//! Shared positions for roadside stalls and the plinths beneath them.
use super::{crossings, ground, nearby, pads, path, reserved, sector, water};
use exact_game_core::math::{atan2, sin_cos, sqrt};
use std::sync::OnceLock;

/// Keep decorative objects off usable road surfaces, platforms and pads.
pub(crate) fn verge(x: f32, y: f32, r: f32) -> bool {
    x.abs() + r < 499.
        && y - r > -139.
        && y + r < 859.
        && !reserved(x, y, r + 1.)
        && water(x, y).is_none()
        && nearby(x, y, r).next().is_none()
        && path(x, y) > r
        && !pads()
            .iter()
            .any(|&[u, v, _]| (x - u).abs() < r + 1.68 && (y - v).abs() < r + 1.68)
}

pub(crate) struct Lot {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) yaw: f32,
    pub(crate) base: f32,
    pub(crate) top: f32,
    pub(crate) width: f32,
    pub(crate) depth: f32,
    radius: f32,
}

// Survey a few dry, near-level sites off each approach. Align the long edge
// with the local tangent of the track, facing the open road.
pub(crate) fn lots() -> &'static [Lot] {
    static DATA: OnceLock<Vec<Lot>> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut nodes: Vec<Lot> = Vec::new();
        for (i, &[cx, cy]) in crossings().iter().enumerate() {
            let start = nodes.len();
            for ring in 0..4 {
                // On the steep outer rim the first approaches may have no
                // suitable footing. Search a little farther down the slope.
                if ring >= 2 + i % 2 && nodes.len() > start {
                    break;
                }
                let tries = if ring == 3 { 1_440 } else { 96 };
                'site: for j in 0..tries {
                    let angle =
                        ((j * 37 + i * 7 + ring * 13) % 96) as f32 * std::f32::consts::TAU / 96.;
                    let r = if ring == 3 {
                        34. + (j / 96) as f32
                    } else {
                        11. + ring as f32 * 9.5 + ((i + j * 5) % 9) as f32
                    };
                    let (sn, cs) = sin_cos(angle);
                    let (x, y) = (cx + r * sn, cy + r * cs);
                    if !verge(x, y, 2.4)
                        || super::spillway::on_approach(x, y, 2.6)
                        || nearby(x, y, 3.54).next().is_some()
                        || path(x, y) > 8.
                        || nodes
                            .iter()
                            .any(|n| (n.x - x).abs() < 8. && (n.y - y).abs() < 8.)
                    {
                        continue;
                    }
                    let yaw = atan2(
                        path(x + 0.5, y) - path(x - 0.5, y),
                        path(x, y + 0.5) - path(x, y - 0.5),
                    );
                    let (s, c) = sin_cos(yaw);
                    let width = [3.71, 2.63, 4.22, 2.74][sector(x, y)];
                    let depth = 2.63;
                    let mut base = ground(x, y);
                    let mut top = base;
                    // Include the crests between the corners of a tilted
                    // plinth where it crosses a triangle on the graded verge.
                    for i in -4..=4 {
                        for j in -4..=4 {
                            let (a, b) = (i as f32 * width / 8., j as f32 * depth / 8.);
                            let u = x + a * c + b * s;
                            let v = y - a * s + b * c;
                            if water(u, v).is_some() || path(u, v) < 0.08 {
                                continue 'site;
                            }
                            let z = ground(u, v);
                            base = base.min(z);
                            top = top.max(z);
                        }
                    }
                    if top - base < 0.78 {
                        nodes.push(Lot {
                            x,
                            y,
                            yaw,
                            base: base - 0.14,
                            top: top + 0.064,
                            width,
                            depth,
                            // Include the bevelled plinth and projecting wheels at any yaw.
                            radius: 0.54 * sqrt(width * width + depth * depth),
                        });
                        break;
                    }
                }
            }
        }
        nodes
    })
}

/// Keep arrivals outside the entire display, including wheels and awnings.
pub(crate) fn overlaps_stall(x: f32, y: f32, radius: f32) -> bool {
    lots().iter().any(|lot| {
        let dx = lot.x - x;
        let dy = lot.y - y;
        let gap = lot.radius + radius;
        dx * dx + dy * dy <= gap * gap
    })
}

#[test]
fn spawn_clearance_includes_stalls_and_the_body_edge() {
    // Wave 1, seed 39 placed a seeker inside the market by the first junction.
    assert!(overlaps_stall(-16.716982, 3.0890992, 0.6));
    assert!(!overlaps_stall(-12.45, 4.14, 0.));
    assert!(overlaps_stall(-12.45, 4.14, 1.2));
    assert!(!overlaps_stall(0., 0., 1.2));
}
