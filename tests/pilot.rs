//! Drive the real desktop input path without a window, clock or GPU.
//! OVERDRIVE_RECORD=1 cargo test --test pilot -- --nocapture also writes
//! capture-ready held input to target/pilot/ and prints the frame counts.
#![cfg(not(target_arch = "wasm32"))]

use exact_game_core::math::{atan2, round, sin_cos, sqrt};
use exact_game_native::{held, Start, World, VIEW};
use rogue_shooter_exact::{bindings, world, Args, State, TheGame, IDENTITY, SEED};
use std::f32::consts::{PI, TAU};

fn host(seed: u64) -> World {
    let mut session = Start::<TheGame>::new(IDENTITY, Args::default())
        .seed(seed)
        .session(None)
        .unwrap();
    session.attach(VIEW, [1280., 720.], 1.).unwrap();
    let mut host = World::new(session, Some(bindings()), Box::new(())).unwrap();
    host.arrive().unwrap();
    host.resume_live().unwrap();
    host
}

struct Pilot {
    seed: u64,
    host: World,
    tick: u64,
    held: Vec<&'static str>,
    script: String,
}

impl Pilot {
    fn start() -> Self {
        Self::seeded(SEED)
    }
    fn seeded(seed: u64) -> Self {
        let mut p = Self {
            seed,
            host: host(seed),
            tick: 0,
            held: vec![],
            script: String::new(),
        };
        p.event("lock granted");
        p
    }
    fn state(&self) -> State {
        *self.host.sim().world().resource::<State>()
    }
    fn event(&mut self, command: &str) {
        // Consume exactly the bytes that the offline capture will consume.
        let line = format!("{} {command}\n", self.tick);
        let (_, held::Line::Event(event)) = held::script(&line).unwrap().pop().unwrap() else {
            unreachable!()
        };
        self.host.apply(event).unwrap();
        self.script.push_str(&line);
    }
    fn frame(&mut self, buttons: &[&'static str]) {
        let old = std::mem::take(&mut self.held);
        let name = |b: &str| {
            if b.starts_with("Mouse") {
                "button"
            } else {
                "key"
            }
        };
        for b in old.iter().filter(|b| !buttons.contains(b)) {
            self.event(&format!("{} {b} up", name(b)));
        }
        for b in buttons.iter().filter(|b| !old.contains(b)) {
            self.event(&format!("{} {b} down", name(b)));
        }
        self.held.extend_from_slice(buttons);
        self.host.session.advance(1).unwrap();
        self.tick += 1;
    }
    fn hold(&mut self, buttons: &[&'static str], ticks: usize) {
        for _ in 0..ticks {
            self.frame(buttons);
        }
    }
    /// Turn at a bounded speed using whole device pixels. Return true once
    /// close enough to start moving forward or firing this frame.
    fn face(&mut self, point: [f32; 3]) -> bool {
        let s = self.state();
        let [x, y, z] = s.eye();
        let [dx, dy, dz] = [point[0] - x, point[1] - y, point[2] - z];
        let yaw = (atan2(dx, dy) - s.yaw + PI).rem_euclid(TAU) - PI;
        let pitch = atan2(dz, sqrt(dx * dx + dy * dy)) - s.pitch;
        let [mx, my] = [yaw, -pitch].map(|a| round(a / 0.0025) as i32);
        if mx != 0 || my != 0 {
            self.event(&format!(
                "motion {} {}",
                mx.clamp(-52, 52),
                my.clamp(-52, 52)
            ));
        }
        mx.abs() <= 52 && my.abs() <= 52
    }

    fn fight(&mut self, home: [f32; 2]) {
        let s = self.state();
        let mut buttons = vec![];
        let live = s.horde.bots.iter().filter(|b| b.hp > 0);
        // Prefer near, wounded targets. Finish the escort before the boss.
        let target = live
            .clone()
            .filter(|b| world::clear(s.eye(), b.center()))
            .min_by_key(|b| {
                (
                    b.kind >= 12,
                    b.hp == b.max_hp,
                    (s.distance([b.x, b.y]) * 10.) as u32,
                )
            });
        if let Some(bot) = target {
            let mut point = bot.center();
            point[2] += bot.height() * 0.30;
            if self.face(if world::clear(s.eye(), point) {
                point
            } else {
                bot.center()
            }) {
                buttons.push("MouseLeft");
            }
        }
        if s.weapon != 0 && s.deploy == 0 && s.wave > 1 {
            buttons.push("KeyT");
        }
        let threatened = live
            .clone()
            .any(|b| (1..=5).contains(&b.charge) && s.distance([b.aim[0], b.aim[1]]) < 4.6);
        if threatened && s.body.dodge_cooldown == 0 {
            let (a, b) = sin_cos(s.yaw);
            let dx = home[0] - s.body.x;
            let dy = home[1] - s.body.y;
            let right = dx * b - dy * a;
            let forward = dx * a + dy * b;
            buttons.push(if forward.abs() > right.abs() {
                if forward > 0. {
                    "KeyW"
                } else {
                    "KeyS"
                }
            } else if right > 0. {
                "KeyD"
            } else {
                "KeyA"
            });
            buttons.push("KeyQ");
        }
        self.frame(&buttons);
    }

    fn choose(&mut self, priority: &[usize]) {
        let s = self.state();
        let cards = s.deck();
        assert!(cards.iter().all(|&id| !s.has(id)));
        let i = priority
            .iter()
            .find_map(|p| cards.iter().position(|v| v == p))
            .unwrap_or(0);
        self.hold(&[], 12);
        self.frame(&[["Digit1", "Digit2", "Digit3"][i]]);
        let current = self.state();
        assert!(!current.choosing && current.level() == s.level() + 1);
        if cards[i] < 9 {
            assert!(current.has(cards[i]));
        }
        assert_eq!(current.health, current.max_health());
    }

    fn scavenge(&mut self) {
        let s = self.state();
        let mut keys = Vec::new();
        if s.opened == 0 {
            let [x, y] = world::CHESTS[0];
            if s.nearby_chest() == Some(0) {
                if s.reload == 0 {
                    keys.push("KeyE");
                }
            } else if self.face([x, y, world::floor(x, y) + 1.65]) {
                keys.extend(["KeyW", "KeyV"]);
            }
        }
        if s.opened != 0 && s.ammo < s.capacity() && s.reload == 0 {
            keys.push("KeyR");
        }
        self.frame(&keys);
    }

    fn check_replay(&self) {
        let mut replay = host(self.seed);
        let mut events = held::script(&self.script).unwrap().into_iter().peekable();
        for tick in 0..self.tick {
            while let Some((_, held::Line::Event(event))) = events.next_if(|(at, _)| *at == tick) {
                replay.apply(event).unwrap();
            }
            replay.session.advance(1).unwrap();
        }
        assert!(events.next().is_none());
        assert_eq!(replay.sim().hash(), self.host.sim().hash());
    }

    fn record(&self, name: &str) {
        if self.seed != SEED || std::env::var_os("OVERDRIVE_RECORD").is_none() {
            return;
        }
        std::fs::create_dir_all("target/pilot").unwrap();
        let path = format!("target/pilot/{name}.script");
        std::fs::write(&path, &self.script).unwrap();
        if name == "victory" {
            std::fs::write(
                "target/pilot/victory.hash",
                format!("{} {:016x}\n", self.tick, self.host.sim().hash()),
            )
            .unwrap();
        }
        eprintln!("{name}: {} frames, {path}", self.tick);
    }
}

fn complete(seed: u64, priority: &[usize], last: u32) -> State {
    let mut p = Pilot::seeded(seed);
    let mut home = [0.; 2];
    let mut active = 0;
    let mut seen = 0;
    let mut gate_ticks = 0;
    let mut gates = 0;
    let mut next = 1;
    let mut start = 0;
    let mut boss_shot = false;
    for _ in 0..60 * 1200 {
        let s = p.state();
        if s.health == 0 {
            break;
        }
        if s.gate > 0 {
            if gate_ticks == 0 {
                gates += 1;
                assert_eq!(s.wave, 30 * gates);
                p.record("seal");
            }
            gate_ticks += 1;
            if s.gate == 104 {
                p.record("gate");
            }
            if s.gate == 220 {
                p.record("open");
            }
            if s.gate == 334 {
                p.record("king");
            }
            p.frame(&[]);
            continue;
        }
        if s.wave != active {
            assert_eq!(s.wave, next);
            assert!(s.horde.remaining() > 0);
            if s.wave.is_multiple_of(30) {
                assert_eq!(gate_ticks, rogue_shooter_exact::arena::HANDOFF - 1);
                assert!(s.in_court());
                gate_ticks = 0;
            } else {
                assert!(!s.in_court());
            }
            active = s.wave;
            next += 1;
            home = [s.body.x, s.body.y];
            start = p.tick;
            boss_shot = false;
            let boss = s
                .horde
                .bots
                .iter()
                .find(|b| b.hp > 0 && b.kind >= 12)
                .map(|b| b.kind);
            assert_eq!(
                boss,
                match active {
                    n if n % 30 == 0 => Some(14),
                    n if n % 20 == 0 => Some(13),
                    n if n % 5 == 0 => Some(12),
                    _ => None,
                }
            );
            eprintln!(
                "seed {seed} round {active} frame={} home={home:?} weapon={} hp={} boss={boss:?}",
                p.tick, s.weapon, s.health
            );
            if active > last {
                break;
            }
            seen += s.horde.remaining();
        }
        if active > 0 && p.tick == start + 9 {
            p.record(&format!("wave-{active}"));
        }
        if !boss_shot
            && s.horde
                .bots
                .iter()
                .any(|b| b.kind >= 12 && b.hp != 0 && b.flash != 0)
        {
            p.record(&format!("boss-{active}"));
            boss_shot = true;
        }
        if s.choosing {
            p.choose(priority);
        } else if s.horde.remaining() > 0 {
            p.fight(home);
        } else {
            p.scavenge();
        }
        if !s.choosing && p.state().choosing {
            p.record(&format!("clear-{active}"));
        }
    }
    let s = p.state();
    assert_eq!(
        s.wave,
        last + 1,
        "frame {} at {:?}, {} left, {} kills, {} HP, {} shots, {} hits, perks {:x}",
        p.tick,
        s.eye(),
        s.horde.remaining(),
        s.kills,
        s.health,
        s.shots,
        s.hits,
        s.perks
    );
    assert_eq!(s.kills, seen);
    if last >= 30 {
        assert_eq!(gates, last / 30);
        assert!(!s.in_court() && s.body.y < 650.);
        let stacks = (20..=last).step_by(5).filter(|n| n % 30 != 0).count();
        assert_eq!(s.boosts.iter().sum::<u32>() as usize, stacks);
    }
    assert_eq!(s.perks.count_ones(), 7);
    assert!(s.inventory.count_ones() > 1 && s.gadget != 0);
    p.check_replay();
    p.record("victory");
    s
}

#[test]
fn automatic_rounds_beat_the_king_and_resume_in_the_basin() {
    let mut inventory = 0;
    let mut perks = 0;
    for (seed, priority, last) in [
        (SEED, [5, 3, 1, 4, 6, 8, 2, 0, 7], 30),
        (3, [0, 2, 7, 1, 4, 5, 6, 8, 3], 16),
        (5, [8, 6, 4, 7, 5, 1, 3, 0, 2], 16),
    ] {
        let s = complete(seed, &priority, last);
        perks |= s.perks;
        inventory |= s.inventory;
    }
    assert_eq!((inventory, perks), (0b1111, 0x1ff));
}

#[test]
fn the_second_court_overrides_the_world_breaker_and_returns_to_round_61() {
    let s = complete(3, &[5, 3, 1, 4, 6, 8, 2, 0, 7, 10, 9], 60);
    assert_eq!(s.boosts, [0, 7, 0]);
}

#[test]
fn a_failed_run_stays_dead_until_retry_and_cannot_skip_the_first_wave() {
    let mut p = Pilot::start();
    p.frame(&["KeyE", "KeyT"]);
    assert_eq!((p.state().wave, p.state().deploy), (0, 0));
    p.frame(&["KeyW"]);
    p.frame(&["KeyP"]);
    let s = p.state();
    assert!(s.paused);
    p.hold(&["KeyW", "MouseLeft", "KeyE"], 120);
    assert_eq!(p.state(), s);
    p.frame(&["KeyP"]);
    for _ in 0..60 * 120 {
        if p.state().health == 0 {
            break;
        }
        p.frame(&[]);
    }
    let lost = p.state();
    assert_eq!((lost.health, lost.wave, lost.kills), (0, 1, 0));
    p.hold(&["MouseLeft", "KeyW", "KeyE"], 12);
    assert_eq!(p.state().time, lost.time);
    p.frame(&["Enter"]);
    let fresh = p.state();
    assert_ne!(fresh.seed, lost.seed);
    assert_ne!(fresh.entry, lost.entry);
    assert_ne!([fresh.body.x, fresh.body.y], [lost.body.x, lost.body.y]);
    assert_eq!(
        (fresh.wave, fresh.health, fresh.perks, fresh.opened),
        (0, 100, 0, 0)
    );
}

#[test]
fn walk_double_tap_slide_jump_and_air_dodge_chain() {
    let mut p = Pilot::start();
    p.hold(&["KeyW"], 18);
    assert_eq!(p.state().body.mode(), "WALK");
    p.hold(&["KeyW", "ShiftLeft"], 9);
    assert_eq!(p.state().body.mode(), "SPRINT");
    p.frame(&["KeyW"]);
    p.hold(&["KeyW", "ShiftLeft"], 12);
    let sprint = p.state().body;
    assert_eq!(sprint.mode(), "OVERDRIVE");
    p.hold(&["KeyW", "KeyC"], 8);
    let slide = p.state().body;
    assert_eq!(slide.mode(), "SLIDE");
    assert!(slide.speed() > sprint.speed() && slide.eye() < sprint.eye() - 0.5);
    p.frame(&["KeyW", "Space"]);
    assert!(p.state().body.vz > 7.);
    p.frame(&["KeyA", "KeyQ"]);
    let dodge = p.state().body;
    assert!(dodge.dodging() && dodge.vx < -15. && dodge.z > 0.);
    p.record("slide-jump");
}

#[test]
fn ledge_cache_requires_approach_and_cannot_duplicate_ammo() {
    let mut p = Pilot::start();
    p.hold(&["KeyA"], 62);
    p.hold(&["KeyW", "ShiftLeft"], 39);
    assert!(p.state().body.y < 4.);
    p.hold(&["KeyW", "Space"], 6);
    assert_eq!(p.state().body.mode(), "MANTLE");
    p.record("mantle");
    p.hold(&["KeyW"], 20);
    let s = p.state();
    assert!(s.body.grounded && s.body.z > 1.5 && s.nearby_chest() == Some(1));
    p.frame(&["KeyE"]);
    let loot = p.state();
    assert!(loot.weapon > 0 && loot.opened == 2 && loot.inventory.count_ones() == 2);
    p.frame(&["MouseLeft", "KeyT"]);
    assert!(p.state().field_active());
    let cooldown = p.state().deploy;
    p.frame(&["KeyE"]);
    p.frame(&["KeyX", "KeyT"]);
    assert_eq!(p.state().weapon, 0);
    assert_eq!(p.state().deploy, cooldown - 2);
    p.frame(&[]);
    p.frame(&["KeyX"]);
    let back = p.state();
    assert_eq!((back.weapon, back.ammo), (loot.weapon, loot.ammo - 1));
}

#[test]
fn wall_kick_and_launch_plate_lift_the_player() {
    let mut p = Pilot::start();
    // Release early enough to coast alongside the wall as we turn north.
    p.hold(&["KeyD"], 41);
    p.hold(&["KeyW", "ShiftLeft"], 45);
    p.frame(&["KeyW", "ShiftLeft", "Space"]);
    p.hold(&["KeyW", "ShiftLeft"], 22);
    assert_eq!(p.state().body.mode(), "WALL RUN", "{:?}", p.state().body);
    p.record("wall-run");
    p.frame(&["KeyW", "ShiftLeft", "Space"]);
    let kick = p.state().body;
    assert!(kick.vx < -5. && kick.vz > 7.);
    let mut p = Pilot::start();
    let [x, y, z] = world::pads()[0];
    assert!(p.face([x, y, z + 1.65]));
    for _ in 0..150 {
        p.frame(&["KeyW", "KeyV"]);
        if p.state().body.vz > 20. {
            break;
        }
    }
    assert!(p.state().body.vz > 20.);
    p.hold(&["KeyW"], 50);
    assert!(p.state().body.z > z + 9.);
    p.record("launch");
}

#[test]
fn crossing_the_shore_starts_wading() {
    let mut p = Pilot::start();
    p.hold(&["KeyW", "KeyV"], 60);
    for _ in 0..160 {
        let forward = p.face([-14., 21., 1.65]);
        if forward {
            p.frame(&["KeyW", "ShiftLeft"]);
        } else {
            p.frame(&[]);
        }
        if p.state().body.wet {
            break;
        }
    }
    let state = p.state();
    assert!(state.body.wet);
    assert_eq!(state.body.mode(), "WADE");
    p.record("water");
}

#[test]
fn first_wave_unlocks_a_swing_that_carries_speed_into_a_jump() {
    let mut p = Pilot::start();
    let hook = world::anchors()[0];
    for _ in 0..24 {
        let facing = p.face(hook);
        p.frame(&["MouseRight"]);
        if facing {
            break;
        }
    }
    assert!(p.state().body.tether.is_none());
    p.frame(&["MouseLeft"]);
    for _ in 0..1000 {
        if p.state().choosing {
            break;
        }
        p.fight([0., 0.]);
    }
    assert!(p.state().choosing);
    p.choose(&[0, 1, 2, 3, 4, 5, 6, 7, 8]);
    assert!(p.state().grapple());
    // Different flanks can force a last-second dodge behind the wall.
    // Step back into the open lane before aiming for the original hook.
    for _ in 0..80 {
        let s = p.state();
        if s.distance([0., 0.]) < 1.5 && s.body.speed() < 0.1 {
            break;
        }
        if s.distance([0., 0.]) >= 1.5 && p.face([0., 0., 1.65]) {
            p.frame(&["KeyW", "ShiftLeft"]);
        } else {
            p.frame(&[]);
        }
    }
    assert!(world::clear(p.state().eye(), hook));
    for _ in 0..30 {
        let facing = p.face(hook);
        p.frame(&[]);
        if facing {
            break;
        }
    }
    p.hold(&["MouseRight", "KeyW", "ShiftLeft"], 28);
    let swing = p.state().body;
    assert_eq!(swing.tether, Some(hook));
    assert!(swing.speed() > 12. && swing.z > 0.6);
    p.record("grapple");
    p.frame(&["MouseRight", "KeyW", "Space"]);
    let release = p.state().body;
    assert!(release.tether.is_none() && release.vz > 5.);
    assert!(release.speed() >= swing.speed() - 0.2);
}

#[test]
fn cards_time_out_and_never_block_the_next_wave() {
    let mut p = Pilot::start();
    p.hold(&[], 60);
    for _ in 0..1200 {
        if p.state().choosing {
            break;
        }
        p.fight([0., 0.]);
    }
    let s = p.state();
    assert!(s.choosing);
    assert_eq!(s.wait, 420);
    p.hold(&[], 419);
    assert!(p.state().choosing);
    p.frame(&[]);
    assert!(p.state().has(s.deck()[0]));
    p.hold(&[], 120);
    assert_eq!(p.state().wave, 2);
    assert!(p.state().horde.remaining() > 0);
    p.check_replay();
}

#[test]
fn every_district_has_ordinary_run_entries_and_a_local_first_pack() {
    for (entry, point) in world::STARTS.iter().enumerate() {
        let args = Args {
            entry: entry as u32,
            ..Args::default()
        };
        let mut sim = exact_game_core::Sim::new::<TheGame>(args, SEED, IDENTITY).unwrap();
        sim.step(60);
        let s = *sim.world().resource::<State>();
        assert_eq!([s.body.x, s.body.y], *point);
        assert_eq!(s.wave, 1);
        assert!(s
            .horde
            .bots
            .iter()
            .filter(|b| b.hp > 0)
            .all(|b| s.distance([b.x, b.y]) < 40.));
    }
}

#[test]
fn looking_back_during_a_retreat_keeps_the_same_pursuers_in_sight() {
    let mut p = Pilot::start();
    p.hold(&["KeyW", "ShiftLeft"], 120);
    // Turn through half a circle during the slide, then watch the pack
    // well beyond the old eight-second recovery timeout.
    for frame in 0..30 {
        let turn = if frame == 29 { 39 } else { 42 };
        p.event(&format!("motion {turn} 0"));
        p.frame(&["KeyC"]);
    }
    let mut seen = 0;
    for t in 0..630 {
        let before = p.state();
        p.frame(if t < 450 { &["KeyS"] } else { &[] });
        let after = p.state();
        assert_eq!((after.wave, after.horde.remaining()), (1, 6));
        for (i, b) in before
            .horde
            .bots
            .iter()
            .enumerate()
            .filter(|(_, b)| b.hp > 0)
        {
            let next = after.horde.bots[i];
            let in_front = b.y < before.body.y && world::clear(before.eye(), b.center());
            seen += usize::from(in_front);
            if in_front || before.distance([b.x, b.y]) < 82. {
                assert!(
                    (next.x - b.x).abs() < 0.25
                        && (next.y - b.y).abs() < 0.25
                        && (next.z - b.z).abs() <= 0.49,
                    "slot {i} jumped at frame {}",
                    p.tick
                );
            }
        }
    }
    assert!(seen > 600, "the camera lost the chase");
    assert!(p.state().health > 0 && p.state().body.y > 50.);
    p.check_replay();
    p.record("pursuit");
}
