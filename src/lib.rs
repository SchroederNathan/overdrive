//! A first-person practice range. One simulation drives the window and capture.
#![forbid(unsafe_code)]
pub mod audio;
mod render;
mod sim;
use exact_game_core::{math::Pose, *};
use exact_game_web::{Renderer, WebGame};
pub use sim::{bindings, State};

pub const SEED: u64 = 1;
pub const IDENTITY: Identity = Identity {
    logic: 0xa9e5_59c9_8436_66fa,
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
        w.insert_resource(State::default());
    }
    fn tick(w: &mut World, input: &Input, _: &Args) {
        let (shot, hit) = w.resource_mut::<State>().step(input);
        let reload = w.resource::<State>().reload;
        audio::tick(w, shot, hit, reload);
    }
    fn present(w: &Read, p: &mut Present, _: &Settings) {
        audio::present(p);
        p.global(|out| {
            out.instance("range").look(Scene(*w.resource::<State>()));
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
