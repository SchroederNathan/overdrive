//! OVERSLOP's wave director and bot simulation. All coordinates are metres, Z up.
#[path = "enemies/boss.rs"]
mod boss;
mod gait;
#[cfg(test)]
mod route_tests;
pub(crate) use boss::{draw_attacks, draw_strike, warning};

use crate::world;
use exact_game_core::{
    math::{atan2, sin, sin_cos, sqrt, Vec2, Vec3},
    Data,
};
use exact_game_net::MAX_PLAYERS;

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
    windup: u32,
    pub strike: u32,
    pub aim: [f32; 3],
    pub burn: u32,
    pub freeze: u32,
    cooldown: u32,
    waypoint: Option<Vec2>,
    reroute: u32,
    stalled: u32,
    seeking: u32,
    progress_from: Vec3,
    vz: f32,
    pressure: u32,
    chamber: bool,
    steps: gait::Steps,
    pub(crate) stride: f32,
    pub(crate) pace: f32,
    sequence: u32,
    tracking: u8,
}

// Hits, chain reactions and field visits each use one bit per enemy.
pub(crate) const CAPACITY: usize = 24;
const _: () = assert!(CAPACITY <= u32::BITS as usize);

#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Horde {
    pub bots: [Bot; CAPACITY],
    next: u8,
    regroup: u8,
    alert_rest: [u8; MAX_PLAYERS],
    hazard: Option<boss::Hazard>,
}

// The round-robin order is already the tiebreaker. Only insert live
// machines, at most 24, and preserve that order within each sequence.
fn attack_order<'a>(
    pack: &[Bot; CAPACITY],
    first: usize,
    turn: bool,
    order: &'a mut [usize; CAPACITY],
) -> &'a [usize] {
    let mut count = 0;
    for i in (first..CAPACITY).chain(0..first) {
        if pack[i].hp == 0 {
            continue;
        }
        let mut at = count;
        while turn && at > 0 && pack[order[at - 1]].sequence > pack[i].sequence {
            order[at] = order[at - 1];
            at -= 1;
        }
        order[at] = i;
        count += 1;
    }
    &order[..count]
}

/// Keep the simulation independent of screen size. Protect the entire
/// forward half-space, including the crown of a tall bot behind cover.
#[derive(Clone, Copy)]
struct Sight {
    eye: [f32; 3],
    forward: Vec3,
}

// The same snapshot assigns the next windup and the last few steps up
// a piece of narrow cover. Waiting attackers keep moving below the rim.
struct Admission {
    turn: bool,
    climber: Option<usize>,
    ranged: Option<usize>,
    tower: bool,
}

fn next_climber(bots: &[Bot], player: [f32; 3], tower: bool, close: bool) -> Option<usize> {
    let target = Vec2::new(player[0], player[1]);
    bots.iter()
        .enumerate()
        .filter(|(_, b)| {
            b.hp > 0
                && b.charge == 0
                && !b.flies()
                && b.kind < 12
                && b.close_quarters() == close
                && (b.xy() - target).length_squared() < 36.
        })
        .min_by_key(|(_, b)| {
            // Once a windup starts, the next climber can approach
            // while that first machine commits to the attack.
            (
                b.sequence,
                b.cooldown,
                // Squared distances are finite and nonnegative. Sort the
                // bits directly to break ties without rounding to metres.
                if tower {
                    (xyz(b.center()) - xyz(player)).length_squared().to_bits()
                } else {
                    (b.xy() - target).length_squared().to_bits()
                },
            )
        })
        .map(|(i, _)| i)
}

#[derive(Clone, Copy)]
enum Arrival {
    Encircle,
    Reveal(f32),
    Conceal([Option<Sight>; MAX_PLAYERS]),
}

/// All target selection uses the same post-movement snapshot.
#[derive(Clone, Copy)]
pub(crate) struct Target {
    pub feet: [f32; 3],
    pub eye: [f32; 3],
    pub forward: [f32; 3],
    pub velocity: [f32; 2],
}

fn nearest(bot: &Bot, targets: &[Option<Target>; MAX_PLAYERS]) -> usize {
    let locked = usize::from(bot.tracking);
    if bot.charge > 0 && targets.get(locked).is_some_and(Option::is_some) {
        return locked;
    }
    let origin = Vec3::new(bot.x, bot.y, bot.z);
    let mut best = f32::MAX;
    let mut slot = 0;
    for (i, t) in targets.iter().enumerate() {
        if let Some(t) = t {
            let d = (xyz(t.feet) - origin).length_squared();
            if d < best {
                best = d;
                slot = i;
            }
        }
    }
    slot
}

impl Sight {
    fn sees(self, bot: &Bot, x: f32, y: f32, z: f32) -> bool {
        let center = [x, y, z + bot.height() * 0.5];
        let depth = (xyz(center) - xyz(self.eye)).dot(self.forward);
        depth >= -(bot.spawn_radius() + bot.height() * 0.5)
            && (world::clear(self.eye, center) || world::clear(self.eye, [x, y, z + bot.height()]))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub(crate) slot: usize,
    pub arc: [Option<[f32; 3]>; 3],
    pub pos: [f32; 3],
    pub kind: u8,
    pub kills: u32,
    pub damage: u32,
}

// A lead group, flankers and a rear guard occupy different radii. Choose
// without replacement in each role before repeating an archetype.
const VANGUARD: &[u8] = &[4, 5, 1, 6, 8];
const SKIRMISH: &[u8] = &[2, 0, 3, 7];
const SUPPORT: &[u8] = &[9, 10, 11];

fn draw(mut seed: u32) -> u32 {
    seed ^= seed >> 16;
    seed = seed.wrapping_mul(0x7feb352d);
    seed ^= seed >> 15;
    seed = seed.wrapping_mul(0x846ca68b);
    seed ^ (seed >> 16)
}

pub(crate) fn boss(wave: u32) -> Option<u8> {
    if wave == 0 {
        None
    } else if wave.is_multiple_of(30) {
        Some(14)
    } else if wave.is_multiple_of(20) {
        Some(13)
    } else if wave.is_multiple_of(5) {
        Some(12)
    } else {
        None
    }
}

// No exterior spawn or recovery may drop through the sealed sanctum.
fn in_keep(x: f32, y: f32, margin: f32) -> bool {
    x.abs() <= 67. + margin && (y - 752.).abs() <= 67. + margin
}

fn xyz([x, y, z]: [f32; 3]) -> Vec3 {
    Vec3::new(x, y, z)
}
fn point(v: Vec3) -> [f32; 3] {
    [v.x, v.y, v.z]
}

impl Bot {
    /// The gravity field can drag machines along their current support,
    /// never across a cliff edge or through a wall. Titans hold their ground.
    pub(crate) fn pull_towards(&mut self, center: [f32; 3], strength: f32) {
        if self.hp == 0 || self.kind >= 12 || (!self.flies() && self.vz != 0.) {
            return;
        }
        let step = strength.clamp(0., 0.3);
        let delta = Vec2::new(center[0], center[1]) - self.xy();
        let at = self.xy() + delta.normalize_or_zero() * step.min(delta.length());
        let margin = self.width() * 0.5;
        if at.x.abs() + margin > 500.
            || (at.y - 360.).abs() + margin > 500.
            || if self.chamber {
                at.x.abs() + margin > 58. || (at.y - 752.).abs() + margin > 58.
            } else {
                in_keep(at.x, at.y, margin)
            }
        {
            return;
        }
        let floor = self.terrain(at.x, at.y);
        let z = if self.flies() {
            (self.z + (center[2] - self.z).max(-step).min(step)).max(floor + 0.25)
        } else {
            world::span_support(at.x, at.y, self.z + 0.23)
                .unwrap_or(floor)
                .max(floor)
        };
        if (z - self.z).abs() <= 0.30 {
            (self.x, self.y, self.z) = (at.x, at.y, z);
        }
    }

    /// Both the windup pose and the floor hazard read this same selection.
    pub(crate) fn alternate(&self) -> bool {
        self.kind >= 12 && self.sequence.is_multiple_of(2)
    }

    pub fn animation(&self) -> [f32; 4] {
        // The first atlas float stores exact integers. Keep charge, freeze and
        // burn separate: the fragment pass uses these for its status effects.
        let gait = (self.stride * (256. / std::f32::consts::TAU)) as u32 & 255;
        let speed = (self.pace * 31.) as u32;
        let rage = u32::from(self.hp <= self.max_hp / 2);
        let bits = self.flash | (self.strike << 4) | (gait << 8) | (speed << 16) | (rage << 21);
        let windup = if self.charge == 0 {
            0.
        } else {
            let duration = self.windup.max(self.charge);
            (duration + 1 - self.charge) as f32 / duration as f32
        };
        [bits as f32, windup, self.freeze as f32, self.burn as f32]
    }
    pub fn height(&self) -> f32 {
        [
            1.0, 0.95, 1.95, 2.5, 1.25, 1.1, 1.85, 2.5, 2.15, 3., 1.5, 2.2, 6.6, 16., 24.,
        ][self.kind as usize]
    }
    pub(crate) fn width(&self) -> f32 {
        [
            1.38, 1.2, 1.2, 1.7, 1.35, 1.6, 1.3, 1.9, 1.55, 2.8, 1.8, 2.2, 5., 12., 17.,
        ][self.kind as usize]
    }
    // Outstretched limbs, wings and armour project past the damage volume.
    // Rounded horizontal radii of the posed Blender meshes, in metres.
    fn spawn_radius(&self) -> f32 {
        [
            1.5, 1.25, 0.95, 1.45, 0.8, 1.65, 2.55, 2.55, 0.95, 2.75, 1.45, 2.2, 3.9, 11.3, 12.9,
        ][self.kind as usize]
    }

