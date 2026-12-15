//! One colour per seat. Shape and text also carry direction and rescue state.
use super::*;
use crate::Buddy;

impl Buddy {
    pub(super) fn name(&self) -> &'static str {
        ["SOL", "TIDE"][self.slot]
    }
    pub(super) fn tint(&self) -> u32 {
        if self.runner.health == 0 {
            RED
        } else {
            [0xFFB240, 0x58F1DD][self.slot]
        }
    }
}

impl Hud<'_> {
    pub(super) fn friend_pin(&mut self, b: &Buddy, [x, y]: [f32; 2], size: f32) {
        self.mark(x, y, size + 4., INK, 2);
        self.mark(x, y, size, b.tint(), 2);
        if b.runner.health == 0 {
            let r = size * 0.24;
            self.line([x - r, y], [x + r, y], 3., WHITE);
            self.line([x, y - r], [x, y + r], 3., WHITE);
        }
    }

    pub(super) fn teammate(&mut self, s: &State, aspect: f32, b: &Buddy) {
        let r = &b.runner;
        let p = r.body;
        let dx = p.x - s.body.x;
        let dy = p.y - s.body.y;
        let dz = p.z - s.body.z;
        let distance = (dx * dx + dy * dy + dz * dz).sqrt();
        let meters = format!("{} M", distance.round() as u32);
        let colour = b.tint();
        let down = r.health == 0;
        let title = if down {
            "DOWN"
        } else if r.choosing {
            "BUILD"
        } else if r.map {
            "MAP"
        } else {
            &meters
        };
        let compact = self.w < 1060. && s.horde.bots.iter().any(|bot| bot.kind >= 12 && bot.hp > 0);
        let y = if compact {
            285.
        } else if TOUCH {
            193.
        } else {
            170.
        };
        if s.health > 0 {
            let face = self.panel([30., y, 252., 41.], Some((6., colour)));
            let x = face.left_at(20.);
            self.label(x + 16., y + 11., 18., colour, b.name());
            self.meter(
                [x + 75., y + 14., 87., 12.],
                r.health as f32 / 100.,
                colour,
                4,
            );
            self.fit(x + 202., y + 12., 16., 66., WHITE, title);
        }
        let head = project(s, aspect, [p.x, p.y, p.z + if down { 1.2 } else { 2.06 }]);
        if let Some([u, v]) = head {
            let x = crate::render::limit(u / self.scale, 71., self.w - 71.);
            let y = crate::render::limit(v / self.scale - 34., 45., self.h - 184.);
            let label = format!("{}   {}", b.name(), meters);
            // The reticle and bottom-of-screen controls always take precedence.
            if distance > 0.7 && (y - self.h * 0.5).abs() < self.h * 0.36 {
                self.slab(x - 60., y, 120., 26., INK);
                self.fit(x, y + 5., 16., 102., colour, &label);
                for side in [-1., 1.] {
                    self.line([x + side * 8., y + 29.], [x, y + 36.], 6., INK);
                    self.line([x + side * 8., y + 29.], [x, y + 36.], 3., colour);
                }
            }
        } else if distance > 0.72 {
            let (sn, cs) = sin_cos(s.yaw);
            let side = if cs * dx - sn * dy < 0. { -1. } else { 1. };
            let x = self.w * 0.5 + side * (self.w * 0.5 - 32.);
            let y = self.h * 0.48;
            self.mark(x, y, 38., INK, 1);
            for h in [-1., 1.] {
                self.line([x - side * 4., y + 9. * h], [x + side * 6., y], 4., colour);
            }
            self.slab(x - 31., y + 24., 62., 23., INK);
            self.fit(x, y + 28., 14., 51., WHITE, &meters);
        }
        if down || s.health == 0 {
            let name = b.name();
            let progress = b.rescue as f32 / f32::from(crate::coop::REVIVE);
            let message = match (down, b.rescue > 0) {
                (true, true) => format!("REVIVING {name}   /   STAY CLOSE"),
                (true, false) => format!("{name} DOWN   /   GET WITHIN 3 M"),
                (false, true) => format!("{name} IS REVIVING YOU"),
                (false, false) => format!("DOWN   /   WAIT FOR {name} OR THE NEXT ROUND"),
            };
            let x = self.w * 0.5;
            let y = self.h * 0.63;
            let tint = if progress > 0. { GREEN } else { RED };
            self.panel([x - 251., y, 502., 56.], Some((9., tint)));
            self.fit(x, y + 9., 21., 445., WHITE, &message);
            self.meter([x - 219., y + 38., 438., 8.], progress, tint, 1);
        }
    }
}
