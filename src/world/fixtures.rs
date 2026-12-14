//! Climbable surfaces from the instance transforms used by the renderer.
//! A roadside cart, its small counterpart on a depot, and a full-sized cart
//! in the loading yard all use the same local measurements in metres.
use super::{column, lots, row, Block, CELLS};
use crate::landscape;
use exact_game_core::math::{sin_cos, Vec2};
use std::sync::OnceLock;

pub(crate) struct Shelf {
    center: Vec2,
    right: Vec2,
    back: Vec2,
    half: Vec2,
    // Circular shelves carry the radius of the next tier up. The cap
    // has a radius of zero inside its rim. Rectangles use None.
    inner: Option<f32>,
    base: f32,
    pub top: f32,
    // Some ledges are canopies. Only the counter and the canvas provide cover.
    counter: f32,
}

impl Shelf {
    pub fn narrow(&self) -> bool {
        self.half.x.max(self.half.y) < 2.
    }

    pub fn drum(&self) -> bool {
        self.inner.is_some()
    }

    // A machine heading for the foot of a tall column should circle
    // the jacket, not climb back to the top from the wrong side.
    pub fn skirt(&self, old: Vec2, next: &mut Vec2, target: Vec2) {
        if self.inner.is_none() || self.contains(target, 0.) {
            return;
        }
        let step = (*next - old).length();
        if let Some(normal) = self.slide(old, next, 0.012) {
            let tangent = Vec2::new(-normal.y, normal.x);
            let toward = (target - old).dot(tangent);
            if normal.dot(target - self.center) < self.half.x && toward.abs() > 0.01 {
                let side = toward.signum();
                let along = (*next - old).dot(tangent) * side;
                *next += tangent * side * (step * 0.64 - along).max(0.);
            }
        }
    }

    fn local(&self, v: Vec2) -> Vec2 {
        Vec2::new(v.dot(self.right), v.dot(self.back))
    }

    fn contains(&self, p: Vec2, pad: f32) -> bool {
        if self.inner.is_some() {
            let r = (self.half.x + pad).max(0.);
            return (p - self.center).length_squared() <= r * r;
        }
        let v = self.local(p - self.center);
        v.x.abs() <= self.half.x + pad && v.y.abs() <= self.half.y + pad
    }

    pub fn face(&self, p: Vec2) -> Option<(Vec2, f32)> {
        if self.inner.is_some() {
            let offset = p - self.center;
            return (offset.length_squared() >= self.half.x * self.half.x)
                .then(|| (offset.normalize_or_zero(), self.top));
        }
        let v = self.local(p - self.center);
        if v.x.abs() >= self.half.x && v.y.abs() <= self.half.y {
            Some((self.right * v.x.signum(), self.top))
        } else if v.y.abs() >= self.half.y && v.x.abs() <= self.half.x {
            Some((self.back * v.y.signum(), self.top))
        } else {
            None
        }
    }

    // A player can balance on the edge of a platform with their centre
    // beyond it. Give the pursuing machine room to set both feet down.
    pub fn landing(&self, p: Vec2, inset: f32) -> Vec2 {
        if let Some(inner) = self.inner {
            let offset = p - self.center;
            let radius = offset.length().min((self.half.x - inset).max(0.));
            // A lower rim can be narrower than the requested inset. Do
            // not direct a climber inside the next, much taller sleeve.
            let r = if inner > 0. {
                radius.max((inner + self.half.x) * 0.5)
            } else {
                radius
            };
            self.center + offset.normalize_or_zero() * r
        } else {
            let v = self.local(p - self.center);
            let inside = |x: f32, half: f32| {
                let span = (half - inset).max(0.);
                x.max(-span).min(span)
            };
            self.center
                + self.right * inside(v.x, self.half.x)
                + self.back * inside(v.y, self.half.y)
        }
    }

    // Project onto the first face the centre crossed. Keep the tangent
    // velocity so a diagonal sprint glances off a tilted cart naturally.
    pub fn slide(&self, old: Vec2, next: &mut Vec2, pad: f32) -> Option<Vec2> {
        if self.inner.is_some() {
            if !self.contains(*next, pad) || self.contains(old, pad - 0.0001) {
                return None;
            }
            let normal = (*next - self.center).normalize_or_zero();
            *next = self.center + normal * (self.half.x + pad);
            return Some(normal);
        }
        let a = self.local(old - self.center);
        let v = self.local(*next - self.center);
        let half = self.half + Vec2::new(pad, pad);
        let dx = half.x - v.x.abs();
        let dy = half.y - v.y.abs();
        if dx <= 0. || dy <= 0. {
            return None;
        }
        let enter_x = a.x.abs() - half.x;
        let enter_y = a.y.abs() - half.y;
        let (axis, depth) =
            if enter_x >= -0.0001 && (enter_y < -0.0001 || enter_x * dy > enter_y * dx) {
                (self.right * v.x.signum(), dx)
            } else if enter_y >= -0.0001 {
                (self.back * v.y.signum(), dy)
            } else {
                return None;
            };
        *next += axis * depth;
        Some(axis)
    }

