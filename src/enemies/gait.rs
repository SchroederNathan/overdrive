//! Two alternating contact groups. A biped has one shoe in each, a
//! quadruped a diagonal pair, and the six-legged crab alternates tripods.
//! Keep the support frame in the save so turns, freezes and restored games
//! never depend on which of the previous ticks happened to be drawn.
use super::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub(super) struct Steps {
    // XY offsets from the hips in world axes, in units of body height.
    // Z is the twist relative to the chassis, in radians.
    stance: Vec3,
    lift: Vec3,
    lead: Vec2,
}

fn step(phase: f32) -> f32 {
    (phase + FRAC_PI_2) % PI / PI
}

fn wrap(angle: f32) -> f32 {
    if angle.abs() > PI {
        angle - TAU.copysign(angle)
    } else {
        angle
    }
}

impl Bot {
    pub(crate) fn advance_gait(&mut self, last: &Self) {
        let h = self.height();
        let delta = (self.xy() - last.xy()) / h;
        let rise = (self.z - last.z) / h;
        let air = self.flies();
        let distance = if air {
            delta.length()
        } else if self.vz < 0. {
            0.
        } else {
            sqrt(delta.length_squared() + rise * rise)
        };
        let drive = (distance * (60. / 1.7)).min(1.);
        self.pace += (drive - self.pace) * 0.28;
        if matches!(self.kind, 4 | 9) {
            // In the Blender kit the courier's axle is 0.398 high. One lap
            // of the smelter belt takes two revolutions of its 0.17 rollers.
            let radius = if self.kind == 4 { 0.398 } else { 0.34 };
            // Either end can lead. Pick the nearer heading and steer into
            // it, then turn to the marked target during the early windup.
            let turn = if self.charge > 0 {
                wrap(atan2(self.aim[0] - self.x, self.aim[1] - self.y) - last.yaw)
            } else if delta.length_squared() > 0.00000001 && distance > 0. {
                let angle = wrap(atan2(delta.x, delta.y) - last.yaw);
                if angle.abs() > FRAC_PI_2 {
                    angle - PI.copysign(angle)
                } else {
                    angle
                }
            } else {
                wrap(self.yaw - last.yaw)
            };
            self.yaw = wrap(last.yaw + turn.clamp(-0.184, 0.184));
            let (sn, cs) = sin_cos(self.yaw);
            let along = delta.x * sn + delta.y * cs;
            let travel = if self.climbing() {
                distance
            } else if distance > 0. {
                along * (distance / delta.length().max(0.000001))
            } else {
                0.
            };
            if travel != 0. {
                self.stride = (self.stride + travel / radius) % TAU;
                if self.stride < 0. {
                    self.stride += TAU;
                }
            }
            return;
        }
        if air {
            self.stride = (self.stride + distance * 4.3) % TAU;
            return;
        }
        if distance == 0. {
            // Settle the raised foot. On resuming from a long pause, don't
            // restore the stride that was in the air before the windup.
            self.steps.lift *= 0.77;
            self.steps.lead *= 0.77;
            if self.charge != 0 || self.yaw == last.yaw {
                return;
            }
        }
        let turn = wrap(self.yaw - last.yaw);
        // Keep a shorter lateral step under the hips. Wide spider stances
        // can cover more ground without crossing the supporting pair.
        let (reach, pivot) = match self.kind {
            5 => (0.306, 0.91),
            10 => (0.26, 0.64),
            6 => (0.22, 0.39),
            11 => (0.173, 0.28),
            12 | 13 => (0.184, 0.16),
            _ => (0.216, 0.16),
        };
        let forward = if pivot < 0.2 && distance > 0.00001 {
            let (sn, cs) = sin_cos(self.yaw);
            ((delta.x * sn + delta.y * cs) / distance).abs().min(1.)
        } else {
            1.
        };
        let width = if pivot < 0.2 {
            0.411 + 0.589 * forward
        } else {
            1.
        };
        let half = reach * width * (0.52 + 0.48 * drive);
        let progress = ((distance + pivot * turn.abs()) / (2. * half)).min(0.49);
        if progress == 0. {
            return;
        }
        let phase = step(self.stride);
        self.stride = (self.stride + PI * progress) % TAU;
        if self.climbing() || self.vz < 0. || last.vz != 0. {
            self.steps = Steps::default();
            return;
        }
        let s = &mut self.steps;
        let shift = Vec3::new(-delta.x, -delta.y, turn);
        let aim = delta * (half / (distance + pivot * turn.abs()).max(0.000001));
        // Follow the next foothold, limiting last-moment changes in the
        // swing. Include steering in the clock so an about-face replants.
        s.lead += (aim - s.lead) * (0.2 + progress * 1.6).min(1.);
        if phase + progress >= 1. {
            let fraction = (1. - phase) / progress;
            s.lift = s.stance + shift * fraction;
            s.stance = Vec3::new(s.lead.x, s.lead.y, 0.) + shift * (1. - fraction);
        } else {
            s.stance += shift;
        }
        // On a reversal or a snap turn, release the old hold before it
        // could wrench a knee backwards or shear the hip off its link.
        let limit = reach * 1.16;
        let extent = sqrt(s.stance.x * s.stance.x + s.stance.y * s.stance.y);
        if extent > limit {
            s.stance.x *= limit / extent;
            s.stance.y *= limit / extent;
        }
        let twist = (0.165 / pivot).min(0.647);
        // Limit magnitude directly. A clamp with runtime bounds pulls
        // floating-point panic formatting into the WebAssembly delivery.
        s.stance.z = s.stance.z.abs().min(twist).copysign(s.stance.z);
    }

    /// Return the local translation and yaw for the two groups. The stance
    /// cancels root movement. The swing is a cubic matched to ground speed
    /// at toe-off and landing, with the lift supplied by the leg solver.
    pub(crate) fn footprints(&self) -> [Vec3; 2] {
        let s = &self.steps;
        let t = step(self.stride);
        let ease = t * t * (3. - 2. * t);
        let lead = Vec3::new(s.lead.x, s.lead.y, 0.);
        let swing = s.lift * (1. - ease) + lead * (ease - 2. * t * (1. - t) * (1. - 2. * t));
        [s.stance, swing * (self.pace * 7.).min(1.)].map(|p| {
            let v = Vec2::new(p.x, p.y).rotate(self.yaw);
            Vec3::new(v.x, v.y, p.z)
        })
    }
}
