//! The shop, rigs and simulation share the same eight slots. The three
//! elemental items keep their original order for existing keyboard runs.
use crate::{world, State};
use exact_game_core::math::Vec3;

pub const NAMES: [&str; 8] = [
    "YELLOWJACKET",
    "ARC COMET",
    "SOLAR FLARE",
    "VOID PRISM",
    "SIDEWINDER",
    "WILDFIRE",
    "FANG",
    "BREACHER-12",
];
pub const STOCK: [u32; 8] = [24, 16, 10, 8, 12, 4, 0, 6];
pub const FANG: usize = 6;
pub const CARDS: [usize; 8] = [1, 2, 3, 4, 5, 6, 7, 0];
pub const KEYS: [&str; 8] = [
    "one", "two", "three", "four", "five", "six", "seven", "eight",
];
pub const PRICES: [u32; 8] = [0, 90, 95, 100, 65, 85, 60, 100];
pub const TRAITS: [(&str, &str); 8] = [
    ("RUSH", "Deal extra damage above 8 m/s."),
    ("ARC", "Chain lightning across three foes."),
    ("FLARE", "Scorch a group on impact."),
    ("FROST", "Freeze a line of machines."),
    ("PULSE", "Pulse echoes between machines."),
    ("EMBER", "Ignite a wide fan of enemies."),
    ("BLADE", "Sweep nearby foes. No ammo needed."),
    ("QUAKE", "Shatter a cluster with a shock burst."),
];
pub const UPGRADES: [[&str; 2]; 8] = [
    ["+8 CAPACITY", "DOUBLE RUSH BONUS"],
    ["+4 CAPACITY", "LONGER CHAIN REACH"],
    ["LARGER ERUPTION", "WIDER FIRESTORM"],
    ["PIERCE 3 TARGETS", "PIERCE 4 TARGETS"],
    ["+6 CAPACITY", "ECHO EVERY 2ND SHOT"],
    ["+2 CAPACITY", "WIDER FLAME FAN"],
    ["LONGER SWEEP", "FASTER SLASH"],
    ["+2 CAPACITY", "BIGGER SHOCKWAVE"],
];

impl State {
    pub fn capacity(&self) -> u32 {
        let i = self.weapon as usize;
        STOCK[i]
            + if self.tier[i] >= 2 {
                [8, 4, 0, 0, 6, 2, 0, 2][i]
            } else {
                0
            }
    }
    pub fn fire_period(&self) -> u32 {
        let i = self.weapon as usize;
        if i == FANG && self.tier[i] == 3 {
            return 13;
        }
        [7, 6, 15, 25, 13, 23, 18, 32][i]
    }
    pub fn reload_duration(&self) -> u32 {
        [104, 92, 115, 108, 66, 83, 0, 126][self.weapon as usize]
    }
    pub fn low_ammo(&self) -> bool {
        self.reload == 0 && self.weapon as usize != FANG && self.ammo * 4 <= self.capacity()
    }
    pub(crate) fn pigment(&self) -> u8 {
        [0, 1, 2, 3, 2, 2, 1, 0][self.weapon as usize]
    }
}

fn vector([x, y, z]: [f32; 3]) -> Vec3 {
    Vec3::new(x, y, z)
}

impl State {
    pub(crate) fn attack(&mut self) -> bool {
        self.arc = [None; 3];
        let id = self.weapon as usize;
        let tier = self.tier[id];
        let bonus = if self.hot_swap > 0 { 3 } else { 1 };
        self.hot_swap = 0;
        let mut base = [20, 22, 48, 85, 36, 78, 95, 108][id];
        if id == 0 && self.body.speed() >= 8. {
            base += if tier == 3 { 8 } else { 4 };
        }
        let damage = base * bonus * (4 + tier) / 5;
        if id != 0 {
            self.events |= 1 << [0, 15, 16, 17, 25, 26, 27, 28][id];
        }
        let hit = match id {
            5 => self.sweep(damage, 25., if tier == 3 { 0.41 } else { 0.27 }, true),
            FANG => self.sweep(damage, if tier >= 2 { 4.8 } else { 3.45 }, 0.96, false),
            _ => self.pulse(damage, tier),
        };
        if hit {
            self.hit_age = 0;
            self.hits = self.hits.saturating_add(1);
        }
        hit
    }

