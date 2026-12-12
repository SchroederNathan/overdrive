//! The basin uses metres, +Y north, +Z up. Collision and presentation share
//! one triangulated height field, one set of ledges and one list of landmarks.
use exact_game_core::math::{floor as down, sin, sqrt};
use std::sync::OnceLock;

pub const GOALS: [[f32; 2]; 4] = [[0., 82.], [-116., 290.], [96., 514.], [-8., 748.]];
pub const CHESTS: [[f32; 2]; 24] = [
    [2.6, 7.],
    [-6., 6.],
    [-36., 55.],
    [46., 84.],
    [-172., 110.],
    [294., 13.],
    [-49., 197.],
    [-85., 263.],
    [-145., 297.],
    [-180., 345.],
    [-333., 268.],
    [175., 225.],
    [18., 416.],
    [61., 506.],
    [123., 540.],
    [167., 513.],
    [336., 502.],
    [-224., 525.],
    [64., 650.],
    [-35., 696.],
    [15., 729.],
    [-57., 762.],
    [-295., 776.],
    [225., 807.],
];
pub const FALLS: [[f32; 2]; 6] = [
    [-14., 30.],
    [31., 93.],
    [-170., 123.],
    [-40., 253.],
    [-75., 765.],
    [58., 785.],
];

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

const WEST: f32 = -500.;
const SOUTH: f32 = -140.;
const SIDE: f32 = 1000.;
const STEP: f32 = 4.;
const VERTS: usize = 251;

