//! The old pressure network, from the southern intakes to the King's orreries.
//! The work sites use surveyed ledges. The smaller pieces follow their hosts.
use super::*;
use exact_game_core::math::{ceil, round, sqrt};
use std::f32::consts::{FRAC_PI_2, PI};

// The second Blender library follows the 71 original field meshes.
pub(super) const MILL: usize = 71;
pub(super) const MARKET: usize = 72;
pub(super) const PUMP: usize = 73;
const COURIER: usize = 74;
const MAST: usize = 75;
pub(super) const TENT: usize = 76;
const EXCAVATOR: usize = 77;
pub(super) const BOILER: usize = 78;
const TRESTLE: usize = 79;
const HOPPER: usize = 80;
const THRESHOLD: usize = 81;
pub(super) const ORRERY: usize = 82;
pub(super) const SHRINE: usize = 83;
pub(super) const GLASS: usize = 84;
const SHUTTERS: usize = 85;
const VENT: usize = 86;
const TANK: usize = 87;
pub(super) const FLAGS: usize = 88;
pub(super) const IBIS: usize = 89;
pub(super) const AGAVE: usize = 94;
const REEDS: usize = 96;
const LILY: usize = 97;
const BASALT: usize = 98;
pub(super) const MESA: usize = 99;
pub(super) const PEAKS: usize = 100;
pub(super) const PUNT: usize = 101;
pub(super) const FOUNTAIN: usize = 130;
pub(super) const CITRUS: usize = 131;

type Mark = [i16; 2];
// These positions identify a shelf, not an absolute height. If a roof moves
// within the mark the foundations and the lines attached to it move together.
const PORTS: [Mark; 3] = [[-157, 233], [297, 331], [-218, 333]];
const PITS: [Mark; 3] = [[-302, 509], [147, 548], [416, 570]];
const TEMPLES: [Mark; 4] = [[-290, 807], [222, 727], [151, 649], [-348, 695]];
const LOADING_DOCK: Mark = [134, 548];
const LIFTS: [[Mark; 3]; 2] = [
    [[-339, 548], [-264, 551], [-155, 467]],
    [[144, 560], [233, 543], [280, 528]],
];

fn shelf([x, y]: Mark) -> &'static Block {
    nearby(f32::from(x), f32::from(y), 0.)
        .next()
        .expect("lost a foundation; fix: move the district survey mark inside a supporting ledge")
}

pub(super) fn site(b: &Block) -> bool {
    PORTS
        .iter()
        .chain(&PITS)
        .chain([&LOADING_DOCK])
        .chain(&TEMPLES)
        .chain(LIFTS.iter().flatten())
        .any(|&[x, y]| (f32::from(x) - b.x).abs() <= b.hx && (f32::from(y) - b.y).abs() <= b.hy)
}

fn basalt_mark(i: usize) -> Mark {
    let [x, y] = FALLS[i];
    [
        (x + if i % 2 == 0 { 11. } else { -11. }) as i16,
        (y + 6.) as i16,
    ]
}
pub(super) fn sanctuary(b: &Block) -> bool {
    (14..FALLS.len()).any(|i| {
        let [x, y] = FALLS[i];
        let [u, v] = basalt_mark(i);
        (b.x == x && b.y == y + 6.)
            || ((b.x - f32::from(u)).abs() <= b.hx && (b.y - f32::from(v)).abs() <= b.hy)
    })
}

