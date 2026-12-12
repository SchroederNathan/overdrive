//! The silhouettes are built from ink, enamel and a single specular colour.
//! Each motif is centred in the same 140-unit print area.
use super::*;

const HOT: u32 = 0xFF7136;
const LIME: u32 = 0xBCEB46;

pub(super) fn accent(tab: u8, item: usize) -> u32 {
    match tab {
        1 => [GOLD, CYAN, HOT, VIOLET][item],
        2 => [GOLD, VIOLET, HOT, CYAN][item],
        _ => [
            CYAN, LIME, HOT, GOLD, CYAN, HOT, CYAN, LIME, VIOLET, HOT, GOLD, LIME, GOLD, CYAN, HOT,
            VIOLET, LIME, GOLD, LIME, CYAN, HOT,
        ][item],
    }
}

impl Hud<'_> {
    pub(super) fn illustration(&mut self, tab: u8, item: usize, x: f32, y: f32, age: f32) {
        let tint = accent(tab, item);
        let (wave, tilt) = sin_cos(age * 0.044 + item as f32);
        let y = y + 2.8 * wave;
        if tab == 1 {
            self.emitter(x, y, tint, item, tilt);
            return;
        }
        // Brisk cel-shaded satellite accents. The orbit tilts without
        // changing the recognisable outline of the item itself.
        for sign in [-1., 1.] {
            let [a, b] = [x + sign * (82. + 3. * wave), y - sign * (26. + 5. * tilt)];
            self.mark(a, b, 22., INK, 2);
            self.mark(a, b, 14., WHITE, 2);
            self.mark(x + sign * 73., y + sign * (37. - 3. * tilt), 10., tint, 2);
        }
        if tab == 2 {
            self.core(x, y, tint, item, age);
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

    fn core(&mut self, x: f32, y: f32, tint: u32, item: usize, age: f32) {
        let (u, v) = sin_cos(age * 0.041);
        match item {
            1 => {
                self.mark(x, y, 107., INK, 1);
                self.mark(x, y, 96., tint, 4);
                self.mark(x, y, 65., NAVY, 1);
                self.mark(x, y, 41., INK, 1);
                // Two broken ellipses read as a tilted accretion disc.
                for direction in [1., -1.] {
                    let a = -0.37 + u * 0.15;
                    self.shape([x - 74., y - 16., 148., 32.], tint, 1., 4, a);
                    self.line(
                        [x + direction * 27., y - direction * 11.],
                        [x + direction * 74., y - direction * 25.],
                        4.,
                        WHITE,
                    );
                }
                self.mark(x + 65. * u, y + 18. * v - 23. * u, 11., WHITE, 2);
            }
            2 => {
                for (u, v, length) in [(-26., -14., 41.), (-7., -26., 67.), (16., -7., 54.)] {
                    self.shape(
                        [x + u - 10., y + v - length * 0.5, 22., length],
                        INK,
                        1.,
                        0,
                        0.26,
                    );
                    self.shape(
                        [x + u - 5., y + v - length * 0.42, 13., length * 0.87],
                        tint,
                        1.,
                        0,
                        0.26,
                    );
                }
                self.mark(x, y + 10., 96., INK, 1);
                self.mark(x, y + 10., 77., tint, 1);
                self.mark(x, y + 9., 63., 0xFFD04C, 5);
                self.mark(x, y + 10., 35., WHITE, 2);
                self.mark(x + 40., y - 35. + 6. * v, 17., WHITE, 2);
                self.mark(x - 41., y - 46. + 4. * u, 9., GOLD, 2);
            }
            _ => {
                self.mark(x, y, 135., INK, 5);
                self.mark(x, y, 109., tint, 5);
                self.mark(x, y, 81., INK, 1);
                self.bolt(x, y, WHITE, 1.);
                for i in 0..3 {
                    let (a, b) = sin_cos(age * 0.042 + i as f32 * TAU / 3.);
                    self.mark(x + a * 63., y + b * 58., 17., INK, 1);
                    self.mark(x + a * 63., y + b * 58., 10., WHITE, 1);
                }
            }
        }
    }

    fn emitter(&mut self, x: f32, y: f32, tint: u32, item: usize, tilt: f32) {
        // Chunky silhouettes and exposed luminous cells echo the in-game kit.
        let angle = -0.21 + tilt * 0.022;
        let (u, v) = sin_cos(angle);
        let mut plate = |dx: f32, dy: f32, w: f32, h: f32, color: u32, extra: f32| {
            self.shape(
                [
                    x + dx * v - dy * u - w * 0.5,
                    y + dx * u + dy * v - h * 0.5,
                    w,
                    h,
                ],
                color,
                1.,
                0,
                angle + extra,
            );
        };
        let span = [0., 134., 111., 156.][item];
        plate(-39., 31., 25., 48., INK, 0.35);
        plate(-39., 31., 12., 34., STEEL, 0.35);
        plate(-62., -2., 59., 35., INK, 0.);
        plate(-68., -3., 32., 20., STEEL, 0.);
        plate(64., -5., 72., 28., INK, 0.);
        plate(77., -5., 33., 13., tint, 0.);
        plate(91., -5., 11., 30., INK, 0.);
        if item == 3 {
            plate(-3., -33., 49., 19., INK, 0.);
            plate(14., -33., 12., 25., INK, 0.);
            plate(15., -33., 5., 16., tint, 0.);
        }
        if item == 2 {
            plate(21., 18., 53., 35., INK, 0.);
            plate(21., 18., 40., 25., HOT, 0.);
        }
        plate(0., -4., span, 52., INK, 0.);
        plate(-2., -6., span - 14., 33., STEEL, 0.);
        plate(8., -8., span - 37., 28., tint, 0.);
        plate(8., -19., span - 37., 4., WHITE, 0.);
        for j in 0..3 {
            plate(-20. + 10. * j as f32, -4., 6., 16., INK, 0.23);
        }
        plate(27., -6., 20., 18., INK, 0.);
        plate(27., -6., 10., 9., WHITE, 0.);
        plate(-52., -6., 9., 16., INK, 0.);
    }
}
