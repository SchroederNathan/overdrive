//! Roadside fixtures share one ground plan. Reserve the full length of
//! every rail and line, including the gap between the two uprights.
use super::*;
use std::f32::consts::{FRAC_PI_2, PI};

#[derive(Clone, Copy)]
pub(super) struct Strip {
    x: f32,
    y: f32,
    yaw: f32,
    c: f32,
    s: f32,
    half: f32,
    depth: f32,
}

impl Strip {
    pub(super) fn new(x: f32, y: f32, yaw: f32, half: f32, depth: f32) -> Self {
        let (s, c) = sin_cos(yaw);
        Self {
            x,
            y,
            yaw,
            c,
            s,
            half,
            depth,
        }
    }

    fn at(self, t: f32) -> (f32, f32) {
        (self.x + t * self.c, self.y - t * self.s)
    }

    pub(super) fn overlaps(self, other: Self) -> bool {
        let (dx, dy) = (other.x - self.x, other.y - self.y);
        let reach = self.half + self.depth + other.half + other.depth;
        if dx.abs() > reach || dy.abs() > reach {
            return false;
        }
        // Project both rectangles onto the two axes of each one.
        let c = (self.c * other.c + self.s * other.s).abs();
        let s = (self.s * other.c - self.c * other.s).abs();
        let touches = |a: Self, b: Self| {
            (dx * a.c - dy * a.s).abs() < a.half + b.half * c + b.depth * s
                && (dx * a.s + dy * a.c).abs() < a.depth + b.half * s + b.depth * c
        };
        touches(self, other) && touches(other, self)
    }

    fn grade(self, half: f32) -> (f32, f32) {
        let (a, b) = self.at(-half);
        let (u, v) = self.at(half);
        let (l, r) = (ground(a, b), ground(u, v));
        (0.5 * (l + r), (r - l) / (2. * half))
    }

    fn graded(self, id: usize, z: f32, size: [f32; 3], slope: f32, distance: f32) -> Decor {
        Decor {
            id,
            item: Item::place(id, [self.x, self.y, z], size, self.yaw, 0.)
                .slope(slope * self.c, -slope * self.s),
            radius: radius(id, size) + self.half * slope.abs(),
            distance,
        }
    }

    // A suspended sign belongs inside the neighborhood, with a clear
    // approach on both sides. The toll gates already mark the boundaries.
    fn readable(self, name: usize) -> bool {
        [-18., -9., 9., 18.].into_iter().all(|t| {
            let (x, y) = (self.x + t * self.s, self.y + t * self.c);
            x.abs() < 492.
                && (-132. ..852.).contains(&y)
                && nearby(x, y, 2.5).next().is_none()
                && wards::neighborhood(x, y) == name
        })
    }
}

pub(super) fn plots() -> Vec<Strip> {
    lots()
        .iter()
        .map(|lot| Strip::new(lot.x, lot.y, 0., 3.6, 3.6))
        .chain(
            pads()
                .iter()
                .map(|&[x, y, _]| Strip::new(x, y, 0., 1.85, 1.85)),
        )
        .chain(spillway::aprons().map(|([x, y], [w, d])| Strip::new(x, y, 0., w, d)))
        .collect()
}

// Walk down a real approach in the warped road grid. Its local normal
// gives the axis between the two posts, including at bends.
pub(super) fn approach([x, y]: [f32; 2], side: usize, offset: f32) -> (f32, f32, f32) {
    let axis = side % 2;
    let sign = if side < 2 { 1. } else { -1. };
    let mut target = survey(x, y);
    target[1 - axis] += offset * sign;
    let (mut u, mut v) = (x, y);
    for _ in 0..6 {
        let [a, b] = survey(u, v);
        u += target[0] - a;
        v += target[1] - b;
    }
    let dx = survey(u + 1., v)[axis] - survey(u - 1., v)[axis];
    let dy = survey(u, v + 1.)[axis] - survey(u, v - 1.)[axis];
    let yaw = atan2(-dy, dx) + if matches!(side, 1 | 2) { PI } else { 0. };
    (u, v, yaw)
}

impl Scenery {
    fn sign(&mut self, line: Strip, z: f32, name: usize, slope: f32, offsets: [f32; 2]) {
        let id = SIGN + sector(line.x, line.y);
        // Turn the whole sign around to face the return lane. Both sides
        // use the same world grade so the lettering never mirrors or twists.
        for (i, d) in offsets.into_iter().enumerate() {
            let at = [line.x + d * line.s, line.y + d * line.c, z];
            self.0.push(Decor {
                id,
                item: Item::place(id, at, [1.; 3], line.yaw + PI * i as f32, name as f32)
                    .slope(slope * line.c, -slope * line.s),
                radius: radius(id, [1.; 3]) + 3.7 * slope.abs(),
                distance: 146.,
            });
        }
    }