    fn fits(&self, x: f32, y: f32, z: f32, radius: f32) -> bool {
        if world::nearby(x, y, radius).any(|b| b.top > z + 0.25)
            || world::overlaps_stall(x, y, radius)
            || world::span_support(x, y, z + self.height()).is_some_and(|top| top > z)
        {
            return false;
        }
        if self.flies() {
            return true;
        }
        let r = self.width() * 0.5;
        // Even a low crate needs to support the full stance. Sample the
        // height field separately so a hillside isn't treated as a wall.
        if world::nearby(x, y, 0.)
            .any(|b| b.top == z && ((b.x - x).abs() + r > b.hx || (b.y - y).abs() + r > b.hy))
        {
            return false;
        }
        let tolerance = self.height() * 0.45;
        [(0., 0.), (r, 0.), (-r, 0.), (0., r), (0., -r)]
            .into_iter()
            .all(|(dx, dy)| {
                let (u, v) = (x + dx, y + dy);
                (world::floor(u, v) - z).abs() <= tolerance && world::water(u, v).is_none()
            })
    }
    pub(crate) fn climbing(&self) -> bool {
        !self.flies() && self.vz > 0.
    }

    fn close_quarters(&self) -> bool {
        matches!(self.kind, 4 | 5 | 6 | 8)
    }

    pub(crate) fn flies(&self) -> bool {
        // Disruptor and Sentinel have long articulated legs. Keep their
        // ranged behaviour, but use the same surface rules as the Crawler.
        matches!(self.kind, 0 | 1 | 7 | 14)
    }
    fn xy(&self) -> Vec2 {
        Vec2::new(self.x, self.y)
    }
    pub fn center(&self) -> [f32; 3] {
        [self.x, self.y, self.z + self.height() * 0.5]
    }
}

impl Horde {
    /// Only warn about committed attacks. A specialist can target the
    /// player's next step, so check both the chest and its projected path.
    pub(crate) fn incoming(&self, p: &crate::motion::Motion) -> Option<&Bot> {
        let chest = Vec3::new(p.x, p.y, p.z + 1.);
        self.bots
            .iter()
            .filter(|b| {
                if b.hp == 0 || b.kind >= 12 || !(1..=SUPPORT_LOCK).contains(&b.charge) {
                    return false;
                }
                let offset = xyz(b.aim) - chest;
                let r = b.blast_radius();
                let lead = Vec3::new(p.vx, p.vy, 0.) * (b.charge as f32 / 60.);
                let closing = b.kind >= 9 && (offset - lead).length_squared() <= r * r;
                (closing || offset.length_squared() <= r * r)
                    && world::clear(b.center(), point(chest))
            })
            .min_by_key(|b| b.charge)
    }

    /// Keep a whole volley to a single audible double tap. Give the player a
    /// full reaction window and never start a chirp right before impact.
    pub(crate) fn alert(&mut self, p: &crate::motion::Motion) -> bool {
        self.alert_for(p, 0)
    }

    pub(crate) fn alert_for(&mut self, p: &crate::motion::Motion, slot: usize) -> bool {
        self.alert_rest[slot] = self.alert_rest[slot].saturating_sub(1);
        if self.alert_rest[slot] == 0
            && self
                .incoming(p)
                .is_some_and(|b| (24..=32).contains(&b.charge))
        {
            self.alert_rest[slot] = 36;
            return true;
        }
        false
    }

    pub fn remaining(&self) -> u32 {
        self.bots.iter().filter(|b| b.hp > 0).count() as u32
    }
    pub fn spawn(&mut self, wave: u32, player: [f32; 3], seed: u32) {
        self.spawn_facing(wave, player, seed, 0.);
    }

    pub(crate) fn spawn_facing(&mut self, wave: u32, player: [f32; 3], seed: u32, yaw: f32) {
        self.spawn_team(wave, &[player], seed, yaw)
    }

    pub(crate) fn spawn_team(&mut self, wave: u32, players: &[[f32; 3]], seed: u32, yaw: f32) {
        *self = Self::default();
        if wave == 0 {
            return;
        }
        let leader = boss(wave);
        let chamber = leader == Some(14);
        let pressure = wave - 1;
        // Grow from nine to twenty-four in the first twenty rounds. Leave
        // breathing room for the large silhouettes and floor hazards.
        let count = 9 + (pressure.min(20) * 3).div_ceil(4) as usize
            - if chamber {
                8
            } else if leader.is_some() {
                3
            } else {
                0
            };
        let roll = draw(seed ^ wave.wrapping_mul(0x9e3779b9));
        let mut cycle = [0u32; 3];
        for slot in 0..count {
            let kind = if slot == 0 && leader.is_some() {
                leader.unwrap()
            } else {
                let role = match (slot + (roll % 5) as usize) % 5 {
                    0 | 1 => 0,
                    4 if wave >= 3 => 2,
                    _ => 1,
                };
                let deck = [VANGUARD, SKIRMISH, SUPPORT][role];
                let n = if wave == 1 {
                    [3, 2, 0][role]
                } else {
                    deck.len()
                };
                let first = draw(roll.wrapping_add(role as u32)) % n as u32;
                let index = (first + cycle[role]) as usize % n;
                cycle[role] += 1;
                deck[index]
            };
            let hp = [
                19u32, 20, 31, 52, 22, 21, 34, 48, 38, 72, 30, 43, 660, 1410, 2350,
            ][kind as usize];
            // Scale after the roster fills, using widened arithmetic so even
            // arbitrarily late saves cannot overflow integer health.
            let extra = u64::from(pressure) * u64::from(hp) / if kind >= 12 { 90 } else { 110 };
            let hp = hp.saturating_add(extra.min(u32::MAX as u64) as u32);
            let hp = if kind >= 12 {
                hp.saturating_add((hp / 2).saturating_mul(players.len() as u32 - 1))
            } else {
                hp
            };
            self.bots[slot] = Bot {
                kind,
                hp,
                max_hp: hp,
                chamber,
                pressure,
                ..Bot::default()
            };
            let arrival = match kind {
                12 | 13 => Arrival::Reveal(yaw),
                _ => Arrival::Encircle,
            };
            let center = players[slot % players.len()];
            if !self.place(slot, center, roll, arrival, players) {
                self.bots[slot] = Bot::default();
            }
        }
    }

    /// The first search stays in the role's ring. Only widen it if a cliff,
    /// crowded corner or pool leaves no legal place for the whole body.
    fn site(
        &self,
        slot: usize,
        [px, py, pz]: [f32; 3],
        seed: u32,
        arrival: Arrival,
        players: &[[f32; 3]],
    ) -> Option<[f32; 3]> {
        let bot = self.bots[slot];
        if bot.kind == 14 && matches!(arrival, Arrival::Encircle) {
            return Some([0., 757., world::floor(0., 757.) + 2.35]);
        }
        let ring = match bot.kind {
            1 | 4 | 5 | 6 | 8 => 16.,
            9..=11 => 24.,
            12.. => 28.,
            _ => 19.,
        };
        let origin = Vec2::new(px, py);
        let radius = bot.spawn_radius();
        // Each slot needs an independent starting bearing. Otherwise one
        // rejected sample walks directly onto the next slot's approach.
        let roll = draw(seed.wrapping_add(slot as u32));
        let bearing_seed = (roll >> 16) as f32;
        let mut angle = bearing_seed * (std::f32::consts::TAU / 65536.);
        // Give the opening pose room in front of the player. If the player
        // faces a wall or the rim, search around it without moving the camera.
        let forward = if let Arrival::Reveal(yaw) = arrival {
            angle = yaw + bearing_seed * (0.5 / 65536.) - 0.25;
            let (sn, cs) = sin_cos(yaw);
            Some(Vec2::new(sn, cs))
        } else {
            None
        };
        // A second ring gives the giant's wide stance another chance to
        // clear scenery if the only nearby openings were behind the player.
        let search = if forward.is_some() { 112 } else { 48 };
        let mut best = f32::INFINITY;
        let mut site = None;
        for attempt in 0..512u32 {
            if attempt >= 48 && site.is_some() && (attempt >= search || best < 7.) {
                break;
            }
            let (dx, dy) = sin_cos(angle);
            angle += 2.4;
            let bearing = Vec2::new(dx, dy);
            let extra = draw(roll.wrapping_add(attempt));
            let r = if attempt < 48 {
                ring + (extra % 10) as f32
            } else {
                28. + (extra % 32) as f32
            };
            let at = origin + bearing * r;
            let (x, y) = (at.x, at.y);
            if x.abs() + radius > 500. || (y - 360.).abs() + radius > 500. {
                continue;
            }
            if bot.chamber {
                if x.abs() + radius > 58. || (y - 752.).abs() + radius > 58. {
                    continue;
                }
            } else if in_keep(x, y, radius) {
                continue;
            }
            if players
                .iter()
                .any(|p| (at - Vec2::new(p[0], p[1])).length_squared() < 12. * 12.)
            {
                continue;
            }
            let mut crowd = 0f32;
            let blocked = self.bots.iter().enumerate().any(|(i, other)| {
                if i == slot || other.hp == 0 {
                    return false;
                }
                let d = (at - other.xy()).length();
                if d < radius + other.spawn_radius() + 0.7 {
                    return true;
                }
                let alignment = bearing.dot((other.xy() - origin).normalize_or_zero());
                crowd = crowd.max((alignment - 0.94) * 120.).max(7. - d);
                false
            });
            if blocked {
                continue;
            }
            let floor = world::floor(x, y);
            let mut score = crowd + attempt as f32 * 0.10 + (pz - floor).abs() * 0.6;
            if let Some(facing) = forward {
                score += (1. - facing.dot(bearing)) * 15.;
            }
            if score >= best {
                continue;
            }
            let z = if bot.flies() { floor + 2.35 } else { floor };
            // For an exceptionally tight basin rim, keep the full stance
            // and body clear even when the outstretched arms lack room.
            let clearance = if attempt < 256 {
                radius
            } else {
                bot.width() * 0.5
            };
            if !bot.fits(x, y, z, clearance)
                || matches!(arrival, Arrival::Conceal(views) if views.iter().flatten().any(|view| view.sees(&bot, x, y, z)))
            {
                continue;
            }
            if !world::clear([x, y, z + bot.height() * 0.5], [px, py, pz + 1.]) {
                score += if forward.is_some() { 35. } else { 6. };
            }
            if score < best {
                best = score;
                site = Some([x, y, z]);
                if best < 2. || attempt >= search {
                    break;
                }
            }
        }
        site
    }

