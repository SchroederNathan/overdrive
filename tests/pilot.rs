//! Drive the real desktop input path without a window, clock or GPU.
//! OVERSLOP_RECORD=1 cargo test --test pilot -- --nocapture also writes
//! capture-ready held input to target/pilot/ and prints the frame counts.
#![cfg(not(target_arch = "wasm32"))]

use exact_game_core::math::{atan2, round, sin_cos, sqrt};
use exact_game_native::{held, Start, World, VIEW};
use rogue_shooter_exact::{
    bindings,
    build::{REPAIR, ROLLING},
    world, Args, State, TheGame, IDENTITY, SEED,
};
use std::f32::consts::{PI, TAU};

#[path = "pilot/circuit.rs"]
mod circuit;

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
        let mut buttons = vec!["KeyV"];
        let live = s.horde.bots.iter().filter(|b| b.hp > 0);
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
            point[2] += bot.height() * 0.32;
            if self.face(if world::clear(s.eye(), point) {
                point
            } else {
                bot.center()
            }) {
                buttons.push("MouseLeft");
                if s.power > 0 && s.deploy == 0 && s.cast.kind == 0 {
                    buttons.push("KeyT");
                }
            }
        }
        // Circle the fight while aiming independently. Discretize the
        // desired world direction to the nearest of eight WASD combinations.
        let (u, v) = sin_cos(s.time as f32 * 0.021);
        let dx = home[0] + 8. * u - s.body.x;
        let dy = home[1] + 8. * v - s.body.y;
        let (a, b) = sin_cos(s.yaw);
        let right = dx * b - dy * a;
        let forward = dx * a + dy * b;
        if forward.abs() > 0.414 * right.abs() {
            buttons.push(if forward > 0. { "KeyW" } else { "KeyS" });
        }
        if right.abs() > 0.414 * forward.abs() {
            buttons.push(if right > 0. { "KeyD" } else { "KeyA" });
        }
        let hazard = s.horde.danger([s.body.x, s.body.y, s.body.z]);
        let jump = matches!(hazard, Some((0..=15, true))) && s.body.grounded;
        if jump || self.held.contains(&"Space") && s.body.vz > 0. {
            buttons.push("Space");
        }
        let threatened = live
            .filter(|b| b.kind < 12)
            .any(|b| (1..=5).contains(&b.charge) && s.distance([b.aim[0], b.aim[1]]) < 3.3);
        if s.body.dodge_cooldown == 0 && (threatened || matches!(hazard, Some((0..=5, _)))) {
            buttons.push("KeyQ");
        }
        self.frame(&buttons);
    }

    fn tab(&mut self, tab: u8) {
        if !self.state().choosing {
            self.frame(&["KeyB"]);
            assert!(self.state().choosing);
        }
        match (3 + tab - self.state().shop.tab) % 3 {
            1 => self.frame(&["KeyE"]),
            2 => self.frame(&["KeyQ"]),
            _ => (),
        }
        assert_eq!(self.state().shop.tab, tab);
        self.frame(&[]);
    }

    fn buy(&mut self, slot: usize) {
        let before = self.state();
        let offer = before.offer(slot);
        assert!(before.choosing && offer.price > 0 && before.credits >= offer.price);
        self.frame(&[[
            "Digit1", "Digit2", "Digit3", "Digit4", "Digit5", "Digit6", "Digit7", "Digit8",
            "Digit9", "KeyF", "KeyG",
        ][slot]]);
        let after = self.state();
        assert_eq!(
            before.credits - after.credits,
            offer.price,
            "{}",
            offer.name
        );
        assert_eq!(after.time, before.time);
        assert_eq!(after.earned, before.earned);
        if offer.tag != "SERVICE" {
            assert_eq!(after.level(), before.level() + 1);
        }
        self.frame(&[]);
    }

    fn shop(&mut self, build: Build) {
        let s = self.state();
        if let Some([first, second]) = build.defense {
            // Buy a defense immediately and a second one after equipping
            // a power. Save for rank II once the offensive build is viable.
            let count = s.defense.count();
            let upgrade = count == 2
                && s.perks.count_ones() >= 4
                && s.tier[build.weapon] == 3
                && s.defense.rank.contains(&1);
            if s.wave == 0 || (count == 1 && s.power != 0) || upgrade {
                self.tab(0);
                let slot =
                    if count == 0 || (upgrade && self.state().offer(first).status == "UPGRADE") {
                        first
                    } else {
                        second
                    };
                let offer = self.state().offer(slot);
                if offer.price > s.credits {
                    self.frame(&["KeyB"]);
                    return;
                }
                self.buy(slot);
                if count == 1 {
                    self.record("defense-pair");
                }
                if upgrade && !self.state().defense.rank.contains(&1) {
                    self.record("defense-rank");
                }
            }
        }
        let s = self.state();
        for (tab, id, rank) in [
            (1, build.weapon, s.tier[build.weapon]),
            (2, build.power, s.power_tier[build.power]),
        ] {
            if rank == 3 || tab == 2 && rank > 0 && s.perks.count_ones() < 6 {
                continue;
            }
            self.tab(tab);
            if self.state().offer(id - 1).price <= self.state().credits {
                self.buy(id - 1);
            }
        }
        if self.state().credits >= 60 && self.state().power != 0 {
            self.tab(0);
            let s = self.state();
            if s.perks.count_ones() < 8 {
                let slot = ROLLING
                    .into_iter()
                    .min_by_key(|&i| {
                        let id = s.offer(i).id;
                        assert!(!s.has(id));
                        build.mods.iter().position(|&m| m == id).unwrap_or(99)
                    })
                    .unwrap();
                let offer = s.offer(slot);
                if offer.price <= s.credits
                    && (s.perks.count_ones() < 2
                        || s.tier[build.weapon] == 3
                        || build.mods[..3].contains(&offer.id))
                {
                    self.buy(slot);
                }
            } else if s.power_tier[build.power] == 3 {
                // Save for the final rank before spending on consumables.
                for (slot, needed) in
                    ROLLING
                        .into_iter()
                        .zip([s.health <= 75, s.barrier == 0, s.overclock == 0])
                {
                    if needed && self.state().credits >= s.offer(slot).price {
                        self.buy(slot);
                    }
                }
            }
        }
        if self.state().choosing {
            self.frame(&["KeyB"]);
            assert!(!self.state().choosing);
        }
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
        if self.seed == SEED && std::env::var_os("OVERSLOP_RECORD").is_some() {
            self.write_script(name);
        }
    }

    fn write_script(&self, name: &str) {
        std::fs::create_dir_all("target/pilot").unwrap();
        let path = format!("target/pilot/{name}.script");
        std::fs::write(&path, &self.script).unwrap();
        eprintln!("{name}: {} frames, {path}", self.tick);
    }

    // The web replay must start from the same seed as the native pilot.
    // Keep the two-field hash file for the default capture.
    fn record_replay(&self, name: &str) {
        if std::env::var_os("OVERSLOP_RECORD").is_none() {
            return;
        }
        self.write_script(name);
        let mut pin = format!("{} {:016x}", self.tick, self.host.sim().hash());
        if self.seed != SEED {
            pin.push_str(&format!(" {}", self.seed));
        }
        std::fs::write(format!("target/pilot/{name}.hash"), pin + "\n").unwrap();
    }
}