    // A single sweep tags each bot at most once. Include the near edge of a
    // titan and keep the hit at eye level when the player is under its crown.
    fn sweep(&mut self, damage: u32, reach: f32, width: f32, fire: bool) -> bool {
        let eye = self.eye();
        let dir = vector(self.direction());
        let mut hit = false;
        let mut marks = 0;
        for i in 0..self.horde.bots.len() {
            let b = &mut self.horde.bots[i];
            if b.hp == 0 {
                continue;
            }
            let r = b.width() * 0.5;
            let mut at = b.center();
            at[2] = (eye[2] + dir.z * (vector(at) - vector(eye)).length())
                // Dynamic clamp bounds pull float panic formatting into the web build.
                .max(b.z + 0.1)
                .min(b.z + b.height() - 0.1);
            let delta = vector(at) - vector(eye);
            let along = delta.dot(dir);
            if along < 0.
                || delta.length() > reach + r
                || (delta - dir * along).length_squared()
                    > (r + along * width) * (r + along * width)
                || !world::clear(eye, at)
            {
                continue;
            }
            let points = if fire && along > 11. {
                damage / 2
            } else {
                damage
            };
            let taken = b.hp.min(points);
            b.hp -= taken;
            b.flash = 6;
            if fire {
                b.burn = 120;
            }
            hit = true;
            if marks < 5 {
                self.effect(at, 1, taken);
                marks += 1;
            }
        }
        hit
    }

    fn pulse(&mut self, damage: u32, tier: u32) -> bool {
        let eye = self.eye();
        let dir = self.direction();
        let id = self.weapon;
        let echo =
            id == 4 && (self.capacity() - self.ammo).is_multiple_of(if tier == 3 { 2 } else { 3 });
        let element = match id {
            1 => 3,
            2 => 1,
            3 => 2,
            _ if echo => 3,
            _ => 0,
        };
        let chain = if id == 1 && tier == 3 { 15. } else { 10. };
        let count = if id == 3 { tier + 1 } else { 1 };
        let mut visited = 0u32;
        let mut impact = None;
        for step in 0..count {
            let points = if step == 0 { damage } else { damage * 3 / 4 };
            let Some(h) = self.horde.trace(eye, dir, points, element, visited, chain) else {
                break;
            };
            visited |= 1 << h.slot;
            self.arc = h.arc;
            self.effect(h.pos, 1, h.damage);
            impact = Some(h.pos);
        }
        if impact.is_none() {
            impact = wall(eye, dir);
            if let Some(pos) = impact {
                self.effect(pos, 0, 0);
            }
        }
        let Some(pos) = impact else { return false };
        let mut hit = visited != 0;
        if id == 2 || id == 7 {
            let radius = if id == 2 {
                3 + tier
            } else if tier == 3 {
                6
            } else {
                4
            };
            let damage = damage / if id == 2 { 2 } else { 3 };
            for (index, b) in self.horde.bots.iter_mut().enumerate() {
                if b.hp == 0 {
                    continue;
                }
                let delta = vector(b.center()) - vector(pos);
                if delta.length_squared() > (radius * radius) as f32
                    || !world::clear(pos, b.center())
                {
                    continue;
                }
                // The direct target already took its impact damage.
                if id == 2 {
                    b.burn = 120;
                }
                if visited & (1 << index) == 0 {
                    b.hp = b.hp.saturating_sub(damage);
                    b.flash = 6;
                }
                hit = true;
            }
            self.effect(pos, 5, radius);
        }
        hit
    }
}

