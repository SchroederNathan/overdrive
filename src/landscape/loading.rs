//! Fit the working side of the freight depots to the street. All heights
//! are surveyed on the wall side of the apron, including the downhill jamb.
use super::*;
use std::f32::consts::{FRAC_PI_2, PI};

const SHUTTER: usize = 132;
const SERVICE: usize = 133;
const COOLER: usize = 134;

#[derive(Clone, Copy, PartialEq)]
enum Entrance {
    Freight,
    Hatch,
    Hillside,
}

struct Wall {
    center: [f32; 2],
    yaw: f32,
    s: f32,
    c: f32,
}

impl Wall {
    fn new(b: &Block, yaw: f32, depth: f32) -> Self {
        let (s, c) = sin_cos(yaw);
        let face = 1.026 * depth + 0.038;
        Self {
            center: [b.x - face * s, b.y - face * c],
            yaw,
            s,
            c,
        }
    }

    fn at(&self, u: f32, v: f32) -> [f32; 2] {
        let [x, y] = self.center;
        [x + self.c * u - self.s * v, y - self.s * u - self.c * v]
    }

    fn threshold(&self, center: f32, width: f32, apron: f32) -> Option<[f32; 2]> {
        let (mut low, mut high) = (f32::INFINITY, f32::NEG_INFINITY);
        for i in -10..=10 {
            let u = center + width * i as f32 * 0.1;
            let [a, b] = self.at(u, apron);
            if nearby(a, b, 0.38).next().is_some() || water(a, b).is_some() {
                return None;
            }
            for v in [0.04, 0.23] {
                let [x, y] = self.at(u, v);
                if water(x, y).is_some() || nearby(x, y, 0.).next().is_some() {
                    return None;
                }
                let z = ground(x, y);
                low = low.min(z);
                high = high.max(z);
            }
        }
        Some([low, high])
    }

    fn loading_lane(&self, center: f32, scale: f32, z: f32) -> bool {
        // A roller shutter needs four metres of dry, gently graded street.
        for i in -4..=4 {
            let u = center + i as f32 * 0.48 * scale;
            for j in 1..=10 {
                let v = j as f32 * 0.4;
                let [x, y] = self.at(u, v);
                if nearby(x, y, 0.19).next().is_some()
                    || water(x, y).is_some()
                    || (ground(x, y) - z).abs() >= 0.55 + 0.38 * v
                {
                    return false;
                }
            }
        }
        true
    }

    fn fit(&self, kind: Entrance, span: f32, limit: f32, tag: f32) -> Option<Decor> {
        // Nominal half width, lintel, projection, foundation depth. A narrow
        // hillside hatch uses the same ladder and a denser downhill search.
        let (id, half, height, depth, footing) = match kind {
            Entrance::Freight => (SHUTTER, 2.85, 4.23, 0.31, 0.802),
            _ => (SERVICE, 1.54, 3.35, 0.47, 1.96),
        };
        let narrow = kind == Entrance::Hillside;
        let width = (span / half).min(if narrow { 0.74 } else { 1. });
        if width < 0.74 {
            return None;
        }
        let room = span - half * width;
        let (steps, min_h, max_h) = if narrow {
            (10, 0.69, 1.04)
        } else {
            (2, 0.76, 1.12)
        };
        let mut best = None;
        let mut score = f32::INFINITY;
        for i in -steps..=steps {
            let step = i as f32 / steps as f32;
            let u = step * room;
            let Some([lo, hi]) = self.threshold(u, half * width, 0.74) else {
                continue;
            };
            let z = hi - 0.042;
            let k = ((limit - z - 0.103) / height).min(max_h);
            if k < min_h || z - lo > k * footing {
                continue;
            }
            let cost = hi - lo + 0.16 * step.abs() + 0.86 * (1. - k);
            if cost >= score || (kind == Entrance::Freight && !self.loading_lane(u, width, z)) {
                continue;
            }
            let [x, y] = self.at(u, 0.);
            let size = [width, depth, k];
            best = Some(Decor {
                id,
                item: Item::place(id, [x, y, z], size, self.yaw, tag),
                distance: 114.,
                radius: radius(id, size),
            });
            score = cost;
        }
        best
    }

    fn door(&self, span: f32, limit: f32, wide: bool, tag: f32) -> Option<Decor> {
        use Entrance::*;
        let order = if wide {
            [Freight, Hatch, Hillside]
        } else {
            [Hatch, Freight, Hillside]
        };
        order
            .into_iter()
            .find_map(|kind| self.fit(kind, span, limit, tag))
    }
}

