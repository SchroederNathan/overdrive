//! OVERSLOP. One simulation drives the window and capture.
#![forbid(unsafe_code)]
pub mod arena;
pub mod arsenal;
pub mod audio;
pub mod build;
mod controls;
pub mod coop;
mod court;
pub mod crosswind;
pub mod drive;
pub mod enemies;
mod grapple;
#[cfg(feature = "handheld")]
pub mod handheld;
mod hud;
mod landscape;
mod meadow;
pub mod motion;
pub mod online;
pub mod powers;
pub mod preferences;
mod punch;
mod render;
mod sim;
pub mod world;
use crosswind::session::Session;
use exact_game_core::{math::Pose, *};
use exact_game_web::{Renderer, WebGame};
use online::Online;
use preferences::Picture;
pub use sim::{bindings, Runner, State};

pub const SEED: u64 = 1;
pub const IDENTITY: Identity = Identity {
    logic: 0xd7d1_011e_ad05_002a,
    content: 0,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Args {
    pub paused: bool,
    pub entry: u32,
}

#[derive(Clone, Copy, PartialEq)]
struct Buddy {
    slot: usize,
    runner: Runner,
    distance: f32,
    helping: bool,
    rescues_local: bool,
}

#[derive(Clone, Copy, PartialEq)]
struct Team {
    local: usize,
    count: usize,
    votes: [bool; exact_game_net::MAX_PLAYERS],
    rescue: [u16; exact_game_net::MAX_PLAYERS],
    peers: [Option<Buddy>; exact_game_net::MAX_PLAYERS - 1],
}

impl Team {
    fn from_squad(run: &coop::Squad, local: usize) -> Self {
        let here = run.runner(local).body;
        let mut slots = (0..run.count()).filter(|&i| i != local);
        let peers = std::array::from_fn(|_| {
            let slot = slots.next()?;
            let runner = *run.runner(slot);
            let p = runner.body;
            let (dx, dy, dz) = (p.x - here.x, p.y - here.y, p.z - here.z);
            Some(Buddy {
                slot,
                runner,
                distance: (dx * dx + dy * dy + dz * dz).sqrt(),
                helping: run.can_rescue(local, slot),
                rescues_local: run.can_rescue(slot, local),
            })
        });
        Self {
            local,
            count: run.count(),
            votes: run.votes,
            rescue: run.rescue,
            peers,
        }
    }

    fn others(&self) -> impl Iterator<Item = &Buddy> {
        self.peers.iter().flatten()
    }

    fn watch(&self) -> Option<&Buddy> {
        self.others()
            .filter(|b| b.runner.health > 0)
            .min_by(|a, b| {
                b.rescues_local
                    .cmp(&a.rescues_local)
                    .then_with(|| a.distance.total_cmp(&b.distance))
            })
    }
}

#[derive(Clone, Copy, PartialEq)]
struct ArenaView {
    game: crosswind::Match,
    slot: usize,
    board: bool,
    practice: bool,
}

#[derive(Clone, PartialEq)]
struct Scene {
    coop_epoch: Option<u32>,
    arena: Option<ArenaView>,
    run: State,
    team: Option<Team>,
    opening: bool,
    pixels: [u32; 2],
    scale: u8,
}
components! { saved: [Session], resources: [State, Picture, Online], looks: [Scene] }
pub struct TheGame;

/// Touch controls follow the same screen as the in-game HUD, even when a
/// keyboard, focus change or encounter switches screens during a gesture.
pub const PANEL: Publication<u8> = Publication::named("panel");
pub const TAB: Publication<u8> = Publication::named("tab");

fn arena_panel(session: &Session) -> u8 {
    if session.live.winner.is_none() {
        5
    } else if session.local() {
        6
    } else {
        7
    }
}

fn screen_panel(s: &State, can_revive: bool) -> u8 {
    if s.map {
        1
    } else if s.health == 0 && can_revive {
        4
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
                .list(exact_game_post::scene_scale_list())
                .list(exact_game_render_core::list()),
        )
    }
    fn setup(w: &mut World, args: &Args) {
        // Keep the original RNG stream so saved runs and recorded routes replay identically.
        let seed = w.roll(0u64, "overdrive.run") as u32;
        w.insert_resource(State::run(seed ^ args.entry.rotate_left(13), args.entry));
        w.insert_resource(Picture::default());
        w.insert_resource(Online::default());
    }
    fn tick(w: &mut World, input: &Input, _: &Args) {
        for msg in input.messages().iter().filter(|m| m.topic == "picture") {
            if let Ok(mut picture) = msg.value::<Picture>() {
                picture.scale = picture.scale.clamp(45, 100);
                picture.adaptive = picture.adaptive.min(1);
                *w.resource_mut::<Picture>() = picture;
            }
        }
        let (time, reload) = {
            let s = w.resource::<State>();
            (s.time, s.reload)
        };
        let (shot, hit) =
            match crosswind::session::play(w, input).or_else(|| online::play(w, input)) {
                Some(online::Update::Waiting) => return,
                Some(online::Update::Played { shot, hit }) => (shot, hit),
                None => w.resource_mut::<State>().step(input),
            };
        mix(w, time, reload, shot, hit);
    }
    fn present(w: &Read, p: &mut Present, _: &Settings) {
        audio::present(p, &w.resource::<State>());
        p.global(|out| {
            let s = *w.resource::<State>();
            let can_revive = w
                .resource::<Online>()
                .live()
                .is_some_and(|(d, _)| !d.wiped());
            let panel = w
                .query::<&Session>()
                .iter()
                .next()
                .map_or_else(|| screen_panel(&s, can_revive), |(_, a)| arena_panel(a));
            out.look(Publish::new(PANEL, &panel));
            out.look(Publish::new(TAB, &s.shop.tab));
        });
    }
    fn view(w: &Read, v: &mut ViewTick) {
        v.camera(Camera::new(Pose::IDENTITY, Lens::orthographic(2.0)));
        // The scene is planned before frame uploads. A resize must invalidate
        // the visible batches even when a paused game advances no ticks.
        let pixels = v.size_pixels();
        let scale = w.resource::<Picture>().scale;
        #[cfg(target_arch = "wasm32")]
        exact_game_post::scene_scale(v, scale);
        let online = w.resource::<Online>();
        let team = online.live().map(|(run, slot)| Team::from_squad(run, slot));
        let arena = w.query::<&Session>().iter().next().map(|(_, c)| ArenaView {
            game: c.live,
            slot: usize::from(c.slot),
            board: c.board,
            practice: c.local(),
        });
        v.instance("overslop").look(Scene {
            coop_epoch: online.camera_epoch(),
            arena,
            team,
            run: *w.resource::<State>(),
            opening: arena.is_none() && w.before(Tick(1)),
            pixels,
            scale,
        });
    }
}

