//! One plan for the collision solver, line queries and art/crosswind/bake.py.
//! Units in the two tables are decimetres. Mirror the south half across Y.
use exact_game_core::math::Vec3;
use std::sync::OnceLock;

pub const X: f32 = 26.;
pub const Y: f32 = 39.;
pub const HEIGHT: f32 = 1.85;
pub const RADIUS: f32 = 0.36;

// West, east, south, north, base and crown. The final number selects the
// model. 1 belfry, 2 pier, 3 bridge, 4 stair, 5 villa, 6 gallery, 7 stall,
// 8 planter, 9 glasshouse, 10 shield, 11 crate, 12 boundary.
const PLAN: &[[i16; 7]] = &[
    [-104, -64, -23, 23, 0, 143, 1],
    [64, 104, -23, 23, 0, 143, 1],
    [-27, -19, -22, 22, 0, 37, 2],
    [19, 27, -22, 22, 0, 37, 2],
    [-64, 64, -23, 23, 37, 47, 3],
    [-63, -35, 23, 117, 0, 47, 4],
    [35, 63, 23, 117, 0, 47, 4],
    [-124, -72, 152, 218, 0, 81, 5],
    [72, 124, 152, 218, 0, 81, 5],
    [-102, -69, 46, 98, 0, 31, 6],
    [69, 102, 46, 98, 0, 31, 6],
    [-258, -216, -63, 63, 0, 55, 9],
    [-260, -219, 169, 229, 0, 35, 6],
    [-211, -182, 104, 123, 0, 18, 8],
    [-161, -132, 35, 67, 0, 18, 8],
    [-166, -135, 185, 212, 0, 17, 11],
    [205, 260, -41, 41, 0, 32, 7],
    [129, 161, 44, 83, 0, 27, 7],
    [193, 221, 93, 117, 0, 15, 11],
    [207, 260, 168, 225, 0, 41, 5],
    [141, 174, 184, 211, 0, 15, 11],
    [-57, 57, 286, 310, 0, 41, 10],
    [-142, -84, 269, 324, 0, 58, 5],
    [84, 142, 269, 324, 0, 58, 5],
    [-232, -183, 282, 304, 0, 35, 10],
    [183, 232, 282, 304, 0, 35, 10],
    [-265, -260, -395, 395, 0, 12, 12],
    [260, 265, -395, 395, 0, 12, 12],
    [-260, 260, 390, 395, 0, 12, 12],
];

// Golden cleats stand just proud of their masonry or cable.
const PINS: &[[i16; 3]] = &[
    [0, 0, 91],
    [-81, 26, 111],
    [81, 26, 111],
    [-60, 26, 46],
    [60, 26, 46],
    [-108, 0, 86],
    [108, 0, 86],
    [-158, 0, 87],
    [158, 0, 87],
    [-211, 35, 54],
    [200, 29, 31],
    [-68, 173, 77],
    [68, 173, 77],
    [-100, 148, 75],
    [100, 148, 75],
    [-100, 222, 75],
    [100, 222, 75],
    [-130, 185, 70],
    [130, 185, 70],
    [-215, 194, 33],
    [203, 192, 39],
    [-175, 143, 100],
    [175, 143, 100],
    [0, 114, 88],
    [0, 251, 85],
    [-112, 265, 55],
    [112, 265, 55],
    [-112, 328, 55],
    [112, 328, 55],
    [-148, 289, 51],
    [148, 289, 51],
    [-79, 292, 51],
    [79, 292, 51],
    [-192, 279, 32],
    [192, 279, 32],
    [0, 315, 39],
    [-175, 366, 90],
    [175, 366, 90],
    [0, 369, 90],
];

pub const LAUNCH: [[f32; 2]; 4] = [[-18., -22.], [-18., 22.], [18., -22.], [18., 22.]];
pub const STRIPS: [[f32; 2]; 6] = [
    [0., -17.],
    [0., 17.],
    [-18., -7.],
    [-18., 7.],
    [18., -7.],
    [18., 7.],
];
pub const HEARTS: [[f32; 3]; 5] = [
    [0., 0., 4.7],
    [-23., -12., 0.],
    [-23., 12., 0.],
    [22., -15., 0.],
    [22., 15., 0.],
];

#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub lo: Vec3,
    pub hi: Vec3,
    pub ramp: bool,
}

impl Block {
    pub fn top(&self, y: f32) -> f32 {
        if !self.ramp {
            return self.hi.z;
        }
        ((11.7 - y.abs()) * 0.5).clamp(0., 4.7)
    }

