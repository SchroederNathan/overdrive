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
    // Ramparts sit on the 62 m boundary with four-metre projecting bases.
    // Leave room for the camera between the player and the nearest relief.
    const OUTER: f32 = 67.4;
    const INNER: f32 = 57.5;
    if court {
        let x = p.x.clamp(-INNER, INNER);
        let y = p.y.clamp(CENTRE[1] - INNER, CENTRE[1] + INNER);
        if p.x != x {
            p.vx = 0.;
        }
        if p.y != y {
            p.vy = 0.;
        }
        p.x = x;
        p.y = y;
    } else if p.x.abs() < OUTER && (p.y - 752.).abs() < OUTER {
        if p.x.abs() > (p.y - 752.).abs() {
            p.x = p.x.signum() * OUTER;
            p.vx = 0.;
        } else {
            p.y = 752. + (p.y - 752.).signum() * OUTER;
            p.vy = 0.;
        }
        p.tether = None;
    }
}

pub(crate) fn lane(slot: usize, count: usize) -> f32 {
    (slot as f32 - (count - 1) as f32 * 0.5) * 2.5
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
        self.gate_pose(0.);
        self.advance_gate(1);
    }
    pub(crate) fn gate_pose(&mut self, side: f32) {
        let t = self.gate as f32;
        if self.gate == 1 {
            self.return_at = [self.body.x, self.body.y, self.body.z, self.yaw, self.pitch];
            self.deploy = 0;
            self.cast = Default::default();
            self.flash = 999;
            self.reload = 0;
            self.inspect = 0;
            self.gloves = 0;
            self.punch = 0;
            self.punch_buffer = 0;
            self.queued_reload = false;
            self.ammo = self.capacity();
            self.recovery = 0;
            self.events |= 1 << 18;
        }
        if self.gate == 22 {
            self.place_at(side, 654., 18.);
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
        if self.gate == HANDOFF {
            self.body.roll = 0.;
            self.body.z = 18.;
            self.events |= 1024;
        }
    }
    pub(crate) fn advance_gate(&mut self, count: usize) {
        if self.gate == REVEAL {
            let players: [[f32; 3]; exact_game_net::MAX_PLAYERS] =
                std::array::from_fn(|i| [lane(i, count), 699., 18.]);
            self.horde.spawn_team(
                self.wave,
                &players[..count],
                self.seed.wrapping_add(self.wave),
                0.,
            );
        }
        self.gate = if self.gate == HANDOFF {
            0
        } else {
            self.gate + 1
        };
    }
    pub(crate) fn leave_court(&mut self) {
        let [x, y, z, yaw, pitch] = self.return_at;
        self.place_at(x, y, z.max(world::floor(x, y)));
        self.body.grounded = self.body.z <= world::floor(x, y) + 0.02;
        self.yaw = yaw;
        self.pitch = pitch;
        self.deploy = 0;
        self.cast = Default::default();
        self.events |= 64;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leave_room_for_the_sentinel_bases_on_both_sides_of_the_seal() {
        for side in [-1., 1.] {
            for inside in [true, false] {
                let mut p = Motion::default();
                p.x = side * if inside { 59. } else { 65. };
                p.y = 752.;
                confine(&mut p, inside);
                // The octagonal columns have a four-metre radius.
                assert!((p.x - side * 62.).abs() >= 4.25);
            }
        }
    }

    #[test]
    fn a_later_royal_round_carries_the_player_through_the_open_seal_and_back() {
        let mut s = State::run(16, 7);
        s.gate = 1;
        s.wait = 0;
        s.wave = 60;
        s.yaw = 1.25;
        let from = s.eye();
        for _ in 0..HANDOFF {
            s.cross_gate();
            if (s.body.y - 690.).abs() < 4. {
                assert!(aperture(s.gate as f32) > 0.92);
            }
            if s.gate != 0 && s.gate <= REVEAL {
                assert_eq!(s.horde.remaining(), 0);
            }
        }
        assert_eq!(s.horde.bots[0].kind, 14);
        assert!(s.in_court());
        s.wait = 65;
        s.leave_court();
        assert!(!s.in_court());
        assert_eq!(s.eye(), from);
        assert_eq!(s.yaw, 1.25);
    }
}
