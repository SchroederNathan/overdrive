//! Local practice and repeatable playtests. Pilots get the same movement,
//! line queries, input precision, magazine sizes and respawns as people.
use super::{map, Match};
use crate::controls::button;
use exact_game_core::math::{atan2, round, sin, sin_cos, Vec3};
use exact_game_core::Data;
use exact_game_net::Controls;
use std::f32::consts::{PI, TAU};

fn wrap(a: f32) -> f32 {
    let a = a % TAU;
    if a > PI {
        a - TAU
    } else if a < -PI {
        a + TAU
    } else {
        a
    }
}

/// A local practice option. All levels use the same health, movement
/// and scoring rules as a match between human players.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Data)]
pub enum Difficulty {
    Relaxed,
    #[default]
    Standard,
    Veteran,
}

struct Attention {
    delay: u8,
    tracking: f32,
    sideways: f32,
    vertical: f32,
    burst: u32,
    turn: f32,
}

impl Difficulty {
    fn attention(self) -> Attention {
        match self {
            Self::Relaxed => Attention {
                delay: 30,
                tracking: 0.30,
                sideways: 0.055,
                vertical: 0.52,
                burst: 68,
                turn: 0.072,
            },
            Self::Standard => Attention {
                delay: 21,
                tracking: 0.48,
                sideways: 0.047,
                vertical: 0.45,
                burst: 78,
                turn: 0.085,
            },
            Self::Veteran => Attention {
                delay: 9,
                tracking: 1.,
                sideways: 0.042,
                vertical: 0.42,
                burst: 87,
                turn: 0.105,
            },
        }
    }
}

/// One practice player's attention. This belongs in the local save, outside
/// the match that a host sends to human players.
#[derive(Clone, Copy, Default, Debug, PartialEq, Data)]
pub struct Pilot {
    target: Option<u8>,
    wait: u8,
    tracked: Vec3,
}

impl Pilot {
    /// Sample once per tick. Begin tracking immediately, then allow fire
    /// after 350 ms of uninterrupted sight of the same rival.
    pub fn input(&mut self, m: &Match, i: usize) -> Controls {
        self.input_at(m, i, Difficulty::Standard)
    }

    pub fn input_at(&mut self, m: &Match, i: usize, difficulty: Difficulty) -> Controls {
        let attention = difficulty.attention();
        let me = m.players[i];
        if !me.active() || !m.present(i) || m.winner.is_some() {
            *self = Self::default();
            return Controls::default();
        }
        let p = me.pawn;
        let eye = p.eye();
        let time = m.tick + 73 * i as u32;
        let mut input = Controls::default();
        let mut range = 41.;
        let mut enemy = None;
        for (j, q) in m.roster().iter().enumerate() {
            if !m.opponent(i, j) || !m.present(j) || !q.active() || q.shield > 0 {
                continue;
            }
            let at = q.pawn.eye() - Vec3::Z * 0.41;
            let distance = (at - eye).length();
            if distance < range && map::clear(eye, at) {
                range = distance;
                enemy = Some((j as u8, at));
            }
        }
        let mut go;
        let mut aim;
        if let Some((j, enemy)) = enemy {
            if self.target != Some(j) {
                self.target = Some(j);
                self.wait = attention.delay;
                self.tracked = enemy;
            } else {
                self.wait = self.wait.saturating_sub(1);
                if difficulty == Difficulty::Veteran {
                    self.tracked = enemy;
                } else {
                    self.tracked += (enemy - self.tracked) * attention.tracking;
                }
            }
            aim = enemy - eye;
            let side = Vec3::new(aim.y, -aim.x, 0.).normalize_or_zero();
            let t = time as f32;
            let towards = if range > 11. {
                0.95
            } else if range < 6. {
                -1.
            } else {
                0.
            };
            go = side * sin(t * 0.051) + aim.normalize_or_zero() * towards;
            // Keep moving toward the rival, but let a quick change of
            // direction break the pilot's tracking for a few ticks.
            aim = self.tracked - eye
                + side * (range * attention.sideways * sin(t * 0.082))
                + Vec3::Z * (attention.vertical * sin(t * 0.117));
            if self.wait == 0
                && time % 120 < attention.burst
                && aim.normalize_or_zero().dot(p.aim()) > 0.982
            {
                input.held |= button("fire");
            }
            if time % 157 == 0 {
                input.pressed |= button("dodge");
            }
        } else {
            *self = Self::default();
            // Take different lanes out of the spawn. Change route at the
            // inner cross street or head back through the arches from mid.
            let x = p.pos.x;
            let y = p.pos.y;
            let along = y.abs();
            let dir = if y < 0. { 1. } else { -1. };
            let (goal_x, goal_y) = if along > 26. {
                (
                    if x.abs() > 10. {
                        x.signum() * 16.2
                    } else {
                        x.signum() * 6.5
                    },
                    -dir * 22.,
                )
            } else if along > 13.5 {
                (
                    if x.abs() > 10. { x.signum() * 18. } else { 0. },
                    -dir * 11.,
                )
            } else if along > 5. && x.abs() > 11. {
                (x.signum() * 18., dir * 4.)
            } else if along > 5. && x.abs() < 6.5 {
                (0., dir * 4.)
            } else {
                let side = if time / 230 % 2 == 0 { 1. } else { -1. };
                (
                    side * 17.,
                    if (time / 135 + i as u32) % 2 == 0 {
                        13.
                    } else {
                        -13.
                    },
                )
            };
            go = Vec3::new(goal_x - x, goal_y - y, 0.).normalize_or_zero();
            if !map::clear(eye, eye + go * 2.) {
                go = Vec3::new(go.y, -go.x, 0.) * if time / 62 % 2 == 0 { 1. } else { -1. };
                if p.grounded {
                    input.pressed |= button("jump");
                }
            }
            aim = go;
            input.held |= button("sprint");
            if time % 198 < 48 {
                let mut best = 0.5_f32;
                for &pin in map::anchors() {
                    let ray = pin - eye;
                    let dot = ray.normalize_or_zero().dot(go);
                    if dot > best && ray.z > 2. && ray.length() < 25. && map::clear(eye, pin) {
                        aim = ray;
                        best = dot;
                    }
                }
                if time % 198 >= 13 {
                    input.held |= button("grapple");
                    if time % 198 == 13 {
                        input.pressed |= button("grapple");
                    }
                }
            }
        }
        if time % 149 == 0 {
            input.pressed |= button("jump");
        }
        let yaw = atan2(aim.x, aim.y);
        let pitch = atan2(aim.z, Vec3::new(aim.x, aim.y, 0.).length());
        // Runtime clamp bounds pull float formatting into the stable Wasm build.
        let mut dx = wrap(yaw - p.yaw);
        if dx.abs() > attention.turn {
            dx = attention.turn.copysign(dx);
        }
        input.look = [dx, (pitch - p.pitch).clamp(-0.064, 0.064)].map(|v| round(v * 8192.) as i16);
        let (s, c) = sin_cos(p.yaw + dx);
        let go = go.normalize_or_zero();
        input.movement = [go.x * c - go.y * s, go.x * s + go.y * c].map(|v| round(v * 127.) as i8);
        input
    }
}