#[derive(Clone, Copy)]
struct Build {
    weapon: usize,
    power: usize,
    mods: [usize; 8],
    defense: Option<[usize; 2]>,
}

// Cluster enemies for the Arc Comet, stack area burns with Solar Flare,
// or stack stun and Shatter with the Void Prism.
const ARC: Build = Build {
    weapon: 1,
    power: 1,
    mods: [11, 1, 17, 8, 9, 10, 4, 3],
    defense: None,
};
const FIRE: Build = Build {
    weapon: 2,
    power: 2,
    mods: [10, 9, 17, 8, 11, 1, 2, 4],
    defense: None,
};
const FROST: Build = Build {
    weapon: 3,
    power: 3,
    mods: [13, 1, 11, 9, 4, 3, 6, 17],
    defense: None,
};

fn complete(seed: u64, build: Build, last: u32) -> State {
    let mut p = Pilot::seeded(seed);
    p.shop(build);
    let mut hits_taken = 0;
    let mut low_hp = 100;
    let mut casts = 0;
    let mut jumps = 0;
    let mut dodges = 0;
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
            let home = [s.body.x, s.body.y];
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
                "seed {seed} round {active} frame={} home={home:?} weapon={} hp={} boss={boss:?} cr={} perks={:x}",
                p.tick, s.weapon, s.health, s.credits, s.perks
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
        if s.horde.remaining() > 0 {
            p.fight(if s.in_court() { [0., 710.] } else { [0., -6.] });
            let after = p.state();
            let leader = s.horde.bots[0];
            if leader.hp > 0 && leader.kind >= 12 && after.horde.bots[0].strike == 9 {
                // The player may kill an escort on the same frame it fires.
                // A dead bot's last strike pose is frozen on subsequent ticks.
                let regular = after
                    .horde
                    .bots
                    .iter()
                    .zip(s.horde.bots)
                    .any(|(b, before)| b.kind < 12 && before.hp > 0 && b.strike == 9);
                assert_eq!(
                    after.events & 8192 != 0,
                    regular,
                    "a titan has its own sound"
                );
            }
            hits_taken += u32::from(after.events & 512 != 0);
            low_hp = low_hp.min(after.health);
            casts += u32::from(after.cast.age == 1);
            jumps += u32::from(after.events & 1 != 0);
            dodges += u32::from(after.events & 2 != 0);
            if after.horde.remaining() == 0 && after.health > 0 {
                assert!(after.wait > 0 && after.round_pay > 0 && !after.choosing);
                p.record(&format!("clear-{active}"));
                p.shop(build);
            }
        } else if s.ammo < s.capacity() && s.reload == 0 {
            p.frame(&["KeyR"]);
        } else {
            p.frame(&[]);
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
        assert_eq!(s.power_tier[build.power], 3);
        assert_eq!(s.perks.count_ones(), 8);
        if build.defense.is_some() {
            assert_eq!(s.defense.rank.iter().filter(|&&r| r == 2).count(), 2);
        }
    }
    assert_eq!(s.tier[build.weapon], 3);
    assert_eq!(
        (s.weapon, s.power),
        (build.weapon as u32, build.power as u32)
    );
    assert!((8..=11).any(|id| s.has(id)), "missing power synergy");
    assert!(s.power_tier[build.power] > 0 && s.perks.count_ones() >= 4);
    assert!(
        casts > 0 && jumps > 0 && dodges > 0,
        "{casts} casts, {jumps} jumps, {dodges} dodges"
    );
    p.check_replay();
    eprintln!(
        "seed {seed} through {last}: {hits_taken} hits taken, {low_hp} minimum HP, {casts} casts, {jumps} jumps, {dodges} dodges, {} earned, {} spent",
        s.earned, s.earned + 100 - s.credits
    );
    if seed == SEED {
        p.record_replay("victory");
    } else if build.defense.is_some() {
        p.record_replay(&format!("survival-{seed}"));
    }
    s
}

