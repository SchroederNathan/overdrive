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
}

#[cfg(test)]
#[path = "tests.rs"]
mod gestures;

#[cfg(any(target_os = "ios", target_os = "android", test))]
mod clock;
#[cfg(any(target_os = "ios", target_os = "android"))]
mod native;
