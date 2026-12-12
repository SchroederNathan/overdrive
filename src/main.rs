//! The game in a window: `cargo run`. `cargo run -- --held --ticks 60 --hash` runs
//! it with no window and prints the hash it ran to; add `--screenshot frame.png` to
//! inspect a deterministic render.
#![forbid(unsafe_code)]

#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    use exact_game_native::{run, Options, Start};
    use exact_game_web::WebGame;
    use rogue_shooter_exact::{bindings, Args, TheGame, IDENTITY, SEED};

    let start = Start::new(IDENTITY, Args::default())
        .seed(SEED)
        .producers(<TheGame as WebGame>::producers)
        .consumer(|run, reader| {
            exact_game_native_sound::consumer(&rogue_shooter_exact::audio::sounds(), run, reader)
        });
    run::<TheGame>(Options {
        title: "Overdrive",
        start,
        bindings: Some(bindings()),
        size: [1280.0, 720.0],
    })
}

#[cfg(target_arch = "wasm32")]
fn main() {}