fn smooth(low: f32, high: f32, x: f32) -> f32 {
    let t = ((x - low) / (high - low)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub fn sector(x: f32, y: f32) -> usize {
    // Follow the passes between sectors instead of a perfectly straight seam.
    let north = y + 15. * sin(x * 0.024) + 6. * sin(x * 0.058);
    if north < 180. {
        0
    } else if north < 390. {
        1
    } else if north < 620. {
        2
    } else {
        3
    }
}

fn altitude(y: f32) -> f32 {
    42. * smooth(124., 277., y) - 51. * smooth(319., 482., y) + 27. * smooth(550., 719., y)
}

fn course_x(y: f32) -> f32 {
    for [[ax, ay], [bx, by]] in GOALS.windows(2).map(|p| [p[0], p[1]]) {
        if y <= by {
            return ax + (bx - ax) * ((y - ay) / (by - ay)).clamp(0., 1.);
        }
    }
    GOALS[3][0]
}

// Each plunge pool flows south to a different length before disappearing
// underground. The ellipse has a slightly winding centreline.
fn basin(i: usize, x: f32, y: f32) -> (f32, f32) {
    let [bx, by] = FALLS[i];
    let (width, length) = [
        (8., 16.),
        (12., 34.),
        (16., 41.),
        (11., 22.),
        (13., 27.),
        (19., 45.),
    ][i];
    let dy = (y - by) / length;
    let dx = (x - bx) / width - 0.16 * sin(6. * dy);
    (dx * dx + (dy + 0.45) * (dy + 0.45), width)
}

fn lake_level(i: usize) -> f32 {
    altitude(FALLS[i][1]) - 0.18
}

fn sample(x: f32, y: f32) -> f32 {
    let lateral = (x - course_x(y)).abs();
    let outer = smooth(368., 500., x.abs()).max(smooth(405., 500., (y - 360.).abs()));
    let hills = 11. * sin(x * 0.029 + y * 0.021)
        + 7. * sin(y * 0.048 - x * 0.016)
        + 2.3 * sin(x * 0.073) * sin(y * 0.092)
        + 0.64 * sin(x * 0.25 + y * 0.12);
    let caldera = sqrt((x + 8.) * (x + 8.) + (y - 748.) * (y - 748.));
    let rim = 24. * (1. - smooth(12., 67., (caldera - 111.).abs()));
    // Excavate the industrial bowl. Mesa-scale undulations return away from
    // the broad haul road, leaving breathing room inside boss arenas.
    let pit = sqrt((x - 96.) * (x - 96.) + (y - 514.) * (y - 514.));
    let quarry = 13. * smooth(42., 105., pit) * (1. - smooth(119., 177., pit));
    let influence = smooth(8., 85., lateral) * smooth(40., 85., pit) * smooth(38., 84., caldera);
    let mut z = altitude(y)
        + (hills + rim + quarry) * influence
        + outer * (36. + 9. * sin(x * 0.037 + y * 0.052));
    for (i, [bx, by]) in FALLS.into_iter().enumerate() {
        if (x - bx).abs() > 90. || (y - by).abs() > 180. {
            continue;
        }
        let (d, width) = basin(i, x, y);
        let bed = lake_level(i) - 0.95 + 1.37 * smooth(0.5, 1.3, d);
        let bank = (sqrt(d) - 1.15) * width;
        // Wide aprons around the high caldera prevent a sheer drop into
        // otherwise knee-deep pools, including between mesh samples.
        let apron = [10., 18., 32., 31., 49., 54.][i];
        let protect_road = smooth(8., if i == 0 { 12. } else { 24. }, lateral);
        z += (bed - z) * (1. - smooth(0., apron, bank)) * protect_road;
    }
    z
}

fn heights() -> &'static [f32] {
    static GRID: OnceLock<Vec<f32>> = OnceLock::new();
    GRID.get_or_init(|| {
        (0..VERTS * VERTS)
            .map(|i| {
                sample(
                    WEST + (i % VERTS) as f32 * STEP,
                    SOUTH + (i / VERTS) as f32 * STEP,
                )
            })
            .collect()
    })
}

/// Piecewise linear, using the same SW–NE split as the terrain mesh.
pub fn ground(x: f32, y: f32) -> f32 {
    let grid = heights();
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

/// Liquid surface elevation, excluding walls and rock protruding through it.
pub fn water(x: f32, y: f32) -> Option<f32> {
    for (i, [bx, by]) in FALLS.into_iter().enumerate() {
        if (x - bx).abs() <= 32. && (by - 86.0..=by).contains(&y) && basin(i, x, y).0 < 1.26 {
            let level = lake_level(i);
            if floor(x, y) < level {
                return Some(level);
            }
        }
    }
    None
}

const CELL: f32 = 32.;
const CELLS: usize = 32;
fn column(x: f32) -> usize {
    (((x - WEST) / CELL) as usize).min(CELLS - 1)
}
fn row(y: f32) -> usize {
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

    fn overlaps(&self, [x, y]: [f32; 2], r: f32) -> bool {
        (x - self.x).abs() < self.hx + r && (y - self.y).abs() < self.hy + r
    }
}

fn build() -> Vec<Block> {
    let mut blocks = Vec::new();
    // The canyon mouth offers a vault on the left, a wall run on the right
    // and a clear central sprint to the first launch plate.
    for (kind, at, size, h) in [
        (CARGO, [-6., 6.], [1.5, 2.], 1.6),
        (STEEL, [6., 14.], [1.5, 9.], 6.),
        (DECK, [8., 6.], [1., 2.], 2.),
        (ROCK, [-12., -6.], [4., 7.], 6.),
        (ROCK, [-22., -2.], [7., 11.], 16.),
        (ROCK, [17., -3.], [6., 6.], 10.),
        (DECK, [-10., -16.], [4., 3.], 1.8),
        (CARGO, [6., -12.], [2., 2.], 1.3),
        (ROCK, [-26., 21.], [5., 11.], 17.),
        (ROCK, [-28., 35.], [9., 8.], 29.),
        (ROCK, [-14., 48.], [8., 6.], 12.),
        (DECK, [-9., 54.], [4., 3.], 7.),
        (CARGO, [-8., 59.], [2., 2.], 1.7),
        (ROCK, [24., 24.], [10., 7.], 16.),
        (ROCK, [33., 32.], [8., 11.], 27.),
        (DECK, [16., 35.], [5., 4.], 7.),
        (DECK, [12., 40.], [4., 2.], 4.),
        (CARGO, [9., 44.], [2., 2.], 1.9),
        (ROCK, [42., 47.], [11., 13.], 22.),
        (ROCK, [-42., 74.], [8., 10.], 15.),
        (ROCK, [-51., 80.], [6., 7.], 31.),
        (STEEL, [-32., 95.], [3., 9.], 9.),
        (ROCK, [22., 106.], [8., 11.], 22.),
        (ROCK, [42., 101.], [6., 9.], 34.),
        (CARGO, [9., 64.], [2., 1.5], 1.4),
        (STEEL, [-23., 119.], [1.5, 8.], 7.),
        (STEEL, [-46., 133.], [1.5, 9.], 8.),
    ] {
        blocks.push(Block::new(kind, at, size, h));
    }
    for (i, [x, y]) in FALLS.into_iter().enumerate() {
        blocks.push(Block::new(
            FALL,
            [x, y + 6.],
            [6., 6.],
            [18., 27., 23., 38., 42., 31.][i],
        ));
    }

    // Striated rock needles around Cloud-Reach. Lower aprons and cantilevered
    // landing pads give successive places to land between ascents.
    for (x, y, h) in [
        (-123., 212., 39.),
        (-67., 245., 57.),
        (-185., 251., 71.),
        (-155., 316., 53.),
        (-48., 291., 62.),
        (-96., 355., 51.),
        (-11., 330., 36.),
        (-195., 370., 70.),
        (-225., 295., 81.),
        (-247., 217., 62.),
        (58., 261., 75.),
        (46., 338., 48.),
    ] {
        let east = if x < course_x(y) { 1. } else { -1. };
        blocks.push(Block::new(ROCK, [x, y], [7., 8.], h));
        blocks.push(Block::new(
            ROCK,
            [x - east * 7., y + 4.],
            [5., 7.],
            h * 0.67,
        ));
        blocks.push(Block::new(
            DECK,
            [x + east * 9., y - 3.],
            [3., 4.],
            h * 0.30,
        ));
        blocks.push(Block::new(ROCK, [x, y - 10.], [6., 3.], h * 0.15));
    }
    // Rust Ridge's cut faces step down into a wide machine court. Gaps
    // between loader bays keep each of the four entrances usable.
    for side in [-1., 1.] {
        for lane in [-1., 1.] {
            let y = 514. + lane * 33.;
            for i in 0..3 {
                let x = 96. + side * (53. + i as f32 * 11.);
                blocks.push(Block::new(ROCK, [x, y], [5.5, 21.], 6. + i as f32 * 8.));
            }
            blocks.push(Block::new(STEEL, [96. + side * 44., y], [2., 13.], 10.));
            for n in 0..3 {
                let x = 96. + side * (30. + n as f32 * 3.);
                blocks.push(Block::new(
                    CARGO,
                    [x, y - lane * 15.],
                    [1.4, 3.],
                    1.6 + n as f32 * 1.55,
                ));
            }
        }
    }
    // Titan Gate flanking pylons, inner ring and broken outer causeway.
    for side in [-1., 1.] {
        for (dx, y, h, w) in [
            (13., 779., 19., 3.),
            (24., 784., 30., 4.),
            (41., 770., 24., 4.),
            (45., 735., 17., 3.),
            (51., 720., 24., 4.),
            (62., 699., 36., 5.),
            (78., 671., 29., 4.),
        ] {
            let x = -8. + dx * side;
            blocks.push(Block::new(BASALT, [x, y], [w, w], h));
            blocks.push(Block::new(BASALT, [x, y], [w + 1.5, w + 1.5], h * 0.27));
        }
    }

    // Remove props in the nine-metre clear lane between the relays, keeping
    // the direct line walkable even without a grapple.
    blocks.retain(|b| {
        let a = course_x(b.y - b.hy);
        let c = course_x(b.y + b.hy);
        let margin = if b.y < 72. { 4.5 } else { 6.5 };
        b.x + b.hx <= a.min(c) - margin || b.x - b.hx >= a.max(c) + margin
    });

    // Mining camps occupy the plateau, each with a low cache or a climb to
    // a lookout. First two caches already have homes on the landing strip.
    for (i, [x, y]) in CHESTS.into_iter().enumerate().skip(2) {
        let h = [1.6, 3.2, 8., 12., 2., 5.][i % 6];
        blocks.push(Block::new(DECK, [x, y], [3.5, 3.5], h));
        if h > 2. {
            let side = if x >= course_x(y) { 1. } else { -1. };
            for j in 1..(h / 1.8) as usize + 1 {
                blocks.push(Block::new(
                    CARGO,
                    [x + side * (2. + j as f32 * 3.), y],
                    [1.5, 2.],
                    h - 1.7 * j as f32,
                ));
            }
        }
    }

    // Break the outer basin into little expeditions with a different rock
    // profile in each biome. A fixed hash keeps the same silhouette on load.
    let mut state = 0x9e37_79b9_u32;
    let mut roll = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 8) as f32 / 16_777_216.
    };
    for j in 0..16 {
        for i in 0..16 {
            let x = -468. + i as f32 * 62. + (roll() - 0.5) * 30.;
            let y = -107. + j as f32 * 62. + (roll() - 0.5) * 30.;
            if (x - course_x(y)).abs() < 42.
                || GOALS
                    .iter()
                    .any(|&[a, b]| (x - a).abs() < 89. && (y - b).abs() < 78.)
            {
                continue;
            }
            let (kind, w, h) = match sector(x, y) {
                0 => (ROCK, 9. + roll() * 10., 12. + roll() * 26.),
                1 => (ROCK, 4. + roll() * 5., 24. + roll() * 55.),
                2 => (
                    if roll() > 0.52 { STEEL } else { ROCK },
                    8. + roll() * 6.,
                    8. + roll() * 18.,
                ),
                _ => (BASALT, 4. + roll() * 6., 15. + roll() * 39.),
            };
            let dir = if roll() > 0.5 { 1. } else { -1. };
            let rock = Block::new(kind, [x, y], [w, w * 0.9], h);
            let toe = Block::new(
                kind,
                [x + w * dir, y - w * 0.35],
                [w * 0.68, w * 0.78],
                h * 0.4,
            );
            if CHESTS
                .iter()
                .chain(FALLS.iter())
                .any(|&at| rock.overlaps(at, 22.) || toe.overlaps(at, 22.))
            {
                continue;
            }
            blocks.extend([rock, toe]);
        }
    }
    blocks
}