impl Scenery {
    pub(super) fn loading_bays(
        &mut self,
        b: &Block,
        tag: usize,
        front: f32,
        sign_height: f32,
        windows: [f32; 2],
    ) {
        let yaw = if b.hx > b.hy { 0. } else { FRAC_PI_2 };
        let (len, depth) = (b.hx.max(b.hy), b.hx.min(b.hy));
        let height = b.top - b.base;
        let eaves = b.top - height * 0.176;
        let space = len * 0.68 - 2.32;
        let mut open = false;
        for side in [-1., 1.] {
            let wall = Wall::new(b, yaw + if side < 0. { 0. } else { PI }, depth);
            let limit = if side == front {
                sign_height.min(eaves)
            } else {
                eaves
            };
            let wide = side != front || space >= 2.85 || tag % 3 == 1;
            if let Some(door) = wall.door(space, limit, wide, tag as f32) {
                self.0.push(door);
                open = true;
            }
        }
        for side in [-1., 1.] {
            // A shallow condenser fits between the vertical corner ribs.
            // Keep the entire piping loop above the bank on a hillside.
            let end = Wall::new(b, yaw + side * FRAC_PI_2, len);
            if !open {
                if let Some(door) = end.door(depth * 0.816, eaves, false, tag as f32) {
                    self.0.push(door);
                    open = true;
                    continue;
                }
            }
            let width = (depth * 0.79 / 1.34).min(1.08);
            let mut hi = f32::NEG_INFINITY;
            // A condenser, unlike a door, can vent over the top of a
            // freight container if there is room between it and the eave.
            for i in -6..=6 {
                for v in [0.03, 0.36, 0.69] {
                    let [x, y] = end.at(i as f32 * width * 0.23, v);
                    hi = hi.max(foundation(x, y));
                }
            }
            let k = ((eaves - hi - 0.31) / 2.62).min(1.07);
            if k < 0.57 {
                continue;
            }
            let z = (hi + 0.74)
                .max(b.base + height * 0.17)
                .min(eaves - k * 2.61);
            let [x, y] = end.center;
            self.styled(
                COOLER,
                [x, y, z],
                [width.min(k * 1.1), 0.48, k],
                end.yaw,
                tag as f32,
                119.,
            );
        }
        if !open {
            for side in [-front, front] {
                let wall = Wall::new(b, yaw + if side < 0. { 0. } else { PI }, depth);
                let top = windows[usize::from(side > 0.)];
                let limit = if side == front {
                    top.min(sign_height)
                } else {
                    top
                };
                if let Some(door) = wall.fit(Entrance::Hillside, len * 0.846, limit, tag as f32) {
                    self.0.push(door);
                    break;
                }
            }
        }
    }
}

impl Scenery {
    // Give a cluster of adjoining freight blocks one recognizable face.
    pub(super) fn paint_depots(&mut self, foundations: &[usize]) {
        let mut walls = Vec::new();
        let mut order: Vec<(f32, usize)> = Vec::new();
        for (i, &index) in foundations.iter().enumerate() {
            if self.0[index].id != 19 {
                continue;
            }
            let end = foundations.get(i + 1).copied().unwrap_or(self.0.len());
            let b = &blocks()[i];
            if let Some((radius, item)) = Self::livery(b, &self.0[index..end]) {
                // At a working dock the loading door is a useful landmark.
                // Prefer it to a similarly sized patch on the adjacent deck.
                let priority = radius + if b.kind == 1 { 1. } else { 0. };
                // Only move small indices while ranking the walls. Insert
                // after ties so equal bays still win in foundation order.
                let rank = order.partition_point(|&(p, _)| p >= priority);
                order.insert(rank, (priority, walls.len()));
                walls.push((index, item, [b.x, b.y]));
            }
        }
        let mut painted: Vec<[f32; 2]> = Vec::new();
        for (_, wall) in order {
            let (index, item, [x, y]) = walls[wall];
            if painted
                .iter()
                .any(|&[u, v]| (x - u) * (x - u) + (y - v) * (y - v) < 20. * 20.)
            {
                continue;
            }
            self.0[index].item = item;
            painted.push([x, y]);
        }
    }

    /// Paint the largest exposed bay facing a road. A depot's sign owns one
    /// long face and a pair of windows frames the opposite one. The shorter
    /// transfer decks have no fittings, so check all four approaches there.
    fn livery(b: &Block, kit: &[Decor]) -> Option<(f32, Item)> {
        let height = b.top - b.base;
        let head = b.top - height * 0.166;
        let depot = b.kind == 1;
        let mut best = f32::NEG_INFINITY;
        let mut winner = None;
        'face: for [nx, ny] in [[0., -1.], [-1., 0.], [0., 1.], [1., 0.]] {
            let (span, depth) = if nx == 0. { (b.hx, b.hy) } else { (b.hy, b.hx) };
            if depot && span <= depth {
                continue;
            }
            let width = if depot {
                span * 0.68 - 2.50
            } else {
                span * 0.8
            };
            let mut sill = b.base + height * 0.125;
            for d in &kit[1..] {
                let (_, [x, y, z], [_, _, k], _) = d.item.placement();
                if (x - b.x) * nx + (y - b.y) * ny < depth {
                    continue;
                }
                let lintel = match d.id {
                    36 => continue 'face,
                    SHUTTER => 4.23,
                    SERVICE => 3.35,
                    _ => continue,
                };
                sill = sill.max(z + lintel * k + 0.18);
            }
            let r = width.min((head - sill) * 0.49).min(3.15);
            if r < 1. {
                continue;
            }
            let cx = b.x + nx * depth * 1.026;
            let cy = b.y + ny * depth * 1.026;
            for i in -10..=10 {
                let u = r * i as f32 * 0.1;
                for v in [0.05, 0.58, 1.31, 1.95, 2.55, 3.13, 3.77] {
                    let x = cx - ny * u + nx * v;
                    let y = cy + nx * u + ny * v;
                    sill = sill.max(foundation(x, y) + 0.39);
                }
            }
            let radius = r.min((head - sill) * 0.49);
            if radius < 1. {
                continue;
            }
            let street = path(cx + nx * 5., cy + ny * 5.).clamp(0., 18.);
            let score = radius - street * 0.042;
            if score > best {
                best = score;
                winner = Some((
                    radius,
                    kit[0]
                        .item
                        .mural([nx, ny], radius, (sill + head) * 0.5 - b.base),
                ));
            }
        }
        winner
    }
}
