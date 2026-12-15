//! North-up survey of the playable kilometre. The court, terrain profiles,
//! launch pads and player marker all use the gameplay coordinate system.
use super::*;

// A full chart is one overlay quad. Glyphs occupy 32..128.
const RELIEF: u32 = 128;
const LIFT: u32 = 129;
const LABEL_SCALE: f32 = 0.022;
const ACCENT: [u32; 4] = [0x88F2BE, 0x8BCDF7, 0xFFAA75, 0xCEA9FC];
const WATER: u32 = 0x2AC2E5;
const BRIDGE: u32 = 0xFFDB8B;

// The 5, 20 and 30 round schedules repeat every 60 rounds. Ask the
// director which boss actually owns each slot, including shared rounds.
fn next_boss(after: u32, kind: u8) -> Option<u32> {
    (1..=12)
        .filter_map(|i| (after / 5 + i).checked_mul(5))
        .find(|&round| crate::enemies::boss(round) == Some(kind))
}

fn court_round(s: &State) -> Option<u32> {
    // The King's live marker occupies the centre of the diamond.
    let leader = &s.horde.bots[0];
    if leader.kind == 14 && leader.hp > 0 {
        None
    } else if s.in_court() || s.gate != 0 {
        Some(s.wave)
    } else {
        next_boss(s.wave, 14)
    }
}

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
        let [x, y] = self.pin([[-222., 66.], [-128., 342.], [260., 446.], [-270., 840.]][index]);
        let size = self.side * LABEL_SCALE;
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
            if self.team.is_some() {
                self.label(left + 288., top - 45., 17., GOLD, "RUN LIVE");
            } else {
                self.label(left + 288., top - 45., 17., COOL, "RUN PAUSED");
            }
        } else if self.team.is_some() {
            self.label(left, top - 27., 16., GOLD, "RUN LIVE");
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

        self.shape([left, top, side, side], WHITE, 1., RELIEF, 0.);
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
        for span in world::spans() {
            let [a, b] = c.bridge(span);
            self.line(a, b, 5.8, INK);
            self.line(a, b, if span.arch() { 3.5 } else { 2.6 }, BRIDGE);
            for [x, y] in [a, b] {
                self.mark(x, y, 7., BRIDGE, 0);
            }
        }
        for (i, &label) in DISTRICTS.iter().enumerate() {
            let [x, y, w, h] = c.district(i);
            let size = side * LABEL_SCALE;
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
        if let Some(round) = court_round(s) {
            self.fit(x, y - 9., 18., d * 0.52, WHITE, &round.to_string());
        }
    }

    fn pins(&mut self, c: Chart, s: &State) {
        let [px, py] = c.pin([s.body.x, s.body.y]);
        // The map is for planning routes. Show the launch network and
        // the last few enemies from the same roster as the radar.
        for &[x, y, _] in world::pads() {
            let [u, v] = c.pin([x, y]);
            self.mark(u, v, 10., GREEN, 2);
        }
        for lift in world::spillway::lifts() {
            let [x, y, _] = lift.plate;
            let [u, v] = c.pin([x, y]);
            self.mark(u, v, 18., CYAN, LIFT);
        }
        let last_ten = s.horde.remaining() <= 10;
        for bot in s.horde.bots.iter().filter(|b| b.hp > 0) {
            let [x, y] = c.pin([bot.x, bot.y]);
            if bot.kind >= 12 {
                self.titan_blip(bot, [x, y]);
            } else if last_ten {
                self.mark(x, y, 14., INK, 1);
                self.mark(x, y, 10., RED, 1);
            }
        }
        let mut names = super::buddy::Labels::default();
        let mut labels = [None; exact_game_net::MAX_PLAYERS - 1];
        names.avoid([px, py - 12.]);
        for (row, friend) in self
            .team
            .into_iter()
            .flat_map(crate::Team::others)
            .enumerate()
        {
            let p = friend.runner.body;
            let [x, y] = c.pin([p.x, p.y]);
            names.avoid([x, y - 12.]);
            labels[row] = Some((friend, [x, y]));
        }
        for (friend, [x, y]) in labels.iter_mut().flatten() {
            let tx = crate::render::limit(*x, c.left + 55., c.left + c.side - 55.);
            let ty = names.place([tx, *y - 46.], 98., [c.top + 9., c.top + c.side - 32.]);
            self.line([*x, *y], [tx, ty + 11.], 3., INK);
            self.friend_pin(friend, [*x, *y], 24.);
            [*x, *y] = [tx, ty];
        }
        // All leaders go under the names, including when the squad is stacked.
        for (friend, [tx, ty]) in labels.into_iter().flatten() {
            self.slab(tx - 47., ty, 94., 24., INK);
            self.centered(tx, ty + 4., 16., friend.tint(), friend.name());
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
        let names = [
            "COURT", "LAUNCH", "PLAYER", "HOSTILE", "FALLS", "LIFT", "BRIDGE",
        ];
        let length: f32 = names.iter().map(|name| 1.56 + width(1., name)).sum();
        let size = 16_f32.min(c.side / (length + 5.));
        let gap = (c.side - length * size) / names.len() as f32;
        let mut x = c.left + gap * 0.5 + 0.63 * size;
        for (i, name) in names.into_iter().enumerate() {
            match i {
                0 => self.mark(x, y, 19., GOLD, 6),
                1 => self.mark(x, y, 12., GREEN, 2),
                2 => self.mark(x, y, 17., CYAN, 4),
                3 => self.mark(x, y, 12., RED, 1),
                4 => self.mark(x, y, 13., WATER, 1),
                5 => self.mark(x, y, 18., CYAN, LIFT),
                _ => {
                    self.line([x - 8., y], [x + 8., y], 3., BRIDGE);
                    for u in [x - 8., x + 8.] {
                        self.mark(u, y, 7., BRIDGE, 0);
                    }
                }
            }
            self.label(x + 0.93 * size, y - size * 0.5, size, WHITE, name);
            x += 1.56 * size + width(size, name) + gap;
        }
    }

    fn journal(&mut self, x: f32, y: f32, w: f32, h: f32, s: &State, compact: bool) {
        let sector = s.district();
        let boss = s.horde.bots.iter().any(|b| b.kind >= 12 && b.hp > 0);
        let objective = mission_title(s, boss);
        let heading = format!("{}   /   {}", DISTRICTS[sector], wave_label(s));
        let local = if s.in_court() || s.gate > 0 {
            "THE HOLLOW COURT"
        } else {
            let i = world::wards::neighborhood(s.body.x, s.body.y);
            world::wards::NEIGHBORHOODS[i].name
        };
        self.shape([x - 4., y - 4., w + 8., h + 8.], INK, 1., 0, 0.);
        self.shape([x, y, w, h], NAVY, 1., 0, 0.);
        self.shape([x, y, w, 5.], GOLD, 1., 0, 0.);
        let col = if compact { w * 0.5 } else { w };
        self.fit(x + col * 0.5, y + 18., 18., col - 32., GOLD, &heading);
        self.fit(x + col * 0.5, y + 43., 18., col - 32., CYAN, local);
        self.fit(x + col * 0.5, y + 71., 27., col - 30., WHITE, objective);
        if !compact {
            let status = format!("{} KILLS   /   {} HOSTILES", s.kills, s.horde.remaining());
            self.fit(x + col * 0.5, y + 195., 16., col - 42., WHITE, &status);
            let visits = [(12, "GOLIATH"), (13, "WORLD-BREAKER"), (14, "HOLLOW COURT")];
            for (i, (kind, name)) in visits.into_iter().enumerate() {
                let Some(round) = next_boss(s.wave, kind) else {
                    continue;
                };
                self.fit(
                    x + col * 0.5,
                    y + 115. + i as f32 * 24.,
                    17.,
                    col - 44.,
                    COOL,
                    &format!("NEXT {name}   /   ROUND {round}"),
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
                    [
                        "HOLD E TO GRAPPLE A SURFACE.",
                        "HOLD Z TO GRAPPLE A SURFACE.",
                        "HOLD H TO GRAPPLE A SURFACE.",
                    ][s.prefs.hook as usize]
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
                "RIDE THE LIFTS BEHIND THE FALLS.",
            );
        }
    }
}

#[test]
fn the_court_marker_advances_after_the_player_leaves() {
    let mut s = State::run(1, 0);
    for (wave, wait, round) in [
        (0, 0, 30),
        (30, 0, 30),
        (30, 66, 30),
        (30, 65, 60),
        (59, 0, 60),
        (60, 0, 60),
        (101, 0, 120),
    ] {
        s.wave = wave;
        s.wait = wait;
        assert_eq!(court_round(&s), Some(round));
    }
    s.wave = 60;
    s.gate = 1;
    assert_eq!(court_round(&s), Some(60));
    s.horde.spawn(60, [0.; 3], 1);
    assert_eq!(court_round(&s), None);
}

#[test]
fn the_journal_skips_replaced_bosses_and_never_wraps() {
    for (wave, rounds) in [
        (0, [5, 20, 30]),
        (19, [25, 20, 30]),
        (55, [65, 80, 60]),
        (60, [65, 80, 90]),
    ] {
        assert_eq!(
            [12, 13, 14].map(|kind| next_boss(wave, kind)),
            rounds.map(Some)
        );
    }
    assert_eq!(next_boss(u32::MAX, 12), None);
}

#[test]
fn the_map_tracks_a_live_titan_before_the_last_ten() {
    let chart = Chart {
        left: 0.,
        top: 0.,
        side: 600.,
    };
    let mut s = State::run(1, 0);
    s.horde.spawn(20, [0.; 3], 74);
    let count = |s: &State| {
        let mut items = Vec::new();
        Hud {
            team: None,
            items: &mut items,
            w: 1600.,
            h: 900.,
            scale: 1.,
            origin: [0.; 2],
        }
        .pins(chart, s);
        items.len()
    };
    let crowded = count(&s);
    s.horde.bots[0].hp = 0;
    assert!(s.horde.remaining() > 10);
    assert!(crowded > count(&s));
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
fn every_walkable_span_marks_both_landings_on_the_printed_chart() {
    let mut items = Vec::new();
    let chart = Chart {
        left: 36.,
        top: 54.,
        side: 555.,
    };
    Hud {
        team: None,
        items: &mut items,
        scale: 1.,
        origin: [0.; 2],
        w: 1200.,
        h: 900.,
    }
    .terrain(chart);
    for span in world::spans() {
        for [x, y] in chart.bridge(span) {
            let marker = Item::ui(x - 3.5, y - 3.5, 7., 7., BRIDGE, 1., 0, 0.);
            assert!(
                items.contains(&marker),
                "missing landing on span {}",
                span.crossing
            );
        }
    }
}

#[test]
fn a_lift_pin_marks_the_dry_pressure_plate_at_each_working_spillway() {
    let mut items = Vec::new();
    let chart = Chart {
        left: 36.,
        top: 54.,
        side: 555.,
    };
    Hud {
        team: None,
        items: &mut items,
        scale: 1.,
        origin: [0.; 2],
        w: 1200.,
        h: 900.,
    }
    .pins(chart, &State::run(5, 0));
    for lift in world::spillway::lifts() {
        let [x, y, _] = lift.plate;
        let [u, v] = chart.pin([x, y]);
        let marker = Item::ui(u - 9., v - 9., 18., 18., CYAN, 1., 129, 0.);
        assert!(items.contains(&marker), "missing lift at {x},{y}");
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
        for s in world::spans() {
            let [[a, b], [c, d]] = map.bridge(s);
            for n in 0..=24 {
                let t = n as f32 / 24.;
                check([a + t * (c - a), b + t * (d - b)]);
            }
        }
        for &[u, v, _] in world::pads() {
            check(map.pin([u, v]));
        }
        for lift in world::spillway::lifts() {
            let [u, v, _] = lift.plate;
            check(map.pin([u, v]));
        }
    }
}