// From in front of a board, +X in the depot frame points right. Choose
// a real launch along the street, ignoring pads directly behind the wall
// and those almost straight ahead of the viewer. A negative range turns
// the chevrons left without mirroring the lettering.
fn launch_range([x, y, z]: [f32; 3], face: f32, half: f32) -> f32 {
    let (s, c) = sin_cos(face);
    let blocked = [-1., 1.].map(|side| {
        (0..=8).any(|n| {
            let u = side * (half + n as f32 * 0.56);
            let v = foundation(x + c * u - 2.5 * s, y - s * u - 2.5 * c);
            v > z - 0.8
        })
    });
    let mut best = f32::INFINITY;
    let mut range = 0.;
    for &[u, v, _] in pads() {
        let (a, b) = (u - x, v - y);
        let d = sqrt(a * a + b * b);
        let right = a * c - b * s;
        let front = -a * s - b * c;
        if right.abs() < d * 0.35 || front < -d * 0.39 {
            continue;
        }
        let cost = if blocked[usize::from(right > 0.)] {
            d + 200.
        } else {
            d
        };
        if cost < best {
            best = cost;
            range = round(d).copysign(right);
        }
    }
    range
}

impl Scenery {
    pub(super) fn districts(&mut self) {
        self.intakes();
        self.moorings();
        self.cuttings();
        self.sanctuaries();
        self.lookouts();
        for (i, &[x, y]) in OUTPOSTS.iter().enumerate().skip(2) {
            // Back row for trade, front corners for service and signals.
            // Keep both the approach from the freight steps and the centre
            // open. The beacon and its weather vane face away from the tent.
            let z = foundation(x, y);
            let side = if x < 0. { 1. } else { -1. };
            let angle = if side > 0. { 0. } else { PI };
            let (trade, scale, service, size) = match sector(x, y) {
                0 => (if i % 3 == 0 { MARKET } else { CITRUS }, 1., FOUNTAIN, 1.),
                1 => (TENT, 0.82, MAST, 0.68),
                2 => (BOILER, 1., 69, 0.51),
                _ => (SHRINE, 1., GLASS, 0.83),
            };
            self.put(
                trade,
                // The tent's guy ropes flare at the foot. Leave a level
                // landing between the luggage and the freight steps.
                [
                    x - 0.31 * side,
                    y + if trade == TENT { 2.04 } else { 1.84 },
                    z,
                ],
                [scale; 3],
                0.072 * side,
                147.,
            );
            let face = if service == MAST { angle } else { 0.12 * side };
            self.put(
                service,
                [x + side * 2.34, y - 1.58, z],
                [size; 3],
                face,
                141.,
            );
            self.put(
                59,
                [x - side * 2.34, y - 2.29, z],
                [0.83, 0.88, 1. + (i % 3) as f32 * 0.12],
                angle + PI + 0.14,
                178.,
            );
        }
    }

    // The cable primitive accepts two world-space endpoints instead of a
    // scale. Its visibility sphere therefore includes the opposite end.
    fn line(&mut self, a: [f32; 3], b: [f32; 3], r: f32, distance: f32) {
        let radius = Vec3::new(a[0] - b[0], a[1] - b[1], a[2] - b[2]).length() + 1.;
        self.0.push(Decor {
            id: 31,
            item: Item::place(31, a, b, 0., r).slope(0x302338 as f32, 0.),
            distance,
            radius,
        });
    }

