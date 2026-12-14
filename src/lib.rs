//! OVERSLOP. One simulation drives the window and capture.
#![forbid(unsafe_code)]
pub mod arena;
pub mod arsenal;
pub mod audio;
pub mod build;
mod court;
pub mod drive;
pub mod enemies;
mod grapple;
#[cfg(feature = "handheld")]
pub mod handheld;
mod hud;
mod landscape;
mod meadow;
pub mod motion;
pub mod powers;
pub mod preferences;
mod punch;
mod render;
mod sim;
pub mod world;
use exact_game_core::{math::Pose, *};
use exact_game_web::{Renderer, WebGame};
pub use sim::{bindings, State};

pub const SEED: u64 = 1;
pub const IDENTITY: Identity = Identity {
    logic: 0xd7d1_011e_ad05_0024,
    content: 0,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Args {
    pub paused: bool,
    pub entry: u32,
}

#[derive(Clone, PartialEq)]
struct Scene {
    run: State,
    opening: bool,
    pixels: [u32; 2],
}
components! { resources: [State], looks: [Scene] }
pub struct TheGame;

/// Touch controls follow the same screen as the in-game HUD, even when a
/// keyboard, focus change or encounter switches screens during a gesture.
pub const PANEL: Publication<u8> = Publication::named("panel");
pub const TAB: Publication<u8> = Publication::named("tab");

fn panel(s: &State) -> u8 {
    if s.map {
        1
    } else if s.health == 0 {
        3
    } else if s.choosing {
        2
    } else {
        0
    }
}

impl Game for TheGame {
    type Args = Args;

    fn registration() -> Registration {
        audio::register(
            Registration::new()
                .hz(60)
                .pause("paused")
                .list(list())
                .list(exact_game_render_core::list()),
        )
    }
    fn setup(w: &mut World, args: &Args) {
        // Keep the original RNG stream so saved runs and recorded routes replay identically.
        let seed = w.roll(0u64, "overdrive.run") as u32;
        w.insert_resource(State::run(seed ^ args.entry.rotate_left(13), args.entry));
    }
    fn tick(w: &mut World, input: &Input, _: &Args) {
        let (time, reload) = {
            let s = w.resource::<State>();
            (s.time, s.reload)
        };
        let (shot, hit) = w.resource_mut::<State>().step(input);
        let s = *w.resource::<State>();
        let mix = audio::Mix::new(w, s.prefs.volume());
        if s.health == 0 {
            mix.fall(s.hurt);
            return;
        }
        if time != s.time {
            mix.tick(shot, hit, reload, &s);
        }
        mix.events(audio::cues(&s, time != s.time), s.body.mode());
    }
    fn present(w: &Read, p: &mut Present, _: &Settings) {
        audio::present(p, &w.resource::<State>());
        p.global(|out| {
            let s = *w.resource::<State>();
            out.look(Publish::new(PANEL, &panel(&s)));
            out.look(Publish::new(TAB, &s.shop.tab));
        });
    }
    fn view(w: &Read, v: &mut ViewTick) {
        v.camera(Camera::new(Pose::IDENTITY, Lens::orthographic(2.0)));
        // The scene is planned before frame uploads. A resize must invalidate
        // the visible batches even when a paused game advances no ticks.
        let pixels = v.size_pixels();
        v.instance("overslop").look(Scene {
            run: *w.resource::<State>(),
            opening: w.before(Tick(1)),
            pixels,
        });
    }
}

impl WebGame for TheGame {
    fn producers(renderer: &mut Renderer) {
        render::register(renderer);
    }
    fn identity() -> Identity {
        IDENTITY
    }
}

#[cfg(target_arch = "wasm32")]
exact_game_web::export!(TheGame);
#[cfg(target_arch = "wasm32")]
exact_game_web::export_bridge!();
#[cfg(target_arch = "wasm32")]
exact_game_web::export_messages!();
#[cfg(target_arch = "wasm32")]
exact_game_web::export_devices!(bindings(), motion);
#[cfg(target_arch = "wasm32")]
exact_game_web_sound::export!(audio::sounds());

#[cfg(test)]
mod touch_tests {
    use super::*;
    #[test]
    fn only_offer_touch_actions_for_the_current_screen() {
        let mut s = State::default();
        assert_eq!(panel(&s), 0);
        s.map = true;
        assert_eq!(panel(&s), 1);
        s.map = false;
        s.choosing = true;
        assert_eq!(panel(&s), 2);
        s.choosing = false;
        s.health = 0;
        assert_eq!(panel(&s), 3);
    }
}
