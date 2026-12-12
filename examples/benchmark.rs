//! Uncapped native offscreen throughput for a slice of a held input recording.
//! Example after OVERDRIVE_RECORD=1 cargo test --test pilot
//! cargo run --release --example benchmark -- 1280 720 6300 300 target/pilot/victory.script
//!
//! Each measured frame includes input, one simulation tick, presentation and
//! GPU submission. Every block ends with a pixel read to drain the GPU queue.
//! The percentile describes block averages. Use a block size of 1 to measure
//! fully serialized frames including the entire readback on every frame.
#![forbid(unsafe_code)]

#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), String> {
    use exact_game_native::{held, Event, Gpu, Shown, Start, World, VIEW};
    use exact_game_web::WebGame;
    use exact_gpu_device::Command;
    use rogue_shooter_exact::{bindings, Args, TheGame, IDENTITY, SEED};
    use std::time::Instant;

    const USAGE: &str = concat!(
        "fix: cargo run --release --example benchmark -- ",
        "WIDTH HEIGHT OFFSET FRAMES [SCRIPT|-] [BLOCK_SIZE]"
    );
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [width, height, offset, frames, options @ ..] = args.as_slice() else {
        return Err(USAGE.into());
    };
    let size = [width, height].map(|n| n.parse::<u32>().unwrap_or_default());
    let offset = offset.parse::<u64>().map_err(|_| USAGE)?;
    let frames = frames.parse::<u64>().map_err(|_| USAGE)?;
    let block = options
        .get(1)
        .map_or(Ok(30), |v| v.parse::<u64>())
        .map_err(|_| USAGE)?;
    if options.len() > 2
        || size.contains(&0)
        || frames == 0
        || block == 0
        || offset.checked_add(frames).is_none()
    {
        return Err(USAGE.into());
    }
    let script = match options.first().map(String::as_str) {
        None | Some("-") => String::new(),
        Some(path) => std::fs::read_to_string(path).map_err(|e| format!("{path} {e}. {USAGE}"))?,
    };
    let events = held::script(&script)?;
    if events
        .iter()
        .any(|(_, cmd)| !matches!(cmd, held::Line::Event(e) if !matches!(e, Event::Size(..))))
    {
        return Err(
            "Expected a fixed view. fix: supply a script of only device events without resizing"
                .into(),
        );
    }
    let mut events = events.into_iter().peekable();
    let mut session = Start::<TheGame>::new(IDENTITY, Args::default())
        .seed(SEED)
        .producers(TheGame::producers)
        .session(None)?;
    let pixels = session.attach(VIEW, size.map(|s| s as f32), 1.)?;
    let mut host = World::new(session, Some(bindings()), Box::new(Gpu::offscreen(pixels)?))?;
    host.arrive()?;
    host.resume_live()?;
    let mut advance = |world: &mut World, tick: u64| -> Result<(), String> {
        while let Some((_, held::Line::Event(e))) = events.next_if(|(at, _)| *at == tick) {
            world.apply(e)?;
        }
        world.session.advance(1)?;
        Ok(())
    };
    let draw = |world: &mut World, read: bool| -> Result<usize, String> {
        let mut calls = 0;
        let result = world.draw(1., read, &mut |frame| {
            calls = frame
                .commands
                .iter()
                .filter(|c| {
                    matches!(
                        c,
                        Command::Draw(..)
                            | Command::DrawIndexed(..)
                            | Command::DrawIndirect(..)
                            | Command::DrawIndexedIndirect(..)
                    )
                })
                .count();
        })?;
        let completed = match result {
            Shown::Done(Some(bytes)) => {
                read && bytes.len() == pixels[0] as usize * pixels[1] as usize * 4
            }
            Shown::Done(None) => !read,
            _ => false,
        };
        if !completed || calls == 0 {
            return Err(
                "Incomplete frame. fix: check the offscreen renderer with ./game inspect".into(),
            );
        }
        Ok(calls)
    };

    for tick in 0..offset {
        advance(&mut host, tick)?;
    }
    // Warm the renderer at the starting state without changing the requested
    // tick range. Fence the last warmup frame before starting the timer.
    for i in 1..=30 {
        draw(&mut host, i == 30)?;
    }
    let mut durations = Vec::new();
    let mut calls = 0;
    let mut done = 0;
    let start = Instant::now();
    while done < frames {
        let count = block.min(frames - done);
        let at = Instant::now();
        for i in 0..count {
            advance(&mut host, offset + done + i)?;
            calls += draw(&mut host, i + 1 == count)?;
        }
        durations.push(at.elapsed().as_secs_f64() * 1000. / count as f64);
        done += count;
    }
    let seconds = start.elapsed().as_secs_f64();
    durations.sort_by(f64::total_cmp);
    let p95 = durations[(durations.len() * 95).div_ceil(100) - 1];
    let slow = durations.last().unwrap();
    let budget = durations.iter().filter(|&&ms| ms > 1000. / 60.).count();
    println!(
        "native offscreen {}x{}  ticks {}..{}  {:.1} fps  {:.2} ms/frame  {:.1} draws/frame",
        pixels[0],
        pixels[1],
        offset,
        offset + frames,
        frames as f64 / seconds,
        seconds * 1000. / frames as f64,
        calls as f64 / frames as f64
    );
    println!(
        "GPU read at most {block} frames apart  p95 block mean {p95:.2} ms  \
         slowest block mean {slow:.2} ms  {budget}/{} blocks above 16.67 ms/frame  hash {:016x}",
        durations.len(),
        host.sim().hash()
    );
    Ok(())
}
