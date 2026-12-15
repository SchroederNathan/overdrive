//! Two independent test drivers. A pilot sees its own copy of the room and
//! emits the same packed buttons, sticks and relative look as a browser.
//! Use Exact math here too so a new recording is identical on Linux and macOS.
use exact_game_core::math::{atan2, round, sin_cos, sqrt};
use exact_game_net::Controls;
use rogue_shooter_exact::{
    arena,
    build::ROLLING,
    coop::{button, Squad},
    world, State,
};
use std::f32::consts::{PI, TAU};

#[derive(Default)]
pub struct Pilot {
    shop: Option<u32>,
    phase: usize,
    last: u32,
}

fn tap(key: &str) -> Controls {
    Controls {
        pressed: button(key),
        ..Controls::default()
    }
}

fn face(s: &State, target: [f32; 3]) -> ([i16; 2], bool) {
    let [x, y, z] = s.eye();
    let [dx, dy, dz] = [target[0] - x, target[1] - y, target[2] - z];
    let yaw = (atan2(dx, dy) - s.yaw + PI).rem_euclid(TAU) - PI;
    let pitch = atan2(dz, sqrt(dx * dx + dy * dy)) - s.pitch;
    let look = [yaw, pitch].map(|v| round(v.clamp(-0.13, 0.13) * 8192.) as i16);
    (look, yaw.abs() <= 0.13 && pitch.abs() <= 0.13)
}

impl Pilot {
    pub fn input(&mut self, d: &Squad, slot: usize) -> Controls {
        let s = d.view(slot);
        let peer = (0..d.count())
            .filter(|&i| i != slot)
            .min_by_key(|&i| {
                let p = d.runner(i);
                (p.health > 0, s.distance([p.body.x, p.body.y]).to_bits())
            })
            .unwrap();
        let mut c = self.play(&s, d.runner(peer), slot);
        c.pressed |= c.held & !self.last;
        self.last = c.held;
        c
    }

    fn shopping(&mut self, s: &State, slot: usize) -> Controls {
        // Distinct equipment, independent purchases. Decisions are made
        // from the public offer sheet and the pilot's own wallet.
        const KEYS: [&str; 9] = [
            "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
        ];
        let item = slot % 3 + 1;
        if !s.choosing {
            self.phase = 0;
            return tap("build");
        }
        while self.phase < 5 {
            let stage = self.phase;
            let tab = [0, 1, 2, 0, 0][stage];
            if s.shop.tab != tab {
                return tap(if (s.shop.tab + 1) % 3 == tab {
                    "next"
                } else {
                    "dodge"
                });
            }
            self.phase += 1;
            let card = match stage {
                0 if s.defense.count() == 0 => [2, 1, 2, 1][slot],
                1 if s.tier[item] < 3 => item - 1,
                2 if s.power_tier[item] == 0
                    || (s.perks.count_ones() >= 6 && s.power_tier[item] < 3) =>
                {
                    item - 1
                }
                3 if s.power != 0 && s.defense.count() == 1 => [3, 7, 3, 7][slot],
                4 if s.power != 0 => {
                    let wanted = [11, 1, 17, 8, 9, 10, 4, 3];
                    ROLLING
                        .into_iter()
                        .min_by_key(|&i| {
                            let offer = s.offer(i);
                            if offer.price == 0 || offer.price > s.credits {
                                return 100;
                            }
                            wanted.iter().position(|&m| m == offer.id).unwrap_or(99)
                        })
                        .unwrap()
                }
                _ => continue,
            };
            let offer = s.offer(card);
            if offer.price > 0 && offer.price <= s.credits {
                return tap(KEYS[card]);
            }
        }
        self.shop = Some(s.wave);
        tap("build")
    }

    fn play(&mut self, s: &State, friend: &rogue_shooter_exact::Runner, slot: usize) -> Controls {
        if s.gate > 0 || s.health == 0 {
            return Controls::default();
        }
        if s.choosing || (s.wait > 12 && self.shop != Some(s.wave)) {
            return self.shopping(s, slot);
        }
        let live = s.horde.bots.iter().filter(|b| b.hp > 0);
        if s.wait > 0 {
            if s.ammo < s.capacity() && s.reload == 0 {
                return tap("reload");
            }
            let mut at = friend.eye();
            at[2] -= 0.56;
            return Controls {
                look: face(s, at).0,
                ..Controls::default()
            };
        }
        let mut c = Controls::default();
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
        if let Some(b) = target {
            let mut at = b.center();
            at[2] += b.height() * 0.32;
            let (look, aligned) = face(
                s,
                if world::clear(s.eye(), at) {
                    at
                } else {
                    b.center()
                },
            );
            c.look = look;
            if aligned {
                c.held |= button("fire");
                if s.power != 0 && s.deploy == 0 && s.cast.kind == 0 {
                    c.held |= button("deploy");
                }
            }
        }
        let home = if s.in_court() {
            [arena::CENTRE[0], 710.]
        } else {
            let [x, y] = world::STARTS[s.entry as usize % world::STARTS.len()];
            [x, y - 6.]
        };
        let (u, v) = sin_cos(s.time as f32 * 0.021 + slot as f32 * PI);
        let [x, y] = if friend.health == 0 {
            [friend.body.x, friend.body.y]
        } else {
            [home[0] + 8. * u, home[1] + 8. * v]
        };
        let (dx, dy) = (x - s.body.x, y - s.body.y);
        let len = sqrt(dx * dx + dy * dy);
        if len > 0.95 {
            let yaw = s.yaw + f32::from(c.look[0]) / 8192.;
            let (a, b) = sin_cos(yaw);
            c.movement = [dx * b - dy * a, dx * a + dy * b].map(|v| round(v * 127. / len) as i8);
            c.held |= button("sprint");
        } else if friend.health == 0 {
            let (a, b) = sin_cos(s.yaw);
            c.movement = [(dx * b - dy * a) * 45., (dx * a + dy * b) * 45.].map(|v| v as i8);
        }
        let hazard = s.horde.danger([s.body.x, s.body.y, s.body.z]);
        let threatened = live
            .filter(|b| b.kind < 12)
            .any(|b| (1..=5).contains(&b.charge) && s.distance([b.aim[0], b.aim[1]]) < 3.3);
        if (s.body.grounded && matches!(hazard, Some((0..=15, true))))
            || (self.last & button("jump") != 0 && s.body.vz > 0.)
        {
            c.held |= button("jump");
        }
        if s.body.dodge_cooldown == 0 && (threatened || matches!(hazard, Some((0..=5, _)))) {
            c.held |= button("dodge");
        }
        c
    }
}