    fn place(
        &mut self,
        slot: usize,
        player: [f32; 3],
        seed: u32,
        arrival: Arrival,
        players: &[[f32; 3]],
    ) -> bool {
        let n = slot as u32;
        let bot = self.bots[slot];
        let [px, py, _] = player;
        let Some([x, y, z]) = self.site(slot, player, seed, arrival, players) else {
            return false;
        };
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
            pressure: bot.pressure,
            chamber: bot.chamber,
            sequence: bot.sequence,
            cooldown: if bot.kind == 14 {
                80
            } else {
                48 + draw(seed.wrapping_add(n)) % 64
            },
            stride: n as f32 * 1.44 % std::f32::consts::TAU,
            ..Bot::default()
        };
        true
    }

    /// Standalone simulations use the default north-facing view.
    pub fn tick(&mut self, player: [f32; 3], time: u32) -> u32 {
        let [x, y, z] = player;
        self.tick_in_view(player, time, [x, y, z + 1.65], [0., 1., 0.], [0.; 2])
    }

    /// Advance the whole pack from the same snapshot for separation. Delayed
    /// kills reduce remaining() on the exact tick they happen.
    pub(crate) fn tick_in_view(
        &mut self,
        player: [f32; 3],
        time: u32,
        eye: [f32; 3],
        forward: [f32; 3],
        velocity: [f32; 2],
    ) -> u32 {
        self.tick_targets(
            [
                Some(Target {
                    feet: player,
                    eye,
                    forward,
                    velocity,
                }),
                None,
                None,
                None,
            ],
            time,
        )[0]
    }

