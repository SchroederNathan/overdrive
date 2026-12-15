//! Render one RGBA frame per game tick to stdout, with held input applied before
//! its frame. For mouse look, use `0 lock granted` then e.g. `12 motion 2 -1`.
//! An optional WAV path captures the same ticks with the recorded listener volume.
//! Pass --entry N to reproduce a basin opening. For seeded pilot recordings,
//! pass the third field of the .hash file as --seed N. With --at T1,T2,...
//! draw only the listed completed ticks, in order, and log their simulation
//! hashes on stderr. Input and optional sound still run for the whole range.
//! With a .duo recording, pass --seat 0 through 3 for a recorded courier.
#![forbid(unsafe_code)]

#[cfg(not(target_arch = "wasm32"))]
#[path = "capture/output.rs"]
mod output;

#[cfg(not(target_arch = "wasm32"))]
use exact_game_native::{Consume, World};
#[cfg(not(target_arch = "wasm32"))]
use exact_game_native_sound::{Heard, Recorder, HELD};
#[cfg(not(target_arch = "wasm32"))]
use std::io::Write;

#[cfg(not(target_arch = "wasm32"))]
fn selection(list: &str, end: u64) -> Result<Vec<u64>, String> {
    let mut ticks = Vec::new();
    for field in list.split(',') {
        let tick = field.parse::<u64>().unwrap_or(0);
        if tick > end || tick <= ticks.last().copied().unwrap_or(0) {
            return Err(format!("Invalid selection {list:?}. fix: pass --at with increasing, comma-separated ticks in 1..={end}"));
        }
        ticks.push(tick);
    }
    Ok(ticks)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn selection_names_complete_frames_in_stream_order() {
    assert_eq!(selection("1,2,85", 85).unwrap(), [1, 2, 85]);
    for list in ["", "0", "2,1", "4,4", "1,", "-1", "x", "1,86"] {
        assert!(selection(list, 85).is_err(), "{list}");
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), String> {
    use exact_game_native::{held, Event, Gpu, Shown, Start, VIEW};
    use exact_game_web::WebGame;
    use rogue_shooter_exact::{
        bindings,
        online::replay::{Playback, Tape},
        Args, TheGame, IDENTITY, SEED,
    };

    const USAGE: &str =
        "fix: cargo run --example capture -- WIDTH HEIGHT FRAMES INPUT.script [OUTPUT.wav] [--entry N] [--seed N] [--at T1,T2,...] [--seat 0|1|2|3]";
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [width, height, count, path, rest @ ..] = args.as_slice() else {
        return Err(USAGE.into());
    };
    let size = [width, height].map(|n| n.parse::<u32>().unwrap_or_default());
    let count = count.parse::<u64>().unwrap_or_default();
    if size.contains(&0) || count == 0 {
        return Err(format!(
            "Expected positive dimensions and frame count. {USAGE}"
        ));
    }
    let (wav, flags) = match rest {
        [out, flags @ ..] if !out.starts_with("--") => (Some(out), flags),
        _ => (None, rest),
    };
    let mut seat = None;
    let (mut entry, mut seed, mut ticks) = (None, None, None);
    for pair in flags.chunks(2) {
        match pair {
            [key, value]
                if key == "--seat"
                    && seat.is_none()
                    && matches!(value.as_str(), "0" | "1" | "2" | "3") =>
            {
                seat = Some(value.parse::<u8>().map_err(|_| USAGE)?)
            }
            [key, value] if key == "--entry" && entry.is_none() => {
                entry = Some(value.parse::<u32>().map_err(|_| USAGE)?)
            }
            [key, value] if key == "--seed" && seed.is_none() => {
                seed = Some(value.parse::<u64>().map_err(|_| USAGE)?)
            }
            [key, value] if key == "--at" && ticks.is_none() => {
                ticks = Some(selection(value, count)?)
            }
            _ => return Err(USAGE.into()),
        }
    }
    let tape = if let Some(slot) = seat {
        if entry.is_some() || seed.is_some() {
            return Err(format!("Recording supplies its seed and entry. {USAGE}"));
        }
        let bytes = std::fs::read(path)
            .map_err(|e| format!("{path}: {e}. fix: supply a readable .duo recording"))?;
        let tape = Tape::read(bytes)?;
        if count > tape.len() as u64 {
            return Err(format!(
                "Recording has {} frames. fix: reduce FRAMES",
                tape.len()
            ));
        }
        Some((tape, slot))
    } else {
        None
    };
    let lines = if tape.is_some() {
        Vec::new()
    } else {
        let script = std::fs::read_to_string(path)
            .map_err(|e| format!("{path}: {e}. fix: supply a readable held input file"))?;
        held::script(&script)?
    };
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

    let mut session = if let Some((tape, _)) = &tape {
        Start::<Playback>::new(
            IDENTITY,
            Args {
                entry: tape.entry,
                paused: false,
            },
        )
        .seed(SEED)
        .producers(<TheGame as WebGame>::producers)
        .session(None)?
    } else {
        Start::<TheGame>::new(
            IDENTITY,
            Args {
                entry: entry.unwrap_or(0),
                paused: false,
            },
        )
        .seed(seed.unwrap_or(SEED))
        .producers(<TheGame as WebGame>::producers)
        .session(None)?
    };
    let pixels = session.attach(VIEW, size.map(|n| n as f32), 1.0)?;
    let mut world = World::new(session, Some(bindings()), Box::new(Gpu::offscreen(pixels)?))?;
    world.arrive()?;
    world.resume_live()?;
    let mut record = wav
        .map(|out| soundtrack(&mut world, path, out, count))
        .transpose()?;

    let mut events = lines.into_iter().peekable();
    let mut output = std::io::stdout().lock();
    let mut selected = ticks.map(|ticks| ticks.into_iter().peekable());
    for frame in 0..count {
        while let Some((_, held::Line::Event(event))) = events.next_if(|(at, _)| *at == frame) {
            world.apply(event)?;
        }
        if let Some((tape, slot)) = &tape {
            world.session.input(tape.event(frame as usize, *slot)?)?;
        }
        world.session.advance(1)?;
        if let Some(record) = &mut record {
            record(&mut world)?;
        }
        if let Some(next) = &mut selected {
            if next.next_if_eq(&(frame + 1)).is_none() {
                continue;
            }
            eprintln!("tick {} {:016x}", frame + 1, world.session.hash()?);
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
    input: &str,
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
    let mut file = output::audio(input, path)?;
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
            let prefs = sim.world().resource::<rogue_shooter_exact::State>().prefs;
            player.volume(exact_game_audio::BusId::MASTER.0, prefs.master_level());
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
