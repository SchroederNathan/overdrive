//! North-up survey of the playable kilometre. The court, terrain profiles,
//! launch pads and player marker all use the gameplay coordinate system.
use super::*;

const LAND: [u32; 4] = [0x28534E, 0x274A67, 0x663F37, 0x41395E];
const ACCENT: [u32; 4] = [0x88F2BE, 0x8BCDF7, 0xFFAA75, 0xCEA9FC];
const WATER: u32 = 0x2AC2E5;
const BRIDGE: u32 = 0xFFDB8B;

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

    // Fit names into open ground between bridges, pads and the Court.
    fn district(self, index: usize) -> [f32; 4] {
        let [x, y] = self.pin([[-230., 65.], [-160., 275.], [285., 550.], [-280., 835.]][index]);
        let size = self.side * 0.024;
        [
            x,
            y,
            width(size, DISTRICTS[index]) + size * 1.25,
            size * 1.8,
        ]
    }

    fn bridge(self, span: &world::Span) -> [[f32; 2]; 2] {
        // Extend the planks to the middle of the roof so both incoming
        // and outgoing decks meet at the same point on the chart.
        span.ends.map(|[x, y, _]| {
            let b = world::nearby(x, y, 0.)
                .next()
                .expect("missing bridge landing; fix: anchor each end to a ledge");
            self.pin([b.x, b.y])
        })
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
        self.label(
            left,
            top - 69.,
            if stacked { 34. } else { 45. },
            WHITE,
            "BASIN MAP",
        );
        self.tag(
            left + span - 93.,
            top - 61.,
            GOLD,
            if TOUCH {
                "TAP TO CLOSE"
            } else {
                "M   CLOSE MAP"
            },
        );
        if !stacked {
            self.label(left + 288., top - 45., 17., COOL, "RUN PAUSED");
        }
        // North and the scale belong to the frame. No point in the playable
        // area can draw over them, even on the narrow layout.
        let x = left + side - if stacked { 216. } else { 16. };
        let y = top - 32.;
        self.centered(x, y - 34., 16., WHITE, "N");
        for dir in [-1., 1.] {
            self.line([x, y - 11.], [x + dir * 8., y + 3.], 4., WHITE);
        }
        let end = x - 40.;
        let start = end - side / 10.;
        self.line([start, y], [end, y], 3., WHITE);
        for u in [start, end] {
            self.line([u, y - 6.], [u, y + 3.], 3., WHITE);
        }
        self.centered((start + end) * 0.5, y - 28., 15., WHITE, "100 M");
        self.terrain(chart);
        self.court(chart, s);
        self.pins(chart, s);
        self.key(chart);
        if stacked {
            self.journal(left, top + side + 58., side, 174., s, true);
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
        // Draw the track network by sampling the exact terrain material.
        // Each segment links neighbouring samples of the same warped contour.
        const STEPS: usize = 15;
        for along_x in [false, true] {
            for lane in -5..=9 {
                let mut prev = None;
                for i in 0..=STEPS {
                    let axis =
                        (if along_x { -500. } else { -140. }) + 1000. * i as f32 / STEPS as f32;
                    let base = 96. * lane as f32;
                    let mut side = base;
                    for _ in 0..4 {
                        let [u, v] = if along_x {
                            world::survey(axis, side)
                        } else {
                            world::survey(side, axis)
                        };
                        side += base - if along_x { v } else { u };
                    }
                    let [x, y] = if along_x { [axis, side] } else { [side, axis] };
                    if !(-500. ..=500.).contains(&x) || !(-140. ..=860.).contains(&y) {
                        prev = None;
                        continue;
                    }
                    let pt = c.pin([x, y]);
                    if let Some(prev) = prev {
                        self.line(prev, pt, 1.65, 0x799391);
                    }
                    prev = Some(pt);
                }
            }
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

        for span in world::spans().iter().filter(|s| !s.arch()) {
            let [a, b] = c.bridge(span);
            self.line(a, b, 6., INK);
            self.line(a, b, 3., BRIDGE);
            for [x, y] in [a, b] {
                self.mark(x, y, 7., BRIDGE, 0);
            }
        }
        for (i, &label) in DISTRICTS.iter().enumerate() {
            let [x, y, w, h] = c.district(i);
            let size = side * 0.024;
            self.slab(x, y, w, h, INK);
            self.centered(x + w * 0.5, y + (h - size) * 0.5, size, ACCENT[i], label);
        }
    }

    fn court(&mut self, c: Chart, s: &State) {
        let [x, y] = c.pin(crate::arena::CENTRE);
        let d = c.side * 0.122;
        let color = if s.in_court() { RED } else { GOLD };
        self.shape([x - d * 0.5, y - d * 0.5, d, d], INK, 0.95, 0, 0.);
        self.mark(x, y, d * 0.78, color, 6);
        self.centered(x, y - 9., 18., WHITE, "30");
    }

    fn pins(&mut self, c: Chart, s: &State) {
        let [px, py] = c.pin([s.body.x, s.body.y]);
        // The map is for planning routes. Show the launch network and
        // the last few enemies from the same roster as the radar.
        for &[x, y, _] in world::pads() {
            let [u, v] = c.pin([x, y]);
            self.mark(u, v, 10., GREEN, 2);
        }
        if s.horde.remaining() <= 10 {
            for bot in s.horde.bots.iter().filter(|b| b.hp > 0) {
                let [x, y] = c.pin([bot.x, bot.y]);
                self.mark(x, y, 14., INK, 1);
                self.mark(x, y, 10., RED, 1);
            }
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

    fn key(&mut self, c: Chart) {
        let y = c.top + c.side + 26.;
        let size = 16_f32.min(c.side / 42.);
        let names = ["COURT", "LAUNCH", "PLAYER", "HOSTILE", "FALLS", "BRIDGE"];
        for (i, name) in names.into_iter().enumerate() {
            let x = c.left + 14. + i as f32 * c.side / names.len() as f32;
            match i {
                0 => self.mark(x, y, 19., GOLD, 6),
                1 => self.mark(x, y, 12., GREEN, 2),
                2 => self.mark(x, y, 17., CYAN, 4),
                3 => self.mark(x, y, 12., RED, 1),
                4 => self.mark(x, y, 13., WATER, 1),
                _ => {
                    self.line([x - 8., y], [x + 8., y], 3., BRIDGE);
                    for u in [x - 8., x + 8.] {
                        self.mark(u, y, 7., BRIDGE, 0);
                    }
                }
            }
            self.label(x + 16., y - size * 0.5, size, WHITE, name);
        }
    }

    fn journal(&mut self, x: f32, y: f32, w: f32, h: f32, s: &State, compact: bool) {
        let sector = s.district();
        let boss = s.horde.bots.iter().any(|b| b.kind >= 12 && b.hp > 0);
        let objective = mission_title(s, boss);
        let heading = format!("{}   /   {}", DISTRICTS[sector], wave_label(s));
        self.shape([x - 4., y - 4., w + 8., h + 8.], INK, 1., 0, 0.);
        self.shape([x, y, w, h], NAVY, 1., 0, 0.);
        self.shape([x, y, w, 5.], GOLD, 1., 0, 0.);
        let col = if compact { w * 0.5 } else { w };
        self.fit(x + col * 0.5, y + 24., 18., col - 32., GOLD, &heading);
        self.fit(x + col * 0.5, y + 60., 29., col - 30., WHITE, objective);
        if !compact {
            let story = [
                "A TITAN ARRIVES EVERY FIVE ROUNDS.",
                "WORLD-BREAKER RISES EVERY 20.",
                "THE HOLLOW COURT OPENS EVERY 30.",
            ];
            let status = format!("{} KILLS   /   {} HOSTILES", s.kills, s.horde.remaining());
            self.fit(x + col * 0.5, y + 195., 16., col - 42., WHITE, &status);
            for (i, line) in story.into_iter().enumerate() {
                self.fit(
                    x + col * 0.5,
                    y + 107. + i as f32 * 24.,
                    17.,
                    col - 44.,
                    COOL,
                    line,
                );
            }
        }
        let row = if compact { y + 114. } else { y + 230. };
        self.fit(
            x + col * 0.5,
            row,
            18.,
            col - 32.,
            CYAN,
            &format!("{} CR   /   {} EARNED", s.credits, s.earned),
        );
        self.fit(
            x + col * 0.5,
            row + 28.,
            17.,
            col - 30.,
            WHITE,
            &format!(
                "{}   /   {}",
                NAMES[s.weapon as usize], POWERS[s.power as usize]
            ),
        );
        let (u, v) = if compact {
            (x + col, y + 17.)
        } else {
            (x, y + 303.)
        };
        let level = s.level();
        self.fit(
            u + col * 0.5,
            v,
            18.,
            col - 40.,
            GOLD,
            &format!(
                "LV {level:02}   /   {} MODS   /   {} DEFENSE",
                s.perks.count_ones(),
                s.defense.count()
            ),
        );
        let empty = s.perks == 0 && s.defense.count() == 0;
        if !compact && empty && h >= 600. {
            self.mark(x + col * 0.5, v + 118., 84., INK, 2);
            self.mark(x + col * 0.5, v + 118., 79., CYAN, 6);
            self.mark(x + col * 0.5, v + 118., 31., CYAN, 4);
            self.fit(
                x + col * 0.5,
                v + 174.,
                16.,
                col - 35.,
                CYAN,
                if TOUCH {
                    "HOLD GRAPPLE TO SWING."
                } else {
                    "HOLD E TO GRAPPLE A SURFACE."
                },
            );
        }
        if empty {
            self.fit(
                u + col * 0.5,
                v + 42.,
                17.,
                col - 36.,
                COOL,
                if TOUCH {
                    "TAP BUILD TO INSTALL MODS"
                } else {
                    "B   BUILD MODS AND DEFENSE"
                },
            );
        }
        let step = if compact {
            24.
        } else {
            ((h - 455.) / 4.).min(30.)
        };
        let first = v + if compact { 32. } else { 37. };
        for (n, id) in s.defense.active().enumerate() {
            let name = crate::build::defense::MODULES[id].name;
            let rank = if s.defense.rank[id] == 2 { "II" } else { "I" };
            self.fit(
                u + col * (0.25 + 0.5 * n as f32),
                first,
                17.,
                col * 0.5 - 20.,
                if id < crate::build::defense::DYNAMO {
                    GREEN
                } else {
                    CYAN
                },
                &format!("{name} {rank}"),
            );
        }
        let first = if s.defense.count() > 0 {
            first + step
        } else {
            first
        };
        for (n, name) in perks(s).enumerate() {
            self.fit(
                u + col * (0.25 + 0.5 * (n % 2) as f32),
                first + (n / 2) as f32 * step,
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
                if TOUCH {
                    "TAP BUILD TO BUY GEAR."
                } else {
                    "B   BUY GEAR BETWEEN FIGHTS."
                },
            );
            self.fit(
                x + w * 0.5,
                y + h - 40.,
                16.,
                w - 36.,
                COOL,
                "NEW MODS AFTER EVERY CLEAR.",
            );
        }
    }
}

#[test]
fn launch_points_and_royal_arena_stay_on_the_chart() {
    let map = Chart {
        left: 36.,
        top: 54.,
        side: 555.,
    };
    for [x, y] in world::pads()
        .iter()
        .map(|&[x, y, _]| [x, y])
        .chain([crate::arena::CENTRE])
    {
        let [u, v] = map.pin([x, y]);
        assert!((map.left..map.left + map.side).contains(&u));
        assert!((map.top..map.top + map.side).contains(&v));
    }
}

#[test]
fn district_names_keep_bridges_and_launches_visible() {
    let map = Chart {
        left: 36.,
        top: 54.,
        side: 555.,
    };
    for (i, &label) in DISTRICTS.iter().enumerate() {
        let [x, y, w, h] = map.district(i);
        let check = |[u, v]: [f32; 2]| {
            assert!(
                !(x - 5. ..x + w + 5.).contains(&u) || !(y - 5. ..y + h + 5.).contains(&v),
                "{label} obscures {u},{v}"
            );
        };
        for s in world::spans().iter().filter(|s| !s.arch()) {
            let [[a, b], [c, d]] = map.bridge(s);
            for n in 0..=24 {
                let t = n as f32 / 24.;
                check([a + t * (c - a), b + t * (d - b)]);
            }
        }
        for &[u, v, _] in world::pads() {
            check(map.pin([u, v]));
        }
    }
}
