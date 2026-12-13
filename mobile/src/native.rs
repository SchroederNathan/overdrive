//! UIKit and Android own the view and their audio devices. They give this
//! bridge display timestamps, stable finger IDs, lifecycle events and PCM
//! requests. The Exact3 world is created and used on one dedicated thread.
use crate::{
    clock::{Clock, Speaker},
    display::Display,
    play::Play,
};
use exact_gpu_wgpu::{Presented, WindowSurface, Windows};
use game::{handheld::Phase, preferences::Preferences};
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle,
};
use std::{
    ffi::{c_char, c_void},
    panic::{catch_unwind, AssertUnwindSafe},
    ptr::NonNull,
    sync::{
        atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering::*},
        mpsc::{self, Receiver, Sender},
        Arc, Mutex,
    },
    thread::{self, ThreadId},
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Viewport {
    width: u32,
    height: u32,
    points_w: f32,
    points_h: f32,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}
impl Viewport {
    fn pixels(&self) -> [u32; 2] {
        [self.width, self.height]
    }
    fn layout(self, play: &mut Play) -> Result<(), String> {
        play.resize(
            self.pixels(),
            [self.points_w, self.points_h],
            [self.left, self.top, self.right, self.bottom],
        )
    }
}

fn unpack(word: u64) -> Preferences {
    if word == 0 {
        return Preferences::default();
    }
    let [fov, detail, shadows, motion, sensitivity, invert, music, hook] = word.to_le_bytes();
    Preferences {
        fov,
        detail,
        shadows,
        motion,
        sensitivity,
        invert,
        music,
        hook,
    }
}
fn pack(p: Preferences) -> u64 {
    u64::from_le_bytes([
        p.fov,
        p.detail,
        p.shadows,
        p.motion,
        p.sensitivity,
        p.invert,
        p.music,
        p.hook,
    ])
}

struct SurfaceOwner {
    pointer: usize,
    ui: ThreadId,
}

#[cfg(target_os = "android")]
impl Drop for SurfaceOwner {
    fn drop(&mut self) {
        extern "C" {
            fn ANativeWindow_release(window: *mut c_void);
        }
        // ANativeWindow_fromSurface transferred one reference to this owner.
        unsafe { ANativeWindow_release(self.pointer as *mut c_void) }
    }
}
impl HasWindowHandle for SurfaceOwner {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        if thread::current().id() != self.ui {
            return Err(HandleError::Unavailable);
        }
        let ptr = NonNull::new(self.pointer as *mut c_void).ok_or(HandleError::Unavailable)?;
        #[cfg(target_os = "ios")]
        let raw = raw_window_handle::UiKitWindowHandle::new(ptr);
        #[cfg(target_os = "android")]
        let raw = raw_window_handle::AndroidNdkWindowHandle::new(ptr);
        // UIKit keeps the view alive until the detach acknowledgement and
        // Android until the surface's own ANativeWindow reference is released.
        Ok(unsafe { WindowHandle::borrow_raw(raw.into()) })
    }
}
impl HasDisplayHandle for SurfaceOwner {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        #[cfg(target_os = "ios")]
        return Ok(DisplayHandle::uikit());
        #[cfg(target_os = "android")]
        return Ok(DisplayHandle::android());
    }
}

enum Event {
    Attach(WindowSurface, Viewport),
    Resize(Viewport),
    Detach(Sender<()>),
    Foreground(bool, Sender<()>),
    Touch(u64, Phase, [f32; 2]),
    Back,
    Frame(u64),
    Quit,
}

struct Shared {
    queued: AtomicBool,
    status: AtomicI32,
    frames: AtomicU64,
    has_run: AtomicBool,
    prefs: AtomicU64,
    audio: Speaker,
    message: Mutex<String>,
}
impl Shared {
    fn fail(&self, description: String) {
        eprintln!("OVERSLOP {description}");
        *self.message.lock().unwrap() = description;
        self.status.store(-1, Release);
    }
}

