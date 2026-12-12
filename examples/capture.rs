//! Render one RGBA frame per game tick to stdout, with held input applied before
//! its frame. For mouse look, use `0 lock granted` then e.g. `12 motion 2 -1`.
#![forbid(unsafe_code)]

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), String> {
    use exact_game_native::{held, Event, Gpu, Shown, Start, World, VIEW};
    use exact_game_web::WebGame;
    use rogue_shooter_exact::{bindings, Args, TheGame, IDENTITY, SEED};
    use std::io::Write;

    const USAGE: &str = "fix: cargo run --example capture -- WIDTH HEIGHT FRAMES INPUT.script";
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [width, height, count, path] = args.as_slice() else {
        return Err(USAGE.into());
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

    let start = Start::<TheGame>::new(IDENTITY, Args::default())
        .seed(SEED)
        .producers(<TheGame as WebGame>::producers);
    let mut session = start.session(None)?;
    let pixels = session.attach(VIEW, size.map(|n| n as f32), 1.0)?;
    let mut world = World::new(session, Some(bindings()), Box::new(Gpu::offscreen(pixels)?))?;
    world.arrive()?;
    world.resume_live()?;

    let mut events = lines.into_iter().peekable();
    let mut output = std::io::stdout().lock();
    for frame in 0..count {
        while let Some((_, held::Line::Event(event))) = events.next_if(|(at, _)| *at == frame) {
            world.apply(event)?;
        }
        world.session.advance(1)?;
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

#[cfg(target_arch = "wasm32")]
fn main() {}
