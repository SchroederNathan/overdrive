//! Local practice and repeatable playtests. Pilots get the same movement,
//! line queries, input precision, magazine sizes and respawns as people.
use super::{map, Match};
use crate::controls::button;
use exact_game_core::math::{atan2, round, sin, sin_cos, Vec3};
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

impl Match {
    pub fn pilot(&self, i: usize) -> Controls {
        let me = self.players[i];
        if !me.active() || self.winner.is_some() {
            return Controls::default();
        }
        let p = me.pawn;
        let eye = p.eye();
        let time = self.tick + 73 * i as u32;
        let mut input = Controls::default();
        let mut range = 41.;
        let mut enemy = None;
        for (j, q) in self.roster().iter().enumerate() {
            if !self.opponent(i, j) || !self.present(j) || !q.active() || q.shield > 0 {
                continue;
            }
            let at = q.pawn.eye() - Vec3::Z * 0.41;
            let distance = (at - eye).length();
            if distance < range && map::clear(eye, at) {
                range = distance;
                enemy = Some(at);
            }
        }
        let mut go;
        let mut aim;
        if let Some(enemy) = enemy {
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
            aim += side * (range * 0.042 * sin(t * 0.082)) + Vec3::Z * (0.42 * sin(t * 0.117));
            if time % 120 < 87 && aim.normalize_or_zero().dot(p.aim()) > 0.982 {
                input.held |= button("fire");
            }
            if time % 157 == 0 {
                input.pressed |= button("dodge");
            }
        } else {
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
                        x.signum() * 5.6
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
        let dx = wrap(yaw - p.yaw).clamp(-0.105, 0.105);
        input.look = [dx, (pitch - p.pitch).clamp(-0.064, 0.064)].map(|v| round(v * 8192.) as i16);
        let (s, c) = sin_cos(p.yaw + dx);
        let go = go.normalize_or_zero();
        input.movement = [go.x * c - go.y * s, go.x * s + go.y * c].map(|v| round(v * 127.) as i8);
        input
    }
}
