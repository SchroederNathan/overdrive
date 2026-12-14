//! The basin uses metres, +Y north, +Z up. Collision and presentation share
//! one triangulated height field, one set of ledges and one list of landmarks.
use exact_game_core::math::{floor as down, sin, sqrt};
use std::sync::OnceLock;

pub(crate) mod fixtures;
mod grips;
pub(crate) mod posts;
pub(crate) use grips::{prepare_grips, sway, Riding};
mod roadbed;
mod routes;
pub(crate) mod spillway;
pub(crate) mod wards;
pub(crate) use routes::landing;
#[path = "world/lots.rs"]
mod lots;
pub(crate) use lots::*;

/// Legal run entries at eight ordinary crossroads, two in each district.
pub const STARTS: [[f32; 2]; 8] = [
    [0., 0.],
    [-296., 84.],
    [289., 296.],
    [-186., 279.],
    [-369., 481.],
    [209., 493.],
    [-278., 761.],
    [272., 676.],
];
pub const OUTPOSTS: [[f32; 2]; 32] = [
    [2.6, 7.],
    [-6., 6.],
    [-303., 91.],
    [296., 303.],
    [-194., 287.],
    [-362., 488.],
    [202., 500.],
    [-270., 768.],
    [265., 684.],
    [-467., -59.],
    [-251., -86.],
    [144., -75.],
    [334., -46.],
    [214., 92.],
    [435., 107.],
    [-154., 56.],
    [-428., 195.],
    [-72., 217.],
    [30., 302.],
    [130., 162.],
    [421., 241.],
    [-315., 335.],
    [-212., 440.],
    [384., 415.],
    [-54., 511.],
    [102., 420.],
    [433., 576.],
    [-440., 667.],
    [-160., 621.],
    [143., 759.],
    [425., 791.],
    [62., 598.],
];
pub const FALLS: [[f32; 2]; 18] = [
    [-14., 30.],
    [-404., -20.],
    [-320., 120.],
    [-172., -44.],
    [88., 72.],
    [240., 40.],
    [396., 16.],
    [-444., 296.],
    [-156., 324.],
    [60., 264.],
    [264., 340.],
    [420., 356.],
    [-332., 520.],
    [244., 540.],
    [-396., 768.],
    [-304., 800.],
    [236., 724.],
    [444., 700.],
];

/// Footprint of the sealed court plus its south-facing threshold.
pub fn reserved(x: f32, y: f32, padding: f32) -> bool {
    (x.abs() <= 62. + padding && (y - 752.).abs() <= 62. + padding)
        || (x.abs() <= 19. + padding && (y - 670.5).abs() <= 19.5 + padding)
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub x: f32,
    pub y: f32,
    pub hx: f32,
    pub hy: f32,
    pub base: f32,
    pub top: f32,
    pub kind: u8,
}

pub(crate) const WEST: f32 = -500.;
pub(crate) const SOUTH: f32 = -140.;
const SIDE: f32 = 1000.;
pub(crate) const STEP: f32 = 4.;
pub(crate) const VERTS: usize = 251;