fn mix(w: &World, time: u32, reload: u32, shot: bool, hit: bool) {
    let s = *w.resource::<State>();
    let mix = audio::Mix::new(w);
    if s.health == 0 {
        mix.fall(s.hurt);
        return;
    }
    if time != s.time {
        mix.tick(shot, hit, reload, &s);
    }
    mix.events(audio::cues(&s, time != s.time), s.body.mode());
}

impl WebGame for TheGame {
    #[cfg(target_arch = "wasm32")]
    fn renderer(caps: exact_game_web::Capabilities, generation: u32, lifetime: u64) -> Renderer {
        Renderer::for_post(caps, generation, lifetime)
    }
    fn producers(renderer: &mut Renderer) {
        #[cfg(target_arch = "wasm32")]
        renderer.add(exact_game_post::ScaledScene::default());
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
    fn competitive_respawns_keep_the_controls_until_the_actual_result() {
        let mut arena = Session::practice(crosswind::Mode::FreeForAll);
        arena.live.players[0].hp = 0;
        assert_eq!(arena_panel(&arena), 5);
        arena.live.winner = Some(3);
        assert_eq!(arena_panel(&arena), 6);
    }

    #[test]
    fn only_offer_touch_actions_for_the_current_screen() {
        let mut s = State::default();
        assert_eq!(screen_panel(&s, false), 0);
        s.map = true;
        assert_eq!(screen_panel(&s, false), 1);
        s.map = false;
        s.choosing = true;
        assert_eq!(screen_panel(&s, false), 2);
        s.choosing = false;
        s.health = 0;
        assert_eq!(screen_panel(&s, false), 3);
        assert_eq!(screen_panel(&s, true), 4, "a friend can still revive us");
    }
}
