//! Secondary bounds for meshes with a distant pivot or a long, narrow footprint.
//! Keep the coarse bound for the contact shadow and the grapple query.
use super::Item;

pub(super) fn plant_radius(t: Item) -> f32 {
    let (id, _, [w, d, h], _) = t.placement();
    // Local spread at the two extremes of the wind in grow(), and height
    // above the root. Tilt stretches the vertical bound on steep terrain.
    let (spread, tip) = match id {
        42 => (0.97, 0.63),
        43 => (0.45, 0.55),
        44 => (0.60, 0.26),
        46 => (1.76, 0.44),
        45 | 90..=93 => return w.max(h) * 8. + 0.16,
        _ => return w.max(h) * 2.6 + 0.16,
    };
    let [dx, dy] = t.grade();
    let radius = spread * w.max(d);
    let rise = tip * h + radius * (dx * dx + dy * dy).sqrt();
    (radius * radius + rise * rise).sqrt() + 0.02
}

pub(super) fn canopy(mut item: Item) -> (Item, f32) {
    // The upper leaves move up to 23 cm in local space. Centre the sphere
    // halfway up the trunk, away from the origin used by the ground shadow.
    let [w, d, h] = item.placement().2;
    item.0[2] += 2.17 * h;
    (item, 4.1 * w.max(d).max(h) + 0.02)
}

// A single sphere inflated by the span's length can include a whole district.
// Test short sections along the actual incline, including the rail animation,
// the ink hull and the slope-induced change in height across each section.
const SPAN: [f32; 3] = [1.03, 0.23, 1.4];
pub(super) fn crossing(item: Item, visible: impl Fn(Item, f32) -> bool) -> bool {
    let (_, [x, y, z], [w, d, h], angle) = item.placement();
    let (s, c) = angle.sin_cos();
    let [dx, dy] = item.grade();
    let grade = dx * c - dy * s;
    let step = w * SPAN[0] / 8.;
    let depth = d * SPAN[1];
    let radius = (step * step + depth * depth + (h * SPAN[2]).powi(2)).sqrt() + 0.22;
    let bound = radius * (1. + (dx * dx + dy * dy).sqrt());
    (0..8).any(|k| {
        let along = step * (k * 2 - 7) as f32;
        let centre = [x + along * c, y - along * s, z + along * grade];
        visible(Item::place(0, centre, [1.; 3], 0., 0.), bound)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{landscape, State};

    #[test]
    fn ground_cover_bounds_include_wind_and_follow_the_contour() {
        for (id, (source, _)) in landscape::field_parts().enumerate() {
            let limit = match id {
                42 => 1.25,
                43 => 0.82,
                44 => 0.75,
                46 => 1.93,
                _ => continue,
            };
            let plant = Item::place(id, [0.; 3], [1.; 3], 0., 0.);
            assert!(plant_radius(plant) <= limit, "overdraw from {id}");
            for [dx, dy] in [[0., 0.], [0.24, -0.45], [1.15, 1.15]] {
                let item = Item::place(id, [0.; 3], [1.2, 0.8, 1.7], 0., 0.).slope(dx, dy);
                let bound = plant_radius(item);
                for v in source.chunks_exact(16) {
                    let [x, y, z] =
                        [0, 4, 8].map(|i| f32::from_le_bytes(v[i..i + 4].try_into().unwrap()));
                    for wave in [-1.39, 1.39] {
                        let bend = 0.15 * wave * z.max(0.);
                        let r2 = ((x + bend) * 1.2).powi(2) + ((y + bend * 0.37) * 0.8).powi(2);
                        // Align a rotated tip with the steepest direction of the hillside.
                        let rise = z.abs() * 1.7 + (r2 * (dx * dx + dy * dy)).sqrt();
                        assert!(r2 + rise * rise <= bound * bound, "clipped plant {id}");
                    }
                }
            }
        }
    }

    #[test]
    fn skip_the_crossing_behind_us_but_retain_the_end_beside_us() {
        let mut s = State::default();
        s.body.x = 0.;
        s.body.y = 0.;
        s.yaw = 0.;
        s.pitch = 0.;
        let visible = super::super::view_test(&s, 1.75);
        let span = |angle| {
            Item::place(119, [0., -16., s.body.eye()], [46., 6., 4.], angle, 0.).slope(0.09, -0.1)
        };
        assert!(crossing(span(std::f32::consts::FRAC_PI_2), &visible));
        assert!(!crossing(span(0.), &visible));
    }

    #[test]
    fn secondary_bounds_include_every_authored_corner_and_the_wind() {
        for (id, (source, _)) in landscape::field_parts().enumerate() {
            if !matches!(id, 90..=93 | 118..=121) {
                continue;
            }
            let item = Item::place(id, [0.; 3], [1.; 3], 0., 0.);
            for v in source.chunks_exact(16) {
                let [x, y, z] =
                    [0, 4, 8].map(|off| f32::from_le_bytes(v[off..off + 4].try_into().unwrap()));
                if id < 94 {
                    let (centre, radius) = canopy(item);
                    let d = (x * x + y * y + (z - centre.0[2]).powi(2)).sqrt();
                    assert!(
                        d + 0.23 <= radius && radius < 4.5,
                        "tree {id} at {x}, {y}, {z}"
                    );
                } else {
                    assert!(
                        x.abs() + 0.0024 <= SPAN[0]
                            && y.abs() + 0.0035 <= SPAN[1]
                            && z.abs() <= SPAN[2]
                    );
                }
            }
        }
    }
}
