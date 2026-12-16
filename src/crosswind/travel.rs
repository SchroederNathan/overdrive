//! The grounded controller catches shallow steps. In flight only a player
//! input, a tether or a landing can take away horizontal momentum.
use super::map::{self, HEIGHT, RADIUS};
use crate::controls::Pad;
use exact_game_core::{
    math::{sin_cos, Vec3},
    Data,
};
use exact_game_net::Controls;
use std::f32::consts::TAU;

const DT: f32 = 1. / 60.;
const STEP: f32 = 0.34;

#[derive(Default, Clone, Copy, Debug, PartialEq, Data)]
pub struct Pawn {
    pub pos: Vec3,
    pub vel: Vec3,
    pub grounded: bool,
    pub yaw: f32,
    pub pitch: f32,
    pub stride: f32,
    pub hook: Option<Vec3>,
    pub slide: u8,
    pub dash: u8,
    pub boost: u8,
    pub pad: bool,
    pub grace: u8,
    pub jump: u8,
    pub air: bool,
    pub reel: u8,
}

impl Pawn {
    pub fn eye(self) -> Vec3 {
        self.pos + Vec3::Z * (1.65 - 0.59 * (f32::from(self.slide.min(5)) / 5.))
    }

    pub fn aim(self) -> Vec3 {
        let (x, y) = sin_cos(self.yaw);
        let (z, r) = sin_cos(self.pitch);
        Vec3::new(x * r, y * r, z)
    }

    pub fn turn(&mut self, c: Controls) {
        let [x, y] = Pad::unpack(c).look;
        self.yaw = (self.yaw + x) % TAU;
        self.pitch = (self.pitch + y).clamp(-1.54, 1.54);
    }

    pub fn travel(&mut self, c: Controls) {
        self.turn(c);
        let c = Pad::unpack(c);
        let (s, b) = sin_cos(self.yaw);
        let [x, y] = c.movement;
        let wish = Vec3::new(b * x + s * y, b * y - s * x, 0.);
        let direction = wish.normalize_or_zero();
        let forward = if direction == Vec3::ZERO {
            Vec3::new(s, b, 0.)
        } else {
            direction
        };
        self.dash = self.dash.saturating_sub(1);
        self.slide = self.slide.saturating_sub(1);
        self.boost = self.boost.saturating_sub(1);
        self.reel = self.reel.saturating_sub(1);
        self.jump = if c.pressed("jump") {
            6
        } else {
            self.jump.saturating_sub(1)
        };
        self.grace = if self.grounded {
            5
        } else {
            self.grace.saturating_sub(1)
        };
        let mut speed = Vec3::new(self.vel.x, self.vel.y, 0.);
        let top = if c.held("sprint") || c.held("tactical") {
            12.8
        } else {
            9.4
        };
        let cap = top * wish.length().min(1.);
        if self.grounded && self.jump == 0 && self.slide == 0 && self.boost == 0 && self.dash < 40 {
            let drag = if speed.length() > top && direction.dot(speed) > 0. {
                0.949
            } else {
                0.81
            };
            speed *= drag;
        }
        let gain = if self.grounded { 2.65 } else { 0.56 };
        speed += direction * (cap - speed.dot(direction)).max(0.).min(gain);
        if self.dash == 0 && c.pressed("dodge") {
            speed = forward * speed.length().clamp(20., 27.);
            self.dash = 50;
        }
        if self.grounded && c.pressed("slide") && self.slide == 0 && speed.length() > 6. {
            self.slide = 31;
            speed *= 1.22;
        }
        if self.slide > 0 {
            speed *= 0.992;
        }
        self.vel.x = speed.x;
        self.vel.y = speed.y;
        if self.jump > 0 && (self.grace > 0 || !self.air) {
            self.air = self.grace == 0;
            self.vel.z = if self.air { 8.2 } else { 9.9 };
            self.slide = 0;
            self.jump = 0;
            self.grace = 0;
            self.grounded = false;
        }
        if c.pressed("grapple") && self.reel == 0 {
            self.hook = map::hook(self.eye(), self.aim());
        } else if !c.held("grapple") {
            self.hook = None;
        }
        if let Some(anchor) = self.hook {
            let to = anchor - self.eye();
            let dir = to.normalize_or_zero();
            if to.length() < 1.45 || !map::clear(self.eye(), anchor) {
                self.hook = None;
                self.reel = 7;
            } else {
                if self.grounded {
                    self.vel.z = self.vel.z.max(5.6);
                }
                self.vel += dir * (26. - self.vel.dot(dir)).clamp(0., 1.52);
                self.vel.z += 0.24;
            }
        }
        let near =
            |[x, y]: [f32; 2]| (self.pos.x - x).abs() < 1.38 && (self.pos.y - y).abs() < 1.48;
        let launch = map::LAUNCH.into_iter().any(near);
        let strip = map::STRIPS.into_iter().any(near);
        if !self.pad && self.pos.z < 0.38 && self.vel.z <= 10. {
            if launch {
                self.vel.z = 17.6;
                self.air = false;
                self.boost = 30;
            } else if strip {
                let launch = forward * speed.length().max(21.);
                self.vel.x = launch.x;
                self.vel.y = launch.y;
                self.boost = 28;
            }
        }
        self.pad = launch || strip;
        self.vel.z = (self.vel.z - 25. * DT).max(-32.);
        let n = self.vel.length();
        if n > 34. {
            self.vel *= 34. / n;
        }
        self.integrate();
        self.stride =
            (self.stride + Vec3::new(self.vel.x, self.vel.y, 0.).length() * DT * 1.73) % TAU;
    }

