//! The game in a window: `cargo run`. `cargo run -- --held --ticks 60 --hash` runs
//! it with no window and prints the hash it ran to; add `--screenshot frame.png` to
//! inspect a deterministic render.
#![forbid(unsafe_code)]

#[cfg(not(target_arch = "wasm32"))]
mod output {
    use exact_game_audio::BusId;
    use exact_game_core::Sim;
    use exact_game_native::{Consume, Consumer, Wake};
    use exact_game_web::Unread;
    use rogue_shooter_exact::State;

    /// The device owns already mixed audio. Update it before handing it any
    /// new cues so a change also affects sounds that started before Pause.
    pub struct Output(pub Consumer);

    impl Consume for Output {
        fn take(&mut self, sim: &Sim, unread: Unread<'_>) -> Option<String> {
            let prefs = sim.world().resource::<State>().prefs;
            self.volume(BusId::MASTER.0, prefs.master_level());
            self.0.take(sim, unread)
        }

        fn volume(&mut self, bus: u64, level: u16) {
            self.0.volume(bus, level);
        }

        fn suspend(&mut self, on: bool) {
            self.0.suspend(on);
        }

        fn wake_by(&mut self, wake: Wake) {
            self.0.wake_by(wake);
        }

        fn finish(&mut self) -> Option<String> {
            self.0.finish()
        }
    }

    #[test]
    fn the_desktop_device_receives_the_level_before_each_batch() {
        use rogue_shooter_exact::{preferences::Preferences, Args, TheGame, IDENTITY, SEED};
        struct Device(Option<u16>);
        impl Consume for Device {
            fn volume(&mut self, bus: u64, level: u16) {
                assert_eq!(bus, BusId::MASTER.0);
                self.0 = Some(level);
            }
            fn take(&mut self, _: &Sim, _: Unread<'_>) -> Option<String> {
                self.0.take().map(|n| n.to_string())
            }
            fn suspend(&mut self, _: bool) {}
            fn finish(&mut self) -> Option<String> {
                None
            }
        }
        let mut output = Output(Box::new(Device(None)));
        let mut sim = Sim::new::<TheGame>(Args::default(), SEED, IDENTITY).unwrap();
        let empty = Unread {
            lost: 0,
            entries: &[],
            history: 0,
        };
        // Exact can restore a device setting before the first game tick.
        output.volume(BusId::MASTER.0, 425);
        assert_eq!(output.0.take(&sim, empty).as_deref(), Some("425"));
        for (master, muted, expected) in
            [(100, 0, "1000"), (35, 1, "0"), (35, 0, "350"), (0, 0, "0")]
        {
            sim.send(
                "preferences",
                Preferences {
                    master,
                    muted,
                    ..Default::default()
                },
            )
            .unwrap();
            sim.step(1);
            assert_eq!(output.take(&sim, empty).as_deref(), Some(expected));
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    use exact_game_native::{run, Options, Start};
    use exact_game_web::WebGame;
    use rogue_shooter_exact::{bindings, Args, TheGame, IDENTITY, SEED};

    // Only a plain interactive launch varies. Captures, scripts and held
    // runs always start at the same crossroads as the replay pilot.
    let mut args = Args::default();
    if std::env::args_os().nth(1).is_none() {
        let micros = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_micros();
        args.entry = (micros ^ (micros >> 16)) as u32;
    }
    let start = Start::new(IDENTITY, args)
        .seed(SEED)
        .producers(<TheGame as WebGame>::producers)
        .consumer(|run, reader| {
            Box::new(output::Output(exact_game_native_sound::consumer(
                &rogue_shooter_exact::audio::sounds(),
                run,
                reader,
            )))
        });
    run::<TheGame>(Options {
        title: "OVERSLOP",
        start,
        bindings: Some(bindings()),
        size: [1280.0, 720.0],
    })
}

#[cfg(target_arch = "wasm32")]
fn main() {}
