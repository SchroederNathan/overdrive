//! Render one RGBA frame per game tick to stdout, with held input applied before
//! its frame. For mouse look, use `0 lock granted` then e.g. `12 motion 2 -1`.
//! An optional WAV path captures the same ticks through Exact's offline player.
//! Pass --entry N at the end to reproduce a particular basin entry.
#![forbid(unsafe_code)]

#[cfg(not(target_arch = "wasm32"))]
use exact_game_native::{Consume, World};
#[cfg(not(target_arch = "wasm32"))]
use exact_game_native_sound::{Heard, Recorder, HELD};
#[cfg(not(target_arch = "wasm32"))]
use std::io::Write;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), String> {
    use exact_game_native::{held, Event, Gpu, Shown, Start, VIEW};
    use exact_game_web::WebGame;
    use rogue_shooter_exact::{bindings, Args, TheGame, IDENTITY, SEED};

    const USAGE: &str =
        "fix: cargo run --example capture -- WIDTH HEIGHT FRAMES INPUT.script [OUTPUT.wav] [--entry N]";
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (args, entry) = match args.as_slice() {
        [args @ .., flag, value] if flag == "--entry" => {
            (args, value.parse::<u32>().map_err(|_| USAGE)?)
        }
        _ => (args.as_slice(), 0),
    };
    let [width, height, count, path, rest @ ..] = args else {
        return Err(USAGE.into());
    };
    let wav = match rest {
        [] => None,
        [out] if out != path => Some(out),
        _ => return Err(USAGE.into()),
    };
    let size = [width, height].map(|n| n.parse::<u32>().unwrap_or_default());
    let count = count.parse::<u64>().unwrap_or_default();
    if size.contains(&0) || count == 0 {
        return Err(format!(
            "Expected positive dimensions and frame count. {USAGE}"
        ));
    }
    let script = std::fs::read_to_string(path)
        .map_err(|e| format!("{path}: {e}. fix: supply a readable held input file"))?;
    let lines = held::script(&script)?;
    for (tick, line) in &lines {
        if *tick >= count {
            return Err(format!(
                "Input at frame {tick}. fix: increase FRAMES above {tick}"
            ));
        }
        if matches!(
            line,
            held::Line::Event(Event::Size(..)) | held::Line::Draw(_) | held::Line::Args(_)
        ) {
            return Err(format!(
                "Frame {tick}. fix: use only device events in a fixed-size capture"
            ));
        }
    }

    let start = Start::<TheGame>::new(
        IDENTITY,
        Args {
            entry,
            paused: false,
        },
    )
    .seed(SEED)
    .producers(<TheGame as WebGame>::producers);
    let mut session = start.session(None)?;
    let pixels = session.attach(VIEW, size.map(|n| n as f32), 1.0)?;
    let mut world = World::new(session, Some(bindings()), Box::new(Gpu::offscreen(pixels)?))?;
    world.arrive()?;
    world.resume_live()?;
    let mut record = wav
        .map(|path| soundtrack(&mut world, path, count))
        .transpose()?;

    let mut events = lines.into_iter().peekable();
    let mut output = std::io::stdout().lock();
    for frame in 0..count {
        while let Some((_, held::Line::Event(event))) = events.next_if(|(at, _)| *at == frame) {
            world.apply(event)?;
        }
        world.session.advance(1)?;
        if let Some(record) = &mut record {
            record(&mut world)?;
        }
        let Shown::Done(Some(rgba)) = world.draw(1.0, true, &mut |_| {})? else {
            return Err(format!(
                "No pixels for frame {frame}. fix: check the GPU and rerun capture"
            ));
        };
        output
            .write_all(&rgba)
            .map_err(|e| format!("Frame {frame}: {e}. fix: check the output pipe"))?;
    }
    output
        .flush()
        .map_err(|e| format!("{e}. fix: check the output pipe"))
}

#[cfg(not(target_arch = "wasm32"))]
fn soundtrack(
    world: &mut World,
    path: &str,
    ticks: u64,
) -> Result<impl FnMut(&mut World) -> Result<(), String>, String> {
    let hz = u64::from(world.sim().world().hz());
    let length = ticks.saturating_mul(u64::from(HELD.rate)) / hz;
    let stride = HELD.channels * 2;
    let bytes = length.saturating_mul(u64::from(stride));
    if bytes > u64::from(u32::MAX - 36) {
        return Err("Audio exceeds the WAV limit. fix: capture fewer frames".into());
    }
    let bytes = bytes as u32;
    let mut header = Vec::with_capacity(44);
    header.extend(b"RIFF");
    header.extend((bytes + 36).to_le_bytes());
    header.extend(b"WAVEfmt ");
    header.extend(16_u32.to_le_bytes());
    header.extend(1_u16.to_le_bytes()); // Linear PCM
    header.extend(HELD.channels.to_le_bytes());
    header.extend(HELD.rate.to_le_bytes());
    header.extend((HELD.rate * u32::from(stride)).to_le_bytes());
    header.extend(stride.to_le_bytes());
    header.extend(16_u16.to_le_bytes());
    header.extend(b"data");
    header.extend(bytes.to_le_bytes());
    let mut file = std::fs::File::create(path)
        .map_err(|e| format!("{path}: {e}. fix: supply a writable WAV path"))?;
    let error = |e| format!("Audio write failed ({e}). fix: check output volume space");
    file.write_all(&header).map_err(error)?;

    let reader = world.reader();
    let recorder = Recorder::new(Some(HELD));
    recorder.tape().keep = true;
    let bank = rogue_shooter_exact::audio::sounds();
    let mut player = Heard::held(&bank, reader.clone(), recorder.clone());
    let mut pcm = Vec::new();
    let mut written = 0;
    Ok(move |world: &mut World| {
        let mut error_note = None;
        world.read(&reader, &mut |sim, unread| {
            error_note = player.take(sim, unread);
        })?;
        if let Some(note) = error_note {
            return Err(note);
        }
        pcm.clear();
        for sample in recorder.tape().kept.drain(..) {
            pcm.extend(((sample * 32767.0).round() as i16).to_le_bytes());
        }
        written += pcm.len() as u64;
        let frame = world.sim().tick().0;
        if written != frame * u64::from(HELD.rate) / hz * u64::from(stride) {
            return Err(format!(
                "Audio length mismatch at tick {frame}. fix: check the held clock and sample rate"
            ));
        }
        file.write_all(&pcm).map_err(error)
    })
}

#[cfg(target_arch = "wasm32")]
fn main() {}
