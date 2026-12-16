//! Crosswind, a competitive arena above the harbor.
pub mod map;
mod practice;
pub mod session;
mod sight;
mod travel;
pub use practice::{Difficulty, Pilot};
pub use sight::{Sight, MAX_AGE};
pub use travel::Pawn;

use crate::controls::Pad;
use exact_game_core::{
    math::{atan2, Vec3},
    Data,
};
use exact_game_net::Controls;

pub const MAX: usize = 8;
pub const COUNTDOWN: u32 = 3 * 60;
pub const LIMIT: u32 = COUNTDOWN + 6 * 60 * 60;
pub const RESPAWN: u8 = 150;
pub const DRAW: u8 = MAX as u8;
pub const NAMES: [&str; MAX] = [
    "SOL", "TIDE", "GALE", "EMBER", "MINT", "DUNE", "IRIS", "ROOK",
];
pub const SIDES: [&str; 2] = ["SUN", "SURF"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Data)]
pub enum Mode {
    Teams,
    FreeForAll,
}

impl Mode {
    pub fn goal(self) -> u16 {
        match self {
            Self::Teams => 40,
            Self::FreeForAll => 20,
        }
    }
    pub fn side(self, i: usize) -> usize {
        if self == Self::Teams {
            i % 2
        } else {
            i
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Teams => "TEAM DEATHMATCH",
            Self::FreeForAll => "FREE FOR ALL",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Fighter {
    pub pawn: Pawn,
    pub hp: u8,
    pub kills: u16,
    pub deaths: u16,
    pub respawn: u8,
    pub shield: u8,
    pub flash: u8,
    pub hurt: u8,
    pub hit: u8,
    pub healed: u8,
    pub last_from: u8,
    pub shots: u16,
    pub target: Vec3,
    pub ammo: [u8; 2],
    pub reload: u8,
    pub alt: bool,
    pub wait: u8,
}

impl Fighter {
    fn spawn(x: f32, y: f32) -> Self {
        Self {
            pawn: Pawn {
                pos: Vec3::new(x, y, 0.),
                grounded: true,
                yaw: if y.abs() > 32. {
                    // Open straight through the quay gates or toward a launch pad.
                    let lane = if x.abs() < 10. { 6.55 } else { 18. };
                    atan2(x.signum() * lane - x, -y.signum() * 13.)
                } else if x.abs() < 19. {
                    atan2(x.signum() * 18. - x, -y)
                } else {
                    atan2(-x, -y)
                },
                ..Default::default()
            },
            hp: 100,
            ammo: [24, 16],
            flash: 255,
            hurt: 255,
            hit: 255,
            healed: 255,
            ..Default::default()
        }
    }
    pub fn active(&self) -> bool {
        self.hp > 0
    }

    // Advance only the owner's controls when predicting. Hit registration,
    // pickups and the standings belong exclusively to the authority.
    pub fn advance(&mut self, input: Controls) -> bool {
        let pad = Pad::unpack(input);
        self.pawn.travel(input);
        self.flash = self.flash.saturating_add(1);
        self.hurt = self.hurt.saturating_add(1);
        self.hit = self.hit.saturating_add(1);
        self.healed = self.healed.saturating_add(1);
        self.shield = self.shield.saturating_sub(1);
        self.wait = self.wait.saturating_sub(1);
        if pad.pressed("cycle") {
            self.alt = !self.alt;
            self.reload = 0;
            self.flash = 255;
            self.wait = self.wait.max(14);
        }
        let k = self.alt as usize;
        let stock = [24, 16][k];
        if self.reload > 0 {
            self.reload -= 1;
            if self.reload == 0 {
                self.ammo[k] = stock;
            }
            return false;
        }
        if self.wait > 0 {
            return false;
        }
        if self.ammo[k] == 0 || self.ammo[k] < stock && pad.pressed("reload") {
            self.reload = if self.alt { 92 } else { 104 };
            return false;
        }
        if !pad.held("fire") && !pad.pressed("fire") {
            return false;
        }
        self.shield = 0;
        self.ammo[k] -= 1;
        self.flash = 0;
        self.wait = if self.alt { 19 } else { 7 };
        self.shots = self.shots.wrapping_add(1);
        let (eye, aim) = (self.pawn.eye(), self.pawn.aim());
        self.target = eye + aim * map::trace(eye, aim, 95.);
        true
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Tag {
    pub tick: u32,
    pub killer: u8,
    pub victim: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct Match {
    pub mode: Mode,
    pub count: u8,
    pub tick: u32,
    pub players: [Fighter; MAX],
    pub hearts: [u16; map::HEARTS.len()],
    pub feed: [Tag; 3],
    /// A player index in FFA, a side in teams, or DRAW after two minutes of overtime.
    pub winner: Option<u8>,
    pub away: u8,
}

const START: [(f32, f32); 8] = [
    (-6.5, -35.),
    (-6.5, 35.),
    (6.5, -35.),
    (6.5, 35.),
    (-15.4, -35.),
    (-15.4, 35.),
    (15.4, -35.),
    (15.4, 35.),
];
const FREE: [(f32, f32); 8] = [
    START[0],
    START[3],
    (-17., 10.),
    (17., -10.),
    (-23., -27.),
    (23., 27.),
    (-24., -9.),
    (24., 9.),
];

impl Match {
    pub fn new(mode: Mode, count: usize) -> Option<Self> {
        if !(2..=MAX).contains(&count) || mode == Mode::Teams && count % 2 != 0 {
            return None;
        }
        let at = if mode == Mode::Teams { START } else { FREE };
        let mut players = [Fighter::default(); MAX];
        for (p, (x, y)) in players[..count].iter_mut().zip(at) {
            *p = Fighter::spawn(x, y);
        }
        Some(Self {
            mode,
            count: count as u8,
            tick: 0,
            players,
            hearts: Default::default(),
            feed: Default::default(),
            winner: None,
            away: 0,
        })
    }

    pub fn roster(&self) -> &[Fighter] {
        &self.players[..self.count as usize]
    }
    pub fn score(&self, index: usize) -> u16 {
        self.roster()
            .iter()
            .enumerate()
            .filter(|(i, _)| self.mode.side(*i) == self.mode.side(index))
            .map(|(_, p)| p.kills)
            .sum()
    }
    pub fn overtime(&self) -> bool {
        self.tick >= LIMIT && self.winner.is_none()
    }
    pub fn present(&self, i: usize) -> bool {
        self.away & (1 << i) == 0
    }
    pub fn opponent(&self, a: usize, b: usize) -> bool {
        self.mode.side(a) != self.mode.side(b)
    }

    fn respawn(&mut self, i: usize) {
        let mut best = f32::NEG_INFINITY;
        let mut at = (0., 0.);
        for (k, &(x, y)) in START.iter().chain(&FREE[2..]).enumerate() {
            if self.mode == Mode::Teams && (k >= 8 || k % 2 != i % 2) {
                continue;
            }
            let eye = Vec3::new(x, y, 1.65);
            let mut cost = 0.;
            let mut nearest = 90_f32;
            for (j, p) in self.roster().iter().enumerate() {
                if j == i || !p.active() || !self.present(j) {
                    continue;
                }
                let d = (p.pawn.eye() - eye).length();
                if d < 2. {
                    cost += 500.;
                }
                if !self.opponent(i, j) {
                    continue;
                }
                nearest = nearest.min(d);
                if map::clear(eye, p.pawn.eye()) {
                    cost += 22.;
                }
            }
            if nearest - cost > best {
                best = nearest - cost;
                at = (x, y);
            }
        }
        let old = self.players[i];
        self.players[i] = Fighter {
            kills: old.kills,
            deaths: old.deaths,
            shots: old.shots,
            shield: 75,
            ..Fighter::spawn(at.0, at.1)
        };
    }

    fn contact(&self, i: usize, view: Option<&Sight>) -> Option<(usize, Vec3)> {
        let p = self.players[i];
        let eye = p.pawn.eye();
        let dir = p.pawn.aim();
        let mut distance = (p.target - eye).length();
        let mut hit = None;
        let view = view.filter(|v| v.recent(self.tick));
        for (j, q) in self.roster().iter().enumerate() {
            if !self.opponent(i, j) || !self.present(j) || !q.active() || q.shield > 0 {
                continue;
            }
            // Three overlapping spheres keep the same silhouette on a slide.
            let (position, height) = if let Some(view) = view {
                let Some(pose) = view.pose(j, q) else {
                    continue;
                };
                pose
            } else {
                (q.pawn.pos, q.pawn.eye().z - q.pawn.pos.z)
            };
            for z in [0.4, height * 0.60, height - 0.12] {
                let v = position + Vec3::Z * z - eye;
                let t = v.dot(dir);
                let s = 0.45 * 0.45 - (v - dir * t).length_squared();
                if s < 0. || t < 0. {
                    continue;
                }
                let t = (t - exact_game_core::math::sqrt(s)).max(0.);
                if t < distance {
                    hit = Some((j, eye + dir * t));
                    distance = t;
                }
            }
        }
        hit
    }

    fn standings(&mut self) {
        let n = if self.mode == Mode::Teams {
            2
        } else {
            self.count as usize
        };
        let mut leader = 0;
        let mut best = self.score(0);
        let mut tie = false;
        for i in 1..n {
            let score = self.score(i);
            if score > best {
                best = score;
                leader = i;
                tie = false;
            } else if score == best {
                tie = true;
            }
        }
        if !tie && (best >= self.mode.goal() || self.tick >= LIMIT) {
            self.winner = Some(leader as u8);
        } else if self.tick >= LIMIT + 7200 {
            self.winner = Some(DRAW);
        }
    }

    pub fn step(&mut self, inputs: [Controls; MAX]) {
        self.step_seen(inputs, [None; MAX]);
    }

    /// A host may select one of its own recent broadcasts for each input.
    /// Only the opponents' positions are historical. Movement, the shooter's
    /// aim, occlusion and damage are resolved once, on this tick.
    pub fn step_seen(&mut self, inputs: [Controls; MAX], views: [Option<&Sight>; MAX]) {
        if self.winner.is_some() {
            return;
        }
        self.tick += 1;
        let mut fired = [false; MAX];
        for i in 0..self.count as usize {
            if !self.present(i) {
                continue;
            }
            let p = &mut self.players[i];
            if self.tick <= COUNTDOWN {
                p.pawn.turn(inputs[i]);
                continue;
            }
            if p.respawn > 0 {
                p.respawn -= 1;
                p.hurt = p.hurt.saturating_add(1);
                p.flash = p.flash.saturating_add(1);
                if p.respawn == 0 {
                    self.respawn(i);
                }
                continue;
            }
            fired[i] = p.advance(inputs[i]);
        }
        if self.tick <= COUNTDOWN {
            return;
        }

        // Resolve a contested heal by distance, independent of network arrival.
        for (j, [x, y, z]) in map::HEARTS.into_iter().enumerate() {
            if self.hearts[j] > 0 {
                self.hearts[j] -= 1;
                continue;
            }
            let spot = Vec3::new(x, y, z);
            let mut best = 1.65 * 1.65;
            let mut take = None;
            for (i, p) in self.roster().iter().enumerate() {
                if !self.present(i) || !p.active() || p.hp == 100 {
                    continue;
                }
                let d = (p.pawn.pos - spot).length_squared();
                if d < best {
                    take = Some(i);
                    best = d;
                }
            }
            if let Some(i) = take {
                let p = &mut self.players[i];
                p.hp = (p.hp + 35).min(100);
                p.healed = 0;
                self.hearts[j] = 600;
            }
        }

        // Acquire all contacts after movement and before damage. Two players
        // can trade eliminations even on the last tick of regulation.
        let contacts: [_; MAX] = std::array::from_fn(|i| {
            if fired[i] {
                self.contact(i, views[i])
            } else {
                None
            }
        });
        for (i, contact) in contacts.into_iter().enumerate() {
            let Some((j, point)) = contact else {
                continue;
            };
            self.players[i].target = point;
            self.players[i].hit = 0;
            // At 100 HP, twelve hits at 7 ticks or six at 19 leave
            // 77 or 95 ticks to react after the first hit.
            let damage = if self.players[i].alt { 18 } else { 9 };
            let q = &mut self.players[j];
            if !q.active() {
                continue;
            }
            q.hp = q.hp.saturating_sub(damage);
            q.hurt = 0;
            q.last_from = i as u8;
            if q.hp == 0 {
                q.deaths += 1;
                q.respawn = RESPAWN;
                q.pawn.hook = None;
                q.pawn.vel = Vec3::ZERO;
                self.players[i].kills += 1;
                self.feed.rotate_right(1);
                self.feed[0] = Tag {
                    tick: self.tick,
                    killer: i as u8,
                    victim: j as u8,
                };
            }
        }
        self.standings();
    }
}