    fn obstructs(&self, a: [f32; 3], d: [f32; 3]) -> bool {
        let p = self.local(Vec2::new(a[0], a[1]) - self.center);
        let v = self.local(Vec2::new(d[0], d[1]));
        if self.inner.is_some() {
            // Restrict the segment to this tier before finding the point
            // nearest its axis. A descending ray can clear a narrow lid
            // while still clipping the wider shoulder below it.
            let (lo, hi) = if d[2] == 0. {
                if a[2] < self.base || a[2] > self.top {
                    return false;
                }
                (0., 1.)
            } else {
                let u = (self.base - a[2]) / d[2];
                let w = (self.top - a[2]) / d[2];
                (u.min(w).max(0.), u.max(w).min(1.))
            };
            if lo > hi {
                return false;
            }
            let speed = v.length_squared();
            let t = if speed > 0. {
                (-p.dot(v) / speed).max(lo).min(hi)
            } else {
                lo
            };
            return (p + v * t).length_squared() <= self.half.x * self.half.x;
        }
        let solid = |base, top| {
            Block {
                x: 0.,
                y: 0.,
                hx: self.half.x,
                hy: self.half.y,
                base,
                top,
                kind: 0,
            }
            .obstructs([p.x, p.y, a[2]], [v.x, v.y, d[2]])
        };
        solid(self.base, self.counter)
            || (self.counter < self.top && solid(self.top - 0.19, self.top))
    }
}

struct Grid {
    fixtures: Vec<Shelf>,
    bins: Vec<Vec<usize>>,
}

impl Grid {
    fn add(&mut self, at: [f32; 3], yaw: f32, size: [f32; 3], counter: f32) {
        self.insert(at, yaw, size, counter, None);
    }

    fn insert(
        &mut self,
        [x, y, z]: [f32; 3],
        yaw: f32,
        [w, d, h]: [f32; 3],
        counter: f32,
        inner: Option<f32>,
    ) {
        let (s, c) = sin_cos(yaw);
        let hx = c.abs() * w + s.abs() * d;
        let hy = s.abs() * w + c.abs() * d;
        for j in row(y - hy)..=row(y + hy) {
            for i in column(x - hx)..=column(x + hx) {
                self.bins[j * CELLS + i].push(self.fixtures.len());
            }
        }
        self.fixtures.push(Shelf {
            center: Vec2::new(x, y),
            right: Vec2::new(c, -s),
            back: Vec2::new(s, c),
            half: Vec2::new(w, d),
            inner,
            base: z,
            top: z + h,
            counter: z + counter,
        });
    }

    fn new() -> Self {
        let mut grid = Grid {
            fixtures: Vec::new(),
            bins: vec![Vec::new(); CELLS * CELLS],
        };
        for l in lots() {
            let rise = l.top - l.base;
            grid.add(
                [l.x, l.y, l.base],
                l.yaw,
                [l.width * 0.5, l.depth * 0.5, rise],
                rise,
            );
        }
        for decor in landscape::scenery() {
            let (id, at, [w, d, h], yaw) = decor.item.placement();
            // Walkable caps and shoulders in art/relay.py. Use the same
            // profile for footing, climbing, grazing a wall and cover.
            let tiers: &[(f32, f32)] = match id {
                28 => &[(2.17, 3.88), (1.70, 15.06), (1.5, 22.22)],
                87 => &[(1.79, 8.56), (1.31, 9.19), (0.82, 9.86)],
                _ => &[],
            };
            let mut inside = 0.;
            for &(radius, top) in tiers.iter().rev() {
                grid.insert(
                    at,
                    0.,
                    [w * radius, w * radius, h * top],
                    h * top,
                    Some(inside),
                );
                inside = w * radius;
            }
            // Leave room beside the rails and between paired displays.
            // Tops follow the load, upper beam or canvas. Narrow supports
            // and moving vanes don't turn into full-width invisible walls.
            let mut part = |x, y, z, cover| grid.add(at, yaw, [w * x, d * y, h * z], h * cover);
            match id {
                29 => part(4., 3., 3.125, 3.125),   // lookout and its flat roof
                67 => part(1.53, 0.87, 3.03, 1.47), // provisioner
                68 => {
                    // wind pump, tapered trestle and hub
                    part(0.83, 0.83, 1.16, 1.16);
                    part(0.56, 0.56, 4.31, 4.31);
                    part(0.26, 0.27, 6.82, 6.82);
                }
                69 => part(1.62, 0.93, 1.97, 1.69), // ore skip
                // The three enlarged votives are suspended over the gates.
                // Their crests can catch the rope without closing the ford.
                70 if h <= 1. => {
                    part(0.86, 0.78, 1.14, 1.14);
                    part(0.87, 0.36, 3.48, 3.48);
                }
                72 => part(1.67, 0.84, 2.64, 1.17), // canal exchange
                76 => {
                    part(1.39, 1.31, 1.09, 1.09);
                    part(0.82, 1.31, 2.0, 2.0);
                    part(0.34, 1.31, 2.62, 2.62);
                }
                78 => part(1.23, 0.61, 3.13, 3.13), // steam battery
                83 => {
                    part(1.02, 0.64, 1.2, 1.2);
                    part(0.96, 0.32, 2.94, 2.94);
                }
                130 => {
                    part(0.82, 0.82, 0.58, 0.58);
                    part(0.47, 0.42, 1., 1.);
                    part(0.22, 0.15, 3.29, 3.29);
                }
                131 => part(1.84, 0.89, 2.9, 1.29), // citrus awning
                _ => {}
            }
        }
        grid
    }
}