    // Stand the signal on the side furthest from both legs of the running
    // line. The lane continues across the roof, even at a tight hairpin.
    fn lookouts(&mut self) {
        for b in blocks()
            .iter()
            .filter(|b| b.hx.min(b.hy) >= 4.5 && landing(b.x, b.y))
        {
            let mut corners = [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)].map(|(u, v)| {
                (
                    u * (b.hx * 0.80 - 1.35),
                    v * (b.hy * 0.80 - 1.35),
                    f32::INFINITY,
                )
            });
            for span in spans().iter().filter(|s| s.crossing >= crossings().len()) {
                for [x, y, z] in span.ends {
                    if (x - b.x).abs() > b.hx || (y - b.y).abs() > b.hy || (z - b.top).abs() > 0.01
                    {
                        continue;
                    }
                    let dx = x - b.x;
                    let dy = y - b.y;
                    for (u, v, d) in &mut corners {
                        let f = ((*u * dx + *v * dy) / (dx * dx + dy * dy).max(0.001)).max(0.);
                        *d = d.min((*u - f * dx).powi(2) + (*v - f * dy).powi(2));
                    }
                }
            }
            corners.sort_by(|a, b| b.2.total_cmp(&a.2));
            if !corners[0].2.is_finite() {
                continue;
            }
            let area = sector(b.x, b.y);
            for (i, (u, v, d)) in corners.into_iter().take(2).enumerate() {
                if d < 8. {
                    continue;
                }
                let (id, k) = if i == 0 {
                    [(PUMP, 1.13), (MAST, 0.91), (BOILER, 0.97), (SHRINE, 1.01)][area]
                } else {
                    [(93, 1.15), (90, 1.12), (AGAVE, 1.48), (GLASS, 0.89)][area]
                };
                let yaw = atan2(u, v);
                self.put(id, [b.x + u, b.y + v, b.top], [k; 3], yaw, 225.);
            }
        }
    }

    fn intakes(&mut self) {
        for (i, [x, y]) in FALLS.into_iter().enumerate() {
            let p = pool(i);
            let district = sector(x, y);
            if district == 0 && i != 1 && i != 4 {
                // The paddles just dip into the reservoir. Offset the hub
                // so the sheet of falling water strikes the ascending rim.
                let size = if i == 0 { 0.8 } else { 1.14 };
                let offset = if i % 2 == 0 { -1.44 } else { 1.44 };
                self.put(
                    MILL,
                    [x + offset, y - 2.36 * size, p.level - 0.08],
                    [size; 3],
                    0.,
                    235.,
                );
            }
            for j in 0..24 {
                let (sa, ca) = sin_cos(j as f32 * 2.39996 + i as f32);
                let u = x + sa * p.half_width * 0.89;
                let v = y - p.length * (0.56 + ca * 0.36);
                if let Some(level) = water(u, v) {
                    if j % 3 == 0 && district < 2 && (level - ground(u, v)) > 0.18 {
                        // Each cluster has six leaves. Move the whole flower
                        // toward open water when the outer leaves hit a bank.
                        let k = 0.82 + 0.28 * sa;
                        for step in 0..=4 {
                            let t = 0.045 * step as f32;
                            let a = u + (x - u) * t;
                            let b = v + (y - p.length * 0.5 - v) * t;
                            if water(a, b) == Some(level)
                                && (0..8).all(|i| {
                                    let (s, c) = sin_cos(i as f32 * FRAC_PI_2 * 0.5);
                                    let (x, y) = (a + 0.78 * k * s, b + 0.78 * k * c);
                                    water(x, y) == Some(level) && level - ground(x, y) > 0.025
                                })
                            {
                                // The blossom in wilds.py starts at local z=0.013.
                                self.put(LILY, [a, b, level - 0.011 * k], [k; 3], sa * 3., 74.);
                                break;
                            }
                        }
                    } else if level - ground(u, v) < 0.37 && district != 3 {
                        self.put(REEDS, [u, v, ground(u, v) - 0.05], [1.14; 3], sa * 4., 91.);
                    }
                }
            }
            // The old berths all sat in the centre of the pool, sometimes
            // right on a crossing. Tie up along the bank, facing open water.
            let berth = match i {
                2 => Some((8., 18.66, 0.41)),
                3 => Some((14., 34.84, 1.2)),
                5 => Some((-8., 21.14, -0.93)),
                6 => Some((-6., 42.86, -1.36)),
                _ => None,
            };
            if let Some((across, down, yaw)) = berth {
                let k = 1.17;
                let deck = [x + across, y - down, p.level + 0.23 * k];
                for id in [PUNT, MARKET] {
                    self.put(id, deck, [k; 3], yaw, 186.);
                }
            }
            if district <= 1 && i % 2 == 0 {
                for j in 0..5 {
                    self.styled(
                        IBIS,
                        [
                            x + j as f32 * 1.88 - 4.,
                            y - 17. + (j as f32 - 2.).abs() * 2.2,
                            p.level + 16.4 + j as f32 * 0.53,
                        ],
                        [0.78; 3],
                        i as f32 + 0.4,
                        i as f32,
                        246.,
                    );
                }
            }
        }
    }

    fn moorings(&mut self) {
        for (i, mark) in PORTS.into_iter().enumerate() {
            let b = shelf(mark);
            let yaw = [-0.31, 0.39, -0.16][i];
            let size = [1.56, 2.52, 2.29][i];
            let (sn, cs) = sin_cos(yaw);
            let (x, y) = (b.x, b.y);
            let balloon = [
                x + cs * size * 5.,
                y - sn * size * 5.,
                b.top + 9. + size * 12.9,
            ];
            self.put(MAST, [x, y, b.top], [1.24; 3], yaw, 526.);
            self.styled(COURIER, balloon, [size; 3], yaw, i as f32, 505.);
            for side in [-1., 1.] {
                self.line(
                    [x, y, b.top + 9.4],
                    [
                        balloon[0] + side * cs * size * 2.2,
                        balloon[1] - side * sn * size * 2.2,
                        balloon[2] - 8.52 * size,
                    ],
                    0.068,
                    410.,
                );
            }
        }
    }

    fn cuttings(&mut self) {
        for (i, m) in PITS.into_iter().enumerate() {
            let b = shelf(m);
            let yaw = [0.41, 0.22, 0.57][i];
            let size = [1.80, 1.45, 1.36][i];
            self.put(EXCAVATOR, [b.x, b.y, b.top], [size; 3], yaw, 358.);
        }
        let dock = shelf(LOADING_DOCK);
        self.put(
            69,
            [dock.x + 0.65, dock.y - 0.93, dock.top],
            [1.16; 3],
            0.13,
            150.,
        );
        self.put(
            BOILER,
            [dock.x - 1.74, dock.y + 1.53, dock.top],
            [1.03; 3],
            -0.23,
            150.,
        );

        // Keep the eastern line north of the rotating buckets and carry
        // full hoppers over the intake stacks and the western tree canopy.
        let heights = [[18.5, 23., 21.5], [22., 31., 23.]];
        for (line, heights) in LIFTS.into_iter().zip(heights) {
            let mut previous: Option<[f32; 3]> = None;
            for (mark, height) in line.into_iter().zip(heights) {
                let b = shelf(mark);
                let top = b.top + height;
                // The cable is culled from the previous tower. Keep the
                // receiving tower through its entire fade at every setting.
                let reach = 355.
                    + previous.map_or(0., |[x, y, _]| {
                        Vec3::new(b.x - x, b.y - y, 0.).length() / FADE_START
                    });
                self.put(
                    TRESTLE,
                    [b.x, b.y, b.top],
                    [1., 1., height / 10.58],
                    0.,
                    reach,
                );
                let end = [b.x, b.y, top];
                if let Some([x, y, z]) = previous {
                    let dx = b.x - x;
                    let dy = b.y - y;
                    let length = exact_game_core::math::sqrt(dx * dx + dy * dy);
                    let yaw = atan2(-dy, dx);
                    self.line([x, y, z], end, 0.093, 355.);
                    // At the turnaround the rollers remain short of the pier.
                    let travel = (length * 0.444).min(length * 0.5 - 4.4);
                    let item = Item::place(
                        HOPPER,
                        [(x + b.x) * 0.5, (y + b.y) * 0.5, (z + top) * 0.5 + 0.32],
                        [1.12; 3],
                        yaw,
                        travel,
                    )
                    .slope((top - z) * (travel / length), 0.);
                    self.0.push(Decor {
                        id: HOPPER,
                        item,
                        radius: length * 0.55 + 6.,
                        distance: 273.,
                    });
                }
                previous = Some(end);
            }
        }
    }

    fn sanctuaries(&mut self) {
        for (i, mark) in TEMPLES.into_iter().enumerate() {
            let b = shelf(mark);
            let k = b.hx.min(b.hy) * 0.218;
            self.put(ORRERY, [b.x, b.y, b.top], [k; 3], i as f32 * 0.7, 395.);
        }
        for (i, &[x, y]) in FALLS.iter().enumerate().skip(14) {
            if !spillway::active(i) {
                self.put(
                    THRESHOLD,
                    [x, y + 5., foundation(x, y + 5.)],
                    [1.1; 3],
                    0.,
                    338.,
                );
            }
            let b = shelf(basalt_mark(i));
            if !site(b) && !landing(b.x, b.y) {
                self.put(BASALT, [b.x, b.y, b.top], [1.34; 3], 0.34, 243.);
            }
        }
    }

    pub(super) fn depot(
        &mut self,
        b: &Block,
        index: usize,
        district: usize,
        number: usize,
        rand: &mut impl FnMut() -> f32,
    ) {
        let (x, y, z) = (b.x, b.y, b.top);
        let yaw = if b.hx > b.hy { 0. } else { FRAC_PI_2 };
        let (len, depth) = (b.hx.max(b.hy), b.hx.min(b.hy));
        let (s, c) = sin_cos(yaw);
        let at = |u: f32, v: f32, h: f32| [x + c * u + s * v, y - s * u + c * v, z + h];

        let ribs = depth * 1.026;
        let along = len * 0.68;
        // A slope can bury the bottom of a long board, and a cargo stack
        // can hide the entire face. Survey the apron on both sides and
        // shift within the middle bay before making the sign smaller.
        let exposed = |side: f32, u: f32, half: f32, distances: &[f32]| {
            let steps = ceil(half * 6.) as i32;
            let mut drop = z - b.base;
            for i in 0..=steps {
                let t = u + half * (i as f32 * 2. / steps as f32 - 1.);
                for &offset in distances {
                    let [a, b, _] = at(t, side * (ribs + offset), 0.);
                    drop = drop.min(z - foundation(a, b));
                }
            }
            drop
        };
        let bay = along - 2.46;
        let mut best = f32::NEG_INFINITY;
        let mut panel = (0., 0., 0., 0.);
        for side in [-1., 1.] {
            let [a, b, _] = at(0., side * (depth + 4.), 0.);
            let track = path(a, b).clamp(0., 16.);
            'fit: for fraction in [1., 0.80, 0.62, 0.51] {
                let half = bay.min(5.85) * fraction;
                for offset in [0., -1., 1.] {
                    let shift = (bay - half) * offset;
                    let drop = exposed(
                        side,
                        shift,
                        half + 0.14,
                        &[0.05, 0.42, 0.9, 1.44, 2., 2.7, 3.6, 4.4, 5.2, 6.],
                    );
                    let score =
                        drop.min(4.2) + fraction * 1.55 - track * 0.023 - 0.08 * shift.abs();
                    if score > best {
                        best = score;
                        panel = (side, shift, half, drop);
                    }
                    if drop >= 4.2 && offset == 0. {
                        break 'fit;
                    }
                }
            }
        }
        let (sign, shift, half, drop) = panel;
        let face = yaw + if sign < 0. { 0. } else { PI };
        // Preserve the proportions of the digital type on short walls.
        // Leave a service entrance under the sign on a low facade. The
        // clear height beside the wall can differ from the viewing apron.
        let opening = exposed(sign, 0., 1.54, &[0.058, 0.26]);
        let height = ((drop - 1.16) / 2.18)
            .clamp(0.48, 1.08)
            .min(half * 0.35)
            .min(((opening - 3.48) / 2.18).clamp(0.69, 1.08));
        let half = half.min(height * 4.);
        let below = ((z - b.base) * 0.45)
            .min(4.1)
            .min((opening - 2.87 - 1.09 * height).max(0.59 + 1.09 * height))
            .min(drop - 1.09 * height - 0.64);
        let board = at(shift, sign * (ribs + 0.035), -below);
        self.styled(
            36,
            board,
            [0.84, half / 3.25, height],
            face - FRAC_PI_2,
            launch_range(board, face, half),
            136.,
        );
        self.put(
            40,
            at(0., sign * (ribs - depth - 0.007), b.base - z),
            [len * 0.70, depth * 2., z - b.base],
            face,
            136.,
        );
        let mut windows = [z; 2];
        for side in [-1., 1.] {
            let industrial = district == 2 || (index % 3 == 0 && side > 0.);
            for u in [-along, along] {
                // Use a short louver instead of an awning where the uphill
                // wall has little room between the eaves and the ground.
                let drop = exposed(side, u, 2.19, &[0., 0.16, 0.33]);
                let (id, width, reach, height, mount) = if industrial || drop < 3.45 {
                    (VENT, 1.15, 0.41, 1.15, 2.15)
                } else {
                    (SHUTTERS, 0.91, 0.19, 0.91, 2.85)
                };
                let above = ((z - b.base) * 0.145).clamp(0.78, 1.85).min(drop * 0.21);
                let k = ((drop - above - 0.31) / mount).clamp(0.23, 1.);
                let sill = &mut windows[usize::from(side > 0.)];
                *sill = sill.min(z - above - mount * k - 0.02);
                self.put(
                    id,
                    at(u, side * (ribs - 0.014), -above - mount * k),
                    [width * k.max(0.65), reach, height * k],
                    yaw + if side < 0. { 0. } else { PI },
                    137.,
                );
            }
        }

        self.loading_bays(
            b,
            district * 100 + number,
            sign,
            z - below - height * 1.09,
            windows,
        );
        if landing(x, y) {
            return;
        }
        // Keep the equipment on the spine of the roof. A setback measured
        // along both world axes put the feet off the short side of the depot.
        if district == 2 {
            if index % 3 == 1 {
                let k = (0.56 + rand() * 0.25).min((depth - 0.17) / 2.45);
                self.put(
                    28,
                    at(-len * 0.54, 0., 0.),
                    [k, k, k * (1. + rand())],
                    0.,
                    275.,
                );
            }
            self.put(BOILER, at(len * 0.55, 0., 0.), [0.89; 3], face, 158.);
            return;
        }
        let tank = index % 3 == 1 && depth > 1.76;
        if index % 4 != 0 {
            let k = 0.77 + rand() * 0.33;
            // Leave room for the cistern's flared cap, including when
            // the shortest building also draws the longest cabin.
            let length = if tank {
                k.min((len * 0.75 - 2.25) / 4.15)
            } else {
                k
            };
            let width = k.min((depth - 0.12) / 3.2);
            let center = if tank { -0.32 } else { -0.19 };
            self.put(
                29,
                at(len * center, 0., 0.),
                [length, width, k.min(0.56 + 0.54 * width)],
                face,
                212.,
            );
        }
        if tank {
            let k = 0.93_f32.min((depth - 0.13) / 1.97);
            self.put(TANK, at(len * 0.43, 0., 0.), [k; 3], face, 213.);
        }
        self.put(
            59,
            at(len - 1.14, 0., 0.),
            [0.76, 0.81, 0.74 + rand() * 0.46],
            yaw,
            165.,
        );
    }
}

#[test]
fn the_high_road_has_a_signal_at_each_large_landing() {
    let mut visited = 0;
    for s in spans().iter().filter(|s| s.crossing >= crossings().len()) {
        for [x, y, _] in s.ends {
            let b = nearby(x, y, 0.).next().unwrap();
            if b.hx.min(b.hy) < 4.5 {
                continue;
            }
            visited += 1;
            assert!(
                scenery().iter().any(|d| {
                    let (id, [u, v, z], _, _) = d.item.placement();
                    matches!(id, 73 | 75 | 78 | 83)
                        && (z - b.top).abs() < 0.1
                        && (b.x - u).abs() < b.hx
                        && (b.y - v).abs() < b.hy
                }),
                "missing signal at {x}, {y}"
            );
        }
    }
    assert!(visited >= 30);
}
