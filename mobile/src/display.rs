//! Both platforms present the same single-sample Exact3 frame. The offscreen
//! path exercises the identical render commands for phone-size inspections.
use exact_gpu_device::{
    Command, Device, Frame, Handle, PresentTarget, ReplyBody, Size, SubmissionId, SurfaceId,
};
use exact_gpu_wgpu::{Presented, WgpuDevice, WindowSurface};
use std::{
    future::Future,
    task::{Context, Poll, Waker},
    time::{Duration, Instant},
};
const SCREEN: SurfaceId = SurfaceId(crate::play::VIEW.0);

fn ready<T>(f: impl Future<Output = T>) -> Result<T, String> {
    match std::pin::pin!(f).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(x) => Ok(x),
        Poll::Pending => Err("GPU request still pending. fix: use a native backend".into()),
    }
}

pub struct Display {
    gpu: WgpuDevice,
    submitted: u64,
}
impl Display {
    pub fn headless([width, height]: [u32; 2]) -> Result<Self, String> {
        let mut gpu = ready(WgpuDevice::new(Default::default()))??;
        gpu.attach(
            SCREEN,
            Handle::new(0, gpu.generation()),
            Size { width, height },
        )?;
        Ok(Self { gpu, submitted: 0 })
    }

    pub fn window(surface: WindowSurface, [width, height]: [u32; 2]) -> Result<Self, String> {
        let gpu = ready(WgpuDevice::for_window(
            surface,
            SCREEN,
            Size { width, height },
            Default::default(),
        ))?
        .map_err(|(reason, _)| reason)?;
        Ok(Self { gpu, submitted: 0 })
    }
    pub fn adapter(&self) -> String {
        format!(
            "{} ({:?})",
            self.gpu.adapter().name,
            self.gpu.adapter().backend
        )
    }
    pub fn resize(&mut self, [width, height]: [u32; 2]) -> Result<(), String> {
        self.gpu.resize(SCREEN, Size { width, height })
    }
    pub fn renew(&mut self, surface: WindowSurface) -> Result<(), String> {
        self.gpu
            .renew(SCREEN, surface)
            .map_err(|(reason, _)| reason)?;
        Ok(())
    }
    pub fn detach(&mut self) {
        self.gpu.take_window(SCREEN);
    }

    pub fn present(&mut self, frame: &Frame) -> Result<Presented, String> {
        self.submit(frame, false)?;
        let shown = self
            .gpu
            .window_presented(SCREEN)
            .filter(|(at, _)| at.0 == self.submitted);
        Ok(shown.map_or(Presented::Again, |s| s.1))
    }

    pub fn read(&mut self, mut frame: Frame) -> Result<Vec<u8>, String> {
        let (pos, texture) = frame
            .commands
            .iter()
            .enumerate()
            .rev()
            .find_map(|(i, c)| match c {
                Command::Present {
                    target: PresentTarget::Surface { texture, .. },
                } => Some((i, *texture)),
                _ => None,
            })
            .ok_or("No surface in frame. fix: attach a mobile game view")?;
        frame
            .commands
            .insert(pos, Command::ReadTexture { texture, into: 1 });
        self.submit(&frame, true)
    }
    fn submit(&mut self, frame: &Frame, read: bool) -> Result<Vec<u8>, String> {
        self.submitted += 1;
        let id = SubmissionId(self.submitted);
        self.gpu.submit(id, frame);
        let mut pixels = vec![];
        let mut committed = false;
        let start = Instant::now();
        loop {
            for reply in self.gpu.poll() {
                match reply.body {
                    ReplyBody::DeviceLost { .. } => {
                        return Err("GPU unavailable. fix: recreate the display".into())
                    }
                    ReplyBody::Fault { reason, .. } => return Err(reason),
                    ReplyBody::Refused(r) => {
                        return Err(format!("GPU command {}: {}", r.command_index, r.reason))
                    }
                    _ if reply.submission != id => {}
                    ReplyBody::Committed => committed = true,
                    ReplyBody::Readback { bytes, .. } => pixels = bytes,
                    _ => {}
                }
            }
            if committed && (!read || !pixels.is_empty()) {
                return Ok(pixels);
            }
            if start.elapsed() > Duration::from_secs(10) {
                return Err("GPU stalled. fix: restart the display".into());
            }
            std::thread::yield_now();
        }
    }
}
