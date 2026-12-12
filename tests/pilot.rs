//! Drive the real desktop input path without a window, clock or GPU.
//! OVERDRIVE_RECORD=1 cargo test --test pilot -- --nocapture also writes
//! capture-ready held input to target/pilot/ and prints the frame counts.
#![cfg(not(target_arch = "wasm32"))]

use exact_game_core::math::{atan2, round, sin_cos, sqrt};
use exact_game_native::{held, Start, World, VIEW};
use rogue_shooter_exact::{bindings, world, Args, State, TheGame, IDENTITY, SEED};
use std::f32::consts::{PI, TAU};

fn host() -> World {
    let mut session = Start::<TheGame>::new(IDENTITY, Args::default())
        .seed(SEED)
        .session(None)
        .unwrap();
    session.attach(VIEW, [1280., 720.], 1.).unwrap();
    let mut host = World::new(session, Some(bindings()), Box::new(())).unwrap();
    host.arrive().unwrap();
    host.resume_live().unwrap();
    host
}

struct Pilot {
    host: World,
    tick: u64,
    held: Vec<&'static str>,
    script: String,
}

impl Pilot {
    fn start() -> Self {
        let mut p = Self {
            host: host(),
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
        // Prefer near, wounded targets. Finish the escort before either boss.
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

    fn choose(&mut self) {
        let s = self.state();
        let cards = s.deck();
        assert!(cards.iter().all(|&id| !s.has(id)));
        let priority = [5, 3, 1, 4, 6, 8, 2, 0, 7];
        let i = priority
            .iter()
            .find_map(|p| cards.iter().position(|v| v == p))
            .unwrap();
        self.hold(&[], 12);
        self.frame(&[["Digit1", "Digit2", "Digit3"][i]]);
        let current = self.state();
        assert!(!current.choosing && current.has(cards[i]));
        assert_eq!(current.health, current.max_health());
    }

    fn travel(&mut self) {
        let s = self.state();
        if s.at_relay() {
            self.frame(&["KeyE"]);
            return;
        }
        let mut buttons = vec![];
        if s.wave == 1 && s.opened == 0 && s.nearby_chest() == Some(0) {
            if s.reload == 0 {
                buttons.push("KeyE");
            }
        } else {
            let [x, y] = if s.wave == 1 && s.opened == 0 {
                world::CHESTS[0]
            } else {
                world::GOALS[s.objective()]
            };
            if self.face([x, y, world::ground(x, y) + 1.65]) && s.wait == 0 {
                buttons.extend(["KeyW", "KeyV"]);
                if s.body.grounded && s.body.speed() < 0.5 {
                    buttons.push("Space");
                }
            }
            if s.ammo < s.capacity() && s.reload == 0 {
                buttons.push("KeyR");
            }
        }
        self.frame(&buttons);
    }

    fn check_replay(&self) {
        let mut replay = host();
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
        if std::env::var_os("OVERDRIVE_RECORD").is_none() {
            return;
        }
        std::fs::create_dir_all("target/pilot").unwrap();
        let path = format!("target/pilot/{name}.script");
        std::fs::write(&path, &self.script).unwrap();
        eprintln!("{name}: {} frames, {path}", self.tick);
    }
}

#[test]
fn all_four_relays_and_the_world_breaker_using_device_input() {
    let mut p = Pilot::start();
    p.frame(&["MouseLeft"]);
    let mut home = [0.; 2];
    let mut active = 0;
    let mut milestones = [false; 2];
    let mut start = 0;
    let mut boss_shot = false;
    let mut seen = 0;
    let mut losses = 0;
    for _ in 0..60 * 300 {
        let s = p.state();
        if s.won || s.health == 0 {
            break;
        }
        if s.wave != active {
            assert_eq!(s.wave, active + 1);
            active = s.wave;
            start = p.tick;
            boss_shot = false;
            home = [s.body.x, s.body.y];
            eprintln!(
                "wave {active} frame={} home={home:?} weapon={} hp={}",
                p.tick, s.weapon, s.health
            );
            for b in s.horde.bots.iter().filter(|b| b.hp > 0) {
                seen += 1;
                if b.kind >= 12 {
                    milestones[(b.kind - 12) as usize] = true;
                }
            }
        }
        if p.tick == start + 9 {
            p.record(&format!("wave-{active}"));
        }
        if !boss_shot
            && s.horde.remaining() == 1
            && s.horde
                .bots
                .iter()
                .any(|b| b.kind >= 12 && b.hp != 0 && b.flash != 0)
        {
            p.record(&format!("boss-{active}"));
            boss_shot = true;
        }
        if s.choosing {
            p.choose();
        } else if s.horde.remaining() > 0 {
            p.fight(home);
        } else {
            p.travel();
        }
        if p.state().health < s.health {
            losses += 1;
        }
        if !s.choosing && p.state().choosing {
            p.record(&format!("clear-{active}"));
        }
    }
    let s = p.state();
    assert!(
        s.won,
        "frame {} wave {} at {:?}, {} left, {} kills, {} HP, {} shots, {} hits, {} damage events",
        p.tick,
        s.wave,
        s.eye(),
        s.horde.remaining(),
        s.kills,
        s.health,
        s.shots,
        s.hits,
        losses
    );
    assert_eq!((s.wave, s.kills, s.horde.remaining()), (8, seen, 0));
    assert_eq!(milestones, [true, true]);
    assert_eq!(s.perks.count_ones(), 7);
    assert!(s.inventory.count_ones() > 1);
    assert!(s.gadget != 0);
    p.check_replay();
    p.record("victory");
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
    assert!(!lost.won);
    p.hold(&["MouseLeft", "KeyW", "KeyE"], 12);
    assert_eq!(p.state().time, lost.time);
    p.frame(&["Enter"]);
    let fresh = p.state();
    assert_ne!(fresh.seed, lost.seed);
    assert_eq!(
        (fresh.wave, fresh.health, fresh.perks, fresh.opened),
        (0, 100, 0, 0)
    );
}
