//! One colour per seat. Shape and text also carry direction and rescue state.
use super::*;
use crate::{Buddy, Team};

pub(super) const NAMES: [&str; exact_game_net::MAX_PLAYERS] = ["SOL", "TIDE", "GALE", "EMBER"];

// Prefer labels above the pin. Stagger only when two names would overlap.
#[derive(Default)]
pub(super) struct Labels {
    taken: [Option<[f32; 2]>; 2 * exact_game_net::MAX_PLAYERS - 1],
}

impl Labels {
    pub(super) fn avoid(&mut self, point: [f32; 2]) {
        if let Some(space) = self.taken.iter_mut().find(|v| v.is_none()) {
            *space = Some(point);
        }
    }

    pub(super) fn place(&mut self, [x, y]: [f32; 2], width: f32, bounds: [f32; 2]) -> f32 {
        let y = crate::render::limit(y, bounds[0], bounds[1]);
        for i in 0..=24 {
            let offset = ((i + 1) / 2) as f32 * if i % 2 == 0 { 32. } else { -32. };
            let u = y + offset;
            if u >= bounds[0]
                && u <= bounds[1]
                && self
                    .taken
                    .iter()
                    .flatten()
                    .all(|[px, py]| (px - x).abs() >= width || (py - u).abs() >= 30.)
            {
                self.avoid([x, u]);
                return u;
            }
        }
        y
    }
}

impl Buddy {
    pub(super) fn name(&self) -> &'static str {
        NAMES[self.slot]
    }
    pub(super) fn tint(&self) -> u32 {
        if self.runner.health == 0 {
            RED
        } else {
            [0xFFB240, 0x58F1DD, 0xDBACFF, 0xFF806C][self.slot]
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

    pub(super) fn teammates(&mut self, s: &State, aspect: f32, team: &Team) {
        let mut names = Labels::default();
        for (row, peer) in team.others().enumerate() {
            self.teammate(s, aspect, peer, row, &mut names);
        }

        // There can be several simultaneous rescues. The one this player
        // can affect takes priority over someone else's progress.
        let (slot, message) = if s.health == 0 {
            let Some(b) = team.watch() else { return };
            let text = if b.rescues_local && team.rescue[team.local] > 0 {
                format!("{} IS REVIVING YOU", b.name())
            } else {
                "DOWN   /   WAIT FOR HELP OR THE NEXT ROUND".into()
            };
            (team.local, text)
        } else {
            let Some(b) = team
                .others()
                .filter(|b| b.runner.health == 0)
                .min_by(|a, b| {
                    b.helping
                        .cmp(&a.helping)
                        .then_with(|| (team.rescue[a.slot] > 0).cmp(&(team.rescue[b.slot] > 0)))
                        .then_with(|| a.distance.total_cmp(&b.distance))
                })
            else {
                return;
            };
            let name = b.name();
            let text = if b.helping {
                format!("REVIVING {name}   /   STAY CLOSE")
            } else if team.rescue[b.slot] > 0 {
                format!("SQUAD REVIVING {name}")
            } else {
                format!("{name} DOWN   /   GET WITHIN 3 M")
            };
            (b.slot, text)
        };
        let progress = team.rescue[slot] as f32 / f32::from(crate::coop::REVIVE);
        let x = self.w * 0.5;
        let y = self.h * 0.63;
        let tint = if progress > 0. { GREEN } else { RED };
        self.panel([x - 251., y, 502., 56.], Some((9., tint)));
        self.fit(x, y + 9., 21., 445., WHITE, &message);
        self.meter([x - 219., y + 38., 438., 8.], progress, tint, 1);
    }

    fn teammate(&mut self, s: &State, aspect: f32, b: &Buddy, row: usize, names: &mut Labels) {
        let r = &b.runner;
        let p = r.body;
        let dx = p.x - s.body.x;
        let dy = p.y - s.body.y;
        let distance = b.distance;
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
        } + row as f32 * 44.;
        if s.health > 0 {
            let face = self.panel([30., y, 252., 41.], Some((6., colour)));
            let x = face.left_at(20.);
            self.fit(x + 39., y + 11., 18., 60., colour, b.name());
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
                let y = names.place([x, y], 124., [50., self.h - 184.]);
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
            let y = self.h * 0.48 + (row as f32 - 0.5) * 76.;
            self.mark(x, y, 38., INK, 1);
            for h in [-1., 1.] {
                self.line([x - side * 4., y + 9. * h], [x + side * 6., y], 4., colour);
            }
            self.slab(x - 31., y + 24., 62., 23., INK);
            self.fit(x, y + 28., 14., 51., WHITE, &meters);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stack_of_names_never_covers_the_local_map_marker() {
        for y in [25., 170., 379.] {
            let mut labels = Labels::default();
            let center = y - 12.;
            for x in [32., 33., 34., 35.] {
                labels.avoid([x, center]);
            }
            let placed: [f32; 3] =
                std::array::from_fn(|i| labels.place([32., y - 46. + i as f32], 98., [15., 382.]));
            for (i, top) in placed.iter().enumerate() {
                assert!((top - center).abs() >= 30.);
                assert!(placed[..i].iter().all(|other| (other - top).abs() >= 30.));
            }
        }
    }

    #[test]
    fn names_stay_separate_for_three_stacked_teammates_at_either_boundary() {
        for y in [-10., 20., 59., 361., 420.] {
            let mut labels = Labels::default();
            let placed: [f32; 3] =
                std::array::from_fn(|i| labels.place([40., y + 2. * i as f32], 124., [20., 380.]));
            for (i, &top) in placed.iter().enumerate() {
                assert!((20.0..=380.).contains(&top));
                assert!(placed[..i].iter().all(|other| (other - top).abs() >= 30.));
            }
        }
    }
}