#[test]
fn automatic_rounds_beat_the_king_and_resume_in_the_basin() {
    let mut inventory = 0;
    let mut powers = 0;
    for (seed, build, last) in [
        (
            SEED,
            Build {
                defense: Some([2, 3]),
                ..ARC
            },
            30,
        ),
        (3, FIRE, 16),
        (5, FROST, 16),
    ] {
        let s = complete(seed, build, last);
        inventory |= s.inventory;
        powers |= 1 << s.power;
    }
    assert_eq!((inventory, powers), (0b1111, 0b1110));
}

#[test]
fn survival_builds_pay_for_all_six_modules_and_return_from_the_court() {
    let mut maxed = [false; 6];
    for (seed, loadout, defense) in [(11, FIRE, [1, 5]), (23, FROST, [6, 7]), (37, ARC, [2, 3])] {
        let s = complete(
            seed,
            Build {
                defense: Some(defense),
                ..loadout
            },
            30,
        );
        for (installed, &rank) in maxed.iter_mut().zip(&s.defense.rank) {
            *installed |= rank == 2;
        }
    }
    assert!(maxed.into_iter().all(|v| v));
}

#[test]
fn the_second_court_overrides_the_world_breaker_and_returns_to_round_61() {
    complete(3, ARC, 60);
}