struct Run {
    screen: Display,
    play: Play,
    clock: Clock,
    size: [u32; 2],
    attached: bool,
    dirty: bool,
}
impl Run {
    fn new(
        entry: u32,
        prefs: Preferences,
        surface: WindowSurface,
        v: Viewport,
    ) -> Result<Self, String> {
        let size = v.pixels();
        let screen = Display::window(surface, size)?;
        let mut play = Play::new(entry, size, prefs)?;
        v.layout(&mut play)?;
        Ok(Self {
            screen,
            play,
            size,
            attached: true,
            dirty: true,
            clock: Default::default(),
        })
    }
    fn resize(&mut self, v: Viewport) -> Result<(), String> {
        if self.size != v.pixels() {
            self.screen.resize(v.pixels())?;
            self.size = v.pixels();
        }
        v.layout(&mut self.play)?;
        self.dirty = true;
        Ok(())
    }
    fn frame(&mut self, shared: &Shared, time: u64) -> Result<(), String> {
        if !self.attached {
            return Ok(());
        }
        if self.play.started() {
            let steps = self.clock.steps(time);
            if steps == 0 && !self.dirty {
                return Ok(());
            }
            let previous = self.play.still();
            for _ in 0..steps {
                shared.audio.push(self.play.tick()?);
            }
            let state = self.play.state();
            shared.prefs.store(pack(state.prefs), Release);
            shared.has_run.store(state.health > 0, Release);
            if !self.dirty && previous.is_some() && previous == self.play.still() {
                return Ok(());
            }
        } else if !self.dirty {
            return Ok(());
        }
        let frame = self.play.frame()?;
        match self.screen.present(&frame)? {
            Presented::Shown => {
                self.dirty = false;
                shared.frames.fetch_add(1, Relaxed);
                shared.status.store(1, Release);
            }
            Presented::Again => self.dirty = true,
            Presented::Lost => {
                self.screen.detach();
                self.attached = false;
                shared.status.store(2, Release);
            }
            Presented::Device => return Err("Graphics device lost. fix: reopen OVERSLOP".into()),
        }
        Ok(())
    }

    fn pause(&mut self, shared: &Shared) -> Result<(), String> {
        self.clock = Clock::default();
        self.play.suspend();
        if self.play.started() {
            self.play.tick()?;
        }
        shared.audio.clear();
        Ok(())
    }
}

fn drive(rx: Receiver<Event>, entry: u32, shared: &Shared) -> Result<(), String> {
    let mut run: Option<Run> = None;
    let mut active = false;
    while let Ok(event) = rx.recv() {
        match event {
            Event::Attach(surface, v) => {
                if let Some(r) = run.as_mut() {
                    r.screen.renew(surface)?;
                    r.attached = true;
                    r.resize(v)?;
                } else {
                    let r = Run::new(entry, unpack(shared.prefs.load(Acquire)), surface, v)?;
                    *shared.message.lock().unwrap() = r.screen.adapter();
                    run = Some(r);
                }
            }
            Event::Resize(v) => {
                if let Some(r) = run.as_mut().filter(|r| r.attached) {
                    r.resize(v)?;
                }
            }
            Event::Detach(done) => {
                if let Some(r) = run.as_mut() {
                    if active {
                        r.pause(shared)?;
                    }
                    r.screen.detach();
                    r.attached = false;
                }
                let _ = done.send(());
            }
            Event::Foreground(on, done) => {
                if let Some(r) = run.as_mut() {
                    if active && !on {
                        r.pause(shared)?;
                    }
                    r.clock = Clock::default();
                    r.dirty = true;
                }
                active = on;
                let _ = done.send(());
            }
            Event::Touch(id, phase, point) => {
                if let Some(r) = run.as_mut().filter(|r| active && r.attached) {
                    r.play.touch(id, phase, point);
                }
            }
            Event::Back => {
                if let Some(r) = run.as_mut() {
                    r.play.back();
                }
            }
            Event::Frame(stamp) => {
                shared.queued.store(false, Release);
                if let Some(r) = run.as_mut().filter(|_| active) {
                    r.frame(shared, stamp)?;
                }
            }
            Event::Quit => break,
        }
    }
    Ok(())
}

pub struct Overslop {
    windows: Windows,
    tx: Sender<Event>,
    thread: thread::JoinHandle<()>,
    shared: Arc<Shared>,
}

impl Overslop {
    fn send(&self, event: Event) {
        let _ = self.tx.send(event);
    }
    fn sync(&self, f: impl FnOnce(Sender<()>) -> Event) {
        let (tx, rx) = mpsc::channel();
        self.send(f(tx));
        // Disconnection on initialization failure also releases the waiter.
        let _ = rx.recv();
    }
}