/// Launch plates follow the main route with optional detours to the high caches.
pub fn pads() -> &'static [[f32; 3]] {
    static PADS: OnceLock<Vec<[f32; 3]>> = OnceLock::new();
    PADS.get_or_init(|| {
        let mut points = vec![[3., 26., 0.]];
        for y in [
            57., 114., 158., 204., 245., 270., 319., 362., 408., 445., 480., 550., 592., 644.,
            697., 719.,
        ] {
            let x = course_x(y) + if points.len() % 2 == 0 { 3. } else { -3. };
            points.push([x, y, floor(x, y)]);
        }
        for [x, y] in CHESTS.into_iter().skip(2) {
            let px = x + if x > course_x(y) { -8. } else { 8. };
            if water(px, y).is_none() && nearby(px, y, 1.6).next().is_none() {
                points.push([px, y, ground(px, y)]);
            }
        }
        points
    })
}

pub fn anchors() -> &'static [[f32; 3]] {
    static HOOKS: OnceLock<Vec<[f32; 3]>> = OnceLock::new();
    HOOKS.get_or_init(|| {
        let mut points = vec![[1., 21., 11.]];
        // Alternating offsets leave an open tangent for releasing each swing.
        for n in 0..28 {
            let y = 56. + n as f32 * 26.;
            let x = course_x(y) + if n % 2 == 0 { 3. } else { -3. };
            points.push([x, y, floor(x, y) + [13., 16., 11.][n % 3]]);
        }
        for (i, b) in blocks().iter().enumerate() {
            if b.kind == FALL
                || (b.top - b.base > 14. && (i % 4 == 0 || (b.x - course_x(b.y)).abs() < 85.))
            {
                let offset = if b.x > course_x(b.y) { -1. } else { 1. };
                let x = b.x + offset * (b.hx + 1.2);
                let z = b.top.min(ground(x, b.y) + 34.) + 1.6;
                if floor(x, b.y) < z - 2. {
                    points.push([x, b.y, z]);
                }
            }
        }
        for [x, y] in CHESTS.into_iter().skip(2) {
            points.push([x, y, floor(x, y) + 9.]);
        }
        points
    })
}