    fn integrate(&mut self) {
        // With the speed cap each half step travels under one body radius.
        for _ in 0..2 {
            for axis in 0..2 {
                let mut next = self.pos;
                if axis == 0 {
                    next.x += self.vel.x * DT * 0.5;
                } else {
                    next.y += self.vel.y * DT * 0.5;
                }
                next.x = next.x.clamp(-map::X + RADIUS, map::X - RADIUS);
                next.y = next.y.clamp(-map::Y + RADIUS, map::Y - RADIUS);
                for b in map::blocks() {
                    if !b.overlaps(next, RADIUS - 0.0001) || self.pos.z + HEIGHT <= b.lo.z {
                        continue;
                    }
                    let top = b.top(next.y);
                    if top <= self.pos.z + STEP {
                        continue;
                    }
                    if axis == 0 {
                        next.x = if self.pos.x < b.lo.x {
                            b.lo.x - RADIUS
                        } else {
                            b.hi.x + RADIUS
                        };
                    } else {
                        next.y = if self.pos.y < b.lo.y {
                            b.lo.y - RADIUS
                        } else {
                            b.hi.y + RADIUS
                        };
                    }
                }
                if axis == 0 && next.x == self.pos.x {
                    self.vel.x = 0.;
                }
                if axis == 1 && next.y == self.pos.y {
                    self.vel.y = 0.;
                }
                self.pos = next;
            }
            let mut support = 0_f32;
            let mut ceiling = 24_f32;
            for b in map::blocks() {
                if !b.overlaps(self.pos, RADIUS - 0.0001) {
                    continue;
                }
                if self.pos.z + HEIGHT <= b.lo.z {
                    ceiling = ceiling.min(b.lo.z - HEIGHT);
                } else {
                    support = support.max(b.top(self.pos.y));
                }
            }
            self.pos.z += self.vel.z * DT * 0.5;
            if self.pos.z >= ceiling {
                self.pos.z = ceiling;
                self.vel.z = 0.;
            }
            let snap = if self.grounded && self.vel.z <= 0. {
                STEP
            } else {
                0.
            };
            self.grounded = self.pos.z <= support + snap;
            if self.grounded {
                self.pos.z = support;
                self.vel.z = 0.;
                self.air = false;
            }
        }
    }
}