    pub(super) fn fence(&mut self, rail: Strip, occupied: &mut Vec<Strip>, range: f32) -> bool {
        if occupied.iter().any(|&p| rail.overlaps(p)) {
            return false;
        }
        let (z, slope) = rail.grade(2.);
        // Three posts, each buried 33 cm. Follow the end posts and
        // reject sites where a hump would bury the lower crosspiece.
        for i in -6..=6 {
            let t = rail.half * i as f32 / 6.;
            let (u, v) = rail.at(t);
            let gap = z + slope * t - ground(u, v);
            if !(-0.14..0.2).contains(&gap)
                || !verge(u, v, 0.48)
                || [-0.13, 0.13]
                    .iter()
                    .any(|d| water(u + rail.s * d, v + rail.c * d).is_some())
            {
                return false;
            }
        }
        self.0.push(rail.graded(53, z, [1.; 3], slope, range));
        occupied.push(rail);
        true
    }

    pub(super) fn settlements(
        &mut self,
        rand: &mut impl FnMut() -> f32,
        occupied: &mut Vec<Strip>,
    ) {
        let mut count = [0; wards::NEIGHBORHOODS.len()];
        let mut signed = vec![false; crossings().len()];
        let mut cables = Vec::new();
        for (i, &node) in crossings().iter().enumerate() {
            let area = sector(node[0], node[1]);
            let choice = (17 * i + i / 5) % 11;
            let mut framed = [false; 4];
            for j in 0..if choice % 3 == 0 { 3 } else { 2 } {
                let industrial = (area == 2 || (area == 3 && choice % 2 == 0)) && j == 0;
                let flags = (area < 2 && j == 0) || choice % 4 == 2;
                let offset = 8. + 4. * rand();
                let width = if industrial {
                    5.72
                } else {
                    7.67 + rand() * 4.48
                };
                'site: for attempt in 0..24 {
                    let side = (i + j + attempt / 6) % 4;
                    if framed[side] {
                        continue;
                    }
                    let (x, y, yaw) = approach(node, side, offset + (attempt % 6) as f32 * 3.18);
                    let span = width
                        - if industrial {
                            0.
                        } else {
                            (attempt % 3) as f32 * 0.86
                        };
                    let (extra, depth) = if industrial {
                        (1.13, 2.21)
                    } else {
                        (0.23, 0.61)
                    };
                    let line = Strip::new(x, y, yaw, span + extra, depth);
                    let margin = if industrial { 1.5 } else { 0.56 };
                    if reserved(x, y, span + 2.)
                        || path(x, y) > 0.
                        || [-span, span].iter().any(|&t| {
                            let (u, v) = line.at(t);
                            !verge(u, v, margin)
                        })
                        || occupied.iter().any(|&p| line.overlaps(p))
                    {
                        continue;
                    }
                    let (z, slope) = line.grade(span);
                    if slope.abs() > if industrial { 0.073 } else { 0.17 } {
                        continue;
                    }
                    let mut crest = 0f32;
                    let steps = (line.half * 5.) as usize;
                    for k in 0..=steps {
                        let t = line.half * (2. * k as f32 / steps as f32 - 1.);
                        let (u, v) = line.at(t);
                        if nearby(u, v, depth + 0.26).next().is_some() || water(u, v).is_some() {
                            continue 'site;
                        }
                        crest = crest.max(ground(u, v) - (z + t * slope));
                    }
                    if crest > 1.4 {
                        continue;
                    }
                    let (distance, name) = wards::closest_address(x, y);
                    if industrial {
                        // Keep the gantry rigid. Sink its shoes to the lower
                        // corner and place the flag's stays on the roof.
                        let mut base = z;
                        for side in [-1., 1.] {
                            for t in [span - 0.7, span + 0.7] {
                                let (u, v) = line.at(side * t);
                                for d in [-1.15, 0.82] {
                                    let (a, b) = (u + d * line.s, v + d * line.c);
                                    if water(a, b).is_some() || path(a, b) < 0.13 {
                                        continue 'site;
                                    }
                                    base = base.min(ground(a, b));
                                }
                            }
                        }
                        base -= 0.17;
                        if z - base > 0.93 {
                            continue;
                        }
                        self.put(54, [x, y, base], [span / 3.36, 1.32, 1.23], yaw, 194.);
                        self.sign(line, base + 6.89 * 1.23, name, 0., [-1.436, 1.36]);
                        count[name] += 1;
                        signed[i] = true;
                        let (u, v) = line.at(span - 0.42);
                        self.put(59, [u, v, base + 7.74 * 1.23], [1., 1., 1.21], yaw, 178.);
                    } else {
                        // Lift both poles by the rise above their chord.
                        // Lengthen the buried portion with them.
                        let h = 6.53 + crest;
                        self.0.push(line.graded(
                            52,
                            z + h,
                            [span / 8.5, 1., (h + 0.47) / 7.],
                            slope,
                            158.,
                        ));
                        if !signed[i] && distance < 55. * 55. && line.readable(name) {
                            cables.push((distance, name, i, line, z + h + 0.35, span, slope));
                        }
                        if flags {
                            self.0.push(line.graded(
                                FLAGS,
                                z + h - 0.56 - crest * 0.2,
                                [span / 5.5, 1., 1.],
                                slope,
                                149.,
                            ));
                        }
                    }
                    framed[side] = true;
                    occupied.push(line);
                    // Fence the shoulders outwards along this approach.
                    for t in [-span, span] {
                        let (u, v) = line.at(t);
                        let a = yaw - FRAC_PI_2;
                        for k in 0..=choice % 3 {
                            let step = depth + 2.24 + k as f32 * 4.34;
                            let rail =
                                Strip::new(u + step * line.s, v + step * line.c, a, 2.16, 0.13);
                            if !self.fence(rail, occupied, 84.) {
                                break;
                            }
                        }
                    }
                    break;
                }
            }
        }
        // After placing the fixed toll gates, fill gaps in the network.
        // Prefer streets nearest a front door and only sign one side of
        // any crossroads, even where two neighborhoods meet.
        for (area, &present) in count.iter().enumerate() {
            for _ in present..2 {
                let best = cables
                    .iter()
                    .filter(|&&(_, name, i, ..)| name == area && !signed[i])
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some(&(_, _, i, line, mount, span, slope)) = best {
                    self.0
                        .push(line.graded(SIGN + 4, mount, [span / 8.5, 1., 1.], slope, 153.));
                    self.sign(line, mount, area, slope, [0.; 2]);
                    signed[i] = true;
                }
            }
        }
    }
}
pub(super) fn furnishings() -> Vec<Decor> {
    let mut items = Vec::new();
    let mut put = |id, at, size, yaw, distance| {
        items.push(Decor {
            id,
            item: Item::place(
                id,
                at,
                size,
                yaw,
                if matches!(id, 19 | 59) {
                    sector(at[0], at[1]) as f32
                } else {
                    0.
                },
            ),
            distance,
            radius: radius(id, size),
        })
    };
    for (
        i,
        &Lot {
            x,
            y,
            yaw,
            base,
            top,
            width,
            depth,
            ..
        },
    ) in lots().iter().enumerate()
    {
        let area = sector(x, y);
        // Keep rigid wheels, rails and windmill legs on a level footing
        // even beside a sloped road. The plinth reaches the lowest corner.
        let bed = [20, 19, 19, 21][area];
        let draw = [102., 173., 116., 148.][area];
        let rise = (top - base) / if bed == 21 { 1.02 } else { 1. };
        put(bed, [x, y, base], [width, depth, rise], yaw, draw);
        let id = match (area, i % 5) {
            (0, 0) => CITRUS,
            (0, 2) => FOUNTAIN,
            (0, 4) => MARKET,
            (1, 0 | 3) => TENT,
            (2, 1 | 2) => BOILER,
            (3, 0 | 3 | 4) => SHRINE,
            _ => 67 + area,
        };
        let size = match id {
            TENT => 0.65,
            MARKET | CITRUS => 0.85,
            _ => 1.,
        };
        put(id, [x, y, top], [size; 3], yaw, draw);
        let (s, c) = sin_cos(yaw);
        for sign in [-1., 1.] {
            let shift = sign * (width * 0.5 + 0.83);
            let u = x + shift * c + 0.64 * s;
            let v = y - shift * s + 0.64 * c;
            if !verge(u, v, 0.72)
                || [-0.62, 0.62].iter().any(|du| {
                    [-0.53, 0.53]
                        .iter()
                        .any(|dv| water(u + du, v + dv).is_some())
                })
            {
                continue;
            }
            let z = ground(u, v);
            match area {
                0 if sign > 0. => {
                    // Set the flat pump shoe into the downhill corner.
                    let mut foot = z;
                    for a in [-0.54, 0.54] {
                        for b in [-0.3, 0.3] {
                            foot = foot.min(ground(u + c * a + s * b, v - s * a + c * b));
                        }
                    }
                    put(PUMP, [u, v, foot], [0.78, 0.78, 0.71], yaw, 112.)
                }
                1 if sign < 0. && i % 2 == 0 => put(
                    59,
                    [u, v, z - 0.08],
                    [0.67; 3],
                    yaw + std::f32::consts::PI,
                    112.,
                ),
                2 => put(AGAVE, [u, v, z - 0.05], [1.12, 1.17, 1.91], yaw, 65.),
                3 => put(GLASS, [u, v, z - 0.07], [0.42; 3], yaw, 83.),
                // The longest blade reaches 0.46 along the planted row.
                // Leave room for it to sway within the 0.83 m setback.
                _ => put(23, [u, v, z - 0.09], [1.58, 1.68, 1.63], yaw, 73.),
            }
        }
    }
    items
}