/// Pick the closest match in a forgiving forward cone, favouring near hooks
/// when two line up. The sight test also applies to the tether during a swing.
pub fn anchor(x: f32, y: f32, z: f32, dir: [f32; 3]) -> Option<[f32; 3]> {
    let [dx, dy, dz] = dir;
    let magnitude = sqrt(dx * dx + dy * dy + dz * dz);
    if magnitude == 0. {
        return None;
    }
    let mut best = None;
    let mut score = 0.;
    for &point in anchors() {
        let (u, v, w) = (point[0] - x, point[1] - y, point[2] - z);
        let dist2 = u * u + v * v + w * w;
        if !(16. ..=3025.).contains(&dist2) {
            continue;
        }
        let distance = sqrt(dist2);
        let cosine = (u * dx + v * dy + w * dz) / (distance * magnitude);
        let rating = cosine - 0.0012 * distance;
        if cosine >= 0.9 && rating > score && clear([x, y, z], point) {
            score = rating;
            best = Some(point);
        }
    }
    best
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

/// A ray can cross a terrain triangle edge only when x, y, or x-y is a
/// multiple of the mesh spacing. Checking those crossings and both ends
/// bounds the entire ray, without a fixed sampling interval.
pub fn clear(a: [f32; 3], b: [f32; 3]) -> bool {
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
    fn landing_strip_leads_to_the_first_pad_and_two_parkour_lines() {
        assert_eq!(ground(0., 0.), 0.);
        assert_eq!(water(0., 0.), None);
        assert_eq!(floor(-6., 6.), 1.6);
        assert_eq!(floor(6., 14.), 6.);
        assert_eq!(pads()[0], [3., 26., 0.]);
        let eye = [0., 0., 1.65];
        assert!(clear(eye, [0., 26., 1.65]));
        assert!(!clear(eye, [12., 22., 1.65]));
        assert_eq!(
            anchor(eye[0], eye[1], eye[2], [1., 21., 9.35]),
            Some([1., 21., 11.])
        );
        assert_eq!(anchor(eye[0], eye[1], eye[2], [0., 0., 0.]), None);
    }

    #[test]
    fn all_four_objectives_have_an_unbroken_walkable_route() {
        let mut start = [0., 0.];
        for (i, destination) in GOALS.into_iter().enumerate() {
            assert_eq!(sector(destination[0], destination[1]), i);
            let delta = [destination[0] - start[0], destination[1] - start[1]];
            let length = sqrt(delta[0] * delta[0] + delta[1] * delta[1]);
            for offset in [-4., 0., 4.] {
                let mut last = None::<f32>;
                for n in 0..=1024 {
                    let t = n as f32 / 1024.;
                    let x = start[0] + delta[0] * t + offset * delta[1] / length;
                    let y = start[1] + delta[1] * t - offset * delta[0] / length;
                    let h = ground(x, y);
                    assert_eq!(floor(x, y), h, "obstruction at {x},{y}");
                    if let Some(prev) = last {
                        assert!((h - prev).abs() < 0.15, "slope at {x},{y}");
                    }
                    last = Some(h);
                }
            }
            start = destination;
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
    fn shoreline_depth_remains_walkable_and_caches_do_not_clip_into_cliffs() {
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
        for [x, y] in CHESTS {
            let h = floor(x, y);
            for dx in [-0.8, 0.8] {
                for dy in [-0.8, 0.8] {
                    assert!(
                        (floor(x + dx, y + dy) - h).abs() < 0.15,
                        "uneven cache support at {x},{y}"
                    );
                }
            }
        }
    }
}
