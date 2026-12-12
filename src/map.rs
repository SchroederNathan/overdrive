//! North-up survey of the playable kilometre. The court, terrain profiles,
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

    fn district(self, index: usize) -> [f32; 2] {
        // Reserve clear space between both the exact and approximate marks.
        self.pin([-378., [17., 242., 578., 710.][index]])
    }

    fn search(self, [x, y]: [f32; 2]) -> Option<[f32; 2]> {
        if x.abs() < 175. {
            return None;
        }
        // Reveal the 100m survey cell only. Move the question mark within
        // its cell if the waterfall symbol already occupies the centre.
        let mut u = floor((x + 500.) / 100.) * 100. - 450.;
        let v = floor((y + 140.) / 100.) * 100. - 90.;
        for (i, [a, b]) in world::FALLS.into_iter().enumerate() {
            if (a - u).abs() < 39. && v < b + 20. && v > b - world::pool(i).length - 20. {
                u += if a > u { -30. } else { 30. };
                break;
            }
        }
        Some(self.pin([u, v]))
    }

    fn cache_pin(self, at: [f32; 2], [px, py]: [f32; 2], used: &[[f32; 2]]) -> [f32; 2] {
        let clear = |[x, y]: [f32; 2]| {
            (self.left + 9. ..=self.left + self.side - 9.).contains(&x)
                && (self.top + 9. ..=self.top + self.side - 9.).contains(&y)
                && (x - px) * (x - px) + (y - py) * (y - py) >= 24. * 24.
                && used
                    .iter()
                    .all(|&[a, b]| (x - a) * (x - a) + (y - b) * (y - b) >= 19. * 19.)
        };
        if clear(at) {
            return at;
        }
        // A second discovered cache can lie on the same bearing. Fan its
        // badge out with a short leader back to the precise location.
        let angle = atan2(at[1] - py, at[0] - px);
        for step in [0., 1., -1., 2., -2., 3., -3., 4.] {
            let (a, b) = sin_cos(angle + step * TAU / 8.);
            let next = [at[0] + 25. * b, at[1] + 25. * a];
            if clear(next) {
                return next;
            }
        }
        at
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
        self.tag(left + span - 93., top - 61., GOLD, "M   CLOSE MAP");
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
        for along_x in [false, true] {
            for lane in -5..=9 {
                let mut prev = None;
                for i in 0..=20 {
                    let axis = (if along_x { -500. } else { -140. }) + 50. * i as f32;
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

        // The western edge leaves the central path free for moving icons.
        for i in 0..DISTRICTS.len() {
            let [u, v] = c.district(i);
            let size = 17_f32.min(side * 0.027);
            let label = format!("0{}  {}", i + 1, DISTRICTS[i]);
            self.slab(u - 6., v - 8., width(size, &label) + 24., size + 16., INK);
            self.label(u + 6., v, size, ACCENT[i], &label);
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
        let mut used = [[0.; 2]; world::CHESTS.len()];
        let mut count = 0;
        for (i, &p) in world::CHESTS.iter().enumerate() {
            let mask = 1 << i;
            if (s.discovered | s.opened) & mask == 0 && s.distance(p) >= 48. {
                // Only hint at the remote caches. Their region is revealed
                // here, the exact position is recorded after exploration.
                if let Some([u, v]) = c.search(p) {
                    self.mark(u, v, 24., INK, 1);
                    self.centered(u, v - 8., 16., COOL, "?");
                }
                continue;
            }
            let at = c.pin(p);
            let [x, y] = c.cache_pin(at, [px, py], &used[..count]);
            used[count] = [x, y];
            count += 1;
            if at != [x, y] {
                self.line(at, [x, y], 1.5, COOL);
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
        for (i, name) in ["COURT", "CACHE", "OPENED", "SEARCH", "FALLS"]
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
        let sector = s.district();
        let boss = s.horde.bots.iter().any(|b| b.kind >= 12 && b.hp > 0);
        let objective = mission_title(s, boss);
        let heading = format!("{}   /   {}", DISTRICTS[sector], wave_label(s));
        let known = world::CHESTS
            .iter()
            .enumerate()
            .filter(|(i, p)| (s.discovered | s.opened) & (1 << i) != 0 || s.distance(**p) < 48.)
            .count();
        let caches = format!(
            "{} OF {} FOUND    /    {} OPENED",
            known,
            world::CHESTS.len(),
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
        self.fit(x + col * 0.5, row, 18., col - 32., CYAN, &caches);
        self.meter(
            [x + 22., row + 35., col - 44., 10.],
            known as f32 / world::CHESTS.len() as f32,
            CYAN,
            6,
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
                "ROUND 1 UNLOCKS THE GRAPPLE.",
            );
        }
        if s.perks == 0 {
            self.fit(
                u + col * 0.5,
                v + 42.,
                17.,
                col - 36.,
                COOL,
                "CLEAR A ROUND TO LEVEL UP.",
            );
        }
        let step = if compact {
            24.
        } else {
            ((h - 455.) * 0.25).min(31.)
        };
        let first = v + if compact { 32. } else { 37. };
        let slots = perks(s).count();
        for (n, name) in perks(s).map(str::to_owned).chain(boosts(s)).enumerate() {
            self.fit(
                u + col * (0.25 + 0.5 * (n % 2) as f32),
                first + (n / 2) as f32 * step,
                17.,
                col * 0.5 - 20.,
                if n < slots { WHITE } else { CYAN },
                &name,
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

#[test]
fn adjacent_caches_and_the_player_keep_separate_marks() {
    let c = Chart {
        left: 0.,
        top: 0.,
        side: 555.,
    };
    for location in [
        [0., 0.],
        [-25., 0.],
        [100., 35.],
        world::CHESTS[0],
        world::CHESTS[1],
    ] {
        let player = c.pin(location);
        let mut used = Vec::new();
        for point in world::CHESTS {
            let [x, y] = c.cache_pin(c.pin(point), player, &used);
            let distance = |&[a, b]: &[f32; 2]| sqrt((x - a) * (x - a) + (y - b) * (y - b));
            assert!(distance(&player) >= 24.);
            assert!(
                used.iter().all(|p| distance(p) >= 18.),
                "cache {point:?} blocked at {location:?}"
            );
            used.push([x, y]);
        }
    }
}

#[test]
fn district_names_clear_both_search_areas_and_revealed_caches() {
    for side in [555., 638., 690.] {
        let chart = Chart {
            left: 0.,
            top: 0.,
            side,
        };
        let size = 17_f32.min(side * 0.027);
        for (i, name) in DISTRICTS.iter().enumerate() {
            let [u, v] = chart.district(i);
            let right = u + width(size, &format!("0{}  {name}", i + 1)) + 18.;
            for p in world::CHESTS {
                for ([x, y], r) in [(chart.pin(p), 9.)]
                    .into_iter()
                    .chain(chart.search(p).map(|q| (q, 12.)))
                {
                    assert!(
                        x + r < u - 6. || x - r > right || y + r < v - 8. || y - r > v + size + 8.,
                        "{name} touches the pin for {p:?} at width {side}"
                    );
                }
            }
        }
    }
}
