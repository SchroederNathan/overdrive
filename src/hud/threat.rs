//! One sightline and one countdown, even when a whole pack is charging.
use super::*;

fn bearing(s: &State, b: &crate::enemies::Bot) -> f32 {
    atan2(b.x - s.body.x, b.y - s.body.y) - s.yaw
}

impl Hud<'_> {
    pub(super) fn threat(&mut self, s: &State) {
        let Some(b) = s.horde.incoming(&s.body) else {
            return;
        };
        let remaining = b.charge as f32 / 36.;
        let angle = bearing(s, b);
        let (u, v) = sin_cos(angle);
        let cx = self.w * 0.5;
        let cy = self.h * 0.5;
        let r = 83. + 33. * remaining;
        let at = |side: f32, depth: f32| [cx + u * depth + v * side, cy - v * depth + u * side];
        let urgency = if b.charge > 14 { GOLD } else { RED };
        // Two wings close onto a fixed arrowhead. Each one loses one notch
        // every tenth of a second, so timing stays readable without colour.
        for side in [-1., 1.] {
            let a = at(0., r + 9.);
            let c = at(13. * side, r - 2.);
            self.line(a, c, 10., INK);
            self.line(a, c, 5., urgency);
            let point = |i: f32| {
                let (x, y) = sin_cos(angle + side * i * 0.095);
                [cx + x * (r - 8.), cy - y * (r - 8.)]
            };
            for n in 0..6 {
                let j = n as f32 + 0.13;
                self.line(point(j - 0.13), point(j + 0.87), 9., INK);
                self.line(
                    point(j),
                    point(j + 0.71),
                    4.,
                    if b.charge > n * 6 { urgency } else { STEEL },
                );
            }
        }
        // Give the first pack a short tutorial. Leave later rounds and
        // boss instructions to the arrow alone.
        if s.wave == 1 && !s.body.dodging() {
            let hint = if u32::from(s.body.dodge_cooldown) < b.charge {
                "DODGE"
            } else {
                "MOVE"
            };
            let label = format!("{}   0.{}S", hint, b.charge.div_ceil(6));
            let w = width(18., &label) + 36.;
            self.slab(cx - w * 0.5, cy + 143., w, 32., INK);
            self.centered(cx, cy + 150., 18., urgency, &label);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn warnings_point_at_the_source_even_when_facing_away() {
        let mut s = State::default();
        s.wave = 1;
        for (x, y, sn, cs) in [
            (0., -5., 0., -1.),
            (5., 0., 1., 0.),
            (-5., 0., -1., 0.),
            (0., 5., 0., 1.),
        ] {
            let mut b = crate::enemies::Bot::default();
            b.kind = 2;
            b.x = x;
            b.y = y;
            b.z = world::floor(x, y);
            b.aim = [0., 0., 1.];
            b.hp = 1;
            b.charge = 32;
            for turn in [0., TAU * 0.25, TAU * 0.5, TAU * 0.75] {
                s.yaw = turn;
                let (u, v) = sin_cos(bearing(&s, &b) + turn);
                assert!((u - sn).abs() < 0.001 && (v - cs).abs() < 0.001);
            }
            s.horde.bots[0] = b;
            let count = |s: &State| {
                let mut items = Vec::new();
                Hud {
                    buddy: None,
                    items: &mut items,
                    w: 760.,
                    h: 900.,
                    scale: 1.,
                    origin: [0.; 2],
                }
                .threat(s);
                items.len()
            };
            let arms = count(&s);
            assert!((30..=48).contains(&arms));
            s.horde.bots.fill(b);
            assert_eq!(count(&s), arms);
            s.horde.bots.fill(Default::default());
            assert_eq!(count(&s), 0);
        }
    }
}