fn smooth(low: f32, high: f32, x: f32) -> f32 {
    let t = ((x - low) / (high - low)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Keep this survey in step with the district and trail materials in basin.wgsl.
pub fn sector(x: f32, y: f32) -> usize {
    let h = y + 34. * sin(0.016 * x) + 13. * sin(0.041 * x);
    [150., 378., 612.]
        .into_iter()
        .filter(|edge| h >= *edge)
        .count()
}

pub(crate) fn survey(x: f32, y: f32) -> [f32; 2] {
    [
        x + 13. * sin(0.022 * y) + 4.7 * sin(0.059 * y) - 2.3 * sin(0.118 * y)
            + 1.75 * sin(0.039 * (x - y)),
        y + 12. * sin(0.018 * x) - 6.3 * sin(0.042 * x) + 1.3 * sin(0.119 * x)
            - 2.2 * sin(0.037 * (x + y)),
    ]
}

/// Signed distance across a track. Ground pigment and verge vegetation
/// follow the same winding rows, diagonals and three orbital trails.
pub fn path(x: f32, y: f32) -> f32 {
    let [u, v] = survey(x, y);
    let gap = |d: f32, p: f32| (d - p * down(d / p + 0.5)).abs();
    let tracks = gap(u, 96.).min(gap(v, 96.)) - 1.79;
    let cuts =
        gap(u - v + 96., 288.).min(gap(u + v - 96., 384.)) * std::f32::consts::FRAC_1_SQRT_2 - 1.07;
    let rings = gap(sqrt(u * u + (v - 360.) * (v - 360.)) - 109., 163.) - 1.43;
    tracks.min(cuts).min(rings)
}

pub(crate) fn crossings() -> &'static [[f32; 2]] {
    static CROSSINGS: OnceLock<Vec<[f32; 2]>> = OnceLock::new();
    CROSSINGS.get_or_init(|| {
        let mut nodes = Vec::new();
        for j in -1..=9 {
            for i in -5..=5 {
                let (a, b) = (i as f32 * 96., j as f32 * 96.);
                let (mut x, mut y) = (a, b);
                // Invert the road warp for the actual junction, including on
                // both sides of a bend. The warp is contractive at this scale.
                for _ in 0..12 {
                    let [u, v] = survey(x, y);
                    x += a - u;
                    y += b - v;
                }
                if x.abs() < 486. && (-126. ..846.).contains(&y) && !reserved(x, y, 7.) {
                    nodes.push([x, y]);
                }
            }
        }
        nodes
    })
}

fn landscape(x: f32, y: f32) -> f32 {
    // A high west saddle and its wind towers look down into the mine.
    let height =
        32. * smooth(94., 254., y) - 38. * smooth(310., 464., y) + 24. * smooth(526., 693., y);
    let rolling = 5.8 * sin(0.029 * x + 0.017 * y)
        + 4.2 * sin(0.031 * y - 0.023 * x)
        + 2.1 * sin(0.061 * x) * sin(0.073 * y)
        + 0.36 * sin(0.19 * x + 0.13 * y);
    let rim = smooth(429., 502., x.abs().max((y - 360.).abs()));
    let slope = height + rolling + rim * (24. + 6. * sin(0.054 * x + 0.037 * y));
    let yard = smooth(0., 43., (x.abs() - 16.).max((y - 10.).abs() - 22.));
    let court = (x.abs() - 67.)
        .max((y - 752.).abs() - 67.)
        .min((x.abs() - 24.).max((y - 670.).abs() - 24.));
    18. + (slope * yard - 18.) * smooth(0., 54., court)
}

#[derive(Clone, Copy)]
pub(crate) struct Pool {
    pub half_width: f32,
    pub length: f32,
    pub level: f32,
}

pub(crate) fn pool(i: usize) -> Pool {
    static POOLS: OnceLock<[Pool; FALLS.len()]> = OnceLock::new();
    POOLS.get_or_init(|| {
        std::array::from_fn(|j| {
            let [x, y] = FALLS[j];
            let (half_width, length) = if j == 0 {
                (10., 22.)
            } else {
                [(16., 44.), (20., 56.), (16., 36.), (24., 64.), (12., 32.)][j % 5]
            };
            Pool {
                half_width,
                length,
                level: landscape(x, y - length * 0.42) - 0.18,
            }
        })
    })[i]
}

fn sample(x: f32, y: f32) -> f32 {
    let mut z = landscape(x, y);
    for (i, [u, v]) in FALLS.into_iter().enumerate() {
        let dx = x - u;
        let dy = v - y;
        if dx.abs() > 64. || !(-40. ..106.).contains(&dy) {
            continue;
        }
        let Pool {
            level,
            half_width,
            length,
        } = pool(i);
        let edge = (dx.abs() - half_width).max(dy - length).max(-dy);
        let blend = 1. - smooth(0., if i == 0 { 4. } else { 32. }, edge);
        if blend == 0. {
            continue;
        }
        // Anchor every outer grid vertex above the liquid. A single level
        // plane can now intersect the bank without protruding on its far side.
        let t = dy / length;
        let wave = sin(t * 7. + i as f32) * sin(t * std::f32::consts::PI);
        let width = 5.6 + (half_width - 8.) * smooth(0., 0.4, t);
        // A wider bowl catches the fall, then one bank cuts in towards the
        // tail. Leave the narrow sluices and every outlet lip undisturbed.
        let tail = if half_width >= 16. {
            smooth(0.51, 0.975, t)
        } else {
            0.
        };
        let bend = wave * 0.11 + 0.16 * tail * sin(i as f32 * 3.17 + 1.3);
        let side = (dx + bend * half_width).abs() - width * (1. - 0.48 * tail);
        let reach = (
            (side + 4.5).max(0.) / 4.5,
            (dy - 0.62 * length).max(0.) / (0.33 * length),
        );
        let shore = reach.0 * reach.0 + reach.1 * reach.1;
        let bank = smooth(0.12, 1.13, shore).max(1. - smooth(-4., 0., dy));
        let lip = if i == 0 { 0.18 } else { 0.57 };
        let basin = level + lip - (lip + 0.91) * (1. - bank);
        z += (basin - z) * blend;
    }
    // Grade the freight yards through the first stride of each staircase.
    // The approach from either side always starts at the bottom step.
    for &[u, v] in &OUTPOSTS[9..] {
        let dx = (x - u).abs();
        let dy = (y - v).abs();
        if dx < 38. && dy < 26. {
            let edge = (dx - 19.).max(dy - 8.);
            z += (landscape(u, v) - z) * (1. - smooth(0., 18., edge));
        }
    }
    z
}

pub(crate) fn heights() -> &'static [f32] {
    static GRID: OnceLock<Vec<f32>> = OnceLock::new();
    GRID.get_or_init(|| {
        let mut grid: Vec<f32> = (0..VERTS * VERTS)
            .map(|i| {
                sample(
                    WEST + (i % VERTS) as f32 * STEP,
                    SOUTH + (i / VERTS) as f32 * STEP,
                )
            })
            .collect();
        roadbed::grade(&mut grid);
        spillway::grade(&mut grid);
        wards::grade(&mut grid);
        grid
    })
}

/// Piecewise linear, using the same SW–NE split as the terrain mesh.
pub fn ground(x: f32, y: f32) -> f32 {
    interpolate(heights(), x, y)
}
fn interpolate(grid: &[f32], x: f32, y: f32) -> f32 {
    let u = (x - WEST).clamp(0., SIDE) / STEP;
    let v = (y - SOUTH).clamp(0., SIDE) / STEP;
    let i = (u as usize).min(VERTS - 2);
    let j = (v as usize).min(VERTS - 2);
    let (a, b) = (u - i as f32, v - j as f32);
    let k = i + j * VERTS;
    let (sw, ne) = (grid[k], grid[k + 1 + VERTS]);
    if a >= b {
        sw * (1. - a) + grid[k + 1] * (a - b) + ne * b
    } else {
        sw * (1. - b) + grid[k + VERTS] * (b - a) + ne * a
    }
}

/// Water rendering uses these same horizontal rectangles. The depth buffer
/// clips to the triangular bank and any solid rising out of the shallows.
pub fn water(x: f32, y: f32) -> Option<f32> {
    for (i, [u, v]) in FALLS.into_iter().enumerate() {
        if (x - u).abs() > 24. || y > v || y < v - 64. {
            continue;
        }
        let p = pool(i);
        if (x - u).abs() <= p.half_width && y >= v - p.length && foundation(x, y) < p.level {
            return Some(p.level);
        }
    }
    None
}

const CELL: f32 = 32.;
pub(crate) const CELLS: usize = 32;
pub(crate) fn column(x: f32) -> usize {
    (((x - WEST) / CELL) as usize).min(CELLS - 1)
}
pub(crate) fn row(y: f32) -> usize {
    (((y - SOUTH) / CELL) as usize).min(CELLS - 1)
}