    pub(crate) fn tick_targets(
        &mut self,
        targets: [Option<Target>; MAX_PLAYERS],
        time: u32,
    ) -> [u32; MAX_PLAYERS] {
        let sights = targets.map(|t| {
            t.map(|t| Sight {
                eye: t.eye,
                forward: xyz(t.forward),
            })
        });
        let pack = self.bots;
        let mut damage = [0; MAX_PLAYERS];
        // Round-robin admission keeps fast attackers from reserving all
        // subsequent openings. Waiting units still move, flank and separate.
        let reserved = pack
            .iter()
            .filter(|b| b.hp > 0 && (b.kind >= 12 || b.charge > 1))
            .count();
        let first = usize::from(self.next) % CAPACITY;
        let pressure = pack.iter().find(|b| b.hp > 0).map_or(0, |b| b.pressure);
        let mut turn = reserved < 3 + (pressure / 10).min(3) as usize;
        let mut admissions = targets.map(|t| {
            t.map(|t| {
                let player = t.feet;
                let rim = world::fixtures::perch(player).filter(|s| s.narrow());
                let tower = rim.is_some_and(|s| s.drum());
                Admission {
                    turn,
                    climber: rim.and_then(|_| next_climber(&pack, player, tower, true)),
                    ranged: if tower {
                        next_climber(&pack, player, true, false)
                    } else {
                        None
                    },
                    tower,
                }
            })
        });
        // A slow climber gets priority over a skirmisher already on its
        // third pass. Break ties in the saved round-robin order.
        for &i in attack_order(&pack, first, turn, &mut [0; CAPACITY]) {
            let b = &mut self.bots[i];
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
            let slot = nearest(b, &targets);
            let Some(target) = targets[slot] else {
                continue;
            };
            let admission = admissions[slot].as_mut().unwrap();
            admission.turn = turn;
            if b.charge == 0 {
                b.tracking = slot as u8;
            }
            damage[slot] += b.pursue(target.feet, time, i, &pack, target.velocity, admission);
            turn = admission.turn;
            // The committed footprint is physical. A friend crossing it can
            // be caught, including when the original target dodges away.
            if b.kind < 12 && b.strike == 9 {
                for (j, other) in targets.iter().enumerate() {
                    if j == slot {
                        continue;
                    }
                    let Some(other) = other else { continue };
                    let [x, y, z] = other.feet;
                    let chest = [x, y, z + 1.];
                    let attack = b.attack();
                    if (xyz(chest) - xyz(b.aim)).length() <= attack.radius
                        && world::clear(b.center(), chest)
                    {
                        damage[j] += attack.damage;
                    }
                }
            }
            if b.kind < 12 && b.charge != 0 && pack[i].charge == 0 {
                self.next = ((i + 1) % CAPACITY) as u8;
            }
            b.advance_gait(&pack[i]);
        }
        let hazard = self.advance_hazard(pack[0].sequence, targets.map(|t| t.map(|t| t.feet)));
        for (hit, amount) in damage.iter_mut().zip(hazard) {
            *hit += amount;
        }
        self.regroup = self.regroup.saturating_sub(1);
        if self.regroup == 0 {
            // Bound even unsuccessful searches at a corner. Rotate the
            // first slot so a large body cannot hold up the whole pack.
            const INTERVAL: u8 = 8;
            let first = (time / u32::from(INTERVAL)) as usize;
            for offset in 0..self.bots.len() {
                let i = (first + offset) % self.bots.len();
                let b = self.bots[i];
                if b.hp == 0 || b.charge != 0 || b.strike != 0 {
                    continue;
                }
                let far = !b.chamber
                    && targets.iter().flatten().all(|p| {
                        (b.xy() - Vec2::new(p.feet[0], p.feet[1])).length_squared() > 83. * 83.
                    });
                if !far && b.stalled <= 480 {
                    continue;
                }
                // Distance alone never removes a watched enemy. A genuinely
                // trapped one gets four more seconds before a forced rescue.
                if b.stalled <= 720
                    && sights
                        .iter()
                        .flatten()
                        .any(|sight| sight.sees(&b, b.x, b.y, b.z))
                {
                    continue;
                }
                let arrival = if b.stalled <= 900 {
                    Arrival::Conceal(sights)
                } else {
                    Arrival::Encircle
                };
                let slot = nearest(&b, &targets);
                if let Some(p) = targets[slot] {
                    let mut positions = [[0.; 3]; MAX_PLAYERS];
                    let mut n = 0;
                    for target in targets.iter().flatten() {
                        positions[n] = target.feet;
                        n += 1;
                    }
                    self.place(i, p.feet, time, arrival, &positions[..n]);
                }
                self.regroup = INTERVAL;
                break;
            }
        }
        damage
    }
    /// Ray vs scaled body ellipsoids. Sort by surface depth, so the near
    /// side of a large boss can occlude a drone even if its centre is farther.
    pub fn shoot(&mut self, eye: [f32; 3], dir: [f32; 3], damage: u32, element: u8) -> Option<Hit> {
        self.trace(eye, dir, damage, element, 0, 10.)
    }
    pub(crate) fn trace(
        &mut self,
        eye: [f32; 3],
        dir: [f32; 3],
        damage: u32,
        element: u8,
        skip: u32,
        chain_reach: f32,
    ) -> Option<Hit> {
        let dir = xyz(dir).normalize_or_zero();
        if dir == Vec3::ZERO || damage == 0 {
            return None;
        }
        let mut depth = 180.;
        let mut slot = None;
        for (i, b) in self.bots.iter().enumerate() {
            if b.hp == 0 || skip & (1 << i) != 0 {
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
            slot: i,
            arc: [None; 3],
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
                hit.arc[0] = Some(origin);
                let mut visited = 1u32 << i;
                for energy in [damage / 2, damage / 4] {
                    if energy == 0 {
                        break;
                    }
                    let mut nearest = chain_reach * chain_reach;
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
                    hit.arc[visited.count_ones() as usize] = Some(origin);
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
// blast radius and damage. Trade part of the old recovery for visible
// anticipation, so the pack keeps pressing even at maximum difficulty.
const SUPPORT_LOCK: u32 = 36;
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
    // Regular attacks reach the locked mark at the end of the windup.
    // Animate the swing into the launch first, then the flight and recoil.
    pub(crate) fn flight_ticks(&self) -> u32 {
        [10, 13, 11, 16, 9, 10, 8, 16, 10, 22, 18, 7, 0, 0, 0][self.kind as usize]
    }

    pub(crate) fn windup_ticks(&self) -> u32 {
        if self.windup == 0 {
            self.attack().windup
        } else {
            self.windup
        }
    }

    pub(crate) fn blast_radius(&self) -> f32 {
        self.attack().radius
    }
    fn attack(&self) -> Attack {
        let (speed, reach, windup, recovery, radius, damage) = match self.kind {
            0 => (6.6, 15., 40, 116, 1.3, 3),   // Scout
            1 => (8.3, 5., 37, 82, 2.0, 5),     // Seeker
            2 => (4.7, 18., 42, 125, 1.4, 4),   // Trooper
            3 => (4.3, 12., 51, 148, 2.0, 7),   // Enforcer
            4 => (8.5, 2.4, 34, 69, 1.5, 5),    // Roller
            5 => (6.4, 2.7, 36, 75, 1.7, 5),    // Crawler
            6 => (9., 3.0, 34, 89, 1.65, 6),    // Hunter-stalker
            7 => (4.1, 8., 47, 135, 2.0, 6),    // Guardian
            8 => (7.2, 3.5, 38, 81, 2.1, 7),    // Striker
            9 => (3.6, 21., 61, 147, 2.7, 10),  // Tank
            10 => (5.8, 17., 55, 130, 2.6, 5),  // Disruptor
            11 => (5.3, 23., 49, 108, 1.45, 7), // Sentinel
            12 if self.hp <= self.max_hp / 2 => (8., 20., 55, 49, 2.5, 20),
            12 => (6.6, 18., 68, 57, 3.0, 18), // Goliath
            14 if self.hp <= self.max_hp / 2 => (10.1, 63., 59, 47, 3.35, 23),
            14 => (8.1, 60., 73, 62, 3.6, 21),
            _ if self.hp <= self.max_hp / 2 => (9., 38., 63, 46, 3.25, 22),
            _ => (6.3, 34., 78, 62, 4.5, 20), // World-Breaker
        };
        // Faster pursuit and shorter rests create pressure without reducing
        // the telegraphed dodge window to an unreadable flash.
        let level = self.pressure.min(50);
        let regular = self.kind < 12;
        Attack {
            speed: speed * (if regular { 1.08 } else { 1. } + level as f32 * 0.006),
            reach,
            windup: if regular { windup.max(40) } else { windup },
            recovery: recovery * (if regular { 90 } else { 100 } - level) / 100,
            radius,
            damage: if regular {
                (damage * (80 + level) + 50) / 100
            } else {
                damage + (damage * level) / 110
            },
        }
    }

    // Support attacks display a moving lead marker, then fix it in place
    // for the last 36 ticks. A change of direction after lock beats the shot.
    fn lead(&mut self, chest: [f32; 3], [vx, vy]: [f32; 2]) {
        if !(9..=11).contains(&self.kind) || self.charge < SUPPORT_LOCK {
            return;
        }
        let velocity = Vec2::new(vx, vy);
        let dt = self.charge as f32 / 60.;
        let lead = velocity * (dt * 15. / velocity.length().max(15.));
        let x = chest[0] + lead.x;
        let y = chest[1] + lead.y;
        let z = world::span_support(x, y, chest[2]).unwrap_or_else(|| world::floor(x, y));
        let mark = [x, y, (z + 1.).max(chest[2] - 2.)];
        self.aim = if mark[2] <= chest[2] + 2.
            && world::clear(chest, mark)
            && world::clear(self.center(), mark)
        {
            mark
        } else {
            chest
        };
        self.yaw = atan2(self.aim[0] - self.x, self.aim[1] - self.y);
    }

    fn pursue(
        &mut self,
        player: [f32; 3],
        time: u32,
        i: usize,
        pack: &[Bot],
        velocity: [f32; 2],
        admission: &mut Admission,
    ) -> u32 {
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
            self.lead(chest, velocity);
            if self.charge == 0 {
                self.strike = 9;
                self.cooldown = attack.recovery;
                if self.kind >= 12 {
                    // The arena hazard resolves separately and must finish
                    // before another tell can replace it.
                    self.cooldown = self.cooldown.max(48);
                } else if (xyz(chest) - xyz(self.aim)).length() <= attack.radius
                    && world::clear(self.center(), chest)
                {
                    return attack.damage;
                }
            }
            return 0;
        }
        self.yaw = atan2(delta.x, delta.y);
        let first = if self.close_quarters() {
            admission.climber
        } else if !self.flies() && self.kind < 12 {
            admission.ranged
        } else {
            None
        };
        let mut waiting = dist < 5.5 && first.is_some_and(|j| i != j);
        // A tall flue can take two seconds to ascend. Queue on the
        // winches at staggered heights and reserve just the last step.
        if waiting && self.vz >= 0. && self.z < pz - 1.5 && admission.tower {
            if self.climbing()
                && self.z >= pz - 2.28 - 1.71 * (i % 4) as f32
                && world::fixtures::near(self.x, self.y, 0.24).any(|q| q.top == pz)
            {
                self.stalled = 0;
                return 0;
            }
            waiting = false;
        }
        // Stop on the preceding tread, or hold at the end of a visible
        // winch under the rim. Never arrest a fall to wait for traffic.
        if Some(i) == first
            && dist < 1.3
            && self.vz >= 0.
            && self.z > pz - 1.54
            // Climbers reaching shoulder height must finish the step.
            // Their cable has reeled all the way into its socket.
            && (!self.climbing() || self.z + self.height() * 0.62 < pz)
            && pack.iter().enumerate().any(|(j, o)| {
                i != j
                    && o.hp > 0
                    && !o.flies()
                    && o.close_quarters() == self.close_quarters()
                    && (!admission.tower || o.charge > 14)
                    && (o.z - pz).abs() < 0.04
                    && (o.xy() - target).length_squared() < 0.84
            })
        {
            self.stalled = 0;
            return 0;
        }
        let visible = !waiting
            && range <= attack.reach
            && (self.flies()
                || (self.vz == 0.
                    && ((self.z - self.terrain(self.x, self.y)).abs() < 0.04
                        || world::span_support(self.x, self.y, self.z + 0.04)
                            .is_some_and(|z| self.z <= z + 0.04))))
            && world::clear(self.center(), chest);
        // Reserve impact times, since different attack lengths can otherwise
        // make staggered windups hit the same frame. Give a titan's release
        // extra clearance. The titan always owns its hazard clock.
        let mut can_commit = || {
            if self.kind >= 12 {
                return true;
            }
            if !admission.turn || self.freeze > 20 {
                return false;
            }
            // Keep this opening for the first eligible pursuer until its
            // impact fits. A quicker arm behind it must not cut the line.
            admission.turn = false;
            pack.iter().all(|o| {
                o.hp == 0
                    || o.charge == 0
                    || (o.charge - 1).abs_diff(attack.windup) >= if o.kind >= 12 { 17 } else { 6 }
            })
        };
        if visible && self.cooldown == 0 && can_commit() {
            self.sequence = self.sequence.wrapping_add(1);
            self.windup = attack.windup;
            self.charge = self.windup;
            self.aim = chest;
            self.lead(chest, velocity);
            self.stalled = 0;
            self.seeking = 0;
            return 0;
        }
        self.seeking = if visible || waiting {
            0
        } else {
            self.seeking.saturating_add(1)
        };
        // Compare both ends of the bot's path to the *current* target. A
        // retreating player can widen the gap even during a clean pursuit.
        if waiting {
            self.stalled = 0;
        } else if visible
            || self.stalled == 0
            || range + 0.5 < (self.progress_from - xyz(chest)).length()
            || (self.xy() - Vec2::new(self.progress_from.x, self.progress_from.y)).length_squared()
                > 8. * 8.
        {
            self.progress_from = xyz(self.center());
            self.stalled = u32::from(!visible);
        } else {
            self.stalled = self.stalled.saturating_add(1);
        }
        // Replan periodically, when reaching a corner or after a route
        // stops making progress. After a prolonged blockage jump over it.
        if visible || waiting {
            self.waypoint = None;
            self.reroute = 0;
        } else if self.reroute == 0
            || self
                .waypoint
                .is_some_and(|p| (p - self.xy()).length() < 0.28)
        {
            self.reroute = 20 + (i as u32 % 9);
            let approach = self.approach(player);
            // Changing waypoints can look like progress when a packed
            // corner repeatedly sends the same walker round a wall.
            self.waypoint = if self.stalled < 210 && self.seeking < 300 {
                let step = if self.flies() {
                    8.
                } else {
                    (self.height() * 0.65).max(2.3)
                };
                detour(
                    self.xy(),
                    approach,
                    self.z.max(pz) + step,
                    self.width() * 0.32,
                )
            } else {
                None
            }
            .or((approach != target).then_some(approach));
        } else {
            self.reroute -= 1;
        }

        let phase = (time % 3600) as f32 * 0.044 + i as f32 * 1.78;
        let mut steering = (self.waypoint.unwrap_or(target) - self.xy()).normalize_or_zero();
        if waiting {
            // Back off the lip, then circle the player on the lower level.
            // For coincident centres assign each machine a distinct exit.
            if dist < 0.01 {
                let (s, c) = sin_cos(i as f32 * 2.4);
                steering = Vec2::new(s, c);
            }
            steering =
                steering * (dist - 3.1).clamp(-1., 1.) + Vec2::new(-steering.y, steering.x) * 0.24;
        } else if visible {
            // Ranged units spread laterally. Melee enemies stay close without
            // running through the player and losing their facing.
            let rise = self.center()[2] - chest[2];
            let radius = sqrt((attack.reach * attack.reach - rise * rise).max(0.))
                * if self.kind == 14 { 0.48 } else { 0.62 };
            let lateral = if attack.reach > 4. {
                0.56 * sin(phase)
            } else {
                0.
            };
            steering = steering * ((dist - radius) * 0.55).clamp(-0.45, 1.)
                + Vec2::new(-steering.y, steering.x) * lateral;
        }
        // On a narrow perch, sideways separation can keep pushing a
        // climber off the same lip. Commit to the ascent, then spread out
        // again when the feet reach the player's level.
        let climbing_lip = !waiting
            && !visible
            && !self.flies()
            && (self.vz != 0. || pz > self.z + 0.23)
            && dist < 2.5
            && world::fixtures::perch(player).is_some();
        let separation = if Some(i) == first && !visible {
            0.09
        } else if climbing_lip {
            1.5 - 1.47 * (self.seeking as f32 / 120.).min(1.)
        } else {
            1.5
        };
        let course = steering;
        for (j, o) in pack.iter().enumerate() {
            if i == j || o.hp == 0 || (self.z - o.z).abs() > 2. {
                continue;
            }
            let offset = self.xy() - o.xy();
            let gap = (self.width() + o.width()) * 0.48;
            let d = offset.length();
            if d < gap {
                steering += offset.normalize_or_zero() * ((gap - d) / gap * separation);
            }
        }
        // On a crowded roof neighbours can press a chassis back from
        // the only edge that overlooks the player. Keep lateral spacing
        // but ease back into the approach after two seconds at a standstill.
        if self.stalled > 120 && dist < 5. && !self.flies() && self.vz <= 0. {
            let advance = ((self.stalled - 120) as f32 / 90.).min(0.7);
            steering += course * (advance - steering.dot(course)).max(0.);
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
        let mut next = self.xy() + movement;
        // A flight lane between two roofs can be narrower than a tick.
        // Stop on the approach point so the drone can actually descend
        // instead of overshooting into the opposite wall on every step.
        if self.flies() {
            if let Some(goal) = self.waypoint {
                let offset = goal - self.xy();
                if offset.dot(movement) >= offset.length_squared() {
                    next = goal;
                }
            }
        }
        if visible
            && !self.flies()
            && self.vz == 0.
            && self.terrain(self.x, self.y) >= self.z - 0.04
        {
            // Do not let a lateral dodge push a waiting unit off the roof.
            // It may still travel along the edge, or drop to pursue a target
            // when the player leaves its sight.
            let level = |x, y| (self.terrain(x, y) - self.z).abs() <= 0.23;
            if !level(next.x, next.y) {
                if level(next.x, self.y) {
                    next.y = self.y;
                } else if level(self.x, next.y) {
                    next.x = self.x;
                } else {
                    next = self.xy();
                }
            }
            // A ranged walker can glimpse the player over a sill before
            // it has a turn to wind up. Don't let its preferred distance
            // take it behind the same sill a tick later.
            let step = Vec3::new(next.x, next.y, self.center()[2]);
            let pushed_out = self.cooldown == 0
                && self.close_quarters()
                && (step - xyz(chest)).length_squared() > attack.reach * attack.reach;
            if pushed_out || (self.z > chest[2] && !world::clear(point(step), chest)) {
                next = self.xy();
            }
        }
        self.travel(next, player, phase);
        0
    }

    // The player can hug cover more tightly than a pursuing bot. Route
    // to a point just clear of the lip so the bot can actually drop down.
    fn approach(&self, [x, y, z]: [f32; 3]) -> Vec2 {
        if !self.flies() {
            if let Some(ledge) = world::fixtures::perch([x, y, z]) {
                return ledge.landing(Vec2::new(x, y), self.width() * 0.22);
            }
        }
        let pad = self.width() * 0.32 + 0.25;
        let mut min = Vec2::new(x - pad, y - pad);
        let mut max = Vec2::new(x + pad, y + pad);
        for b in world::nearby(x, y, 2. * pad) {
            if b.top <= z + self.attack().reach * 0.5 {
                continue;
            }
            let (dx, dy) = (x - b.x, y - b.y);
            if dx.abs() - b.hx > dy.abs() - b.hy {
                if dx > 0. {
                    min.x = min.x.max(b.x + b.hx + pad);
                } else {
                    max.x = max.x.min(b.x - b.hx - pad);
                }
            } else if dy > 0. {
                min.y = min.y.max(b.y + b.hy + pad);
            } else {
                max.y = max.y.min(b.y - b.hy - pad);
            }
        }
        // In a tight passage, take its centreline.
        let fit = |p: f32, lo: f32, hi: f32| {
            if lo > hi {
                (lo + hi) * 0.5
            } else {
                p.max(lo).min(hi)
            }
        };
        let mut goal = Vec2::new(fit(x, min.x, max.x), fit(y, min.y, max.y));
        if !self.chamber && in_keep(goal.x, goal.y, self.width() * 0.5) {
            let edge = 67.2 + self.width() * 0.5;
            if x.abs() >= 67. {
                goal.x = x.signum() * edge;
            } else {
                goal.y = 752. + (y - 752.).signum() * edge;
            }
        }
        goal
    }

    // A wall brushing an arm is not a foothold. Only the continuous tracks
    // of a tank can still bear weight as its centre rolls past a lip.
    fn terrain(&self, x: f32, y: f32) -> f32 {
        if !self.flies() && self.kind != 9 {
            return world::floor(x, y);
        }
        world::nearby(x, y, self.width() * 0.3).fold(world::floor(x, y), |h, b| h.max(b.top))
    }

    pub(crate) fn target_span([x, y, z]: [f32; 3]) -> Option<&'static world::Span> {
        if z <= world::floor(x, y) {
            return None;
        }
        world::span_below(x, y, z + 0.05)
            .filter(|&(_, top)| z - top < 3.)
            .map(|(span, _)| span)
    }

    fn travel(&mut self, next: Vec2, [px, py, target_z]: [f32; 3], phase: f32) {
        let mut x = next.x.clamp(-499.9, 499.9);
        let mut y = next.y.clamp(-139.9, 859.9);
        let edge = self.width() * 0.5;
        if self.chamber {
            // Width is bounded by the roster. Variable f32::clamp bounds
            // otherwise pull the float panic formatter into WebAssembly.
            x = x.max(-58. + edge).min(58. - edge);
            y = y.max(694. + edge).min(810. - edge);
        } else if in_keep(x, y, edge) {
            if self.x.abs() > 67. + edge {
                x = self.x;
            }
            if (self.y - 752.).abs() > 67. + edge {
                y = self.y;
            }
        }
        // Climb the player's span at its edge, using the same jet speed as
        // a ledge. Someone travelling underneath must leave the lower route open.
        let mut deck = None;
        if !self.flies() {
            if let Some(span) = Self::target_span([px, py, target_z]) {
                // Keep the winch anchored at the first point of contact.
                // Lateral movement resumes only once the feet reach the deck.
                if self.climbing()
                    && span
                        .top_at(self.x, self.y)
                        .is_some_and(|top| top > self.z + 0.23)
                {
                    x = self.x;
                    y = self.y;
                }
                if let Some(top) = span.top_at(x, y) {
                    deck = Some(top);
                } else if let Some(top) = span.top_at(self.x, self.y) {
                    // Project sidesteps onto the deck instead of repeatedly
                    // walking off a narrow cable bridge between attacks.
                    let [u, v] = span.axis;
                    let along = (x - self.x) * u + (y - self.y) * v;
                    x = self.x + along * u;
                    y = self.y + along * v;
                    deck = span.top_at(x, y);
                    if deck.is_none() {
                        x = self.x;
                        y = self.y;
                        deck = Some(top);
                    }
                }
            }
        }
        // While closing the final few metres, slide along tall cover
        // instead of jetting back up it under pressure from another bot.
        if (self.x - px).abs() < 5. && (self.y - py).abs() < 5. {
            let pad = self.width() * 0.3;
            let mut next = Vec2::new(x, y);
            for s in world::fixtures::near(x, y, 0.04) {
                if s.top > target_z + 0.23 {
                    s.skirt(self.xy(), &mut next, Vec2::new(px, py));
                }
            }
            (x, y) = (next.x, next.y);
            for b in world::nearby(x, y, pad) {
                if b.top <= target_z + self.attack().reach * 0.5 {
                    continue;
                }
                if (self.x - b.x).abs() > b.hx + pad && (px - b.x) * (self.x - b.x).signum() > b.hx
                {
                    x = self.x;
                }
                if (self.y - b.y).abs() > b.hy + pad && (py - b.y) * (self.y - b.y).signum() > b.hy
                {
                    y = self.y;
                }
            }
        }
        let terrain = self.terrain(x, y);
        let support = deck.unwrap_or(terrain).max(terrain);
        if support - self.z > 0.23 {
            if terrain <= self.z + 0.23 {
                // Dropping off a high roof and climbing the next span can
                // exceed the timeout before closing the original range.
                self.stalled = 0;
                self.x = x;
                self.y = y;
            }
            // Jet-assisted climb. Finish clearing the leading edge before
            // crossing it, including when a player grapples up a tall cliff.
            self.vz = if self.flies() { 0.30 } else { 0.23 };
            self.z += self.vz;
            return;
        }
        self.x = x;
        self.y = y;
        if self.flies() {
            let cruise = (support + 2.2).max(target_z + 1.6) + sin(phase) * 0.35;
            self.z = (self.z + (cruise - self.z).clamp(-0.18, 0.18)).max(support);
        } else if self.vz >= 0. && self.z - support <= 0.23 {
            // Follow downhill grades as directly as uphill ones. Falling
            // under gravity on every downward step leaves feet in the air.
            self.z = support;
            self.vz = 0.;
        } else {
            self.vz = (self.vz.min(0.) - 22. / 3600.).max(-0.48);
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
    let keep = Rect {
        min: Vec2::new(-64. - padding, 688. - padding),
        max: Vec2::new(64. + padding, 816. + padding),
    };
    if keep.cuts(start, target) && !keep.cuts(target, target) && !keep.cuts(start, start) {
        walls[0] = keep;
        n += 1;
    }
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
    fn attack_order_matches_sequence_then_rotating_slot() {
        let mut pack = [Bot::default(); CAPACITY];
        for seed in 0..48u32 {
            for (i, b) in pack.iter_mut().enumerate() {
                let x = draw(seed * 31 + i as u32);
                b.hp = u32::from(seed > 0 && (seed <= 2 || !x.is_multiple_of(3)));
                b.sequence = match seed {
                    1 => u32::MAX,
                    2 => (CAPACITY - i) as u32,
                    _ => (x >> 8) % 5,
                };
            }
            for first in 0..CAPACITY {
                let mut expected: Vec<_> = (first..CAPACITY)
                    .chain(0..first)
                    .filter(|&i| pack[i].hp > 0)
                    .collect();
                for turn in [false, true] {
                    if turn {
                        expected.sort_by_key(|&i| pack[i].sequence);
                    }
                    assert_eq!(
                        attack_order(&pack, first, turn, &mut [0; CAPACITY]),
                        expected
                    );
                }
            }
        }
    }

    #[test]
    fn all_spider_rigs_spawn_and_strike_on_foot() {
        let mut pack = Horde::default();
        pack.spawn(21, [0.; 3], 0x504);
        for kind in [5, 6, 10, 11] {
            let spider = *pack.bots.iter().find(|b| b.kind == kind).unwrap();
            assert_eq!(spider.z, world::floor(spider.x, spider.y), "spawn {kind}");
            let mut lone = Horde::default();
            lone.bots[0] = unit(kind, 0., 10.);
            let mut attacked = false;
            for t in 0..200 {
                lone.tick([0.; 3], t);
                let b = lone.bots[0];
                assert_eq!(b.z, world::floor(b.x, b.y), "kind {kind}, tick {t}");
                attacked |= b.strike > 0;
            }
            assert!(attacked, "kind {kind}");
        }
    }

    #[test]
    fn a_gravity_field_moves_ground_units_but_respects_cliffs_and_boss_mass() {
        let mut walker = unit(2, 0., 12.);
        let mut boss = unit(12, 0., 12.);
        for _ in 0..40 {
            walker.pull_towards([6., 12., 7.], 0.22);
            boss.pull_towards([6., 12., 7.], 0.22);
            assert_eq!(walker.z, world::floor(walker.x, walker.y));
        }
        assert!(walker.x > 3.5 && walker.x < 4.5 && walker.z < 1.);
        assert_eq!(boss.x, 0.);
        let mut drone = unit(1, 0., 0.);
        drone.z = 3.;
        drone.pull_towards([1., 1., 0.], 0.2);
        assert!(drone.x > 0. && drone.y > 0. && drone.z < 3.);
    }

    #[test]
    fn larger_packs_are_lighter_and_stagger_their_commitments() {
        for (wave, count, max_hp, limit) in [(1, 9, 250, 3), (21, 24, 1180, 5), (61, 24, 1580, 6)] {
            for seed in [0, 1, 2, 42, 155, 0xe2f3_4aa1] {
                let mut h = Horde::default();
                h.spawn(wave, [0.; 3], seed);
                assert_eq!(h.remaining(), count, "wave {wave} seed {seed}");
                let hp = h.bots.iter().map(|b| b.hp).sum::<u32>();
                assert!(hp <= max_hp, "wave {wave}, seed {seed}: {hp} HP");
                let mut previous = None;
                let mut hit = 0u32;
                for t in 0..1200 {
                    h.tick([0.; 3], t);
                    assert!(
                        h.bots.iter().filter(|b| b.charge > 0).count() <= limit,
                        "pile-up at {wave}/{seed}/{t}"
                    );
                    for (i, b) in h.bots.iter().enumerate().filter(|(_, b)| b.strike == 9) {
                        assert!(
                            previous.is_none_or(|p| t - p >= 6),
                            "stacked impacts {wave}/{seed}/{t}"
                        );
                        assert!(b.attack().windup >= 40, "short tell on {}", b.kind);
                        previous = Some(t);
                        hit |= 1 << i;
                    }
                }
                assert_eq!(hit.count_ones(), count, "starved {wave}/{seed}: {hit:024b}");
            }
        }
    }

    #[test]
    fn a_stationary_target_gets_a_grace_period_then_comes_under_pressure() {
        let mut h = Horde::default();
        h.spawn(1, [0.; 3], 2);
        let mut harm = 0;
        for t in 0..360 {
            harm += h.tick([0.; 3], t);
            if t < 65 {
                assert_eq!(harm, 0);
            }
        }
        assert!((34..=74).contains(&harm), "{harm} damage in six seconds");
    }

    #[test]
    fn every_fifth_round_brings_a_boss_and_thirty_has_priority_over_twenty() {
        let mut types = 0u32;
        for wave in (1u32..=65).chain([999_999, u32::MAX]) {
            let expected = if wave.is_multiple_of(30) {
                Some(14)
            } else if wave.is_multiple_of(20) {
                Some(13)
            } else if wave.is_multiple_of(5) {
                Some(12)
            } else {
                None
            };
            for [x, y] in [[0., 0.], [-499., -139.], [499., 859.], [1., 674.]] {
                let chamber = expected == Some(14);
                let player = if chamber {
                    [0., 699., 18.]
                } else {
                    [x, y, world::floor(x, y)]
                };
                let mut h = Horde::default();
                h.spawn(wave, player, u32::MAX);
                let mut repeat = Horde::default();
                repeat.spawn(wave, player, u32::MAX);
                assert_eq!(repeat, h);
                assert!((9..=24).contains(&h.remaining()), "wave {wave}");
                let mut boss = None;
                for b in h.bots.iter().filter(|b| b.hp > 0) {
                    types |= 1 << b.kind;
                    assert!((-500.0..=500.0).contains(&b.x) && (-140.0..=860.0).contains(&b.y));
                    assert!(b.z >= world::floor(b.x, b.y));
                    assert_eq!(b.x.abs() <= 64. && (688. ..=816.).contains(&b.y), chamber);
                    let d = (b.x - player[0]) * (b.x - player[0])
                        + (b.y - player[1]) * (b.y - player[1]);
                    assert!((100.0..=3600.0).contains(&d), "{wave} {b:?} {d}");
                    if b.kind >= 12 {
                        assert_eq!(boss.replace(b.kind), None);
                    }
                }
                assert_eq!(boss, expected);
            }
        }
        assert_eq!(types, 0x7fff);
    }

    #[test]
    fn first_packs_spread_out_instead_of_sharing_the_same_approach() {
        for [x, y] in world::STARTS {
            for seed in 0..32 {
                let mut h = Horde::default();
                h.spawn(1, [x, y, world::floor(x, y)], seed);
                for (i, b) in h.bots[..9].iter().enumerate() {
                    let approach = |o: &Bot| (o.xy() - Vec2::new(x, y)).normalize_or_zero();
                    for other in &h.bots[..i] {
                        assert!(
                            approach(b).dot(approach(other)) < 0.999,
                            "stacked approach at {x},{y} seed {seed} slot {i}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn an_open_boss_entrance_uses_the_players_heading_without_turning_them() {
        use crate::State;
        for wave in [5, 20] {
            for seed in 0..16 {
                let mut s = State::run(seed, 0);
                s.wave = wave - 1;
                s.wait = 1;
                // The open southern slope has room for both titans.
                let yaw = std::f32::consts::PI - 0.36;
                s.yaw = yaw;
                s.step(&exact_game_core::Input::default());
                let b = s.horde.bots[0];
                let (sn, cs) = sin_cos(yaw);
                let towards = (b.xy() - Vec2::new(s.body.x, s.body.y)).normalize_or_zero();
                assert!(
                    towards.dot(Vec2::new(sn, cs)) > 0.75 && world::clear(s.eye(), b.center()),
                    "wave {wave}, seed {seed}, bot {b:?}"
                );
                assert_eq!(s.yaw, yaw);
                assert_eq!(s.round_age, 0);
                assert_eq!(s.gate, 0);
            }
        }
    }

    #[test]
    fn spawn_sites_fit_on_dry_ground_or_supported_roofs_even_at_the_rim() {
        for &[x, y] in world::STARTS
            .iter()
            .chain(&world::OUTPOSTS)
            .chain(&world::FALLS)
            .chain(&[
                [-499., -139.],
                [499., 859.],
                [-499., 859.],
                [499., -139.],
                [67.4, 814.],
            ])
        {
            for wave in [1, 20, 21] {
                for seed in 0..12 {
                    let mut h = Horde::default();
                    let p = [x, y, world::floor(x, y)];
                    h.spawn(wave, p, seed);
                    assert_eq!(
                        h.remaining(),
                        match wave {
                            1 => 9,
                            20 => 21,
                            _ => 24,
                        }
                    );
                    for (i, b) in h.bots.iter().enumerate().filter(|(_, b)| b.hp > 0) {
                        let r = b.width() * 0.5;
                        assert!(b.x.abs() + r <= 500. && (b.y - 360.).abs() + r <= 500.);
                        let range = (b.xy() - Vec2::new(x, y)).length();
                        assert!(
                            (15.9..=60.).contains(&range),
                            "{p:?} wave {wave} seed {seed}: {b:?}"
                        );
                        assert!(world::nearby(b.x, b.y, r).all(|s| s.top <= b.z + 0.25));
                        assert!(!world::overlaps_stall(b.x, b.y, r));
                        assert!(h.bots[..i].iter().all(|o| {
                            (o.xy() - b.xy()).length() >= b.spawn_radius() + o.spawn_radius()
                        }));
                        if !b.flies() {
                            assert!(
                                world::water(b.x, b.y).is_none(),
                                "wet spawn at {p:?} wave {wave} seed {seed}: {b:?}"
                            );
                            for (dx, dy) in [(r, 0.), (-r, 0.), (0., r), (0., -r)] {
                                let support = world::floor(b.x + dx, b.y + dy);
                                assert!(
                                    (support - b.z).abs() <= b.height() * 0.45,
                                    "bad footing at {p:?} wave {wave} seed {seed}: {b:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn different_seeds_change_the_roster_and_later_cycles_scale_beyond_the_slot_limit() {
        let spawn = |wave, seed| {
            let mut h = Horde::default();
            h.spawn(wave, [0.; 3], seed);
            h
        };
        assert_eq!(spawn(0, 1).remaining(), 0);
        assert_ne!(
            spawn(7, 1).bots.map(|b| b.kind),
            spawn(7, 2).bots.map(|b| b.kind)
        );
        let early = spawn(5, 1);
        let late = spawn(75, 1);
        assert!(late.remaining() > early.remaining());
        assert!(late.bots[0].max_hp > early.bots[0].max_hp);
        assert!(late.bots[0].attack().speed > early.bots[0].attack().speed);
        assert!(late.bots[0].attack().recovery < early.bots[0].attack().recovery);
    }

    #[test]
    fn the_hollow_king_stays_within_the_room_and_changes_pattern_after_damage() {
        let mut h = Horde::default();
        h.spawn(30, [0., 699., 18.], 42);
        let awake = h.bots[0].attack();
        h.bots[0].hp = h.bots[0].max_hp / 4;
        let enraged = h.bots[0].attack();
        assert!(awake.recovery > enraged.recovery && awake.windup > enraged.windup);
        let mut strikes = 0;
        for t in 0..1200 {
            h.tick([57., 809., 18.], t);
            for bot in h.bots.iter().filter(|b| b.hp > 0) {
                assert!(
                    bot.x.abs() < 62. && (690. ..814.).contains(&bot.y),
                    "{bot:?}"
                );
            }
            strikes += u32::from(h.bots[0].strike == 9);
        }
        assert!(strikes >= 5, "{strikes}");
    }

    #[test]
    fn tyres_and_tread_pads_roll_the_distance_travelled() {
        use std::f32::consts::TAU;
        for (kind, radius) in [(4, 0.398), (9, 0.34)] {
            let mut b = unit(kind, 0., -5.);
            let r = radius * b.height();
            // Traverse several full rotations in each direction and repeat
            // in reverse. A pause must leave the wheel exactly in place.
            for direction in [1., 0., -1.] {
                for _ in 0..120 {
                    let old = b;
                    b.y += 0.075 * direction;
                    b.z += 0.012 * direction;
                    b.advance_gait(&old);
                    let path = sqrt((b.xy() - old.xy()).length_squared() + (b.z - old.z).powi(2));
                    let rotation = (b.stride - old.stride + TAU * 1.5) % TAU - TAU * 0.5;
                    assert!(
                        (rotation * r - direction * path).abs() < 0.00001,
                        "kind {kind}, wheel {} m across {path} m",
                        rotation * r
                    );
                    if direction == 0. {
                        assert_eq!(old.stride, b.stride);
                    }
                }
            }
        }
    }

    #[test]
    fn rolling_chassis_steers_into_crossing_and_turns_to_telegraph() {
        for kind in [4, 9] {
            let mut b = unit(kind, 0., 0.);
            for tick in 0..40 {
                let old = b;
                b.yaw = 0.;
                if tick < 20 {
                    b.x += 0.092;
                } else {
                    b.charge = 42;
                    b.aim = [b.x, 12., 1.];
                }
                b.advance_gait(&old);
                assert!((old.yaw - b.yaw).abs() < 0.21, "abrupt turn");
                if tick == 19 {
                    assert!(b.yaw.abs() > 1.53, "sideways skid {kind}");
                }
            }
            assert!(b.yaw.abs() < 0.001, "missed the tell");
        }
    }

    #[test]
    fn joint_motion_tracks_travel_and_attack_progress() {
        let mut h = Horde::default();
        h.bots[0] = unit(2, 0., 8.);
        let before = h.bots[0].animation();
        h.tick([0.; 3], 0);
        let start = h.bots[0].animation();
        assert_eq!(before[0], start[0], "no stride on a planted attack");
        assert!(
            (0. ..0.1).contains(&start[1]),
            "the first windup frame must blend into rest"
        );
        for t in 1..h.bots[0].charge {
            h.tick([0.; 3], t);
        }
        assert!(h.bots[0].animation()[1] > 0.96);
        h.tick([0.; 3], 61);
        let strike = h.bots[0].animation();
        assert_eq!(strike[1], 0.);
        assert_eq!((strike[0] as u32 >> 4) & 15, 9);
        for t in 62..75 {
            h.tick([0.; 3], t);
        }
        let walk = h.bots[0].animation()[0] as u32;
        assert_ne!((walk >> 8) & 255, 0);
        assert_ne!((walk >> 16) & 31, 0);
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
        assert_eq!(jump.arc[2], Some(exposed.bots[2].center()));
        let hit = h.shoot([0., 0., 1.], [0., 1., 0.], 20, 3).unwrap();
        assert_eq!((hit.kills, hit.damage, h.remaining()), (2, 10, 1));
        assert!(hit.arc[0].is_some() && hit.arc[1].is_some() && hit.arc[2].is_none());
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
    fn alert_tracks_the_earliest_real_threat_and_drops_when_the_player_breaks_away() {
        let mut h = Horde::default();
        let mut p = crate::motion::Motion::default();
        for (slot, kind, charge) in [(0, 9, 37), (1, 4, 30), (2, 6, 18), (3, 12, 2)] {
            let mut b = unit(kind, 0., 2.);
            b.aim = [0., 0., 1.];
            b.charge = charge;
            h.bots[slot] = b;
        }
        assert_eq!(h.incoming(&p).unwrap().kind, 6);
        h.bots[2].hp = 0;
        assert_eq!(h.incoming(&p).unwrap().kind, 4);
        h.bots[1].charge = 0;
        assert!(h.incoming(&p).is_none());
        p.x = -6.;
        p.vx = 10.;
        h.bots[0].charge = 36;
        assert_eq!(h.incoming(&p).unwrap().kind, 9);
        p.vx = -10.;
        assert!(h.incoming(&p).is_none());
    }

    #[test]
    fn a_late_reaction_can_still_escape_every_locked_attack() {
        use crate::motion::{Control, Motion};
        for kind in 0..12 {
            for pressure in [0, 50] {
                let mut h = Horde::default();
                h.bots[0] = unit(
                    kind,
                    0.,
                    if matches!(kind, 4 | 5 | 6 | 8) {
                        1.65
                    } else if kind == 1 {
                        3.
                    } else {
                        6.
                    },
                );
                h.bots[0].pressure = pressure;
                let mut runner = Motion::default();
                let start = [runner.x, runner.y, runner.z];
                let mut t = 0;
                while h.bots[0].charge == 0 || (kind >= 9 && h.bots[0].charge > 36) {
                    assert_eq!(h.tick(start, t), 0);
                    t += 1;
                    assert!(t < 100, "kind {kind} never armed");
                }
                let commit = h.bots[0].charge;
                let aim = h.bots[0].aim;
                assert!(commit >= 34, "only {commit} ticks to escape kind {kind}");
                let mut standing = h;
                for dt in 1..=commit {
                    assert_eq!(
                        standing.tick(start, t + dt) > 0,
                        dt == commit,
                        "wrong impact tick on {kind}"
                    );
                    // 300 ms of reaction time before moving a single pixel.
                    runner.step(Control {
                        side: if dt > 18 { 1. } else { 0. },
                        dodge: dt == 19,
                        ..Control::default()
                    });
                    let player = [runner.x, runner.y, runner.z];
                    assert_eq!(
                        h.tick_in_view(
                            player,
                            t + dt,
                            [runner.x, runner.y, runner.eye()],
                            [0., 1., 0.],
                            [runner.vx, runner.vy]
                        ),
                        0,
                        "could not evade {kind} at {pressure}"
                    );
                    assert_eq!(h.bots[0].aim, aim, "kind {kind} steered after committing");
                }
                assert_eq!(h.bots[0].strike, 9);
            }
        }
    }

    #[test]
    fn specialists_catch_a_predictable_sprint_but_commit_before_impact() {
        use crate::motion::{Control, Motion};
        for kind in 9..=11 {
            for reverse in [false, true] {
                let mut runner = Motion::default();
                runner.x = -5.;
                runner.y = -8.;
                runner.vx = 9.6;
                let mut h = Horde::default();
                h.bots[0] = unit(kind, 0., 0.);
                let mut locked = None;
                let windup = h.bots[0].attack().windup;
                for tick in 0..=windup {
                    let harm = h.tick_in_view(
                        [runner.x, runner.y, runner.z],
                        tick,
                        [runner.x, runner.y, runner.eye()],
                        [0., 1., 0.],
                        [runner.vx, runner.vy],
                    );
                    let b = h.bots[0];
                    if let Some(mark) = locked {
                        assert_eq!(b.aim, mark, "retargeted during the final 36 ticks");
                    }
                    if b.charge == 36 {
                        locked = Some(b.aim);
                    }
                    assert_eq!(
                        harm > 0,
                        !reverse && tick == windup,
                        "kind {kind} reverse {reverse} tick {tick}"
                    );
                    runner.step(Control {
                        side: if reverse && locked.is_some() { -1. } else { 1. },
                        sprint: true,
                        ..Control::default()
                    });
                }
                assert!(locked.is_some());
            }
        }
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
            for [x, y] in [
                [36., 72.],
                world::OUTPOSTS[wave as usize * 2],
                [0., 0.],
                [0., 17.],
                [6., 12.],
                [-123., 212.],
                [17., -2.],
                [-8., 650.],
                [496., -139.],
                [-100., 300.],
            ] {
                let player = [x, y, world::floor(x, y)];
                let mut h = Horde::default();
                h.spawn(wave, player, 0xdee_dee);
                let mut attacked = [false; CAPACITY];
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
    fn climbing_onto_a_suspended_span_uses_one_fixed_attachment() {
        let span = world::spans().iter().find(|s| !s.arch()).unwrap();
        let [x, y, _] = span.center;
        let [u, v] = span.axis;
        let target = [x, y, span.top_at(x, y).unwrap()];
        let mut h = Horde::default();
        h.bots[0] = unit(4, x + 5. * u, y + 5. * v);
        h.tick(target, 0);
        let hook = h.bots[0].xy();
        let mut ticks = 0;
        for t in 1..600 {
            h.tick(target, t);
            let b = h.bots[0];
            if !b.climbing() {
                break;
            }
            ticks += 1;
            assert!(
                (b.xy() - hook).length() < 0.001,
                "drifted off the cable at {t}"
            );
        }
        assert!(ticks > 12);
        assert!((h.bots[0].z - target[2]).abs() < 1.);
    }

    #[test]
    fn planted_bots_follow_the_ground_both_uphill_and_downhill() {
        let mut grades = [false; 2];
        for [x, y] in world::STARTS {
            for kind in [2, 3, 4, 5, 6, 8, 9, 10, 11, 12, 13] {
                let mut b = unit(kind, x, y);
                for step in 1..=90 {
                    let u = x + step as f32 * 0.105;
                    let z = world::ground(u, y);
                    if world::nearby(u, y, b.width() * 0.3).next().is_some() {
                        break;
                    }
                    let change = z - b.z;
                    if change.abs() > 0.15 {
                        break;
                    }
                    if change.abs() > 0.01 {
                        grades[usize::from(change > 0.)] = true;
                    }
                    b.travel(Vec2::new(u, y), [x, y, z], 0.);
                    assert!(
                        (b.z - z).abs() < 0.0001,
                        "kind {kind} lost contact at {u},{y} by {} m",
                        b.z - z
                    );
                }
            }
        }
        assert_eq!(grades, [true, true]);
    }

    #[test]
    fn a_wall_ascent_cycles_the_legs_and_a_real_drop_still_takes_time() {
        let mut h = Horde::default();
        h.bots[0] = unit(2, 4.13, 14.);
        let top = world::floor(6., 14.);
        let mut lifts = 0;
        for t in 0..120 {
            let old = h.bots[0];
            h.tick([6., 14., top], t);
            let b = h.bots[0];
            if b.z > old.z + 0.15 {
                lifts += 1;
                // The final stride onto the upper roof plants both feet.
                let landed = b.z == top && b.vz == 0. && old.climbing();
                assert!(
                    (b.climbing() || landed) && b.stride != old.stride && b.pace > 0.,
                    "idle during lift: {b:?}"
                );
            }
            if b.z >= top {
                break;
            }
        }
        assert!(lifts >= 12);
        let mut b = unit(4, 4.95, 14.);
        b.travel(Vec2::new(4.05, 14.), [0., 14., 0.], 0.);
        assert!(b.z < top && b.z > top - 0.1 && b.vz < 0.);
    }

    #[test]
    fn the_pack_can_drop_down_to_a_player_pressed_against_a_wall() {
        for [x, y] in [[4.18, 12.], [289., 358.53113], [-238.58939, 221.61757]] {
            let p = [x, y, world::floor(x, y)];
            let mut h = Horde::default();
            h.spawn(21, p, 0);
            let mut attacked = [false; CAPACITY];
            for tick in 0..1200 {
                let before = h;
                h.tick(p, tick);
                for (i, b) in h.bots.iter().enumerate() {
                    assert!(
                        (b.xy() - before.bots[i].xy()).length() < 0.25,
                        "recycled slot {i} at {p:?} tick {tick}: {:?}",
                        before.bots[i]
                    );
                    attacked[i] |= b.strike > 0;
                }
                if attacked.iter().all(|&done| done) {
                    break;
                }
            }
            for (b, done) in h.bots.iter().zip(attacked) {
                assert!(done, "stranded over {p:?}: {b:?}");
            }
        }
    }

    #[test]
    fn a_moving_player_does_not_reset_the_chase_after_eight_seconds() {
        use crate::motion::{Control, Motion};
        for sprint in [false, true] {
            let mut p = Motion::default();
            let mut h = Horde::default();
            h.spawn(21, [p.x, p.y, p.z], 0);
            for t in 0..900 {
                p.step(Control {
                    forward: 1.,
                    sprint,
                    ..Control::default()
                });
                let previous = h;
                h.tick([p.x, p.y, p.z], t);
                for (i, b) in h.bots.iter().enumerate() {
                    let old = previous.bots[i].xy();
                    let range = (old - Vec2::new(p.x, p.y)).length();
                    if range < 82. {
                        assert!(
                            (b.xy() - old).length() < 0.25,
                            "slot {i} jumped at tick {t} while only {range} m away"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn no_visible_departures_or_arrivals_when_regrouping() {
        let player = [0.; 3];
        let eye = [0., 0., 1.65];
        for t in 0..32 {
            let mut h = Horde::default();
            h.bots[0] = unit(1, 0., 89.);
            h.bots[0].z = 40.;
            assert!(world::clear(eye, h.bots[0].center()));
            h.bots[1] = unit(5, 0., -88.);
            h.bots[1].hp = 12;
            h.bots[1].freeze = 64;
            h.bots[2] = unit(2, -10., -92.);
            h.tick(player, t);
            assert!(h.bots[0].y > 88., "watched bot disappeared");
            assert_eq!((h.bots[1].hp, h.bots[1].freeze), (12, 63));
            let returned = if h.bots[1].xy().length() < 60. { 1 } else { 2 };
            let b = h.bots[returned];
            assert!(b.xy().length() < 60.);
            assert!(
                b.y < 0. || !world::clear(eye, b.center()),
                "visible arrival: {b:?}"
            );
            assert!(
                h.bots[3 - returned].y < -87.,
                "regrouped the entire pack at once"
            );
            for step in 1..=10 {
                h.tick(player, t + step);
            }
            assert!(
                h.bots[3 - returned].xy().length() < 60.,
                "lost the next pursuer"
            );
        }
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
        let mut h = Horde::default();
        h.bots[1] = unit(4, 0., -11.);
        h.bots[1].progress_from = xyz(h.bots[1].center());
        h.bots[1].stalled = 480;
        h.bots[1].hp = 5;
        h.tick([0.; 3], 0);
        assert_eq!((h.bots[1].stalled, h.bots[1].hp), (0, 5));
        assert!(h.bots[1].xy().length() > 15.);
    }
}

#[cfg(test)]
mod span_tests {
    use super::*;

    #[test]
    fn walkers_keep_moving_until_they_can_plant_their_feet_to_attack() {
        for ([x, y], wave, seed) in [
            (world::OUTPOSTS[0], 20, 3),
            (world::STARTS[7], 21, 1),
            (world::STARTS[3], 20, 6),
            (world::STARTS[2], 20, 3),
        ] {
            let player = [x, y, world::floor(x, y)];
            let mut pack = Horde::default();
            pack.spawn(wave, player, seed);
            let mut attacked = false;
            for t in 0..610 {
                pack.tick(player, t);
                for b in &pack.bots {
                    if b.charge == 0 || b.flies() || b.kind == 9 {
                        continue;
                    }
                    let ground = world::floor(b.x, b.y);
                    let top = world::span_support(b.x, b.y, b.z + 0.04).unwrap_or(ground);
                    assert!(
                        b.vz == 0. && (b.z - top.max(ground)).abs() < 0.04,
                        "attacking above the floor at {player:?}, tick {t}: {b:?}"
                    );
                    attacked |= b.kind == if wave == 20 { 13 } else { 3 };
                }
            }
            assert!(attacked);
        }
    }

    #[test]
    fn a_heavy_bot_standing_on_a_ledge_can_attack_from_its_edge() {
        let mut h = Horde::default();
        h.bots[0] = Bot {
            kind: 9,
            x: 4.1,
            y: 14.,
            // The outer edge is the depot deck, below the narrower lookout.
            z: world::foundation(6., 14.),
            hp: 100,
            max_hp: 100,
            ..Bot::default()
        };
        assert!(h.bots[0].z > world::floor(4.1, 14.) + 5.);
        let mut airborne = h;
        airborne.bots[0].z += 1.;
        h.tick([0., 14., 0.], 0);
        airborne.tick([0., 14., 0.], 0);
        assert!(h.bots[0].charge > 0);
        assert_eq!(airborne.bots[0].charge, 0);
    }

    #[test]
    fn grounded_pursuers_climb_each_walkable_span_and_keep_attacking() {
        let mut surfaces = [false; 2];
        for span in world::spans() {
            // A pillar occupies the midpoint on one arch. Move along the
            // same crest until the whole player footprint can stand there.
            let player = [0., -0.5, 0.5]
                .into_iter()
                .find_map(|t| {
                    let x = span.center[0] + t * span.half * span.axis[0];
                    let y = span.center[1] + t * span.half * span.axis[1];
                    let z = span.top_at(x, y)?;
                    world::nearby(x, y, 0.32)
                        .all(|b| b.top <= z)
                        .then_some([x, y, z])
                })
                .unwrap();
            surfaces[usize::from(span.arch())] = true;
            let mut h = Horde::default();
            h.spawn(21, player, 0);
            assert_eq!(h.remaining(), 24);
            let mut strikes = [0; CAPACITY];
            for t in 0..1500 {
                let before = h;
                h.tick(player, t);
                for (i, b) in h.bots.iter().enumerate() {
                    let prior = before.bots[i];
                    assert!(
                        (b.xy() - prior.xy()).length() <= 0.25 && (b.z - prior.z).abs() <= 0.49,
                        "jump at crossing {} tick {t} slot {i}: {prior:?} to {b:?}",
                        span.crossing
                    );
                    strikes[i] += u32::from(b.strike == 9);
                }
                if strikes.iter().filter(|&&n| n >= 2).count() as u32 == h.remaining() {
                    break;
                }
            }
            for (b, count) in h.bots.iter().zip(strikes) {
                assert!(b.hp == 0 || count >= 2, "crossing {}: {b:?}", span.crossing);
            }
        }
        assert_eq!(surfaces, [true, true]);
    }

    #[test]
    fn pursuing_below_the_deck_does_not_pull_bots_onto_it() {
        for arch in [true, false] {
            let span = world::spans().iter().find(|s| s.arch() == arch).unwrap();
            let [x, y, _] = span.center;
            let z = world::floor(x, y);
            let deck = world::span_support(x, y, f32::INFINITY).unwrap();
            assert!(deck > z + 10.);
            let mut h = Horde::default();
            h.bots[0] = Bot {
                kind: 4,
                x,
                y,
                z: deck,
                hp: 100,
                max_hp: 100,
                ..Bot::default()
            };
            let mut hits = 0;
            for tick in 0..500 {
                let old = h.bots[0];
                hits += h.tick([x, y, z], tick);
                let b = h.bots[0];
                assert!((b.z - old.z).abs() < 0.49 && (b.xy() - old.xy()).length() < 0.25);
            }
            assert!(hits > 0 && h.bots[0].z <= z + 1.);
        }
    }
}
