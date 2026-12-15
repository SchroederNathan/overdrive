//! A single 60 Hz run with two to four independent couriers. Only controls enter a tick.
//! The authority and all clients execute these phases in the same order.
pub use crate::controls::{button, ACTIONS};
use crate::{
    arena,
    controls::Pad,
    enemies::{Horde, Target, CAPACITY},
    motion::Motion,
    powers,
    sim::FALL_END,
    world, Runner, State,
};
use exact_game_core::{Data, Input, Player};
use exact_game_net::{Controls, Inputs, Seats, MAX_PLAYERS};

pub const REVIVE: u16 = 90;
pub const RESCUE_METRES: f32 = 3.;

#[derive(Clone, Copy, Debug, PartialEq, Data)]
enum Guests {
    One([Runner; 1]),
    Two([Runner; 2]),
    Three([Runner; 3]),
}

// Store only real participants. The variant also fixes the roster across a save.
impl Guests {
    fn all(&self) -> &[Runner] {
        match self {
            Self::One(r) => r,
            Self::Two(r) => r,
            Self::Three(r) => r,
        }
    }
    fn all_mut(&mut self) -> &mut [Runner] {
        match self {
            Self::One(r) => r,
            Self::Two(r) => r,
            Self::Three(r) => r,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct Squad {
    pub world: State,
    guests: Guests,
    pub rescue: [u16; MAX_PLAYERS],
    pub votes: [bool; MAX_PLAYERS],
    // The owner of each timed fire effect survives later hits and checkpoints.
    ember: [u8; CAPACITY],
}

// Check both the sole and the sightline. A fixed lateral offset can land
// beside a cliff or on a different storey of a cable crossing.
fn alongside(live: &Runner, occupied: &[[f32; 3]]) -> Motion {
    let p = live.body;
    let floor = |x, y| {
        let ground = world::floor(x, y);
        world::span_support(x, y, p.z + 0.34)
            .unwrap_or(ground)
            .max(ground)
    };
    let base = floor(p.x, p.y);
    let mut body = Motion::default();
    let mut at = [p.x, p.y, base];
    let mut best = f32::MAX;
    for [dx, dy] in [
        [2., 0.],
        [-2., 0.],
        [1.6, 1.6],
        [1.6, -1.6],
        [-1.6, 1.6],
        [-1.6, -1.6],
        [1.35, 0.],
        [-1.35, 0.],
        [1.25, 2.],
        [1.25, -2.],
        [-1.25, 2.],
        [-1.25, -2.],
        [0., 2.],
        [0., -2.],
        [0., 1.35],
        [0., -1.35],
    ] {
        let (x, y) = (p.x + dx, p.y + dy);
        if occupied
            .iter()
            .any(|p| (x - p[0]) * (x - p[0]) + (y - p[1]) * (y - p[1]) < 1.21)
            || x.abs() > 499.66
            || !(-139.66..=859.66).contains(&y)
            || x.abs() < 67.4 && (y - 752.).abs() < 67.4
        {
            continue;
        }
        let z = floor(x, y);
        let change = (z - base).abs();
        let cost = change + if dx == 0. { 0.4 } else { 0. };
        if change > 0.36
            || cost >= best
            || !world::clear([p.x, p.y, base + 1.55], [x, y, z + 1.55])
            || [[0.32, 0.], [-0.32, 0.], [0., 0.32], [0., -0.32]]
                .into_iter()
                .any(|[u, v]| (floor(x + u, y + v) - z).abs() > 0.34)
        {
            continue;
        }
        at = [x, y, z];
        best = cost;
        if best < 0.08 {
            break;
        }
    }
    [body.x, body.y, body.z] = at;
    body
}

impl Runner {
    fn target(&self) -> Option<Target> {
        let p = self.body;
        (self.health != 0).then(|| Target {
            feet: [p.x, p.y, p.z],
            eye: self.eye(),
            forward: self.direction(),
            velocity: [p.vx, p.vy],
        })
    }

    fn return_to_play(&mut self) {
        self.health = 50;
        self.hurt = 0;
        self.events |= 128;
        self.defense.healing = 25;
    }

    fn down(&mut self) {
        self.map = false;
        self.choosing = false;
        self.punch = 0;
        self.punch_buffer = 0;
        self.queued_reload = false;
        self.inspect = 0;
        self.gloves = 0;
        self.drive = Default::default();
        self.cast = Default::default();
        self.flash = 999;
        let (x, y, z) = (self.body.x, self.body.y, self.body.z);
        let support = world::span_support(x, y, z + 0.08).unwrap_or_else(|| world::floor(x, y));
        self.body = Default::default();
        self.body.x = x;
        self.body.y = y;
        self.body.z = support;
    }
}

/// The only per-bot history needed to award kills across a phase.
struct Before {
    living: u32,
    burn: [u32; CAPACITY],
}

fn living(horde: &Horde) -> u32 {
    horde
        .bots
        .iter()
        .enumerate()
        .fold(0, |mask, (i, b)| mask | (u32::from(b.hp > 0) << i))
}

impl Before {
    fn new(horde: &Horde) -> Self {
        Self {
            living: living(horde),
            burn: horde.bots.each_ref().map(|b| b.burn),
        }
    }
}

impl Squad {
    pub fn new(seed: u32, entry: u32, seats: Seats) -> Self {
        let world = State::run(seed, entry);
        let mut guests = match seats {
            Seats::Two => Guests::One([world.runner; 1]),
            Seats::Three => Guests::Two([world.runner; 2]),
            Seats::Four => Guests::Three([world.runner; 3]),
        };
        let mut occupied = [[0.; 3]; MAX_PLAYERS - 1];
        for (i, runner) in guests.all_mut().iter_mut().enumerate() {
            let p = alongside(&world.runner, &occupied[..i]);
            runner.body = p;
            occupied[i] = [p.x, p.y, p.z];
        }
        Self {
            world,
            guests,
            rescue: [0; MAX_PLAYERS],
            votes: [false; MAX_PLAYERS],
            ember: [0; CAPACITY],
        }
    }

    pub fn count(&self) -> usize {
        1 + self.guests.all().len()
    }

    pub fn seats(&self) -> Seats {
        Seats::new(self.count()).expect("the guest list has one to three members")
    }

    pub fn runner(&self, slot: usize) -> &Runner {
        if slot == 0 {
            &self.world.runner
        } else {
            &self.guests.all()[slot - 1]
        }
    }

    pub fn runner_mut(&mut self, slot: usize) -> &mut Runner {
        if slot == 0 {
            &mut self.world.runner
        } else {
            &mut self.guests.all_mut()[slot - 1]
        }
    }

    pub fn view(&self, slot: usize) -> State {
        let mut s = self.world;
        if slot != 0 {
            s.runner = *self.runner(slot);
            s.horde.local_view(slot);
        }
        s
    }

    pub fn capture(input: &Input, local: &State) -> Controls {
        Pad::read(input.player(Player(0)), local.prefs, local.choosing).pack()
    }

    pub fn wiped(&self) -> bool {
        self.world.health == 0 && self.guests.all().iter().all(|r| r.health == 0)
    }

    // Only the acting runner changes. The horde, gate, wave and RNG are shared.
    fn swap(&mut self, slot: usize) {
        if slot != 0 {
            std::mem::swap(&mut self.world.runner, &mut self.guests.all_mut()[slot - 1]);
        }
    }

    fn each(&mut self, mut f: impl FnMut(&mut State, usize)) {
        for i in 0..self.count() {
            self.swap(i);
            f(&mut self.world, i);
            self.swap(i);
        }
    }

    pub fn can_rescue(&self, helper: usize, fallen: usize) -> bool {
        let a = self.runner(helper);
        let b = self.runner(fallen);
        if a.health == 0 || b.health != 0 {
            return false;
        }
        let [dx, dy, dz] = [
            a.body.x - b.body.x,
            a.body.y - b.body.y,
            a.body.z - b.body.z,
        ];
        dx * dx + dy * dy + dz * dz <= RESCUE_METRES * RESCUE_METRES
            && world::clear(a.eye(), b.eye())
    }

    fn rescue(&mut self) {
        // Resolve from one snapshot. Two helpers never double the rate and a
        // just-revived player cannot start someone else's timer this tick.
        let n = self.count();
        for i in 0..n {
            self.rescue[i] = if self.runner(i).health == 0 && (0..n).any(|j| self.can_rescue(j, i))
            {
                self.rescue[i] + 1
            } else {
                0
            };
        }
        for i in 0..n {
            if self.rescue[i] == REVIVE {
                self.runner_mut(i).return_to_play();
                self.rescue[i] = 0;
            }
        }
    }

    fn start_wave(&mut self, previous: &mut [Motion; MAX_PLAYERS]) {
        self.rescue.fill(0);
        self.ember.fill(0);
        let n = self.count();
        let anchor = (0..n)
            .find(|&i| self.runner(i).health > 0)
            .expect("the team is still playing");
        let mut occupied = [[0.; 3]; MAX_PLAYERS];
        let mut placed = 0;
        for i in 0..n {
            let runner = self.runner(i);
            if runner.health > 0 {
                let p = runner.body;
                occupied[placed] = [p.x, p.y, p.z];
                placed += 1;
            }
        }
        for (i, before) in previous.iter_mut().enumerate().take(n) {
            if self.runner(i).health == 0 {
                let p = alongside(self.runner(anchor), &occupied[..placed]);
                occupied[placed] = [p.x, p.y, p.z];
                placed += 1;
                self.runner_mut(i).body = p;
                self.runner_mut(i).return_to_play();
                *before = p;
            }
        }
        let positions: [[f32; 3]; MAX_PLAYERS] = std::array::from_fn(|i| {
            if i >= n {
                return [0.; 3];
            }
            let p = self.runner(i).body;
            [p.x, p.y, p.z]
        });
        self.world.activate(&positions[..n]);
        for partner in self.guests.all_mut() {
            partner.wounded = false;
            partner.round_pay = 0;
            if self.world.gate != 0 {
                partner.drive = Default::default();
            } else {
                partner.events |= 1024;
            }
        }
    }

    fn gate(&mut self) {
        let n = self.count();
        self.each(|s, i| {
            s.choosing = false;
            s.map = false;
            s.gate_pose(arena::lane(i, n));
        });
        self.world.advance_gate(n);
    }

    fn attribute(&mut self, before: &Before, slot: usize) {
        for (i, b) in self.world.horde.bots.iter().enumerate() {
            if b.burn > before.burn[i] {
                self.ember[i] = slot as u8;
            }
        }
    }

    // Capture all primary kills before settling any one of them. Secondary
    // explosions can add new victims, but cannot pay a victim twice.
    fn settle(&mut self, before: Before, actor: Option<usize>) {
        let mut pending = before.living & !living(&self.world.horde);
        let mut owners = actor.map_or(self.ember, |i| [i as u8; CAPACITY]);
        if let Some(i) = actor {
            self.attribute(&before, i);
        }
        while pending != 0 {
            let i = pending.trailing_zeros() as usize;
            pending &= pending - 1;
            let slot = usize::from(owners[i]);
            let prior = Before::new(&self.world.horde);
            self.swap(slot);
            let bounty = self.world.settle_one(i);
            for peer in self.guests.all_mut() {
                peer.credit(bounty);
            }
            self.swap(slot);
            self.attribute(&prior, slot);
            let extra = prior.living & !living(&self.world.horde);
            pending |= extra;
            if extra != 0 {
                for (j, owner) in owners.iter_mut().enumerate() {
                    if extra & (1 << j) != 0 {
                        *owner = slot as u8;
                    }
                }
            }
        }
    }

    fn act(&mut self, slot: usize, f: impl FnOnce(&mut State)) {
        self.swap(slot);
        let before = Before::new(&self.world.horde);
        if self.world.health != 0 {
            f(&mut self.world);
        }
        self.swap(slot);
        self.settle(before, Some(slot));
    }

    pub fn step(&mut self, inputs: Inputs) {
        let n = self.count();
        let mut controls = inputs.map(Pad::unpack);
        self.world.events = 0;
        for runner in self.guests.all_mut() {
            runner.events = 0;
        }
        if self.wiped() {
            for (i, pad) in controls[..n].iter().enumerate() {
                self.votes[i] |= pad.pressed("retry");
            }
            self.each(|s, _| s.hurt = s.hurt.saturating_add(1).min(FALL_END));
            if self.votes[..n].iter().all(|v| *v) {
                *self = Self::new(
                    self.world.seed.wrapping_add(1),
                    self.world.entry.wrapping_add(3),
                    self.seats(),
                );
            }
            return;
        }
        self.world.time = self.world.time.wrapping_add(1);
        self.each(|s, _| {
            s.age();
            if s.health == 0 {
                s.hurt = s.hurt.min(FALL_END);
            }
        });
        if self.world.gate != 0 {
            self.gate();
            return;
        }
        self.world.round_age = self.world.round_age.saturating_add(1);
        let mut previous = [Motion::default(); MAX_PLAYERS];
        self.each(|s, i| {
            previous[i] = s.body;
            if s.health == 0 {
                controls[i] = Pad::default();
                return;
            }
            let c = controls[i];
            if !s.choosing && c.pressed("map") {
                s.map = !s.map;
            }
            if s.map || s.shop_input(c) {
                controls[i] = Pad::default();
            }
            s.update_motion(controls[i]);
        });
        self.rescue();
        if self.world.wait > 0 {
            self.world.wait -= 1;
            if self.world.wait == 65 && arena::royal(self.world.wave) {
                self.each(|s, i| {
                    s.leave_court();
                    previous[i] = s.body;
                });
            }
            if self.world.wait == 0 {
                self.start_wave(&mut previous);
                if self.world.gate != 0 {
                    self.gate();
                    return;
                }
            }
        }
        let active = self.world.horde.remaining() != 0;
        // Rotate the tie break for simultaneous actions.
        let first = self.world.time as usize % n;
        let order = (first..n).chain(0..first);
        for i in order.clone() {
            self.act(i, |s| {
                let p = previous[i];
                s.inventory(controls[i]);
                powers::tick(s, controls[i].pressed("deploy"));
                s.advance_defense([p.x, p.y]);
                s.apply_mods(p.mode() == "WALL RUN");
            });
        }
        let before = Before::new(&self.world.horde);
        let targets = std::array::from_fn(|i| if i < n { self.runner(i).target() } else { None });
        let damage = self.world.horde.tick_targets(targets, self.world.time);
        self.settle(before, None);
        let impact = self
            .world
            .horde
            .bots
            .iter()
            .any(|b| b.hp > 0 && b.kind < 12 && b.strike == 9);
        self.each(|s, i| {
            if s.health == 0 {
                return;
            }
            if impact {
                s.events |= 8192;
            }
            s.take_damage(damage[i]);
            if s.health == 0 {
                s.down();
            }
        });
        for i in order {
            self.act(i, |s| {
                if s.animate(controls[i]) {
                    s.attack();
                }
                if s.horde.alert_for(&s.runner.body, i) {
                    s.events |= 1 << 31;
                }
            });
        }
        if active && self.world.horde.remaining() == 0 && !self.wiped() {
            self.world.clear_round();
            for slot in 1..n {
                self.swap(slot);
                self.world.reward();
                self.swap(slot);
            }
        }
    }
}