#[test]
fn a_failed_run_stays_dead_until_retry_and_cannot_skip_the_first_wave() {
    let mut p = Pilot::start();
    p.frame(&["KeyE", "KeyT"]);
    assert_eq!((p.state().wave, p.state().deploy), (0, 0));
    p.tab(2);
    p.buy(0);
    p.frame(&["KeyB"]);
    p.frame(&["KeyW", "KeyT"]);
    let deployed = p.state();
    assert_eq!((deployed.cast.kind, deployed.cast.age), (1, 1));
    p.frame(&["KeyP"]);
    let s = p.state();
    assert!(s.paused);
    p.hold(&["KeyW", "MouseLeft", "KeyE"], 120);
    assert_eq!(p.state(), s);
    p.frame(&["KeyP"]);
    p.frame(&["KeyT"]);
    assert_eq!(p.state().deploy, deployed.deploy - 2);
    assert_eq!(p.state().cast.age, 3);
    for _ in 0..60 * 120 {
        if p.state().health == 0 {
            break;
        }
        p.frame(&[]);
    }
    p.record("last-hit");
    let lost = p.state();
    assert_eq!((lost.health, lost.wave, lost.shots), (0, 1, 0));
    assert_eq!(lost.horde.remaining() + lost.kills, 9);
    p.hold(&["MouseLeft", "KeyW", "KeyE"], 12);
    assert_eq!(p.state().time, lost.time);
    assert_eq!(p.state().hurt, 12);
    p.frame(&["Enter"]);
    let fresh = p.state();
    assert_ne!(fresh.seed, lost.seed);
    assert_ne!(fresh.entry, lost.entry);
    assert_ne!([fresh.body.x, fresh.body.y], [lost.body.x, lost.body.y]);
    assert_eq!(
        (
            fresh.wave,
            fresh.health,
            fresh.perks,
            fresh.credits,
            fresh.inventory,
            fresh.power
        ),
        (0, 100, 0, 100, 1, 0)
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
    assert_eq!(sprint.mode(), "TAC SPRINT");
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
fn shop_on_a_ledge_equips_a_purchase_and_cannot_duplicate_ammo() {
    let mut p = Pilot::start();
    p.hold(&["KeyA"], 62);
    p.hold(&["KeyW", "ShiftLeft"], 39);
    assert!(p.state().body.y < 4.);
    p.hold(&["KeyW", "Space"], 6);
    assert_eq!(p.state().body.mode(), "MANTLE");
    p.record("mantle");
    p.hold(&["KeyW"], 20);
    let s = p.state();
    assert!(s.body.grounded && s.body.z > 1.5);
    p.tab(1);
    p.buy(0);
    let loot = p.state();
    assert_eq!((loot.weapon, loot.credits, loot.inventory), (1, 10, 3));
    p.frame(&["Digit2"]);
    assert_eq!(p.state().shop.message(), "NOT ENOUGH CR");
    assert_eq!(p.state().inventory, loot.inventory);
    p.frame(&["KeyB"]);
    p.frame(&["MouseLeft"]);
    p.frame(&["KeyX"]);
    assert_eq!(p.state().weapon, 0);
    p.frame(&[]);
    p.frame(&["KeyX"]);
    let back = p.state();
    assert_eq!((back.weapon, back.ammo), (loot.weapon, loot.ammo - 1));
}

#[test]
fn wall_climb_from_a_sprint_into_a_rooftop_slide_counts_three_distinct_moves() {
    let mut p = Pilot::start();
    p.hold(&["KeyW", "ShiftLeft"], 54);
    for _ in 0..16 {
        let facing = p.face([20., 8.5, 8.]);
        p.frame(&[]);
        if facing {
            break;
        }
    }
    p.hold(&["KeyW", "ShiftLeft"], 15);
    let mut climbed = false;
    let mut vaulted = false;
    for _ in 0..78 {
        if vaulted {
            p.frame(&["KeyW", "ShiftLeft", "KeyC"]);
        } else {
            p.frame(&["KeyW", "ShiftLeft", "Space"]);
        }
        let s = p.state();
        if s.body.mode() == "WALL CLIMB" {
            climbed = true;
            assert_eq!(s.drive.links(), 2);
        }
        if s.body.mode() == "MANTLE" {
            assert!(climbed && s.drive.active > 0);
            vaulted = true;
        }
        if vaulted && s.body.grounded {
            break;
        }
    }
    let s = p.state();
    assert!(climbed && vaulted && s.body.grounded, "{:?}", s.body);
    assert_eq!(s.body.mode(), "SLIDE");
    assert!((s.body.z - 6.).abs() < 0.001 && s.body.vx > 11.);
    p.hold(&["KeyW", "KeyC"], 8);
    p.check_replay();
    p.record_replay("climb");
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
fn grapple_retracts_in_the_sky_then_catches_a_lip_without_steering_the_camera() {
    let mut p = Pilot::start();
    for _ in 0..10 {
        let facing = p.face([4.5, 5.76, 21.]);
        p.frame(&[]);
        if facing {
            break;
        }
    }
    assert!(!p.state().grapple());
    p.hold(&["KeyE"], 10);
    for _ in 0..10 {
        let facing = p.face([4.5, 5.76, 6.77]);
        p.frame(&["KeyE"]);
        if facing {
            break;
        }
    }
    p.hold(&["KeyE"], 27);
    assert!(p.state().body.tether.is_none());
    assert_eq!(p.state().drive.links(), 0);
    p.hold(&[], 12);
    let before = p.state();
    let [x, y, z] = before.eye();
    assert!(world::anchor(x, y, z, before.direction()).is_none());
    assert!(before.grapple());
    p.hold(&["KeyE"], 13);
    let after = p.state();
    let to = after.body.tether.expect("assist on fresh press");
    assert!(
        (to[0] - 4.5).abs() < 0.1 && (to[2] - 6.).abs() < 0.3,
        "{to:?}"
    );
    assert_eq!((before.yaw, before.pitch), (after.yaw, after.pitch));
    assert!(after.body.z > 1.5 && after.drive.links() == 1);
    p.hold(&[], 20);
    assert!(p.state().body.tether.is_none());
    p.check_replay();
    p.record_replay("assist");
}

#[test]
fn grapple_is_available_before_round_one_without_capturing_right_click_or_build_navigation() {
    let mut p = Pilot::start();
    let target = [-13., 30., 14.];
    for _ in 0..24 {
        let facing = p.face(target);
        p.frame(&["MouseRight"]);
        if facing {
            break;
        }
    }
    assert_eq!(p.state().body.tether, None);
    p.frame(&["KeyB"]);
    p.frame(&["KeyE"]);
    assert_eq!(p.state().shop.tab, 1);
    p.frame(&["KeyB", "KeyE"]);
    p.frame(&["KeyE"]);
    assert_eq!(p.state().body.tether, None, "the shop owns that press");
    p.frame(&[]);
    p.hold(&["KeyE", "KeyW", "ShiftLeft"], 28);
    let swing = p.state().body;
    assert_eq!(p.state().wave, 0);
    let hit = swing
        .tether
        .expect("E should grip the waterfall cliff immediately");
    for (actual, aimed) in hit.into_iter().zip(target) {
        assert!((actual - aimed).abs() < 0.35, "missed aim: {hit:?}");
    }
    assert!(swing.speed() > 12. && swing.z > 0.6);
    p.record("grapple");
    p.frame(&["KeyE", "KeyW", "Space"]);
    let release = p.state().body;
    assert!(release.tether.is_none() && release.vz > 5.);
    assert!(release.speed() >= swing.speed() - 0.2);
    p.hold(&["KeyE"], 10);
    assert!(p.state().body.tether.is_none());
    p.frame(&[]);
    p.frame(&["KeyK"]);
    assert!(p.state().body.tether.is_some());
    p.check_replay();
}

#[test]
fn shop_freezes_the_countdown_until_the_player_closes_it() {
    let mut p = Pilot::start();
    p.hold(&[], 60);
    for _ in 0..1200 {
        if p.state().wait > 0 {
            break;
        }
        p.fight([0., -6.]);
    }
    let s = p.state();
    assert!(!s.choosing);
    assert_eq!(s.wait, 160);
    p.tab(0);
    p.hold(&[], 480);
    assert!(p.state().choosing);
    assert_eq!(p.state().time, s.time);
    assert_eq!(p.state().wait, s.wait);
    assert_eq!((p.state().credits, p.state().perks), (s.credits, 0));
    p.frame(&["KeyR"]);
    assert_eq!(p.state().credits, s.credits - s.reroll_price());
    assert!(ROLLING.into_iter().all(|i| ROLLING
        .into_iter()
        .all(|j| p.state().offer(i).id != s.offer(j).id)));
    p.frame(&["KeyB"]);
    p.hold(&[], s.wait as usize - 1);
    assert_eq!(p.state().wave, 1);
    p.frame(&[]);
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
        assert_eq!((after.wave, after.horde.remaining()), (1, 9));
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

#[test]
fn trailer_routes_chain_into_overslop_during_play() {
    for (entry, script, frames, expected_blasts) in [
        (4, include_str!("../video/launch/rust-ridge.script"), 129, 1),
        (0, include_str!("../video/launch/wall-kick.script"), 129, 1),
        (
            0,
            include_str!("../video/launch/oasis-swing.script"),
            388,
            1,
        ),
        (3, include_str!("../video/launch/cloud-run.script"), 558, 0),
    ] {
        let mut session = Start::<TheGame>::new(
            IDENTITY,
            Args {
                entry,
                paused: false,
            },
        )
        .seed(SEED)
        .session(None)
        .unwrap();
        session.attach(VIEW, [1280., 720.], 1.).unwrap();
        let mut run = World::new(session, Some(bindings()), Box::new(())).unwrap();
        run.arrive().unwrap();
        run.resume_live().unwrap();
        let mut events = held::script(script).unwrap().into_iter().peekable();
        let mut starts = 0;
        let mut blasts = 0;
        let mut hooks = 0;
        let mut wall_ticks = 0;
        for tick in 0..frames {
            while let Some((_, held::Line::Event(e))) = events.next_if(|(at, _)| *at == tick) {
                run.apply(e).unwrap();
            }
            run.session.advance(1).unwrap();
            let s = run.sim().world().resource::<State>();
            hooks += u32::from(s.events & 16 != 0);
            wall_ticks += u32::from(s.body.mode() == "WALL RUN");
            if s.events & (1 << 24) != 0 {
                assert_eq!(s.drive.active, 240);
                starts += 1;
            }
            if s.drive.pulse == 30 {
                assert!(s.drive.active > 0 && s.events & 256 != 0);
                blasts += 1;
            }
        }
        assert!(events.next().is_none());
        assert_eq!(starts, 1, "entry {entry}, {frames} ticks");
        assert_eq!(blasts, expected_blasts, "entry {entry}, {frames} ticks");
        if entry == 4 {
            // The wall kick must take the runner past the weather mast,
            // across the lane and under the Bellows gantry at speed.
            let s = run.sim().world().resource::<State>();
            assert!(wall_ticks >= 20 && s.kills == 2);
            assert!(s.body.y > 513. && s.body.speed() > 24.);
            assert_eq!(s.body.mode(), "SLIDE");
        }
        if frames == 388 {
            // The larger first wave follows us past the falls. Turn back
            // on the way up and trigger the blast during the airborne dodge.
            let s = run.sim().world().resource::<State>();
            assert_eq!(hooks, 1);
            assert!(s.body.y > 40. && s.body.z > 9. && !s.body.grounded);
            assert!(s.direction()[1] < -0.96 && s.horde.remaining() > 0);
        }
        if entry == 3 {
            // Stay airborne from the launch pad to the far side of the bridge.
            let s = run.sim().world().resource::<State>();
            assert_eq!(hooks, 2);
            assert!(s.body.y > 389. && s.body.speed() > 29. && !s.body.grounded);
        }
    }
}

#[test]
fn slide_onto_the_turbine_and_grapple_across_the_falls() {
    let script = include_str!("../video/daybreak/headgate.script");
    let mut events = held::script(script).unwrap().into_iter().peekable();
    let mut run = host(SEED);
    let mut lift = 0;
    let mut latch = 0;
    let mut landed = false;
    for tick in 0..590 {
        while let Some((_, held::Line::Event(e))) = events.next_if(|(t, _)| *t == tick) {
            run.apply(e).unwrap();
        }
        let before = run.sim().world().resource::<State>().body.mode();
        run.session.advance(1).unwrap();
        let s = run.sim().world().resource::<State>();
        let p = s.body;
        if p.mode() == "UPDRAFT" {
            if lift == 0 {
                assert_eq!(before, "SLIDE");
            }
            assert!(p.vz > 0. && p.speed() > 14.);
            lift += 1;
        }
        if p.tether.is_some() {
            assert!(lift >= 35 && s.drive.active > 0 && p.z > 21.);
            latch += 1;
        }
        if latch > 0 && p.grounded && !landed {
            assert_eq!(p.mode(), "SLIDE");
            assert!(p.y < -5. && p.z > 22. && p.speed() >= 31.);
            landed = true;
        }
    }
    let s = run.sim().world().resource::<State>();
    assert!(events.next().is_none() && latch >= 30 && landed);
    assert!(!s.body.grounded && s.body.y < -25. && s.body.speed() > 29.);
}

// Take actual first-wave hits before attempting to recover. The opening
// purchases pause the clock, so each run faces the same attack sequence.
fn wounded(slot: Option<usize>) -> Pilot {
    let mut p = Pilot::start();
    if let Some(slot) = slot {
        p.tab(0);
        p.buy(slot);
        p.frame(&["KeyB"]);
    }
    for _ in 0..600 {
        if p.state().health <= 51 {
            break;
        }
        p.frame(&[]);
    }
    let s = p.state();
    assert_eq!((s.wave, s.kills, s.barrier), (1, 0, 0));
    assert!((36..=51).contains(&s.health));
    p
}

#[test]
fn retreat_at_low_health_distinguishes_speed_healing_rest_and_shield_recharge() {
    for (name, slot, wounded_hp, three_seconds, recovered, shield) in [
        ("retreat-none", None, 48, 48, 48, 0),
        ("retreat-mend", Some(1), 48, 48, 63, 0),
        ("retreat-pacemaker", Some(3), 48, 51, 57, 0),
        // Dynamo absorbs a hit on the way in.
        ("retreat-dynamo", Some(2), 48, 48, 48, 18),
    ] {
        let mut p = wounded(slot);
        assert_eq!(p.state().health, wounded_hp);
        p.hold(&["KeyW", "KeyV"], 180);
        assert_eq!((p.state().health, p.state().barrier), (three_seconds, 0));
        p.hold(&["KeyW", "KeyV"], 360);
        let s = p.state();
        assert_eq!((s.wave, s.kills), (1, 0));
        assert_eq!((s.health, s.barrier), (recovered, shield));
        p.check_replay();
        p.record_replay(name);
    }
}

#[test]
fn an_early_repair_is_available_once_even_after_a_reroll() {
    let mut p = wounded(None);
    p.tab(0);
    p.buy(REPAIR);
    assert_eq!((p.state().health, p.state().credits), (73, 25));
    p.tab(0);
    p.frame(&["KeyR"]);
    p.tab(0);
    assert_eq!(p.state().offer(REPAIR).status, "SOLD");
    p.frame(&["KeyF"]);
    let s = p.state();
    assert_eq!((s.health, s.credits, s.defense.count()), (73, 5, 0));
    assert_eq!(s.shop.message(), "SOLD OUT");
    p.check_replay();
    p.record_replay("early-repair");
}

#[test]
fn failsafe_absorbs_followup_damage_but_a_retry_starts_clean() {
    let mut p = wounded(Some(6));
    for _ in 0..300 {
        if p.state().health <= 35 {
            break;
        }
        p.frame(&[]);
    }
    let saved = p.state();
    assert!((1..=35).contains(&saved.health));
    assert_eq!(saved.barrier, 22);
    p.record("failsafe");
    for _ in 0..300 {
        if p.state().barrier < 22 {
            break;
        }
        p.frame(&[]);
    }
    assert!(p.state().barrier < 22);
    assert_eq!(p.state().health, saved.health);
    p.hold(&[], 900);
    assert_eq!(p.state().health, 0);
    p.frame(&["Enter"]);
    let fresh = p.state();
    assert_eq!((fresh.health, fresh.barrier, fresh.credits), (100, 0, 100));
    assert_eq!(fresh.defense, Default::default());
    p.check_replay();
    p.record_replay("failsafe-retry");
}

#[test]
fn mouse_and_key_punch_once_per_press_during_a_run_and_reload() {
    let mut p = Pilot::start();
    p.frame(&["MouseLeft", "KeyW"]);
    p.hold(&["KeyW", "KeyR"], 24);
    let before = p.state();
    p.hold(&["KeyW", "MouseRight"], 9);
    let strike = p.state();
    assert!(strike.body.y > before.body.y && strike.body.tether.is_none());
    assert_eq!((strike.punch, strike.reload), (9, before.reload));
    p.hold(&["KeyW", "MouseRight"], 24);
    assert_eq!((p.state().punch, p.state().reload), (0, before.reload + 9));
    p.hold(&[], 76);
    p.hold(&["KeyY", "MouseLeft"], 9);
    assert_eq!((p.state().punch, p.state().shots), (9, 1));
    p.hold(&["MouseLeft"], 16);
    assert_eq!((p.state().punch, p.state().shots), (0, 2));
    p.check_replay();
    p.record_replay("punch");
}

#[test]
fn a_running_punch_connects_with_the_first_pack() {
    let mut p = Pilot::start();
    p.frame(&["KeyY"]);
    let mut hit = None;
    for _ in 0..500 {
        let s = p.state();
        let nearest = s
            .horde
            .bots
            .iter()
            .filter(|b| b.hp > 0)
            .min_by(|a, b| s.distance([a.x, a.y]).total_cmp(&s.distance([b.x, b.y])));
        if let Some(b) = nearest {
            let target = b.center();
            let close = s.distance([b.x, b.y]) < 3.8;
            let aimed = p.face(target);
            if aimed && close && s.punch == 0 {
                p.frame(&["KeyY", "KeyW"]);
            } else if close {
                p.frame(&[]);
            } else {
                p.frame(&["KeyW", "ShiftLeft"]);
            }
        } else {
            p.frame(&[]);
        }
        let now = p.state();
        if now.hit_age == 0 {
            assert_eq!((now.shots, now.punch), (0, 9));
            hit = Some(p.tick - 1);
            break;
        }
    }
    hit.expect("no punch connected");
    p.hold(&[], 28);
    p.check_replay();
    p.record_replay("contact");
}
