//! A narrow trunk or pole deflects a runner around its side. It never
//! becomes a floor, a seven-metre mantle or a wall across a street.
use super::{column, row, CELLS};
use crate::{landscape, meadow, motion::RADIUS, render::Item};
use exact_game_core::math::{sin_cos, Vec2};
use std::sync::OnceLock;

#[derive(Clone, Copy)]
struct Post {
    center: Vec2,
    bottom: f32,
    top: f32,
    reach: f32,
}

fn columns() -> &'static [Vec<Post>] {
    static BINS: OnceLock<Vec<Vec<Post>>> = OnceLock::new();
    BINS.get_or_init(|| {
        let mut bins = vec![Vec::new(); CELLS * CELLS];
        let mut survey = |item: Item| {
            let (id, [x, y, z], [w, d, h], yaw) = item.placement();
            let mut put = |u: f32, v: f32, low: f32, high: f32, r: f32| {
                let (s, c) = sin_cos(yaw);
                let p = Vec2::new(x + c * u + s * v, y - s * u + c * v);
                let [gx, gy] = item.grade();
                let base = z + gx * (p.x - x) + gy * (p.y - y);
                let reach = RADIUS + r;
                let post = Post {
                    center: p,
                    bottom: base + h * low,
                    top: base + h * high,
                    reach,
                };
                for j in row(p.y - reach)..=row(p.y + reach) {
                    for i in column(p.x - reach)..=column(p.x + reach) {
                        bins[j * CELLS + i].push(post);
                    }
                }
            };
            match id {
                29 => {
                    // Keep the walkable cap clear between the three aerials.
                    for i in 0..3 {
                        let u = i as f32;
                        put((2. - 0.72 * u) * w, 1.6 * d, 3., 6.04 + u, 0.078 * w.max(d));
                    }
                }
                59 => {
                    put(0., 0., -0.28, 1.4, 0.30 * w.max(d));
                    put(0., 0., 1.4, 7.44, 0.117 * w.max(d));
                }
                52 => {
                    for t in [-8.5, 8.5] {
                        put(t * w, 0., -7., 0.5, 0.112 * w);
                    }
                }
                54 => {
                    for side in [-1., 1.] {
                        for depth in [-0.41, 0.41] {
                            put(side * 3.36 * w, depth * d, -0.2, 6.1, 0.265 * w);
                        }
                    }
                }
                // Only the trunk below the primary fork is rigid. The
                // swinging branches are open for an aerial approach.
                45 | 90..=93 => put(0., 0., -0.4, 2.74, 0.43 * w),
                _ => {}
            }
        };
        for d in landscape::scenery() {
            survey(d.item);
        }
        meadow::trees(survey);
        bins
    })
}

fn at(p: Vec2, feet: f32, eye: f32) -> impl Iterator<Item = &'static Post> {
    columns()[row(p.y) * CELLS + column(p.x)]
        .iter()
        .filter(move |q| feet < q.top && eye > q.bottom)
}

pub(crate) fn blocked(p: Vec2, feet: f32, eye: f32) -> bool {
    at(p, feet, eye).any(|q| (q.center - p).length_squared() < q.reach * q.reach)
}

pub(crate) fn glance(old: Vec2, next: &mut Vec2, feet: f32, eye: f32, v: &mut Vec2) {
    for q in at(*next, feet, eye) {
        let delta = *next - q.center;
        if delta.length_squared() >= q.reach * q.reach {
            continue;
        }
        // At full swing a single step can pass the centre of a thin pole.
        // Resolve on the entrance side. Keep tangential momentum.
        let entry = old - q.center;
        let normal = if delta.dot(entry) > 0. {
            delta.normalize_or_zero()
        } else if entry.length_squared() > 0. {
            entry.normalize_or_zero()
        } else {
            Vec2::X
        };
        // On a vertical descent into a crown, ease out of the trunk
        // instead of snapping sideways by its entire width in one tick.
        let reach = q.reach.min(entry.length() + 0.19);
        *next = q.center + normal * reach;
        *v -= normal * v.dot(normal).min(0.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pole_stops_a_sprint_but_the_air_below_a_raised_mast_is_clear() {
        let p = Vec2::new(-364.34, 485.71);
        let floor = crate::world::floor(p.x, p.y);
        let mut next = p;
        let mut velocity = Vec2::Y * 32.;
        glance(
            p - Vec2::Y * 0.62,
            &mut next,
            floor,
            floor + 1.65,
            &mut velocity,
        );
        assert!(next.y < p.y - 0.56 && velocity.y.abs() < 0.001);
        assert!(!blocked(p, floor - 3., floor - 1.35));
        assert!(!blocked(p, floor + 10., floor + 11.65));
    }

    #[test]
    fn every_lantern_post_and_tree_trunk_meets_the_runner_at_ground_level() {
        let mut pairs = 0;
        for d in landscape::scenery().iter().filter(|d| d.id == 52) {
            let (_, [x, y, _], [w, ..], a) = d.item.placement();
            let (s, c) = sin_cos(a);
            for t in [-8.5, 8.5] {
                let p = Vec2::new(x + t * w * c, y - t * w * s);
                let z = crate::world::ground(p.x, p.y);
                assert!(blocked(p, z, z + 1.65), "missing support at {p:?}");
            }
            pairs += 1;
        }
        assert!(pairs > 150);
        let mut trunks = 0;
        meadow::trees(|t| {
            let (_, [x, y, _], ..) = t.placement();
            let z = crate::world::ground(x, y);
            assert!(blocked(Vec2::new(x, y), z, z + 1.65));
            trunks += 1;
        });
        assert!(trunks > 2000);
    }
}
