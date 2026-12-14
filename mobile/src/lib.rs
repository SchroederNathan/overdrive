//! Native, offline phone host for OVERSLOP.

pub mod display;
pub mod play;
#[cfg(test)]
mod tests {
    #[test]
    fn native_game_starts_with_the_same_simulation_as_the_web_build() {
        use exact_game_session::core::Sim;
        let mut sim =
            Sim::new::<game::TheGame>(game::Args::default(), game::SEED, game::IDENTITY).unwrap();
        sim.step(60);
        let s = sim.world().resource::<game::State>();
        assert_eq!(s.wave, 1);
        assert_eq!(s.horde.remaining(), 9);
    }

    #[test]
    fn phone_and_tablet_frames_resize_both_multisampled_attachments() {
        use exact_gpu_device::{Command, Format, SampleCount};
        let mut play = super::play::Play::new(0, [2080, 960], Default::default()).unwrap();
        for [w, h] in [[2080, 960], [1600, 1200]] {
            play.resize([w, h], [w as f32 / 2., h as f32 / 2.], [0.; 4])
                .unwrap();
            let mut attachments = [false; 2];
            for cmd in play.frame().unwrap().commands {
                if let Command::CreateTexture(_, desc) = cmd {
                    if desc.samples == SampleCount::Four
                        && [desc.size.width, desc.size.height] == [w, h]
                    {
                        attachments[usize::from(desc.format == Format::Depth32Float)] = true;
                    }
                }
            }
            assert_eq!(attachments, [true, true], "color and depth at {w} × {h}");
        }
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod gestures;

#[cfg(any(target_os = "ios", target_os = "android", test))]
mod clock;
#[cfg(any(target_os = "ios", target_os = "android"))]
mod native;
#[cfg(any(target_os = "ios", target_os = "android", test))]
mod settings;
