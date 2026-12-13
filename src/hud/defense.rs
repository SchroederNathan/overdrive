//! Defense uses paired health and shield rows, with one service on each.
//! At rank I, keep today's benefit visible alongside the upgrade preview.
use super::*;
use crate::build::defense::*;

impl Hud<'_> {
    pub(super) fn defense_card(
        &mut self,
        s: &State,
        slot: usize,
        [x, y, w, h]: [f32; 4],
        hover: bool,
        narrow: bool,
    ) {
        let card = s.offer(slot);
        let service = card.tag == "SERVICE";
        let hp = slot < 4;
        let tint = if hp { GREEN } else { CYAN };
        let rank = if service { 0 } else { s.defense.rank[card.id] };
        let available = matches!(card.status, "INSTALL" | "BUY" | "UPGRADE");
        let edge = if hover {
            WHITE
        } else if rank > 0 {
            tint
        } else {
            STEEL
        };
        let border = if hover || rank > 0 { 3. } else { 2. };
        let mid = x + w * 0.5;
        let top = if narrow { 59. } else { 80. };
        let fill = if service { GOLD } else { tint };
        self.shape([x + 4., y + 6., w, h], INK, 1., 0, 0.);
        self.shape(
            [x - border, y - border, w + 2. * border, h + 2. * border],
            edge,
            1.,
            0,
            0.,
        );
        self.shape([x, y, w, h], NAVY, 1., 0, 0.);
        self.shape(
            [x, y, w, top],
            fill,
            if !available && rank == 0 { 0.43 } else { 0.89 },
            7,
            0.,
        );
        self.slab(x + 5., y + 5., 27., 25., INK);
        self.centered(x + 18., y + 8., 18., WHITE, &(slot + 1).to_string());
        let (pulse, _) = sin_cos(s.shop.age as f32 * 0.067 + slot as f32);
        self.defense_badge(
            slot,
            x + 66.,
            y + 0.5 * top,
            if narrow { 0.73 } else { 1. },
            fill,
            pulse,
        );
        let title = x + (w + 92.) * 0.5;
        self.fit(
            title,
            y + if narrow { 6. } else { 12. },
            26.,
            w - 123.,
            WHITE,
            card.name,
        );
        let category = match (service, rank, hp) {
            (true, ..) => "SERVICE",
            (_, 1, _) => "RANK I",
            (_, 2, _) => "RANK II",
            (_, _, true) => "HEALING",
            _ => "SHIELD",
        };
        let label_y = y + top - if narrow { 25. } else { 34. };
        self.slab(title - 56., label_y, 112., 22., INK);
        self.fit(title, label_y + 3., 16., 97., fill, category);

        let line = if narrow { 23. } else { 26. };
        let first = y + top + if narrow { 7. } else { 12. };
        let trigger = if service {
            "Once per round"
        } else if card.id == DYNAMO && rank == 0 {
            "Start at 18. Avoid hits for 3s"
        } else {
            card.tag
        };
        let effect = if rank == 1 {
            MODULES[card.id].effect[0]
        } else {
            card.detail
        };
        let upgradable = rank == 1;
        let offset = if upgradable { 0. } else { line * 0.36 };
        self.fit(mid, first + offset, 19., w - 23., COOL, trigger);
        self.fit(
            mid,
            first + line + offset,
            20.,
            w - 22.,
            if available || rank > 0 { WHITE } else { COOL },
            effect,
        );
        if upgradable {
            self.fit(
                mid,
                first + line * 2.,
                17.,
                w - 19.,
                tint,
                &format!("II   {}", card.detail),
            );
        }
        let action = if available {
            format!("{}    {} CR", card.status, card.price)
        } else {
            card.status.to_string()
        };
        let color = if !available {
            INK
        } else if hover {
            WHITE
        } else if card.price > s.credits {
            STEEL
        } else if rank != 0 {
            tint
        } else {
            GOLD
        };
        let ink = if color == INK && rank > 0 {
            tint
        } else if color == INK {
            COOL
        } else if color == STEEL {
            WHITE
        } else {
            INK
        };
        self.slab(x + 12., y + h - 43., w - 24., 34., color);
        self.fit(mid, y + h - 35., 18., w - 54., ink, &action);
    }

    fn defense_badge(&mut self, slot: usize, x: f32, y: f32, k: f32, tint: u32, pulse: f32) {
        let at = |u, v| [x + k * u, y + k * v];
        let stroke = |hud: &mut Self, a: [f32; 2], b: [f32; 2], width, color| {
            hud.line(at(a[0], a[1]), at(b[0], b[1]), k * width, color);
        };
        self.mark(x + 1., y + 3., 70. * k, INK, 2);
        self.mark(x, y, 72. * k, WHITE, 2);
        self.mark(x, y, 65. * k, INK, 2);
        match slot {
            0 => {
                // Cross with a pair of rising sparks.
                let arm = 11. + pulse;
                stroke(self, [-arm, 0.], [arm, 0.], 8., tint);
                stroke(self, [0., -arm], [0., arm], 8., WHITE);
                self.mark(x, y - 18. * k, 6. * k, tint, 2);
                self.mark(x, y + 18. * k, 6. * k, tint, 2);
            }
            1 => {
                let peak = 11. + pulse * 2.;
                let path = [
                    [-20., 1.],
                    [-9., 1.],
                    [-4., -peak],
                    [3., peak],
                    [9., -1.],
                    [20., -1.],
                ];
                for (i, w) in path.windows(2).enumerate() {
                    stroke(self, w[0], w[1], 4.6, if i == 2 { WHITE } else { tint });
                }
            }
            2 => {
                for side in [-1., 1.] {
                    self.mark(x + 6. * side * k, y - 4. * k, (13. + pulse) * k, tint, 1);
                    stroke(self, [side * 8., -3.], [0., 7.], 10., tint);
                }
                for i in -1..=1 {
                    self.mark(
                        x + 7. * i as f32 * k,
                        y + (17. - 4. * (i as f32).abs()) * k,
                        5. * k,
                        WHITE,
                        2,
                    );
                }
            }
            3 => {
                self.shape([x - 16. * k, y - 9. * k, 32. * k, 20. * k], tint, 1., 0, 0.);
                self.shape([x - 8. * k, y - 13. * k, 16. * k, 4. * k], WHITE, 1., 0, 0.);
                stroke(self, [-7., 1.], [7., 1.], 5., INK);
                stroke(self, [0., -6.], [0., 8.], 5., INK);
            }
            4 => {
                self.mark(x, y, 32. * k, tint, 4);
                self.bolt(x, y, WHITE, 0.33 * k);
                for side in [-1., 1.] {
                    self.mark(x + side * (20. + pulse) * k, y, 7. * k, WHITE, 2);
                }
            }
            5 => {
                self.bolt(x, y, WHITE, k * 0.55);
                for side in [-1., 1.] {
                    stroke(self, [side * 18., -6.], [side * 13., 1.], 4., tint);
                    stroke(self, [side * 13., -1.], [side * 18., 6.], 4., tint);
                }
            }
            6 | 7 => {
                for sign in [-1., 1.] {
                    let path = [[0., -16.], [sign * 14., -9.], [sign * 11., 5.], [0., 17.]];
                    for (i, w) in path.windows(2).enumerate() {
                        stroke(self, w[0], w[1], 4.6, if i == 2 { tint } else { WHITE });
                    }
                }
                if slot == 6 {
                    stroke(self, [0., -8.], [0., 1.], 4., tint);
                    self.mark(x, y + 6. * k, 4.8 * k, tint, 1);
                } else {
                    self.mark(x, y, 13. * k, CYAN, 2);
                }
            }
            _ => unreachable!(),
        }
    }
}
