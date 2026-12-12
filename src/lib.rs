//! Overdrive. One simulation drives the window and capture.
#![forbid(unsafe_code)]
pub mod audio;
pub mod enemies;
mod hud;
mod landscape;
mod meadow;
pub mod motion;
mod render;
mod sim;
pub mod world;
use exact_game_core::{math::Pose, *};
use exact_game_web::{Renderer, WebGame};
pub use sim::{bindings, State};

pub const SEED: u64 = 1;
pub const IDENTITY: Identity = Identity {
    logic: 0xd7d1_011e_ad04_0001,
    content: 0,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Args {
    pub paused: bool,
}

#[derive(Clone, PartialEq)]
struct Scene(State);
components! { resources: [State], looks: [Scene] }
pub struct TheGame;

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
    fn setup(w: &mut World, _: &Args) {
        let seed = w.roll(0u64, "overdrive.run") as u32;
        let mut s = State::default();
        s.seed = seed;
        w.insert_resource(s);
    }
    fn tick(w: &mut World, input: &Input, _: &Args) {
        let time = w.resource::<State>().time;
        let (shot, hit) = w.resource_mut::<State>().step(input);
        let s = *w.resource::<State>();
        if time != s.time {
            audio::tick(w, shot, hit, s.reload);
        }
        if s.events != 0 {
            audio::events(w, s.events, s.body.mode());
        }
    }
    fn present(w: &Read, p: &mut Present, _: &Settings) {
        audio::present(p);
        p.global(|out| {
            out.instance("overdrive")
                .look(Scene(*w.resource::<State>()));
        });
    }
    fn view(_: &Read, v: &mut ViewTick) {
        v.camera(Camera::new(Pose::IDENTITY, Lens::orthographic(2.0)));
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
exact_game_web::export_devices!(bindings(), motion);
#[cfg(target_arch = "wasm32")]
exact_game_web_sound::export!(audio::sounds());
