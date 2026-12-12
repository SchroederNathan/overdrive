//! Animated mod and service emblems share a print area with the six
//! cel-shaded gear illustrations baked by art/store.py.
use super::*;

const HOT: u32 = 0xFF7136;
const LIME: u32 = 0xBCEB46;

pub(super) fn accent(tab: u8, item: usize) -> u32 {
    match tab {
        1 => [GOLD, CYAN, HOT, VIOLET, 0xFF5966, 0xFBA45A, 0x72F4ED, GOLD][item],
        2 => [GOLD, VIOLET, HOT, CYAN][item],
        _ => [
            CYAN, LIME, HOT, GOLD, CYAN, HOT, CYAN, LIME, VIOLET, HOT, GOLD, LIME, GOLD, CYAN, HOT,
            VIOLET, LIME, GOLD, LIME, CYAN, HOT,
        ][item],
    }
}

impl Hud<'_> {
    pub(super) fn illustration(
        &mut self,
        tab: u8,
        item: usize,
        x: f32,
        y: f32,
        age: f32,
        narrow: bool,
    ) {
        let tint = accent(tab, item);
        let (wave, tilt) = sin_cos(age * 0.044 + item as f32);
        let y = y + 2.8 * wave;
        let (span, size) = match (tab, narrow) {
            (0, _) => (82., 22.),
            (_, true) => (92., 14.),
            (_, false) => (162., 22.),
        };
        // Brisk cel-shaded satellite accents. The orbit tilts without
        // changing the recognisable outline of the item itself.
        for sign in [-1., 1.] {
            let [a, b] = [x + sign * (span + 3. * wave), y - sign * (26. + 5. * tilt)];
            self.mark(a, b, size, INK, 2);
            self.mark(a, b, size * 0.64, WHITE, 2);
            self.mark(
                x + sign * (span - 9.),
                y + sign * (37. - 3. * tilt),
                10.,
                tint,
                2,
            );
        }
        if tab != 0 {
            // The first row of the atlas is the arsenal, the second powers.
            let glyph = 10 + u32::from(tab - 1) * 3 + item as u32 - 1;
            let w = if narrow { 199. } else { 314. };
            self.shape(
                [x - w * 0.5, y - w * 0.25, w, w * 0.5],
                WHITE,
                1.,
                glyph,
                0.,
            );
            return;
        }
        self.mark(x + 1., y + 7., 133., INK, 2);
        self.mark(x, y, 134., WHITE, 2);
        self.mark(x, y, 125., INK, 2);
        self.mark(x, y, 106., tint, 6);
        let plus = |h: &mut Self| {
            h.line([x - 19., y], [x + 19., y], 12., WHITE);
            h.line([x, y - 19.], [x, y + 19.], 12., WHITE);
        };
        match item {
            0 | 5 | 10 => {
                let dy = if item == 5 { -1. } else { 1. };
                for (i, t) in [-7., 10.].into_iter().enumerate() {
                    for sign in [-1., 1.] {
                        self.line(
                            [x, y + dy * (t - 9.)],
                            [x + sign * 18., y + dy * (t + 4.)],
                            9.,
                            if i == 0 { WHITE } else { tint },
                        );
                    }
                }
                if item == 10 {
                    self.mark(x, y + 29., 10., WHITE, 2);
                    self.mark(x, y - 29., 10., WHITE, 2);
                }
                if item == 5 {
                    self.line([x - 11., y + 26.], [x + 11., y + 26.], 5., WHITE);
                }
            }
            1 | 16 => {
                for sign in [-1., 1.] {
                    self.mark(x + sign * 10., y - 9., 24., tint, 1);
                    self.line([x + sign * 14., y - 7.], [x, y + 11.], 18., tint);
                }
                self.mark(x, y + 22., 10., WHITE, 2);
                if item == 16 {
                    self.line([x - 12., y - 6.], [x + 12., y - 6.], 5., WHITE);
                    self.line([x, y - 16.], [x, y + 5.], 5., WHITE);
                }
            }
            2 | 7 | 14 => {
                for (i, t) in [-16., 0., 16.].into_iter().enumerate() {
                    self.shape(
                        [x + t - 5., y - 17., 10., 34.],
                        if i == 2 { WHITE } else { tint },
                        1.,
                        0,
                        0.39,
                    );
                }
                if item == 14 {
                    self.line([x - 12., y + 24.], [x + 11., y + 24.], 5., WHITE);
                }
                if item == 7 {
                    self.line([x - 12., y - 24.], [x + 11., y - 24.], 5., WHITE);
                }
            }
            3 | 8 | 15 | 20 => {
                self.bolt(x, y, WHITE, 0.72);
                if item == 8 {
                    self.mark(x, y, 59., tint, 4);
                }
                if item == 15 {
                    self.mark(x + 21., y - 13., 15., tint, 4);
                    self.mark(x - 21., y + 13., 15., tint, 4);
                }
                if item == 20 {
                    self.mark(x + 24., y, 10., tint, 2);
                    self.mark(x - 24., y, 10., tint, 2);
                }
            }
            4 | 19 => {
                for side in [-1., 1.] {
                    self.line([x, y - 16.], [x + side * 17., y - 10.], 8., WHITE);
                    self.line(
                        [x + side * 17., y - 12.],
                        [x + side * 13., y + 9.],
                        8.,
                        WHITE,
                    );
                    self.line([x + side * 13., y + 6.], [x, y + 21.], 8., tint);
                }
                self.mark(
                    x,
                    y,
                    if item == 4 { 17. } else { 11. },
                    tint,
                    if item == 4 { 2 } else { 1 },
                );
            }
            6 | 9 | 13 => {
                let count = if item == 6 { 6 } else { 8 };
                for n in 0..count {
                    let (a, b) = sin_cos(n as f32 * TAU / count as f32);
                    let inner = if item == 13 { 12. } else { 0. };
                    self.line(
                        [x + a * inner, y + b * inner],
                        [x + a * 23., y + b * 23.],
                        5.,
                        tint,
                    );
                    self.mark(x + a * 23., y + b * 23., 9., WHITE, 2);
                }
                if item != 6 {
                    self.mark(x, y, if item == 9 { 28. } else { 10. }, WHITE, 2);
                }
            }
            11 | 18 => {
                plus(self);
                if item == 11 {
                    self.mark(x, y, 60., tint, 4);
                }
            }
            _ => {
                self.mark(x, y, 51., tint, 4);
                self.centered(x, y - 12., 24., WHITE, if item == 17 { "$" } else { "2X" });
            }
        }
    }

    fn bolt(&mut self, x: f32, y: f32, color: u32, k: f32) {
        for (u, v, a, b) in [
            (15., -32., -15., 2.),
            (-19., 1., 18., -1.),
            (15., -3., -12., 31.),
        ] {
            self.line(
                [x + u * k, y + v * k],
                [x + a * k, y + b * k],
                12. * k,
                color,
            );
        }
    }
}