struct Layout {
    blocks: Vec<Block>,
    bins: Vec<Vec<usize>>,
}
fn layout() -> &'static Layout {
    static DATA: OnceLock<Layout> = OnceLock::new();
    DATA.get_or_init(|| {
        let blocks = build();
        let mut bins = vec![Vec::new(); CELLS * CELLS];
        for (n, b) in blocks.iter().enumerate() {
            for iy in row(b.y - b.hy)..=row(b.y + b.hy) {
                for ix in column(b.x - b.hx)..=column(b.x + b.hx) {
                    bins[iy * CELLS + ix].push(n);
                }
            }
        }
        Layout { blocks, bins }
    })
}

pub fn blocks() -> &'static [Block] {
    &layout().blocks
}

/// Query the square centred on (x,y), visiting a block once even when its
/// footprint straddles several cells. No temporary set or heap allocation.
pub fn nearby(x: f32, y: f32, radius: f32) -> impl Iterator<Item = &'static Block> {
    let data = layout();
    let r = radius.max(0.);
    let (x0, x1) = (column(x - r), column(x + r));
    let (y0, y1) = (row(y - r), row(y + r));
    (y0..=y1).flat_map(move |j| {
        (x0..=x1).flat_map(move |i| {
            data.bins[i + j * CELLS].iter().filter_map(move |&index| {
                let b = &data.blocks[index];
                ((x - b.x).abs() <= r + b.hx
                    && (y - b.y).abs() <= r + b.hy
                    && column(b.x - b.hx).max(x0) == i
                    && row(b.y - b.hy).max(y0) == j)
                    .then_some(b)
            })
        })
    })
}

pub fn floor(x: f32, y: f32) -> f32 {
    fixtures::floor(x, y, foundation(x, y))
}

// The structures and the land they stand on must be available while the
// scenery is still being placed. The resulting survey supplies the props.
pub(crate) fn foundation(x: f32, y: f32) -> f32 {
    let data = layout();
    let mut z = ground(x, y);
    for &i in &data.bins[column(x) + row(y) * CELLS] {
        let b = &data.blocks[i];
        if (x - b.x).abs() <= b.hx && (y - b.y).abs() <= b.hy {
            z = z.max(b.top);
        }
    }
    z
}

const ROCK: u8 = 0;
const STEEL: u8 = 1;
const CARGO: u8 = 2;
const BASALT: u8 = 3;
const FALL: u8 = 4;
const DECK: u8 = 5;

impl Block {
    fn new(kind: u8, [x, y]: [f32; 2], [hx, hy]: [f32; 2], rise: f32) -> Self {
        // Sink the base into the lowest intersected triangle so mesa rims
        // never float above a hillside.
        let mut base = ground(x, y);
        let mut high = base;
        for j in down((y - hy) / STEP) as i32..=down((y + hy) / STEP) as i32 + 1 {
            for i in down((x - hx) / STEP) as i32..=down((x + hx) / STEP) as i32 + 1 {
                let h = ground(i as f32 * STEP, j as f32 * STEP);
                base = base.min(h);
                high = high.max(h);
            }
        }
        Self {
            x,
            y,
            hx,
            hy,
            base: base - 0.35,
            top: (ground(x, y) + rise).max(high + 0.2),
            kind,
        }
    }
}

fn in_pool(x: f32, y: f32, r: f32) -> bool {
    FALLS.iter().enumerate().any(|(i, &[u, v])| {
        let p = pool(i);
        (x - u).abs() < p.half_width + r && y > v - p.length - r && y < v + 12. + r
    })
}

fn can_build(blocks: &[Block], x: f32, y: f32, hx: f32, hy: f32) -> bool {
    let r = hx.max(hy);
    if x.abs() + hx > 495.
        || y - hy < -135.
        || y + hy > 855.
        || reserved(x, y, r + 6.)
        || in_pool(x, y, r + 1.)
        || STARTS
            .iter()
            .any(|&[u, v]| (x - u).abs() < hx + 12. && (y - v).abs() < hy + 12.)
        || (x.abs() < 15. + hx && (y - 12.).abs() < 20. + hy)
        || blocks
            .iter()
            .any(|b| (x - b.x).abs() < hx + b.hx + 1. && (y - b.y).abs() < hy + b.hy + 1.)
    {
        return false;
    }
    // Test the footprint along both axes. Avoid blocking a track where
    // it rounds a corner between widely separated samples.
    let nx = (hx * 0.5) as usize + 1;
    let ny = (hy * 0.5) as usize + 1;
    (0..=ny).all(|j| {
        let v = y - hy + 2. * hy * j as f32 / ny as f32;
        (0..=nx).all(|i| {
            let u = x - hx + 2. * hx * i as f32 / nx as f32;
            path(u, v) > 0.85
        })
    })
}

