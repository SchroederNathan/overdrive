//! Overdrive's wave director and bot simulation. All coordinates are metres, Z up.

use crate::world;
use exact_game_core::{
    math::{atan2, sin, sin_cos, sqrt, Vec2, Vec3},
    Data,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Bot {
    pub kind: u8,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub hp: u32,
    pub max_hp: u32,
    pub flash: u32,
    pub charge: u32,
    pub strike: u32,
    pub aim: [f32; 3],
    pub burn: u32,
    pub freeze: u32,
    cooldown: u32,
    waypoint: Option<Vec2>,
    reroute: u32,
    stalled: u32,
    best_range: f32,
    vz: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Horde {
    pub bots: [Bot; 16],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub pos: [f32; 3],
    pub kind: u8,
    pub kills: u32,
    pub damage: u32,
}

// The renderer uses these same kind numbers for the mesh atlas.
// The director varies the formation around the player, but always introduces
// a new class alone or in a pair before it arrives in a mixed group.
const WAVES: [&[u8]; 8] = [
    &[2, 0, 0, 4],
    &[2, 1, 2, 4, 5, 0],
    &[6, 0, 5, 2, 3, 1, 4],
    &[7, 0, 2, 8, 1, 3, 2, 5, 4],
    &[9, 8, 2, 4, 10, 3, 5, 4, 0, 2, 7],
    &[12, 0, 1, 9, 6, 11, 5, 2],
    &[8, 6, 7, 3, 1, 0, 10, 11, 2, 4, 5, 9, 2, 8],
    &[13, 11, 3, 4, 1, 8, 10, 9, 7, 5],
];

fn xyz([x, y, z]: [f32; 3]) -> Vec3 {
    Vec3::new(x, y, z)
}
fn point(v: Vec3) -> [f32; 3] {
    [v.x, v.y, v.z]
}

impl Bot {
    pub fn height(&self) -> f32 {
        [
            1.0, 0.95, 1.95, 2.5, 1.25, 1.1, 1.85, 2.5, 2.15, 3., 1.5, 2.2, 6.6, 16.,
        ][self.kind as usize]
    }
    fn width(&self) -> f32 {
        [
            1.38, 1.2, 1.2, 1.7, 1.35, 1.6, 1.3, 1.9, 1.55, 2.8, 1.8, 2.2, 5., 12.,
        ][self.kind as usize]
    }
    fn flies(&self) -> bool {
        matches!(self.kind, 0 | 1 | 10 | 11)
    }
    fn xy(&self) -> Vec2 {
        Vec2::new(self.x, self.y)
    }
    pub fn center(&self) -> [f32; 3] {
        [self.x, self.y, self.z + self.height() * 0.5]
    }
}

impl Horde {
    pub fn remaining(&self) -> u32 {
        self.bots.iter().filter(|b| b.hp > 0).count() as u32
    }
    pub fn spawn(&mut self, wave: u32, player: [f32; 3], seed: u32) {
        *self = Self::default();
        let Some(&pack) = WAVES.get(wave.wrapping_sub(1) as usize) else {
            return;
        };
        for (slot, &kind) in pack.iter().enumerate() {
            let hp = [30, 32, 50, 82, 38, 36, 54, 78, 62, 115, 48, 72, 650, 1500][kind as usize];
            self.bots[slot] = Bot {
                kind,
                hp,
                max_hp: hp,
                ..Bot::default()
            };
            self.place(slot, player, seed, wave == 1);
        }
    }

    /// Score nearby drop sites. Skipping off-map candidates rather than
    /// clamping them avoids stacking on top of the player at a map corner.
    fn place(&mut self, slot: usize, [px, py, pz]: [f32; 3], seed: u32, intro: bool) {
        let n = slot as u32;
        let phase = seed.wrapping_mul(0x9E3779B9) >> 16;
        let mut angle = if intro {
            [0., -0.51, 0.83, -1.25][slot]
        } else {
            phase as f32 * (std::f32::consts::TAU / 65536.) + n as f32 * 2.4
        };
        let bot = self.bots[slot];
        let mut best = f32::INFINITY;
        let mut site = [0.; 3];
        for attempt in 0..24u32 {
            let (dx, dy) = sin_cos(angle);
            angle += 2.4;
            let r = if intro && slot == 0 && attempt == 0 {
                17.
            } else {
                18. + ((seed.wrapping_add(n * 7).wrapping_add(attempt * 11)) % 13) as f32
            };
            let x = px + dx * r;
            let y = py + dy * r;
            if !(-499.0..=499.).contains(&x) || !(-139.0..=859.).contains(&y) {
                continue;
            }
            let floor = world::floor(x, y);
            let z = if bot.flies() { floor + 2.35 } else { floor };
            let mut score = attempt as f32 * 0.15 + (pz - floor).abs() * 0.6;
            if self.bots.iter().enumerate().any(|(i, o)| {
                i != slot
                    && o.hp != 0
                    && (Vec2::new(x, y) - o.xy()).length() < 1. + (bot.width() + o.width()) * 0.5
            }) {
                score += 100.;
            }
            if world::nearby(x, y, bot.width() * 0.5).any(|b| b.top > z + 0.25) {
                score += 50.;
            }
            if score >= best {
                continue;
            }
            if !world::clear([x, y, z + bot.height() * 0.5], [px, py, pz + 1.]) {
                score += 6.;
            }
            if score < best {
                best = score;
                site = [x, y, z];
                if best < 2. {
                    break;
                }
            }
        }
        let [x, y, z] = site;
        // A lost bot keeps its damage and statuses. Discard old path and aim.
        self.bots[slot] = Bot {
            x,
            y,
            z,
            yaw: atan2(px - x, py - y),
            kind: bot.kind,
            hp: bot.hp,
            max_hp: bot.max_hp,
            burn: bot.burn,
            freeze: bot.freeze,
            flash: bot.flash,
            cooldown: 75 + 11 * n,
            ..Bot::default()
        };
    }
    /// Advance the whole pack from the same snapshot for separation. Delayed
    /// kills reduce remaining() on the exact tick they happen.
    pub fn tick(&mut self, player: [f32; 3], time: u32) -> u32 {
        let pack = self.bots;
        let mut damage = 0;
        for (i, b) in self.bots.iter_mut().enumerate() {
            if b.hp == 0 {
                continue;
            }
            b.flash = b.flash.saturating_sub(1);
            b.strike = b.strike.saturating_sub(1);
            b.freeze = b.freeze.saturating_sub(1);
            if b.burn != 0 {
                b.burn -= 1;
                // A fire field refreshes the duration every frame. Damage
                // follows the simulation clock so refreshes cannot defer it.
                if time.is_multiple_of(20) {
                    b.hp = b.hp.saturating_sub(4);
                    b.flash = 3;
                    if b.hp == 0 {
                        continue;
                    }
                }
            }
            damage += b.pursue(player, time, i, &pack);
        }
        for i in 0..self.bots.len() {
            let b = &self.bots[i];
            if b.hp != 0
                && (b.stalled > 480
                    || (b.xy() - Vec2::new(player[0], player[1])).length_squared() > 92. * 92.)
            {
                self.place(i, player, time, false);
            }
        }
        damage
    }
    /// Ray vs scaled body ellipsoids. Sort by surface depth, so the near
    /// side of a large boss can occlude a drone even if its centre is farther.
    pub fn shoot(&mut self, eye: [f32; 3], dir: [f32; 3], damage: u32, element: u8) -> Option<Hit> {
        let dir = xyz(dir).normalize_or_zero();
        if dir == Vec3::ZERO || damage == 0 {
            return None;
        }
        let mut depth = 180.;
        let mut slot = None;
        for (i, b) in self.bots.iter().enumerate() {
            if b.hp == 0 {
                continue;
            }
            let inv = Vec3::new(2. / b.width(), 2. / b.width(), 2. / b.height());
            let delta = (xyz(b.center()) - xyz(eye)) * inv;
            let ray = dir * inv;
            let length = ray.length_squared();
            let along = ray.dot(delta);
            let span = along * along - length * (delta.length_squared() - 1.);
            if span < 0. {
                continue;
            }
            let radius = sqrt(span);
            if along + radius < 0. {
                continue;
            }
            let dist = ((along - radius) / length).max(0.);
            if dist < depth {
                slot = Some(i);
                depth = dist;
            }
        }
        let i = slot?;
        let pos = point(xyz(eye) + dir * depth);
        if !world::clear(eye, pos) {
            return None;
        }
        let b = &mut self.bots[i];
        // The guardian exposes its core while charging. Hits on the upper
        // sensor, flanking hits and arcs all bypass its frontal shield.
        let (sx, sy) = sin_cos(b.yaw);
        let sensor = pos[2] > b.z + b.height() * 0.76;
        let damage = if sensor {
            damage.saturating_add(damage / 2)
        } else if b.kind == 7 && b.charge == 0 && element != 3 && dir.x * sx + dir.y * sy < -0.5 {
            damage.div_ceil(3)
        } else {
            damage
        };
        let mut hit = Hit {
            pos,
            kind: b.kind,
            kills: 0,
            damage: 0,
        };
        let mut origin = b.center();
        b.hurt(damage, &mut hit);
        match element {
            1 => b.burn = 120,
            2 => b.freeze = 100,
            3 => {
                let mut visited = 1u32 << i;
                for energy in [damage / 2, damage / 4] {
                    if energy == 0 {
                        break;
                    }
                    let mut nearest = 10. * 10.;
                    let mut next = None;
                    for (j, o) in self.bots.iter().enumerate() {
                        if o.hp == 0 || visited & (1 << j) != 0 {
                            continue;
                        }
                        let d = (xyz(origin) - xyz(o.center())).length_squared();
                        if d < nearest && world::clear(origin, o.center()) {
                            nearest = d;
                            next = Some(j);
                        }
                    }
                    let Some(j) = next else { break };
                    self.bots[j].hurt(energy, &mut hit);
                    origin = self.bots[j].center();
                    visited |= 1 << j;
                }
            }
            _ => {}
        }
        Some(hit)
    }
}

impl Bot {
    fn hurt(&mut self, damage: u32, hit: &mut Hit) {
        hit.damage = hit.damage.saturating_add(damage.min(self.hp));
        self.hp = self.hp.saturating_sub(damage);
        hit.kills += u32::from(self.hp == 0);
        self.flash = 6;
    }
}

// Metres per second, acquisition range, windup ticks, recovery ticks,
// blast radius and damage. Aim stays fixed from windup through the strike.
#[derive(Clone, Copy)]
struct Attack {
    speed: f32,
    reach: f32,
    windup: u32,
    recovery: u32,
    radius: f32,
    damage: u32,
}
impl Bot {
    pub(crate) fn blast_radius(&self) -> f32 {
        self.attack().radius
    }
    fn attack(&self) -> Attack {
        let (speed, reach, windup, recovery, radius, damage) = match self.kind {
            0 => (6.6, 15., 32, 126, 1.3, 3),   // Scout
            1 => (8.3, 5., 26, 96, 2.0, 5),     // Seeker
            2 => (4.7, 18., 34, 135, 1.4, 4),   // Trooper
            3 => (4.3, 12., 45, 156, 2.0, 7),   // Enforcer
            4 => (8.5, 2.4, 20, 86, 1.5, 5),    // Roller
            5 => (6.4, 2.7, 24, 90, 1.7, 5),    // Crawler
            6 => (9., 3.0, 19, 108, 1.65, 6),   // Hunter-stalker
            7 => (4.1, 8., 40, 144, 2.0, 6),    // Guardian
            8 => (7.2, 3.5, 26, 96, 2.1, 7),    // Striker
            9 => (3.6, 21., 54, 156, 2.7, 10),  // Tank
            10 => (5.8, 17., 42, 146, 2.6, 5),  // Disruptor
            11 => (5.3, 23., 38, 122, 1.45, 7), // Sentinel
            12 if self.hp <= self.max_hp / 2 => (8., 18., 32, 52, 2.5, 12),
            12 => (6., 14., 46, 90, 3.0, 12), // Goliath
            _ if self.hp <= self.max_hp / 2 => (9., 38., 38, 42, 3.25, 17),
            _ => (6.3, 32., 62, 75, 4.5, 17), // World-Breaker
        };
        Attack {
            speed,
            reach,
            windup,
            recovery,
            radius,
            damage,
        }
    }

    fn pursue(&mut self, player: [f32; 3], time: u32, i: usize, pack: &[Bot]) -> u32 {
        let [px, py, pz] = player;
        let target = Vec2::new(px, py);
        let chest = [px, py, pz + 1.];
        let delta = target - self.xy();
        let dist = delta.length();
        let range = (xyz(self.center()) - xyz(chest)).length();
        let attack = self.attack();
        self.cooldown = self.cooldown.saturating_sub(1);
        if self.charge > 0 {
            self.charge -= 1;
            if self.charge == 0 {
                self.strike = 9;
                self.cooldown = attack.recovery;
                if (xyz(chest) - xyz(self.aim)).length() <= attack.radius
                    && world::clear(self.center(), chest)
                {
                    return attack.damage;
                }
            }
            return 0;
        }
        self.yaw = atan2(delta.x, delta.y);
        let visible = range <= attack.reach
            && (self.flies() || self.z <= world::floor(self.x, self.y) + 0.3)
            && world::clear(self.center(), chest);
        if visible && self.cooldown == 0 {
            self.charge = attack.windup;
            self.aim = chest;
            self.stalled = 0;
            return 0;
        }
        if visible || range + 0.5 < self.best_range || self.best_range == 0. {
            self.stalled = 0;
            self.best_range = range;
        } else {
            self.stalled += 1;
        }
        // Replan periodically, when reaching a corner or after a route
        // stops making progress. After a prolonged blockage jump over it.
        if visible {
            self.waypoint = None;
            self.reroute = 0;
        } else if self.reroute == 0
            || self
                .waypoint
                .is_some_and(|p| (p - self.xy()).length() < 0.28)
        {
            self.reroute = 20 + (i as u32 % 9);
            self.waypoint = if self.stalled < 210 {
                let step = if self.flies() {
                    8.
                } else {
                    (self.height() * 0.65).max(2.3)
                };
                detour(
                    self.xy(),
                    target,
                    self.z.max(pz) + step,
                    self.width() * 0.32,
                )
            } else {
                None
            };
        } else {
            self.reroute -= 1;
        }

        let phase = (time % 3600) as f32 * 0.044 + i as f32 * 1.78;
        let mut steering = (self.waypoint.unwrap_or(target) - self.xy()).normalize_or_zero();
        if visible {
            // Ranged units spread laterally. Melee enemies stay close without
            // running through the player and losing their facing.
            let radius = attack.reach * 0.62;
            let lateral = if attack.reach > 4. {
                0.44 * sin(phase)
            } else {
                0.
            };
            steering = steering * ((dist - radius) * 0.55).clamp(-0.45, 1.)
                + Vec2::new(-steering.y, steering.x) * lateral;
        }
        for (j, o) in pack.iter().enumerate() {
            if i == j || o.hp == 0 || (self.z - o.z).abs() > 2. {
                continue;
            }
            let offset = self.xy() - o.xy();
            let gap = (self.width() + o.width()) * 0.48;
            let d = offset.length();
            if d < gap {
                steering += offset.normalize_or_zero() * ((gap - d) / gap * 1.5);
            }
        }
        let slow = if self.freeze == 0 {
            1.
        } else if self.kind >= 12 {
            0.70
        } else {
            0.32
        };
        let speed = attack.speed * slow / 60.;
        let movement = steering * (speed / steering.length().max(1.));
        self.travel(self.xy() + movement, pz, phase);
        0
    }

    fn travel(&mut self, next: Vec2, target_z: f32, phase: f32) {
        let x = next.x.clamp(-499.9, 499.9);
        let y = next.y.clamp(-139.9, 859.9);
        let support =
            world::nearby(x, y, self.width() * 0.3).fold(world::ground(x, y), |h, b| h.max(b.top));
        if support - self.z > 0.23 {
            // Jet-assisted climb. Finish clearing the leading edge before
            // crossing it, including when a player grapples up a tall cliff.
            self.vz = 0.;
            self.z += if self.flies() { 0.30 } else { 0.23 };
            return;
        }
        self.x = x;
        self.y = y;
        if self.flies() {
            let cruise = (support + 2.2).max(target_z + 1.6) + sin(phase) * 0.35;
            self.z = (self.z + (cruise - self.z).clamp(-0.18, 0.18)).max(support);
        } else {
            self.vz = (self.vz - 22. / 3600.).max(-0.48);
            self.z = (self.z + self.vz).max(support);
            if self.z == support {
                self.vz = 0.;
            }
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Rect {
    min: Vec2,
    max: Vec2,
}
impl Rect {
    fn cuts(self, a: Vec2, b: Vec2) -> bool {
        let mut near = 0f32;
        let mut far = 1f32;
        for (start, end, min, max) in [
            (a.x, b.x, self.min.x, self.max.x),
            (a.y, b.y, self.min.y, self.max.y),
        ] {
            if start == end {
                if start < min || start > max {
                    return false;
                }
            } else {
                let t = (min - start) / (end - start);
                let u = (max - start) / (end - start);
                near = near.max(t.min(u));
                far = far.min(t.max(u));
                if near > far {
                    return false;
                }
            }
        }
        true
    }
}

/// Local visibility graph, edges between the four expanded corners of each
/// nearby obstacle. A* needs only the first turn before the player moves.
/// Storage and work are bounded in dense sectors. If enclosed, climb instead.
fn detour(start: Vec2, target: Vec2, step: f32, padding: f32) -> Option<Vec2> {
    const LIMIT: usize = 10;
    let mid = (start + target) * 0.5;
    let radius = (start - mid).length() + padding + 7.;
    let mut walls = [Rect::default(); LIMIT];
    let mut n = 0;
    for b in world::nearby(mid.x, mid.y, radius) {
        if b.top <= step {
            continue;
        }
        let extent = Vec2::new(b.hx + padding, b.hy + padding);
        let center = Vec2::new(b.x, b.y);
        let rect = Rect {
            min: center - extent,
            max: center + extent,
        };
        if rect.cuts(start, start) || rect.cuts(target, target) {
            continue;
        }
        walls[n] = rect;
        n += 1;
        if n == LIMIT {
            break;
        }
    }
    let walls = &walls[..n];
    let clear = |a, b| !walls.iter().any(|r| r.cuts(a, b));
    if clear(start, target) {
        return None;
    }

    const CAP: usize = LIMIT * 4 + 2;
    let mut corners = [Vec2::ZERO; CAP];
    corners[0] = start;
    corners[1] = target;
    let mut count = 2;
    for r in walls {
        for x in [r.min.x - 0.42, r.max.x + 0.42] {
            for y in [r.min.y - 0.42, r.max.y + 0.42] {
                let p = Vec2::new(x, y);
                if clear(p, p) && (-499.8..=499.8).contains(&x) && (-139.8..=859.8).contains(&y) {
                    corners[count] = p;
                    count += 1;
                }
            }
        }
    }
    let mut cost = [f32::INFINITY; CAP];
    let mut used = [false; CAP];
    let mut first = [0; CAP];
    cost[0] = 0.;
    loop {
        let mut best = f32::INFINITY;
        let mut next = None;
        for j in 0..count {
            let score = cost[j] + (corners[j] - target).length();
            if !used[j] && score < best {
                next = Some(j);
                best = score;
            }
        }
        let i = next?;
        if i == 1 {
            return Some(corners[first[i]]);
        }
        used[i] = true;
        for j in 1..count {
            if used[j] {
                continue;
            }
            let total = cost[i] + (corners[i] - corners[j]).length();
            if total < cost[j] && clear(corners[i], corners[j]) {
                cost[j] = total;
                first[j] = if i == 0 { j } else { first[i] };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world;

    fn unit(kind: u8, x: f32, y: f32) -> Bot {
        Bot {
            kind,
            x,
            y,
            z: world::floor(x, y),
            hp: 100,
            max_hp: 100,
            ..Bot::default()
        }
    }

    fn line() -> Horde {
        let mut h = Horde::default();
        h.bots[0] = unit(2, 0., 12.);
        h.bots[1] = unit(2, 0., 6.);
        h
    }

    #[test]
    fn all_waves_spawn_locally_even_at_the_map_edges() {
        let mut types = 0u32;
        for wave in 1..=8 {
            let [gx, gy] = world::GOALS[(wave as usize - 1) / 2];
            for [x, y] in [[gx, gy], [-499., -139.], [499., 859.]] {
                let player = [x, y, world::floor(x, y)];
                let mut h = Horde::default();
                h.spawn(wave, player, u32::MAX);
                let mut repeat = Horde::default();
                repeat.spawn(wave, player, u32::MAX);
                assert_eq!(repeat, h);
                assert!((4..=16).contains(&h.remaining()));
                let mut bosses = 0;
                for b in h.bots.iter().filter(|b| b.hp > 0) {
                    types |= 1 << b.kind;
                    assert!((-500.0..=500.0).contains(&b.x) && (-140.0..=860.0).contains(&b.y));
                    assert!(b.z >= world::floor(b.x, b.y));
                    let d = (b.x - x) * (b.x - x) + (b.y - y) * (b.y - y);
                    assert!((100.0..=2500.0).contains(&d), "{wave} {b:?} {d}");
                    if b.kind >= 12 {
                        bosses += 1;
                        assert_eq!((wave, b.kind), if wave == 6 { (6, 12) } else { (8, 13) });
                    }
                }
                assert_eq!(bosses, u32::from(matches!(wave, 6 | 8)));
            }
        }
        assert_eq!(types, 0x3fff);
    }

    #[test]
    fn closest_body_takes_the_hit_and_dead_bodies_do_not_block() {
        let mut h = line();
        let eye = h.bots[1].center();
        let eye = [eye[0], 0., eye[2]];
        assert!(h.shoot(eye, [0., -1., 0.], 100, 0).is_none());
        assert!(h.shoot(eye, [0.; 3], 100, 0).is_none());
        let hit = h.shoot(eye, [0., 1., 0.], 100, 0).unwrap();
        assert_eq!((hit.damage, hit.kills, h.remaining()), (100, 1, 1));
        assert!((4.5..6.).contains(&hit.pos[1]));
        assert_eq!(h.bots[0].hp, 100);
        h.shoot(eye, [0., 1., 0.], 15, 0).unwrap();
        assert_eq!(h.bots[0].hp, 85);
    }

    #[test]
    fn chain_selects_live_neighbours_and_cannot_arc_through_cover() {
        let mut h = line();
        h.bots[2] = unit(2, 9., 12.);
        for b in &mut h.bots[..3] {
            b.hp = 5;
        }
        // Mirror the third body into an exposed lane to prove that range and
        // energy permit two jumps when there is no wall in the way.
        let mut exposed = h;
        exposed.bots[2].x = -9.;
        exposed.bots[2].z = world::floor(-9., 12.);
        let jump = exposed.shoot([0., 0., 1.], [0., 1., 0.], 20, 3).unwrap();
        assert_eq!((jump.kills, jump.damage, exposed.remaining()), (3, 15, 0));
        let hit = h.shoot([0., 0., 1.], [0., 1., 0.], 20, 3).unwrap();
        assert_eq!((hit.kills, hit.damage, h.remaining()), (2, 10, 1));
        assert_eq!(h.bots[2].hp, 5);
        let src = [0., 12., 1.];
        assert!(!world::clear(src, h.bots[2].center()));
        assert!(h.shoot(src, [1., 0., 0.], 20, 0).is_none());
    }

    #[test]
    fn a_continuously_refreshed_fire_field_still_ticks() {
        let mut h = line();
        for t in 1..=60 {
            h.bots[1].burn = 40;
            h.tick([0.; 3], t);
        }
        assert_eq!(h.bots[1].hp, 88);
    }

    #[test]
    fn fire_finishes_a_target_and_frost_slows_the_pursuit() {
        let mut h = line();
        h.bots[1].hp = 11;
        h.shoot([0., 0., 1.], [0., 1., 0.], 10, 1).unwrap();
        assert!(h.bots[1].burn > 0);
        for t in 0..40 {
            h.tick([0.; 3], t);
        }
        assert_eq!(h.remaining(), 1);

        let mut cold = Horde::default();
        cold.bots[0] = unit(4, 0., 12.);
        let mut warm = cold;
        cold.shoot([0., 0., cold.bots[0].center()[2]], [0., 1., 0.], 1, 2)
            .unwrap();
        for t in 0..36 {
            cold.tick([0.; 3], t);
            warm.tick([0.; 3], t);
        }
        assert!(cold.bots[0].y > warm.bots[0].y + 1.0);
    }

    #[test]
    fn attacks_telegraph_and_snapshot_aim_so_a_dodge_works() {
        let mut h = Horde::default();
        h.bots[0] = unit(2, 0., 8.);
        for t in 0..=180 {
            assert_eq!(h.tick([0.; 3], t), 0);
            if h.bots[0].charge > 0 {
                break;
            }
        }
        let ticks = h.bots[0].charge;
        assert!(ticks > 12);
        let mut dodged = h;
        for t in 0..ticks {
            assert_eq!(dodged.tick([-4., 0., 0.], t), 0);
            assert_eq!(h.tick([0.; 3], t) > 0, t + 1 == ticks);
        }
        assert_eq!(h.bots[0].strike, 9);
    }

    #[test]
    fn melee_routes_around_a_wall_and_mounts_when_the_player_is_above() {
        let mut h = Horde::default();
        h.bots[0] = unit(4, 10., 12.);
        let mut attacked = false;
        for t in 0..600 {
            let old = h.bots[0];
            let damage = h.tick([0., 12., 0.], t);
            let b = h.bots[0];
            assert!(
                (old.x - b.x).abs() + (old.y - b.y).abs() < 0.4,
                "teleport {old:?} -> {b:?}"
            );
            assert!(b.z >= world::floor(b.x, b.y));
            assert!(b.z < 4.0, "tall solid wall should be skirted {b:?}");
            if damage > 0 {
                attacked = true;
                break;
            }
        }
        assert!(attacked, "{:?}", h.bots[0]);
        h.bots[0] = unit(4, 0., 12.);
        let top = world::floor(6., 12.);
        assert!(top > 4.);
        assert!((0..420).any(|t| h.tick([6., 12., top], t) > 0));
        assert!(h.bots[0].z >= top - 0.2);
    }

    #[test]
    fn every_pack_reaches_ground_and_rooftop_players_before_fallback_is_needed() {
        for wave in 1..=8 {
            let sector = (wave as usize - 1) / 2;
            for [x, y] in [
                world::GOALS[sector],
                world::CHESTS[wave as usize * 2],
                [0., 0.],
                [0., 17.],
                [6., 12.],
                [-123., 212.],
                [17., -2.],
                [-8., 770.],
                [496., -139.],
                [-100., 300.],
            ] {
                let player = [x, y, world::floor(x, y)];
                let mut h = Horde::default();
                h.spawn(wave, player, 0xdee_dee);
                let mut attacked = [false; 16];
                for t in 0..720 {
                    let before = h;
                    h.tick(player, t);
                    for (i, b) in h.bots.iter().enumerate().filter(|(_, b)| b.hp > 0) {
                        let step = b.xy() - before.bots[i].xy();
                        assert!(
                            step.length() < 0.2,
                            "wave {wave} at {player:?} teleported {b:?}"
                        );
                        assert!(b.z >= world::floor(b.x, b.y));
                        attacked[i] |= b.strike > 0;
                    }
                    if attacked.iter().filter(|&&a| a).count() as u32 == h.remaining() {
                        break;
                    }
                }
                for (b, did_attack) in h.bots.iter().zip(attacked) {
                    assert!(did_attack || b.hp == 0, "wave {wave} at {player:?}: {b:?}");
                }
            }
        }
    }

    #[test]
    fn guardians_shield_the_front_except_during_windup() {
        let mut h = Horde::default();
        h.bots[0] = unit(7, 0., 6.);
        let eye = [0., 12., 1.25];
        let dir = [0., -1., 0.];
        assert_eq!(h.shoot(eye, dir, 30, 0).unwrap().damage, 10);
        assert_eq!(
            h.shoot([0., 0., 1.25], [0., 1., 0.], 30, 0).unwrap().damage,
            30
        );
        h.bots[0].charge = 5;
        assert_eq!(h.shoot(eye, dir, 30, 0).unwrap().damage, 30);
    }

    #[test]
    fn recovery_never_heals_an_injured_or_dead_enemy() {
        let mut h = Horde::default();
        h.bots[0] = unit(13, 300., 300.);
        h.bots[0].hp = 9;
        h.tick([0.; 3], u32::MAX);
        assert_eq!((h.remaining(), h.bots[0].hp, h.bots[0].kind), (1, 9, 13));
        assert!(h.bots[0].x.abs() < 50. && h.bots[0].y.abs() < 50.);

        // A close but permanently obstructed bot has a progress timeout too.
        h.bots[1] = unit(4, 0., 11.);
        h.bots[1].best_range = 1.;
        h.bots[1].stalled = 480;
        h.bots[1].hp = 5;
        h.tick([0.; 3], 0);
        assert_eq!((h.bots[1].stalled, h.bots[1].hp), (0, 5));
        assert!(h.bots[1].xy().length() > 15.);
    }
}