    pub fn overlaps(&self, p: Vec3, margin: f32) -> bool {
        p.x > self.lo.x - margin
            && p.x < self.hi.x + margin
            && p.y > self.lo.y - margin
            && p.y < self.hi.y + margin
    }

    // Intersect the ray with the six axial planes and, on stairs, the
    // incline. The latter matters when looking down from a landing.
    fn cut(&self, a: Vec3, d: Vec3, limit: f32) -> f32 {
        let mut near = 0_f32;
        let mut far = limit;
        for (p, v, lo, hi) in [
            (a.x, d.x, self.lo.x, self.hi.x),
            (a.y, d.y, self.lo.y, self.hi.y),
            (a.z, d.z, self.lo.z, self.hi.z),
        ] {
            if v == 0. {
                if p < lo || p > hi {
                    return limit;
                }
                continue;
            }
            let ta = (lo - p) / v;
            let tb = (hi - p) / v;
            near = near.max(ta.min(tb));
            far = far.min(ta.max(tb));
            if near >= far {
                return limit;
            }
        }
        if self.ramp {
            let slope = if self.lo.y > 0. { 0.5 } else { -0.5 };
            let k = 5.85 - a.z - a.y * slope;
            let rate = d.z + d.y * slope;
            if rate < 0. {
                near = near.max(k / rate);
            } else if rate > 0. {
                far = far.min(k / rate);
            } else if k < 0. {
                return limit;
            }
        }
        if near < far {
            near
        } else {
            limit
        }
    }
}

fn placements() -> impl Iterator<Item = (i16, Block)> {
    PLAN.iter().flat_map(|&[l, r, s, n, b, t, kind]| {
        let [l, r, s, n, b, t] = [l, r, s, n, b, t].map(|v| f32::from(v) / 10.);
        let block = |y0, y1| {
            (
                kind,
                Block {
                    lo: Vec3::new(l, y0, b),
                    hi: Vec3::new(r, y1, t),
                    ramp: kind == 4,
                },
            )
        };
        std::iter::once(block(s, n)).chain((s > 0.).then_some(block(-n, -s)))
    })
}

pub fn blocks() -> &'static [Block] {
    static ALL: OnceLock<Vec<Block>> = OnceLock::new();
    ALL.get_or_init(|| placements().map(|(_, b)| b).collect())
}

/// Only types with a closed, full-width masonry core in harbor.py.
/// The market stalls, stepped ramps and glasshouse fronts have recesses.
pub(crate) fn facades() -> &'static [Block] {
    static OPAQUE: OnceLock<Vec<Block>> = OnceLock::new();
    OPAQUE.get_or_init(|| {
        placements()
            .filter_map(|(kind, b)| matches!(kind, 1 | 2 | 3 | 5 | 6 | 8 | 10 | 12).then_some(b))
            .collect()
    })
}

pub fn anchors() -> &'static [Vec3] {
    static ALL: OnceLock<Vec<Vec3>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut points = Vec::new();
        for &[x, y, z] in PINS {
            let [x, y, z] = [x, y, z].map(|v| f32::from(v) / 10.);
            points.push(Vec3::new(x, y, z));
            if y > 0. {
                points.push(Vec3::new(x, -y, z));
            }
        }
        points
    })
}

pub fn trace(a: Vec3, d: Vec3, mut limit: f32) -> f32 {
    if d.z < 0. {
        limit = limit.min(-a.z / d.z);
    }
    for b in blocks() {
        limit = b.cut(a, d, limit);
    }
    limit
}

pub fn clear(a: Vec3, b: Vec3) -> bool {
    // Sight only needs the first obstruction. Keep the same contact
    // tolerance as a full trace for anchors right up against a facade.
    let d = b - a;
    if d.z < 0. && -a.z / d.z < 0.9999 {
        return false;
    }
    blocks().iter().all(|block| block.cut(a, d, 1.) >= 0.9999)
}

pub fn hook(eye: Vec3, dir: Vec3) -> Option<Vec3> {
    let mut best = 0.971;
    let mut aim = None;
    for &point in anchors() {
        let delta = point - eye;
        let r = delta.length();
        if !(1.45..=32.).contains(&r) {
            continue;
        }
        let score = delta.dot(dir) / r;
        if score > best && clear(eye, point) {
            best = score;
            aim = Some(point);
        }
    }
    if aim.is_some() {
        return aim;
    }
    // Free aim can attach anywhere on solid structures too.
    let t = trace(eye, dir, 32.);
    let point = eye + dir * t;
    ((1.5..32.).contains(&t) && point.z >= 1.2).then_some(point)
}