fn grid() -> &'static Grid {
    static SCENE: OnceLock<Grid> = OnceLock::new();
    SCENE.get_or_init(Grid::new)
}

pub(crate) fn perch([x, y, z]: [f32; 3]) -> Option<&'static Shelf> {
    near(x, y, crate::motion::RADIUS).find(|s| (s.top - z).abs() < 0.04)
}

// A rotated square projects by at most sqrt(2) on either world axis.
// Emit a shelf just once, including at a bin corner.
pub(crate) fn near(x: f32, y: f32, pad: f32) -> impl Iterator<Item = &'static Shelf> {
    let g = grid();
    let reach = pad * std::f32::consts::SQRT_2;
    let (i0, i1) = (column(x - reach), column(x + reach));
    let (j0, j1) = (row(y - reach), row(y + reach));
    (j0..=j1).flat_map(move |j| {
        (i0..=i1).flat_map(move |i| {
            g.bins[j * CELLS + i].iter().filter_map(move |&idx| {
                let s = &g.fixtures[idx];
                if !s.contains(Vec2::new(x, y), pad) {
                    return None;
                }
                let dx = s.right.x.abs() * s.half.x + s.back.x.abs() * s.half.y;
                let dy = s.right.y.abs() * s.half.x + s.back.y.abs() * s.half.y;
                (column(s.center.x - dx).max(i0) == i && row(s.center.y - dy).max(j0) == j)
                    .then_some(s)
            })
        })
    })
}

pub(super) fn floor(x: f32, y: f32, mut z: f32) -> f32 {
    let g = grid();
    for &index in &g.bins[row(y) * CELLS + column(x)] {
        let s = &g.fixtures[index];
        if s.top > z && s.contains(Vec2::new(x, y), 0.) {
            z = s.top;
        }
    }
    z
}

