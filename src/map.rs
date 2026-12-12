//! North-up survey of the playable kilometre. The route, terrain profiles,
//! cache pins and player marker all use the gameplay coordinate system.
use super::*;
use exact_game_core::math::floor;

const LAND: [u32; 4] = [0x28534E, 0x274A67, 0x663F37, 0x41395E];
const ACCENT: [u32; 4] = [0x88F2BE, 0x8BCDF7, 0xFFAA75, 0xCEA9FC];
const WATER: u32 = 0x2AC2E5;

#[derive(Clone, Copy)]
struct Chart {
    left: f32,
    top: f32,
    side: f32,
}

impl Chart {
    fn pin(self, [x, y]: [f32; 2]) -> [f32; 2] {
        [
            self.left + (x + 500.) * self.side / 1000.,
            self.top + (860. - y) * self.side / 1000.,
        ]
    }
}

impl Hud<'_> {
    pub(super) fn map(&mut self, s: &State) {
        // Leave the last 100 units clear for touch buttons in landscape.
        let stacked = self.w < 980.;
        let side = if stacked {
            (self.h - 345.).min(self.w - 70.)
        } else {
            (self.w - 425.).min(638.)
        };
        let span = if stacked { side } else { side + 406. };
        let left = (self.w - span) * 0.5;
        let top = (self.h - side - if stacked { 155. } else { 35. }) * 0.5;
        let chart = Chart { left, top, side };
        self.shape([0., 0., self.w, self.h], INK, 0.83, 0, 0.);
        self.label(left, top - 69., 45., WHITE, "BASIN MAP");
        self.tag(left + span - 80., top - 61., GOLD, "M   CLOSE MAP");
        if !stacked {
            self.label(left + 288., top - 43., 17., COOL, "RUN PAUSED");
        }
        self.terrain(chart);
        self.route(chart, s);
        self.pins(chart, s);
        self.key(chart);
        if stacked {
            self.journal(left, top + side + 58., side, 188., s, true);
        } else {
            self.journal(left + side + 25., top, 381., side, s, false);
        }
    }

    fn terrain(&mut self, c: Chart) {
        let Chart { left, top, side } = c;
        let unit = side / 1000.;
        self.shape(
            [left - 7., top - 7., side + 14., side + 14.],
            INK,
            1.,
            0,
            0.,
        );
        self.shape([left - 2., top - 2., side + 4., side + 4.], COOL, 1., 0, 0.);

        // Find each border from the same sector function used by the world.
        // A few columns of fill and a connected line follow the winding passes.
        self.shape([left, top, side, side], LAND[0], 1., 0, 0.);
        const COLUMNS: usize = 18;
        for (sector, &color) in LAND.iter().enumerate().skip(1) {
            let mut prev: Option<[f32; 2]> = None;
            for i in 0..=COLUMNS {
                let x = -500. + 1000. * i as f32 / COLUMNS as f32;
                let (mut lo, mut hi) = (-140., 860.);
                for _ in 0..9 {
                    let y = (lo + hi) * 0.5;
                    if world::sector(x, y) < sector {
                        lo = y;
                    } else {
                        hi = y;
                    }
                }
                let [u, v] = c.pin([x, hi]);
                if let Some([a, b]) = prev {
                    self.shape([a, top, u - a + 0.3, (v + b) * 0.5 - top], color, 1., 0, 0.);
                    self.line([a - 0.6, b], [u + 0.6, v], 8., INK);
                }
                prev = Some([u, v]);
            }
        }
        // Sample the outcrops across the entire basin. A capped stride
        // keeps the marker budget independent of the number of rock meshes.
        let peaks = world::blocks().iter().filter(|b| b.top - b.base > 15.);
        let stride = peaks.clone().count().div_ceil(68).max(1);
        for b in peaks.step_by(stride) {
            let [x, y] = c.pin([b.x, b.y]);
            let w = (b.hx * 2. * unit).max(6.);
            let h = (b.hy * 2. * unit).max(6.);
            let k = if b.kind == 0 { 2 } else { 0 };
            self.shape([x - w * 0.5 + 1., y - h * 0.5 + 3., w, h], INK, 0.51, k, 0.);
            self.shape([x - w * 0.5, y - h * 0.5, w, h], COOL, 0.21, k, 0.);
        }
        let [gx, gy] = c.pin(world::GOALS[3]);
        self.shape(
            [gx - unit * 111., gy - unit * 111., unit * 222., unit * 222.],
            VIOLET,
            0.2,
            4,
            0.,
        );
        let [qx, qy] = c.pin(world::GOALS[2]);
        for x in [-66., 45.] {
            self.shape(
                [qx + unit * x, qy - unit * 53., unit * 21., unit * 106.],
                INK,
                0.33,
                0,
                0.,
            );
        }
        for [x, y] in world::FALLS {
            let depth = (1..80)
                .find(|n| world::water(x, y - *n as f32).is_none())
                .unwrap_or(80) as f32;
            let [u, v] = c.pin([x, y]);
            let h = (depth * unit).max(12.);
            let w = (h * 0.59).max(8.);
            self.shape([u - w * 0.5, v, w, h], WATER, 1., 1, 0.);
            self.line([u - w * 0.5, v + 2.], [u + w * 0.5, v + 2.], 3., CYAN);
        }
        for i in 1..10 {
            let offset = side * i as f32 / 10.;
            self.shape([left + offset, top, 1., side], WHITE, 0.14, 0, 0.);
            self.shape([left, top + offset, side, 1.], WHITE, 0.14, 0, 0.);
        }

        // The western edge leaves the central path free for moving icons.
        for (i, y) in [126., 370., 586., 709.].into_iter().enumerate() {
            let [u, v] = c.pin([-466., y]);
            let size = 17_f32.min(side * 0.027);
            let label = format!("0{}  {}", i + 1, DISTRICTS[i]);
            self.slab(u - 6., v - 8., width(size, &label) + 24., size + 16., INK);
            self.label(u + 6., v, size, ACCENT[i], &label);
        }
        let x = left + side - 37.;
        self.centered(x, top + 16., 16., WHITE, "N");
        for direction in [-1., 1.] {
            self.line([x, top + 40.], [x + direction * 9., top + 58.], 4., WHITE);
        }
        let y = top + side - 22.;
        self.line([x - 100. * unit, y], [x, y], 4., WHITE);
        self.centered(x - 50. * unit, y - 23., 15., WHITE, "100 M");
    }

    fn route(&mut self, c: Chart, s: &State) {
        let current = s.objective();
        let trace = |i: usize| {
            if i < current {
                GREEN
            } else if i == current {
                GOLD
            } else {
                COOL
            }
        };
        let mut from = c.pin([0., 0.]);
        for (i, &goal) in world::GOALS.iter().enumerate() {
            let to = c.pin(goal);
            let color = trace(i);
            self.line(from, to, 8., INK);
            self.line(from, to, 4., color);
            from = to;
        }
        for (i, &goal) in world::GOALS.iter().enumerate() {
            let [x, y] = c.pin(goal);
            let color = trace(i);
            if i == current {
                self.mark(x, y, 47., GOLD, 6);
            }
            self.mark(x, y, 34., INK, 2);
            self.mark(x, y, 29., color, 6);
            self.centered(x, y - 6., 12., WHITE, &(i + 1).to_string());
        }
    }

    fn pins(&mut self, c: Chart, s: &State) {
        let [px, py] = c.pin([s.body.x, s.body.y]);
        for (i, &p) in world::CHESTS.iter().enumerate() {
            let [mut x, mut y] = c.pin(p);
            let mask = 1 << i;
            if (s.discovered | s.opened) & mask == 0 && s.distance(p) >= 48. {
                // Only hint at the remote caches. Their region is revealed
                // here, the exact position is recorded after exploration.
                if p[0].abs() >= 175. {
                    let [u, v] = c.pin([
                        floor((p[0] + 500.) / 100.) * 100. - 450.,
                        floor((p[1] + 140.) / 100.) * 100. - 90.,
                    ]);
                    self.mark(u, v, 24., INK, 1);
                    self.centered(u, v - 8., 16., COOL, "?");
                }
                continue;
            }
            // Separate neighbouring pins at the spawn and busy relays.
            for [u, v] in world::GOALS
                .map(|g| c.pin(g))
                .into_iter()
                .chain([c.pin([0., 0.]), [px, py]])
            {
                let (dx, dy) = (x - u, y - v);
                let d = sqrt(dx * dx + dy * dy);
                if d < 24. {
                    let out = if d > 0.1 {
                        [u + 25. * dx / d, v + 25. * dy / d]
                    } else {
                        [x + 25., y]
                    };
                    self.line([x, y], out, 1.5, COOL);
                    [x, y] = out;
                }
            }
            self.cache(x, y, s.opened & mask != 0);
        }
        self.mark(px, py, 31., INK, 1);
        self.mark(px, py, 28., CYAN, 4);
        let (a, b) = sin_cos(s.yaw);
        for side in [-1., 1.] {
            self.line(
                [px + a * 10., py - b * 10.],
                [px - a * 5. + b * side * 6., py + b * 5. + a * side * 6.],
                4.,
                WHITE,
            );
        }
    }

    fn cache(&mut self, x: f32, y: f32, opened: bool) {
        self.mark(x, y, 17., INK, 1);
        if opened {
            self.line([x - 4., y], [x - 1., y + 3.], 2.5, GREEN);
            self.line([x - 1., y + 3.], [x + 5., y - 4.], 2.5, GREEN);
        } else {
            self.mark(x, y, 13., CYAN, 6);
        }
    }

    fn key(&mut self, c: Chart) {
        let y = c.top + c.side + 26.;
        let size = 16_f32.min(c.side / 38.);
        for (i, name) in ["RELAY", "CACHE", "OPENED", "SEARCH", "FALLS"]
            .into_iter()
            .enumerate()
        {
            let x = c.left + 14. + i as f32 * c.side / 5.;
            match i {
                0 => self.mark(x, y, 19., GOLD, 6),
                1 | 2 => self.cache(x, y, i == 2),
                3 => self.centered(x, y - 9., 18., COOL, "?"),
                _ => self.mark(x, y, 13., WATER, 1),
            }
            self.label(x + 16., y - size * 0.5, size, WHITE, name);
        }
    }

    fn journal(&mut self, x: f32, y: f32, w: f32, h: f32, s: &State, compact: bool) {
        let sector = s.objective();
        let boss = s.horde.bots.iter().any(|b| b.kind >= 12 && b.hp > 0);
        let objective = mission_title(s, boss);
        let goal = world::GOALS[sector];
        let heading = format!(
            "0{}   /   {}    {} M",
            sector + 1,
            DISTRICTS[sector],
            s.distance(goal) as u32
        );
        let known = world::CHESTS
            .iter()
            .enumerate()
            .filter(|(i, p)| (s.discovered | s.opened) & (1 << i) != 0 || s.distance(**p) < 48.)
            .count();
        let caches = format!(
            "{} OF 24 FOUND    /    {} OPENED",
            known,
            s.opened.count_ones()
        );
        self.shape([x - 4., y - 4., w + 8., h + 8.], INK, 1., 0, 0.);
        self.shape([x, y, w, h], NAVY, 1., 0, 0.);
        self.shape([x, y, w, 5.], GOLD, 1., 0, 0.);
        let col = if compact { w * 0.5 } else { w };
        self.fit(x + col * 0.5, y + 24., 18., col - 32., GOLD, &heading);
        self.fit(x + col * 0.5, y + 60., 29., col - 30., WHITE, objective);
        if !compact {
            let story = [
                [
                    "WORLD-BREAKER DRAINS THE OASIS.",
                    "RESTART THE PUMP AT THE FALLS.",
                ],
                ["FOLLOW THE SIGNAL UP THE SPIRE.", "CONNECT THE UPLINK."],
                ["GOLIATH HOLDS THE GATE KEY.", "DRAW HIM INTO THE QUARRY."],
                [
                    "THE KEY OPENS TITAN GATE.",
                    "STOP WORLD-BREAKER AT THE SOURCE.",
                ],
            ][sector];
            let status = format!("{}    /    RELAYS {}/4", wave_label(s), sector);
            self.fit(x + col * 0.5, y + 186., 16., col - 42., WHITE, &status);
            for (i, line) in story.into_iter().enumerate() {
                self.fit(
                    x + col * 0.5,
                    y + 116. + i as f32 * 26.,
                    17.,
                    col - 44.,
                    COOL,
                    line,
                );
            }
        }
        let row = if compact { y + 114. } else { y + 230. };
        self.fit(x + col * 0.5, row, 18., col - 32., CYAN, &caches);
        self.meter(
            [x + 22., row + 35., col - 44., 10.],
            known as f32 / 24.,
            CYAN,
            6,
        );

        let (u, v) = if compact {
            (x + col, y + 20.)
        } else {
            (x, y + 303.)
        };
        let level = s.perks.count_ones() + 1;
        self.fit(
            u + col * 0.5,
            v,
            18.,
            col - 40.,
            GOLD,
            &format!("LEVEL {level:02}   /   UPGRADES"),
        );
        if !compact && s.perks == 0 && h >= 600. {
            self.mark(x + col * 0.5, v + 118., 84., INK, 2);
            self.mark(x + col * 0.5, v + 118., 79., CYAN, 6);
            self.mark(x + col * 0.5, v + 118., 31., CYAN, 4);
            self.fit(
                x + col * 0.5,
                v + 174.,
                16.,
                col - 35.,
                CYAN,
                "WAVE 1 UNLOCKS THE GRAPPLE.",
            );
        }
        if s.perks == 0 {
            self.fit(
                u + col * 0.5,
                v + 42.,
                17.,
                col - 36.,
                COOL,
                "CLEAR A WAVE TO LEVEL UP.",
            );
        }
        for (n, (name, _)) in PERKS
            .iter()
            .enumerate()
            .filter(|(i, _)| s.has(*i))
            .map(|(_, p)| p)
            .enumerate()
        {
            self.fit(
                u + col * (0.25 + 0.5 * (n % 2) as f32),
                v + 37. + (n / 2) as f32 * 31.,
                17.,
                col * 0.5 - 20.,
                WHITE,
                name,
            );
        }
        if !compact {
            self.shape([x + 23., y + h - 87., w - 46., 2.], STEEL, 1., 0, 0.);
            self.fit(
                x + w * 0.5,
                y + h - 67.,
                16.,
                w - 34.,
                COOL,
                "SEARCH THE ? ZONES FOR LOOT.",
            );
            self.fit(
                x + w * 0.5,
                y + h - 40.,
                16.,
                w - 36.,
                COOL,
                "GET WITHIN 48 M TO MARK A CACHE.",
            );
        }
    }
}