// Keep the flash and the circular burst on the visible side of the surface.
fn wall(eye: [f32; 3], dir: [f32; 3]) -> Option<[f32; 3]> {
    let point = |d: f32| std::array::from_fn(|i| eye[i] + dir[i] * d);
    let (mut lo, mut hi) = (0., 110.);
    if world::clear(eye, point(hi)) {
        return None;
    }
    for _ in 0..12 {
        let m = (lo + hi) * 0.5;
        if world::clear(eye, point(m)) {
            lo = m;
        } else {
            hi = m;
        }
    }
    Some(point(lo))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stage(id: usize, tier: u32, coords: &[[f32; 2]]) -> State {
        let mut s = State::run(5, 0);
        s.weapon = id as u32;
        s.tier[id] = tier;
        s.ammo = s.capacity();
        s.wait = 40;
        for (bot, &[x, y]) in s.horde.bots.iter_mut().zip(coords) {
            bot.x = x;
            bot.y = y;
            bot.z = 0.;
            bot.kind = 7;
            bot.hp = 400;
            bot.max_hp = 400;
        }
        s
    }
    fn trial(id: usize, tier: u32, coords: &[[f32; 2]]) -> State {
        let mut s = stage(id, tier, coords);
        s.ammo = s.ammo.saturating_sub(1);
        s.attack();
        s
    }
    #[test]
    fn sidewinder_echoes_on_its_third_beat_or_second_at_full_rank() {
        for (tier, beat) in [(1, 3), (2, 3), (3, 2)] {
            let mut s = stage(4, tier, &[[0., 4.], [2., 4.], [-2., 4.]]);
            for count in 1..=beat {
                s.ammo -= 1;
                assert!(s.attack());
                assert_eq!(s.arc[2].is_some(), count == beat);
            }
        }
    }
    #[test]
    fn maximum_rank_extends_arc_reach_and_widens_wildfire() {
        for tier in [2, 3] {
            let arc = trial(1, tier, &[[0., 3.], [0., 14.]]);
            assert_eq!(arc.arc[1].is_some(), tier == 3);
            // Mirror the exposed machine behind the wall to the right.
            let flame = trial(5, tier, &[[-4.7, 11.], [0., -2.], [4.7, 11.]]);
            assert_eq!(flame.horde.bots[0].burn > 0, tier == 3);
            assert_eq!(flame.horde.bots[1].hp, 400);
            assert_eq!(flame.horde.bots[2].hp, 400);
        }
    }
    #[test]
    fn yellowjacket_rewards_a_moving_player_at_every_rank() {
        for tier in 1..=3 {
            let run = |vx| {
                let mut s = stage(0, tier, &[[0., 3.]]);
                s.body.vx = vx;
                s.attack();
                400 - s.horde.bots[0].hp
            };
            assert!(run(8.) > run(7.9));
        }
    }
    #[test]
    fn fang_sweeps_the_near_pair_but_never_reaches_a_distant_bot() {
        let s = trial(FANG, 1, &[[-1., 2.], [1., 2.], [0., 7.]]);
        let b = &s.horde.bots;
        assert!(b[0].hp < 400 && b[1].hp < 400);
        assert_eq!(b[2].hp, 400);
        assert_eq!((s.ammo, s.reload), (0, 0));
    }
    #[test]
    fn prism_pierces_a_longer_line_as_it_ranks_up() {
        for tier in 1..=3 {
            let s = trial(3, tier, &[[0., 3.], [0., 5.], [0., 7.], [0., 9.]]);
            assert_eq!(
                s.horde.bots.iter().filter(|b| b.freeze > 0).count(),
                tier as usize + 1
            );
        }
    }
    #[test]
    fn nova_and_breacher_reward_grouping_but_only_solar_lights_the_pack() {
        for id in [2, 7] {
            let s = trial(id, 1, &[[0., 5.], [2., 5.]]);
            assert!(s.horde.bots[1].hp < 400);
            assert_eq!(s.horde.bots[1].burn > 0, id == 2);
        }
    }
}