// The C interface in overslop.h only accepts the live pointer returned by
// overslop_new. Its owner stops callbacks before dropping that pointer.
#[no_mangle]
pub extern "C" fn overslop_new(entry: u32, preferences: u64) -> *mut Overslop {
    catch_unwind(|| {
        let (tx, rx) = mpsc::channel();
        let shared = Arc::new(Shared {
            queued: AtomicBool::new(false),
            status: AtomicI32::new(0),
            frames: AtomicU64::new(0),
            has_run: AtomicBool::new(false),
            prefs: AtomicU64::new(preferences),
            audio: Speaker::new(),
            message: Mutex::new(String::new()),
        });
        let output = shared.clone();
        let windows = Windows::new();
        let Ok(thread) = thread::Builder::new()
            .name("OVERSLOP".into())
            .stack_size(8 << 20)
            .spawn(
                move || match catch_unwind(AssertUnwindSafe(|| drive(rx, entry, &output))) {
                    Ok(Ok(())) => {}
                    Ok(Err(reason)) => output.fail(reason),
                    Err(panic) => {
                        let why = panic
                            .downcast_ref::<String>()
                            .map(String::as_str)
                            .or_else(|| panic.downcast_ref::<&str>().copied())
                            .unwrap_or("Unknown graphics error");
                        output.fail(format!("{why}. fix: reopen OVERSLOP"));
                    }
                },
            )
        else {
            return std::ptr::null_mut();
        };
        Box::into_raw(Box::new(Overslop {
            windows,
            tx,
            thread,
            shared,
        }))
    })
    .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn overslop_destroy(ptr: *mut Overslop) {
    if ptr.is_null() {
        return;
    }
    let game = unsafe { Box::from_raw(ptr) };
    game.send(Event::Quit);
    let _ = game.thread.join();
}
#[no_mangle]
pub extern "C" fn overslop_attach(game: &Overslop, window: *mut c_void, v: Viewport) {
    if window.is_null() {
        return;
    }
    let owner = SurfaceOwner {
        pointer: window as usize,
        ui: thread::current().id(),
    };
    game.shared.status.store(0, Release);
    match catch_unwind(AssertUnwindSafe(|| game.windows.surface(owner))) {
        Ok(Ok(surface)) => game.send(Event::Attach(surface, v)),
        Ok(Err(reason)) => game.shared.fail(reason),
        Err(_) => game
            .shared
            .fail("No render surface. fix: reopen OVERSLOP".into()),
    }
}
#[no_mangle]
pub extern "C" fn overslop_resize(game: &Overslop, v: Viewport) {
    game.send(Event::Resize(v));
}
#[no_mangle]
pub extern "C" fn overslop_detach(game: &Overslop) {
    game.sync(Event::Detach);
}
#[no_mangle]
pub extern "C" fn overslop_foreground(game: &Overslop, on: bool) {
    if on {
        game.send(Event::Foreground(true, mpsc::channel().0));
    } else {
        game.sync(|done| Event::Foreground(false, done));
    }
}
#[no_mangle]
pub extern "C" fn overslop_touch(game: &Overslop, id: u64, phase: i32, x: f32, y: f32) {
    let phase = match phase {
        0 => Phase::Down,
        1 => Phase::Move,
        2 => Phase::Up,
        _ => Phase::Cancel,
    };
    game.send(Event::Touch(id, phase, [x, y]));
}
#[no_mangle]
pub extern "C" fn overslop_back(game: &Overslop) {
    game.send(Event::Back);
}
#[no_mangle]
pub extern "C" fn overslop_frame(game: &Overslop, timestamp_ns: u64) {
    if !game.shared.queued.swap(true, AcqRel) {
        game.send(Event::Frame(timestamp_ns));
    }
}
#[no_mangle]
pub extern "C" fn overslop_preferences(game: &Overslop) -> u64 {
    game.shared.prefs.load(Acquire)
}
#[no_mangle]
pub extern "C" fn overslop_frames(game: &Overslop) -> u64 {
    game.shared.frames.load(Relaxed)
}
#[no_mangle]
pub extern "C" fn overslop_has_run(game: &Overslop) -> bool {
    game.shared.has_run.load(Acquire)
}
#[no_mangle]
pub extern "C" fn overslop_status(game: &Overslop) -> i32 {
    game.shared.status.load(Acquire)
}
#[no_mangle]
pub unsafe extern "C" fn overslop_message(game: &Overslop, output: *mut c_char, capacity: u32) {
    if output.is_null() || capacity == 0 {
        return;
    }
    let Ok(message) = game.shared.message.lock() else {
        return;
    };
    let n = message.len().min(capacity as usize - 1);
    // Caller supplies a writable byte buffer of the declared capacity.
    unsafe {
        std::ptr::copy_nonoverlapping(message.as_ptr(), output.cast(), n);
        *output.add(n) = 0;
    }
}
#[no_mangle]
pub unsafe extern "C" fn overslop_samples(game: &Overslop, output: *mut f32, frames: u32) {
    if output.is_null() || frames == 0 {
        return;
    }
    // Two float samples per frame. Only the platform audio callback writes it.
    game.shared
        .audio
        .pull(unsafe { std::slice::from_raw_parts_mut(output, frames as usize * 2) });
}
