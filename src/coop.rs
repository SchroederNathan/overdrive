//! A single 60 Hz run with two independent couriers. Only controls enter a tick.
//! The authority and both clients execute these phases in the same order.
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
use exact_game_net::Controls;

pub const REVIVE: u16 = 90;
pub const RESCUE_METRES: f32 = 3.;

#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct Duo {
    pub world: State,
    pub partner: Runner,
    pub rescue: u16,
    pub votes: [bool; 2],
    // The owner of each timed fire effect survives later hits and checkpoints.
    ember: [u8; CAPACITY],
}

// Check both the sole and the sightline. A fixed lateral offset can land
// beside a cliff or on a different storey of a cable crossing.
fn alongside(live: &Runner) -> Motion {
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
        if x.abs() > 499.66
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

impl Duo {
    pub fn new(seed: u32, entry: u32) -> Self {
        let world = State::run(seed, entry);
        let mut partner = world.runner;
        partner.body = alongside(&world.runner);
        Self {
            world,
            partner,
            rescue: 0,
            votes: [false; 2],
            ember: [0; CAPACITY],
        }
    }

    pub fn view(&self, slot: usize) -> State {
        let mut s = self.world;
        if slot == 1 {
            s.runner = self.partner;
            s.horde.second_view();
        }
        s
    }

    pub fn teammate(&self, slot: usize) -> &Runner {
        if slot == 0 {
            &self.partner
        } else {
            &self.world.runner
        }
    }

    pub fn capture(input: &Input, local: &State) -> Controls {
        Pad::read(input.player(Player(0)), local.prefs, local.choosing).pack()
    }

    pub fn wiped(&self) -> bool {
        self.world.health == 0 && self.partner.health == 0
    }

    // Existing combat and shop rules operate on a State. Change only the
    // current actor, keeping one horde, gate, wave, RNG and event timeline.
    fn swap(&mut self) {
        std::mem::swap(&mut self.world.runner, &mut self.partner);
    }

    fn both(&mut self, mut f: impl FnMut(&mut State, usize)) {
        f(&mut self.world, 0);
        self.swap();
        f(&mut self.world, 1);
        self.swap();
    }

    fn rescue(&mut self) {
        let a = &self.world.runner;
        let b = &self.partner;
        let [dx, dy, dz] = [
            a.body.x - b.body.x,
            a.body.y - b.body.y,
            a.body.z - b.body.z,
        ];
        if (a.health == 0) == (b.health == 0)
            || dx * dx + dy * dy + dz * dz > RESCUE_METRES * RESCUE_METRES
            || !world::clear(a.eye(), b.eye())
        {
            self.rescue = 0;
            return;
        }
        self.rescue += 1;
        if self.rescue == REVIVE {
            if a.health == 0 {
                self.world.return_to_play();
            } else {
                self.partner.return_to_play();
            }
            self.rescue = 0;
        }
    }

    fn start_wave(&mut self) {
        self.rescue = 0;
        self.ember = [0; CAPACITY];
        // A missed rescue never locks a friend out of the next wave. Keep a
        // separate return point if both runners were active at the handoff.
        if self.world.health == 0 {
            self.world.body = alongside(&self.partner);
            self.world.return_to_play();
        } else if self.partner.health == 0 {
            self.partner.body = alongside(&self.world.runner);
            self.partner.return_to_play();
        }
        let p = self.partner.body;
        self.world.activate(Some([p.x, p.y, p.z]));
        self.partner.wounded = false;
        self.partner.round_pay = 0;
        if self.world.gate != 0 {
            self.partner.drive = Default::default();
        } else {
            self.partner.events |= 1024;
        }
    }

    fn gate(&mut self) {
        self.both(|s, i| {
            s.choosing = false;
            s.map = false;
            s.gate_pose(if i == 0 { -1.25 } else { 1.25 });
        });
        self.world.advance_gate(true);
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
            if slot == 1 {
                self.swap();
            }
            let bounty = self.world.settle_one(i);
            self.partner.credit(bounty);
            if slot == 1 {
                self.swap();
            }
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
        if slot == 1 {
            self.swap();
        }
        let before = Before::new(&self.world.horde);
        if self.world.health != 0 {
            f(&mut self.world);
        }
        if slot == 1 {
            self.swap();
        }
        self.settle(before, Some(slot));
    }

    pub fn step(&mut self, pair: [Controls; 2]) {
        let mut controls = pair.map(Pad::unpack);
        self.world.events = 0;
        self.partner.events = 0;
        if self.wiped() {
            for (i, pad) in controls.iter().enumerate() {
                self.votes[i] |= pad.pressed("retry");
            }
            self.both(|s, _| s.hurt = s.hurt.saturating_add(1).min(FALL_END));
            if self.votes == [true, true] {
                *self = Self::new(
                    self.world.seed.wrapping_add(1),
                    self.world.entry.wrapping_add(3),
                );
            }
            return;
        }
        self.world.time = self.world.time.wrapping_add(1);
        self.both(|s, _| {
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
        let mut previous = [self.world.body, self.partner.body];
        self.both(|s, i| {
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
                self.both(|s, i| {
                    s.leave_court();
                    previous[i] = s.body;
                });
            }
            if self.world.wait == 0 {
                let fallen = [self.world.health == 0, self.partner.health == 0];
                self.start_wave();
                // A teleport is not distance travelled for Dynamo.
                for (i, back) in fallen.into_iter().enumerate() {
                    if back {
                        previous[i] = self.teammate(1 - i).body;
                    }
                }
                if self.world.gate != 0 {
                    self.gate();
                    return;
                }
            }
        }
        let active = self.world.horde.remaining() != 0;
        // Rotate the tie break for simultaneous actions.
        let first = (self.world.time & 1) as usize;
        for i in [first, 1 - first] {
            self.act(i, |s| {
                let p = previous[i];
                s.inventory(controls[i]);
                powers::tick(s, controls[i].pressed("deploy"));
                s.advance_defense([p.x, p.y]);
                s.apply_mods(p.mode() == "WALL RUN");
            });
        }
        let before = Before::new(&self.world.horde);
        let damage = self.world.horde.tick_targets(
            [self.world.target(), self.partner.target()],
            self.world.time,
        );
        self.settle(before, None);
        let impact = self
            .world
            .horde
            .bots
            .iter()
            .any(|b| b.hp > 0 && b.kind < 12 && b.strike == 9);
        self.both(|s, i| {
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
        for i in [first, 1 - first] {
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
            self.swap();
            self.world.reward();
            self.swap();
        }
    }
}
