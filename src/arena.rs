//! The Hollow Court is part of the kilometre. Its only entrance is the moving
//! seal. A round transition carries the player through it and back to their run.
use crate::{motion::Motion, world, State};
use exact_game_core::math::sin;

pub const CENTRE: [f32; 2] = [0., 752.];
pub const REVEAL: u32 = 242;
pub const HANDOFF: u32 = 350;

pub fn royal(wave: u32) -> bool {
    wave != 0 && wave.is_multiple_of(30)
}

pub fn ease(t: f32, a: f32, b: f32) -> f32 {
    let f = ((t - a) / (b - a)).clamp(0., 1.);
    f * f * (3. - 2. * f)
}

pub fn aperture(t: f32) -> f32 {
    let open = 0.044 * ease(t, 77., 94.) + 0.956 * ease(t, 103., 222.);
    open * (1. - ease(t, 290., 343.))
}

pub fn confine(p: &mut Motion, court: bool) {
    if court {
        let x = p.x.clamp(-59.5, 59.5);
        let y = p.y.clamp(692.5, 811.5);
        if p.x != x {
            p.vx = 0.;
        }
        if p.y != y {
            p.vy = 0.;
        }
        p.x = x;
        p.y = y;
    } else if p.x.abs() < 64.4 && (p.y - 752.).abs() < 64.4 {
        if p.x.abs() > (p.y - 752.).abs() {
            p.x = p.x.signum() * 64.4;
            p.vx = 0.;
        } else {
            p.y = 752. + (p.y - 752.).signum() * 64.4;
            p.vy = 0.;
        }
        p.tether = None;
    }
}

impl State {
    pub fn in_court(&self) -> bool {
        royal(self.wave) && self.gate == 0 && (self.wait == 0 || self.wait > 65)
    }

    pub(crate) fn place_at(&mut self, x: f32, y: f32, z: f32) {
        self.body = Motion::default();
        self.body.x = x;
        self.body.y = y;
        self.body.z = z;
        self.yaw = 0.;
        self.pitch = 0.;
        self.sway_x = 0.;
        self.sway_y = 0.;
        self.walk = 0.;
        self.stride = 0.;
    }

    // Rail the eye through the opening. No enemy thinks, attacks or takes
    // damage during the reveal. All timing, including the exit, is saved.
    pub(crate) fn cross_gate(&mut self) {
        let t = self.gate as f32;
        if self.gate == 1 {
            self.return_at = [self.body.x, self.body.y, self.body.z, self.yaw, self.pitch];
            self.deploy = 0;
            self.flash = 999;
            self.reload = 0;
            self.inspect = 0;
            self.gloves = 0;
            self.ammo = self.capacity();
            self.recovery = 0;
            self.events |= 1 << 18;
        }
        if self.gate == 22 {
            self.place_at(0., 654., 18.);
        }
        if self.gate >= 22 {
            let push = ease(t, 143., 297.);
            let shock = (1. - ease(t, 103., 137.)) * ease(t, 76., 94.)
                + (1. - ease(t, 340., 350.)) * ease(t, 330., 340.);
            self.body.y = 654. + 45. * push;
            self.body.z = 18. + 0.065 * shock * sin(t * 2.3);
            self.body.roll = 0.009 * shock * sin(t * 1.64);
            self.pitch = 0.23 + 0.125 * ease(t, 22., 97.) - 0.19 * ease(t, 110., 246.)
                + 0.032 * ease(t, 265., 349.);
        }
        if self.gate == REVEAL {
            self.horde.spawn(
                self.wave,
                [0., 699., 18.],
                self.seed.wrapping_add(self.wave),
            );
        }
        if self.gate == HANDOFF {
            self.gate = 0;
            self.body.roll = 0.;
            self.body.z = 18.;
            self.events |= 1024;
        } else {
            self.gate += 1;
        }
    }
    pub(crate) fn leave_court(&mut self) {
        let [x, y, z, yaw, pitch] = self.return_at;
        self.place_at(x, y, z.max(world::floor(x, y)));
        self.body.grounded = self.body.z <= world::floor(x, y) + 0.02;
        self.yaw = yaw;
        self.pitch = pitch;
        self.deploy = 0;
        self.events |= 64;
    }
}