fn build() -> Vec<Block> {
    // The first two salvage vaults sit at an existing wall and a low crate.
    let mut blocks = vec![
        Block::new(CARGO, [-6., 6.], [1.5, 2.], 1.6),
        Block::new(STEEL, [6., 14.], [1.5, 9.], 6.),
    ];
    for (i, [x, y]) in FALLS.into_iter().enumerate() {
        let height =
            [18., 26., 16., 22., 33., 17.][i % 6] + if sector(x, y) == 1 { 15. } else { 0. };
        blocks.push(Block::new(FALL, [x, y + 6.], [6., 6.], height));
        // Anchor the spillway to a stepped rock shelf. Its sides are
        // deliberately unequal, breaking the cliff silhouette.
        for sign in [-1., 1.] {
            let span = if (sign > 0.) == (i % 2 == 0) { 5. } else { 8. };
            let u = x + sign * (6. + span);
            let v = y + 5. + 2. * sign;
            let rises = if span == 5. {
                height * 0.52
            } else {
                height * 1.27
            };
            if STARTS
                .iter()
                .all(|&[a, b]| (a - u).abs() > span + 5. || (b - v).abs() > 14.)
                && !reserved(u, v, span + 3.)
                && !(u.abs() < 5. && v < 40. && v > 0.)
            {
                blocks.push(Block::new(ROCK, [u, v], [span, 7.], rises));
            }
        }
    }

    // Lift the larger shelters, then stagger low stacked freight up one
    // side. Each outpost can be reached by climbing even without a grapple.
    for (i, [x, y]) in OUTPOSTS.into_iter().enumerate().skip(2) {
        let steps = if i < 9 { 0 } else { [0, 1, 0, 3, 1, 2][i % 6] };
        let height = 1.5 * (steps + 1) as f32;
        let deck = Block::new(DECK, [x, y], [3.65, 3.48], height);
        let side = if x < 0. { -1. } else { 1. };
        for step in 0..steps {
            let u = x + side * (5.14 + 3. * step as f32);
            let mut cargo = Block::new(CARGO, [u, y], [1.5, 1.78], 1.36);
            cargo.top = deck.top - 1.5 * (step + 1) as f32;
            if cargo.top > ground(u, y) + 0.2 && !reserved(u, y, 3.) {
                blocks.push(cargo);
            }
        }
        blocks.push(deck);
    }

    // At the mine, wind farm, floodplain and column fields the same road
    // network passes different buildings and different natural formations.
    let mut seed = 0x3b55_6aa9u32;
    let mut roll = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    };
    for j in 0..22 {
        for i in 0..22 {
            let px = -472.5 + i as f32 * 45.;
            let py = -112.5 + j as f32 * 45.;
            let area = sector(px, py);
            let family = roll();
            let works = family < [0.22, 0.16, 0.55, 0.23][area];
            let spire = area == 3 && !works && family < 0.85;
            let kind = if works {
                STEEL
            } else if spire {
                BASALT
            } else {
                ROCK
            };
            let (short, long, rise) = if works {
                (1.65 + roll() * 2.2, 7.5 + roll() * 5.7, 4.4 + roll() * 7.2)
            } else if spire {
                (2.3 + 3.8 * roll(), 4.2 + 2.6 * roll(), 13. + 38. * roll())
            } else {
                (
                    4.6 + roll() * 5.4,
                    6. + roll() * 6.8,
                    [11., 21., 7., 9.][area] + [16., 46., 14., 22.][area] * roll(),
                )
            };
            let (hx, hy) = if roll() > 0.54 {
                (short, long)
            } else {
                (long, short)
            };
            let mut center = None;
            for _ in 0..10 {
                let (x, y) = (px + 34. * (roll() - 0.5), py + 34. * (roll() - 0.5));
                if can_build(&blocks, x, y, hx, hy) {
                    center = Some([x, y]);
                    break;
                }
            }
            let Some([x, y]) = center else {
                continue;
            };
            blocks.push(Block::new(kind, [x, y], [hx, hy], rise));

            // One side scales up into a ridge, the other breaks into
            // traversable ledges. Leave gaps between neighbouring groups.
            let side = if roll() > 0.5 { 1. } else { -1. };
            for part in 0..3 {
                let sign = if part == 1 { -side } else { side };
                let (width, depth, h, material) = match (works, part) {
                    (true, 0) => (2.1, 1.5, 1.46, CARGO),
                    (true, 1) => (3.6, 3.2, rise * 0.46, DECK),
                    (true, _) => (1.7, 3.4, 2.9, CARGO),
                    (false, 0) => (hx * 0.64, hy * 0.77, rise * (0.48 + 0.4 * roll()), kind),
                    (false, 1) => (
                        hx * 0.71,
                        hy * 0.56,
                        rise * 0.32,
                        if area == 1 { DECK } else { kind },
                    ),
                    (false, _) => (2.9, 2.6, 1.55, if area == 2 { CARGO } else { ROCK }),
                };
                let (u, v) = if part == 2 {
                    (x + hx * (roll() - 0.5), y + sign * (hy + depth + 1.2))
                } else {
                    (x + sign * (hx + width + 1.2), y + hy * (roll() - 0.5))
                };
                if can_build(&blocks, u, v, width, depth) {
                    blocks.push(Block::new(material, [u, v], [width, depth], h));
                }
            }
        }
    }
    wards::build(&mut blocks);
    spillway::cut_approaches(&mut blocks);
    blocks
}

/// Each crossroads has a nearby launch, biased towards the flattest
/// available shoulder so the plate can sit flush with the lane.
pub fn pads() -> &'static [[f32; 3]] {
    static PADS: OnceLock<Vec<[f32; 3]>> = OnceLock::new();
    PADS.get_or_init(|| {
        let mut points = vec![[3., 26., 0.]];
        for (i, &[cx, cy]) in crossings().iter().enumerate() {
            if cx.abs() < 1. && cy.abs() < 1. {
                continue;
            }
            let mut best = 0.87;
            let mut pick = None;
            for k in 0..12 {
                let angle = (i * 13 + k * 5) as f32 * std::f32::consts::FRAC_PI_6;
                let (sn, cs) = exact_game_core::math::sin_cos(angle);
                let x = cx + 14.5 * sn;
                let y = cy + 14.5 * cs;
                if x.abs() > 492.
                    || !(-132. ..852.).contains(&y)
                    || reserved(x, y, 4.)
                    || in_pool(x, y, 2.)
                    || nearby(x, y, 2.1).next().is_some()
                {
                    continue;
                }
                let z = ground(x, y);
                let slope = (ground(x + 1., y) - ground(x - 1., y)).abs()
                    + (ground(x, y + 1.) - ground(x, y - 1.)).abs();
                if slope < best {
                    best = slope;
                    pick = Some([x, y, z]);
                }
            }
            if let Some(p) = pick {
                points.push(p);
            }
        }
        points.extend(spillway::lifts().iter().map(|lift| lift.plate));
        points
    })
}

pub const GRAPPLE_RANGE: f32 = 88.;

/// Return the first grip on the reticle ray. The near side of the contact
/// stays visible to the same obstruction check as the line during a swing.
pub fn anchor(x: f32, y: f32, z: f32, dir: [f32; 3]) -> Option<[f32; 3]> {
    anchor_at([x, y, z], dir, 0).map(|(point, _)| point)
}

/// Exact queries still see the holes between planks and lamp leads.
/// Only a player cast into empty space may seek a neighboring surface.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Grip {
    pub point: [f32; 3],
    pub riding: Option<Riding>,
    pub assisted: bool,
}