pub(super) fn clear(a: [f32; 3], b: [f32; 3]) -> bool {
    let g = grid();
    let d = std::array::from_fn(|i| b[i] - a[i]);
    for j in row(a[1].min(b[1]))..=row(a[1].max(b[1])) {
        for i in column(a[0].min(b[0]))..=column(a[0].max(b[0])) {
            for &index in &g.bins[j * CELLS + i] {
                let s = &g.fixtures[index];
                if s.top >= a[2].min(b[2]) && s.base <= a[2].max(b[2]) && s.obstructs(a, d) {
                    return false;
                }
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world;

    #[test]
    fn circular_roof_plant_supports_the_lid_but_leaves_the_corners_free() {
        let mut seen = [0, 0];
        for d in landscape::scenery()
            .iter()
            .filter(|d| matches!(d.id, 28 | 87))
        {
            let (id, [x, y, z], [w, _, h], _) = d.item.placement();
            let (height, radius) = if id == 28 {
                (22.22, 1.50)
            } else {
                (9.86, 0.82)
            };
            seen[usize::from(id == 87)] += 1;
            let top = z + h * height;
            let cap = perch([x, y, top]).unwrap_or_else(|| panic!("no lid at {x},{y} id {id}"));
            assert!((world::floor(x, y) - top).abs() < 0.001);
            let hook = world::anchor(x, y, top + 3., [0., 0., -1.]);
            assert!(
                hook.is_some_and(|p| (top - p[2]).abs() < 0.03),
                "at {x},{y} expected {top} got {hook:?}"
            );
            let r = radius * w;
            let center = Vec2::new(x, y);
            let p = center + Vec2::new(r * 0.85, r * 0.85);
            assert!(world::floor(p.x, p.y) < top - 0.1);
            let q = cap.landing(p, 0.21);
            assert!(cap.contains(q, -0.2099));
            assert!(!cap.contains(p, 0.));
            let v = Vec2::new(-0.18, 0.18) * r;
            let clear = |p: Vec2, z: f32| {
                world::clear([p.x - v.x, p.y - v.y, z], [p.x + v.x, p.y + v.y, z])
            };
            assert!(clear(p, top - 0.074), "{x} {y} blocked corner");
            assert!(!clear(center, top - 0.074), "{x} {y} missing lid");
            assert!(clear(center, top + 0.03));
            for j in 0..24 {
                let (s, c) = sin_cos(j as f32 * std::f32::consts::TAU / 24.);
                let unit = Vec2::new(c, s);
                let start = center + unit * (r + 0.47);
                let mut end = center + unit * (r + 0.13) + Vec2::new(-s, c) * 0.11;
                let normal = cap.slide(start, &mut end, 0.32).unwrap();
                assert!(normal.dot(unit) > 0.987);
                assert!(!cap.contains(end, 0.3199));
                assert!(cap.contains(end, 0.3201));
                assert!(cap.face(end).unwrap().0.dot(normal) > 0.999);
            }
        }
        assert_eq!(seen, [18, 24]);
    }

    #[test]
    fn every_lookout_takes_a_landing_and_screens_the_far_side() {
        let mut n = 0;
        for d in landscape::scenery().iter().filter(|d| d.id == 29) {
            let (_, [x, y, z], [w, depth, h], angle) = d.item.placement();
            let top = z + 3.125 * h;
            assert!(
                (world::floor(x, y) - top).abs() < 0.001,
                "missing cabin at {x},{y}"
            );
            let (s, c) = sin_cos(angle);
            let through = |v| {
                world::clear(
                    [x - 4.3 * w * c, y + 4.3 * w * s, v],
                    [x + 4.3 * w * c, y - 4.3 * w * s, v],
                )
            };
            assert!(!through(z + 1.47 * h));
            assert!(through(top + 0.17), "blocked lookout at {x},{y}");
            let pole = Vec2::new(
                x + 0.56 * w * c + 1.6 * depth * s,
                y - 0.56 * w * s + 1.6 * depth * c,
            );
            assert!(world::posts::blocked(pole, top, top + 1.65));
            n += 1;
        }
        assert_eq!(n, 51);
    }

    #[test]
    fn each_roadside_display_is_solid_at_foot_and_roof() {
        let mut n = 0;
        for lot in lots() {
            let top = world::floor(lot.x, lot.y);
            assert!(
                top > lot.top + 1.5,
                "missing display at {},{}",
                lot.x,
                lot.y
            );
            let list: Vec<_> = near(lot.x, lot.y, 0.32).collect();
            assert!(list.iter().any(|f| (f.top - lot.top).abs() < 0.001));
            let s = list.iter().find(|f| f.top == top).unwrap();
            assert_eq!(list.iter().filter(|f| f.top == top).count(), 1);
            // A small step into any side must leave the tangent unchanged,
            // even on a rotated site straddling two cells.
            for (normal, half) in [(s.right, s.half.x), (s.back, s.half.y)] {
                let tangent = Vec2::new(-normal.y, normal.x);
                for sign in [-1., 1.] {
                    let start = s.center + normal * (half + 0.47) * sign;
                    let mut end = s.center + normal * (half + 0.07) * sign + tangent * 0.11;
                    let response = s.slide(start, &mut end, 0.32).unwrap();
                    assert!(response.dot(normal) * sign > 0.999);
                    assert!(!s.contains(end, 0.3199));
                    assert!(((end - start).dot(tangent) - 0.11).abs() < 0.0002);
                    assert_eq!(
                        near(end.x, end.y, 0.321)
                            .filter(|q| std::ptr::eq(*q, *s))
                            .count(),
                        1
                    );
                    n += 1;
                }
            }
        }
        assert_eq!(n, 860);
    }

    #[test]
    fn market_counters_leave_the_serving_gap_open() {
        let mut n = 0;
        for s in &grid().fixtures {
            if s.top - s.counter < 0.8 {
                continue;
            }
            let through = |z| {
                let v = s.back * (s.half.y + 0.3);
                let a = s.center - v;
                let b = s.center + v;
                world::clear([a.x, a.y, z], [b.x, b.y, z])
            };
            assert!(!through(s.counter - 0.15));
            assert!(through((s.counter + s.top) * 0.5), "{:?}", s.center);
            assert!(!through(s.top - 0.1));
            n += 1;
        }
        assert!(n >= 60);
    }
}