pub(crate) fn grapple_at(eye: [f32; 3], dir: [f32; 3], tick: u32) -> Option<Grip> {
    cast(eye, dir, tick, true)
}

fn anchor_at(eye: [f32; 3], dir: [f32; 3], tick: u32) -> Option<([f32; 3], Option<Riding>)> {
    cast(eye, dir, tick, false).map(|hit| (hit.point, hit.riding))
}

fn cast(eye: [f32; 3], dir: [f32; 3], tick: u32, assist: bool) -> Option<Grip> {
    let [x, y, z] = eye;
    let [dx, dy, dz] = dir;
    let magnitude = sqrt(dx * dx + dy * dy + dz * dz);
    if magnitude == 0. {
        return None;
    }
    let ray = |d: f32| {
        let k = d / magnitude;
        [x + dx * k, y + dy * k, z + dz * k]
    };
    let mut lo = 0.;
    let mut hi = GRAPPLE_RANGE;
    if terrain_clear(eye, ray(hi)) {
        lo = hi;
    } else {
        for _ in 0..15 {
            let mid = (lo + hi) * 0.5;
            if terrain_clear(eye, ray(mid)) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
    }
    let mut hinge = None;
    if let Some((t, carrier)) = grips::contact(eye, ray(lo), tick) {
        lo *= t;
        hinge = carrier;
    } else if lo == GRAPPLE_RANGE {
        return if assist {
            grips::assist(eye, dir.map(|d| d / magnitude), tick)
        } else {
            None
        };
    }
    let hit = ray(lo - 0.01);
    (lo > 2. && hit[0].abs() <= 500. && (-140. ..=860.).contains(&hit[1])).then(|| Grip {
        point: hit,
        riding: hinge.map(|k| k.catch(hit, tick)),
        assisted: false,
    })
}

#[cfg(test)]
pub(crate) fn line_clear(a: [f32; 3], b: [f32; 3]) -> bool {
    clear_at(a, b, 0)
}

pub(crate) fn clear_at(a: [f32; 3], b: [f32; 3], tick: u32) -> bool {
    terrain_clear(a, b) && grips::contact(a, b, tick).is_none()
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Span {
    pub crossing: usize,
    pub ends: [[f32; 3]; 2],
    pub center: [f32; 3],
    pub axis: [f32; 2],
    pub half: f32,
    pub height: f32,
    pub depth: f32,
    // Change in deck datum over half the span, independent of cable sag.
    rise: f32,
}
impl Span {
    pub fn grade(&self) -> [f32; 2] {
        self.axis
            .map(|component| component * (self.rise / self.half))
    }

    // Each survey has a different clearance. The four profiles run from
    // the Exchange over the high plateau to the basalt gateway.
    pub fn arch_mesh(&self) -> usize {
        arch_design(self.crossing).0
    }

    pub fn arch(&self) -> bool {
        self.depth > 0.
    }
}
fn arch_design(crossing: usize) -> (usize, f32) {
    // Measured rise is scaled by the chosen profile, independently of the
    // two landing elevations. Both shoulders are exactly flush.
    match crossing {
        2 | 13 | 16 | 29 | 45 => (118, 0.267),
        4 | 22 | 36 | 52 | 91 => (119, 0.532),
        11 | 18 | 27 | 38 | 61 | 82 => (120, 0.192),
        84 | 89 | 93 | 98 | 100 => (121, 0.378),
        _ => panic!("unknown crossing {crossing}; fix: choose a profile in arch_design"),
    }
}

// The first edge of every baked walking strip has 17 stations, spaced by
// one eighth of the half span. The height map and the art cannot diverge.
fn crest(model: usize, t: f32) -> f32 {
    static CURVES: OnceLock<[[f32; 17]; 4]> = OnceLock::new();
    let curves = CURVES.get_or_init(|| {
        let mut meshes = crate::landscape::archive::field().skip(118);
        std::array::from_fn(|_| {
            let points = meshes
                .next()
                .expect("missing crossing; fix: run art/passages.py")
                .points();
            std::array::from_fn(|i| {
                f32::from_le_bytes(points[i * 16 + 8..i * 16 + 12].try_into().unwrap())
            })
        })
    });
    let profile = &curves[model - 118];
    let u = ((t + 1.) * 8.).clamp(0., 16.);
    let j = (u as usize).min(15);
    profile[j] + (u - j as f32) * (profile[j + 1] - profile[j])
}

pub(crate) fn spans() -> &'static [Span] {
    static DATA: OnceLock<Vec<Span>> = OnceLock::new();
    DATA.get_or_init(|| {
        // Survey marks inside the two bearing ledges. For stone, the last
        // two values are rise and thickness. Cables use deck datum and zero.
        let survey: &[(usize, [f32; 2], [f32; 2], f32, f32)] = &[
            (2, [-300., -62.], [-330., -121.], 41.71, 19.89),
            (4, [-69., -69.], [-113., -125.], 36.254837, 22.23206),
            (11, [-411., 38.], [-390., -13.], 35.638298, 18.74241),
            (13, [-183., -41.], [-234., 16.], 41.3, 19.63),
            (16, [111., 13.], [123., -53.], 31.57243, 16.94182),
            (18, [303., 35.], [309., -15.], 31.69, 14.51),
            (22, [-273., 64.], [-334., 123.], 49.428802, 12.48032),
            (27, [208., 125.], [170., 118.], 25.0, 12.95),
            (29, [340., 63.], [412., 68.], 37.66727, 11.862785),
            (32, [-337., 211.], [-395., 193.], 71.219086, 0.),
            (34, [-135., 192.], [-209., 233.], 92.463615, 0.),
            (36, [-14., 234.], [-13., 168.], 41.63, 19.84),
            (38, [126., 234.], [118., 157.], 27.41, 14.41),
            (45, [-153., 353.], [-102., 353.], 32.2, 14.96),
            (48, [161., 352.], [188., 255.], 42.145775, 0.),
            (50, [367., 300.], [376., 254.], 97.12382, 0.),
            (52, [-422., 347.], [-473., 341.], 32.25, 22.47),
            (55, [-241., 393.], [-197., 354.], 47.881775, 0.),
            (57, [-28., 400.], [17., 374.], 69.5, 0.),
            (59, [211., 412.], [185., 351.], 48.89057, 0.),
            (61, [396., 396.], [337., 353.], 45.85, 20.62),
            (64, [-347., 457.], [-395., 456.], 20.832901, 0.),
            (66, [-186., 506.], [-164., 428.], 22.85244, 0.),
            (68, [34., 525.], [-23., 444.], 13.77948, 0.),
            (73, [-415., 618.], [-369., 615.], 39.25, 0.),
            (75, [-173., 597.], [-214., 528.], 12.234971, 0.),
            (77, [11., 601.], [-13., 556.], 49.25, 0.),
            (80, [252., 599.], [329., 569.], 17.85433, 0.),
            (82, [489., 613.], [415., 591.], 42.9, 14.63),
            (84, [-334., 699.], [-280., 649.], 39.747368, 12.10664),
            (89, [257., 652.], [208., 669.], 32.37, 12.59),
            (91, [478., 656.], [427., 644.], 33.24, 13.46),
            // Leave the launch over the western shrine unobstructed.
            // This arch follows the ridge from the shelf beside the gate.
            (93, [-434., 839.], [-410., 771.], 23.62, 12.92),
            (98, [189., 801.], [241., 744.], 40.4, 12.21),
            (100, [353., 802.], [373., 714.], 44.75, 16.17),
        ];
        let mut spans = survey
            .iter()
            .map(|&(crossing, a, b, height, depth)| {
                let ends = [a, b].map(|[x, y]| {
                    let block = nearby(x, y, 0.)
                        .next()
                        .expect("missing span support; fix: move the survey mark inside a ledge");
                    [block.x, block.y, block.top]
                });
                let [[x, y, p], [u, v, q]] = ends;
                let (dx, dy) = (u - x, v - y);
                let length = sqrt(dx * dx + dy * dy);
                let (z, rise, height) = if depth > 0. {
                    (
                        (p + q) * 0.5,
                        (q - p) * 0.5,
                        height * arch_design(crossing).1,
                    )
                } else {
                    (height, 0., height)
                };
                Span {
                    crossing,
                    ends,
                    center: [(x + u) * 0.5, (y + v) * 0.5, z],
                    axis: [dx / length, dy / length],
                    half: length * 0.5,
                    height,
                    rise,
                    depth,
                }
            })
            .collect();
        routes::extend(&mut spans);
        spans
    })
}

/// Only catch feet on or above the top skin. A player beneath a span
/// keeps the ordinary terrain and block supports, even while ascending.
pub(crate) fn span_support(x: f32, y: f32, high: f32) -> Option<f32> {
    span_below(x, y, high).map(|(_, z)| z)
}

/// Keep the identity of the highest supporting surface so pursuers can
/// follow the same bridge or arch without riding a different one overhead.
pub(crate) fn span_below(x: f32, y: f32, high: f32) -> Option<(&'static Span, f32)> {
    let mut best = None;
    for span in spans() {
        if let Some(top) = span.top_at(x, y) {
            if top <= high && best.is_none_or(|(_, h)| top > h) {
                best = Some((span, top));
            }
        }
    }
    best
}

impl Span {
    pub(crate) fn half_width(&self) -> f32 {
        if self.arch() {
            0.115 * self.depth
        } else {
            0.83
        }
    }

    pub(crate) fn top_at(&self, x: f32, y: f32) -> Option<f32> {
        let [cx, cy, z] = self.center;
        let [u, v] = self.axis;
        let (dx, dy) = (x - cx, y - cy);
        let across = dy * u - dx * v;
        if across.abs() > self.half_width() {
            return None;
        }
        let t = (dx * u + dy * v) / self.half;
        let top = if self.arch() {
            if t.abs() > 1.00001 {
                return None;
            }
            z + self.rise * t + self.height * crest(self.arch_mesh(), t)
        } else {
            // The bridge planks follow the same parabolic sag as the cables.
            if t.abs() > 1.005 {
                return None;
            }
            z + self.rise * t + 1.12 * (0.056 + 1.65 * (t * t - 1.))
        };
        Some(top)
    }
}

impl Block {
    fn obstructs(&self, a: [f32; 3], d: [f32; 3]) -> bool {
        let mut lo = 0_f32;
        let mut hi = 1_f32;
        for (p, v, min, max) in [
            (a[0], d[0], self.x - self.hx, self.x + self.hx),
            (a[1], d[1], self.y - self.hy, self.y + self.hy),
            (a[2], d[2], self.base, self.top),
        ] {
            if v == 0. {
                if p < min || p > max {
                    return false;
                }
            } else {
                let (a, b) = ((min - p) / v, (max - p) / v);
                lo = lo.max(a.min(b));
                hi = hi.min(a.max(b));
                if lo > hi {
                    return false;
                }
            }
        }
        true
    }
}

/// Combat sightlines keep the two arenas separate. The grapple checks
/// the actual stepped ramparts and projecting door relief in grips.
pub fn clear(a: [f32; 3], b: [f32; 3]) -> bool {
    // The seal opens only during the scripted crossing. Use four planes
    // instead of enclosing the interior in a solid, so both combatants
    // in the court have clear lines of sight to one another.
    if a[1].max(b[1]) >= 690. && a[1].min(b[1]) <= 814. {
        let delta = std::array::from_fn(|i| b[i] - a[i]);
        for (x, y, hx, hy) in [
            (-62., 752., 0., 62.),
            (62., 752., 0., 62.),
            (0., 690., 62., 0.),
            (0., 814., 62., 0.),
        ] {
            let wall = Block {
                x,
                y,
                hx,
                hy,
                base: 18.,
                top: 64.,
                kind: BASALT,
            };
            if wall.obstructs(a, delta) {
                return false;
            }
        }
    }
    terrain_clear(a, b) && fixtures::clear(a, b)
}

/// A ray can cross a terrain triangle edge only when x, y, or x-y is a
/// multiple of the mesh spacing. Checking those crossings and both ends
/// bounds the entire ray, without a fixed sampling interval.
fn terrain_clear(a: [f32; 3], b: [f32; 3]) -> bool {
    if a[2] <= ground(a[0], a[1]) || b[2] <= ground(b[0], b[1]) {
        return false;
    }
    let [dx, dy, dz] = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let range = dx.abs().max(dy.abs()) * 0.5;
    for block in nearby(a[0] + dx * 0.5, a[1] + dy * 0.5, range) {
        if block.obstructs(a, [dx, dy, dz]) {
            return false;
        }
    }
    for (start, step) in [(a[0], dx), (a[1], dy), (a[0] - a[1], dx - dy)] {
        let end = start + step;
        let mut edge = STEP * (down(start.min(end) / STEP) + 1.);
        while edge < start.max(end) {
            let t = (edge - start) / step;
            if a[2] + dz * t <= ground(a[0] + dx * t, a[1] + dy * t) {
                return false;
            }
            edge += STEP;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn movement_fixtures_are_part_of_an_open_crossing() {
        assert_eq!(ground(0., 0.), 0.);
        assert_eq!(water(0., 0.), None);
        assert_eq!(floor(-6., 6.), 1.6);
        assert_eq!(foundation(6., 14.), 6.);
        assert_eq!(floor(6., 8.), 6.);
        assert!(floor(6., 14.) > 8.4);
        assert_eq!(pads()[0], [3., 26., 0.]);
        let eye = [0., 0., 1.65];
        assert!(clear(eye, [0., 26., 1.65]));
        assert!(!clear(eye, [12., 22., 1.65]));
    }

    #[test]
    fn grapple_aim_hits_the_first_surface_and_never_snaps_to_the_old_rings() {
        let aim = |dir| anchor(0., 0., 1.65, dir);
        let near = aim([12., 22., 1.]).unwrap();
        assert!((near[0] - 4.5).abs() < 0.04 && (near[1] - 8.25).abs() < 0.04);
        assert!(clear([0., 0., 1.65], near));
        let ground = aim([0., 8., -1.65]).unwrap();
        assert!((ground[1] - 8.).abs() < 0.04 && ground[2].abs() < 0.04);
        assert_eq!(aim([0., 0., 0.]), None);
        assert_eq!(aim([0., 0., 1.]), None);
        assert_ne!(aim([1., 21., 9.35]), Some([1., 21., 11.]));
    }

    #[test]
    fn grapple_reaches_the_inner_faces_of_both_court_walls_from_the_threshold() {
        for x in [-62., 62.] {
            let hook = anchor(0., 699., 19.65, [x, 23., 17.35]).unwrap();
            assert!((58.4..60.2).contains(&(hook[0] * x.signum())), "{hook:?}");
            assert!(line_clear([0., 699., 19.65], hook));
            assert!(!clear([0., 681., 19.65], hook));
        }
    }

    #[test]
    fn grapple_passes_over_the_crenellations_below_the_sightline_ceiling() {
        let eye = [30., 730., 19.65];
        let sky = [30., 690., 63.];
        assert!(!clear(eye, sky));
        assert!(line_clear(eye, sky));
        assert_eq!(anchor(eye[0], eye[1], eye[2], [0., -40., 43.35]), None);
    }

    #[test]
    fn grapple_catches_the_closed_seal_and_its_lintel_before_the_centre_plane() {
        for height in [33., 52.] {
            let eye = [3., 730., height];
            let hit = anchor(eye[0], eye[1], eye[2], [0., -1., 0.]).unwrap();
            assert!((692. ..694.).contains(&hit[1]), "{hit:?}");
            assert!(line_clear(eye, hit));
            assert!(!line_clear(eye, [3., 691., height]));
        }
    }

    #[test]
    fn grapple_distinguishes_span_undersides_from_the_openings_beside_them() {
        for arch in [true, false] {
            let span = spans().iter().find(|s| s.arch() == arch).unwrap();
            let [cx, cy, _] = span.center;
            let [a, b] = span.axis;
            // A board centre, between two planks' narrow air gaps.
            let x = cx + 0.042 * span.half * a;
            let y = cy + 0.042 * span.half * b;
            let top = span.top_at(x, y).unwrap();
            let z = top - if arch { span.height * 0.55 } else { 4. };
            let hit = anchor(x, y, z, [0., 0., 1.]).expect("underside");
            assert!(hit[2] < top && hit[2] > z + 2.);
            let outside = anchor(x - 10. * b, y + 10. * a, z, [0., 0., 1.]);
            assert!(outside.is_none(), "caught a phantom span: {outside:?}");
        }
    }

    #[test]
    fn grapple_does_not_reach_a_real_surface_outside_its_range() {
        assert_eq!(anchor(0., 0., 91., [0., 0., -1.]), None);
        assert!(anchor(0., 0., 87., [0., 0., -1.]).is_some());
    }

    #[test]
    fn sealed_court_blocks_crossing_sightlines_but_never_internal_ones() {
        let centre = [0., 752., 23.];
        for outside in [
            [-65., 752., 23.],
            [65., 752., 23.],
            [0., 687., 23.],
            [0., 817., 23.],
        ] {
            assert!(!clear(centre, outside));
            assert!(!clear(outside, centre));
        }
        assert!(!clear([-65., 752., 23.], [65., 752., 23.]));
        assert!(clear([-60., 693., 20.], [60., 811., 50.]));
        assert!(clear([-65., 752., 65.], [65., 752., 65.]));
        assert!(clear([65., 691., 24.], [65., 812., 24.]));
    }

    #[test]
    fn keep_the_vault_and_its_forecourt_level_and_empty() {
        for y in 651..=814 {
            let span = if y < 690 { 19 } else { 62 };
            for x in -span..=span {
                let (x, y) = (x as f32, y as f32);
                assert_eq!(floor(x, y), 18., "{x}, {y}");
                assert!(water(x, y).is_none() && nearby(x, y, 0.).next().is_none());
            }
        }
    }

    #[test]
    fn the_new_buildings_leave_the_roads_and_docks_open_in_all_four_districts() {
        let mut houses = [0; 4];
        let mut connections = [0; 4];
        for b in blocks().iter().filter(|b| b.kind >= 6) {
            let area = sector(b.x, b.y);
            houses[area] += 1;
            connections[area] += usize::from(landing(b.x, b.y));
            assert!(!reserved(b.x, b.y, 8.));
            assert_eq!(floor(b.x, b.y), b.top);
            for dx in -10..=10 {
                for dy in -10..=10 {
                    let (x, y) = (b.x + dx as f32 * b.hx / 10., b.y + dy as f32 * b.hy / 10.);
                    assert!(
                        path(x, y) > 0. && water(x, y).is_none() && b.top > ground(x, y) + 1.,
                        "bad site {b:?} at {x},{y}"
                    );
                }
            }
            for other in nearby(b.x, b.y, 7.) {
                assert!(
                    b == other
                        || (b.x - other.x).abs() >= b.hx + other.hx
                        || (b.y - other.y).abs() >= b.hy + other.hy,
                    "intersection {b:?} {other:?}"
                );
            }
            for &[x, y, _] in pads() {
                assert!((b.x - x).abs() > b.hx + 1.75 || (b.y - y).abs() > b.hy + 1.75);
            }
        }
        assert!(houses.iter().all(|&n| n >= 30), "{houses:?}");
        assert!(connections.iter().all(|&n| n >= 6), "{connections:?}");
    }

    #[test]
    fn districts_offer_local_vertical_routes_and_shorelines() {
        // Traversal is available around the entire map, including its flanks.
        for i in 0..5 {
            for j in 0..5 {
                let x = -400. + 200. * i as f32;
                let y = -40. + 200. * j as f32;
                let local = |p: &&[f32; 3]| (p[0] - x).abs() <= 100. && (p[1] - y).abs() <= 100.;
                assert!(
                    pads().iter().filter(local).count() >= 2,
                    "too few pads near {x},{y}"
                );
                assert!(nearby(x, y, 100.).count() >= 14, "no cover near {x},{y}");
            }
        }
        for [x, y, _] in pads() {
            assert_eq!(water(*x, *y), None);
        }
    }
    #[test]
    fn water_planes_are_entirely_enclosed_by_terrain_or_headwall() {
        for (i, [x, y]) in FALLS.into_iter().enumerate() {
            let p = pool(i);
            for k in 0..=256 {
                let t = k as f32 / 256.;
                let u = x + p.half_width * (2. * t - 1.);
                let v = y - t * p.length;
                for [px, py] in [
                    [u, y],
                    [u, y - p.length],
                    [x - p.half_width, v],
                    [x + p.half_width, v],
                ] {
                    assert!(
                        floor(px, py) > p.level,
                        "exposed edge at pool {i}, {px},{py}"
                    );
                }
            }
        }
    }

    #[test]
    fn climbable_routes_up_each_salvage_platform() {
        for (i, [x, y]) in OUTPOSTS.into_iter().enumerate().skip(9) {
            let side = if x < 0. { -1. } else { 1. };
            let mut h = floor(x, y);
            for step in 0..=3 {
                let u = x + side * (5.14 + 3. * step as f32);
                let next = floor(u, y);
                assert!(
                    h - next < 1.7,
                    "unclimbable outpost {i}, step {step}: {h} to {next}"
                );
                if next <= ground(u, y) {
                    break;
                }
                h = next;
            }
        }
    }

    #[test]
    fn each_waterfall_lands_in_a_shallow_pool_below_a_cliff() {
        for [x, y] in FALLS {
            let surface = water(x, y - 0.2).unwrap();
            let depth = surface - floor(x, y - 0.2);
            assert!(depth > 0.1 && depth <= 1.2, "{depth}m at {x},{y}");
            assert!(floor(x, y + 0.1) > surface + 12.);
            assert_eq!(water(x, y + 0.1), None);
        }
    }

    #[test]
    fn spatial_queries_find_every_overlapping_block_just_once() {
        assert!(blocks().len() > 100);
        for (n, b) in blocks().iter().enumerate().step_by(11) {
            let r = (n % 61) as f32;
            let expected = blocks()
                .iter()
                .filter(|o| (b.x - o.x).abs() <= r + o.hx && (b.y - o.y).abs() <= r + o.hy);
            let hits = nearby(b.x, b.y, r).collect::<Vec<_>>();
            let mut count = 0;
            for o in expected {
                assert!(hits.contains(&o));
                count += 1;
            }
            assert_eq!(hits.len(), count);
        }
    }

    #[test]
    fn shoreline_depth_remains_walkable_and_outposts_do_not_clip_into_cliffs() {
        for [cx, cy] in FALLS {
            for i in -32..=32 {
                for j in -80..=24 {
                    let (x, y) = (cx + i as f32, cy + j as f32);
                    if let Some(surface) = water(x, y) {
                        assert!(y <= cy, "invisible water behind the falls at {x},{y}");
                        let depth = surface - ground(x, y);
                        assert!(depth <= 1.2, "unmarked deep water at {x},{y}: {depth}");
                    }
                }
            }
        }
        for [x, y] in OUTPOSTS {
            let h = floor(x, y);
            for dx in [-0.8, 0.8] {
                for dy in [-0.8, 0.8] {
                    assert!(
                        (floor(x + dx, y + dy) - h).abs() < 0.15,
                        "uneven outpost support at {x},{y}"
                    );
                }
            }
        }
    }
}

#[test]
fn larger_pools_have_a_narrow_tail_below_the_catchment() {
    for (i, [x, y]) in FALLS.into_iter().enumerate() {
        let p = pool(i);
        if p.half_width < 16. {
            continue;
        }
        let width = |t: f32| {
            (-48..=48)
                .filter(|&k| water(x + k as f32 * 0.5, y - t * p.length).is_some())
                .count()
        };
        assert!(
            width(0.85) * 5 < width(0.5) * 4,
            "pool {i}: {} vs {}",
            width(0.85),
            width(0.5)
        );
    }
}
