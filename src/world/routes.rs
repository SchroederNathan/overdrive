//! Linked running lines. Each route touches down on a succession of ledges
//! and stays open beneath the planks for a second route at street level.

use super::{crossings, nearby, spans, Block, Span};
use exact_game_core::math::sqrt;

// Survey marks lie inside solid ledges. Consecutive pairs share a landing
// where a player can switch direction, drop to the track or start a swing.
const LINES: &[&[[i16; 2]]] = &[
    // Oasis Falls: along the western intake and around the eastern cistern.
    &[[-297, -33], [-258, 67], [-189, 110], [-142, 156]],
    &[[474, -59], [381, -77], [323, -14], [324, 62], [250, 117]],
    // Cloud-Reach: windward approach, east mooring, and the waterfall pass.
    &[[-170, 327], [-231, 253], [-295, 210]],
    &[[250, 343], [328, 279], [257, 216]],
    &[[115, 234], [74, 271], [108, 352]],
    // Rust Ridge: western cut and the transfer station above the pit.
    &[[-440, 482], [-346, 523], [-321, 434]],
    &[[153, 430], [193, 528], [281, 476], [186, 476]],
    // Titan Gate: two colonnades overlooking opposite sides of the Court.
    &[
        [-148, 668],
        [-214, 638],
        [-250, 682],
        [-325, 729],
        [-425, 757],
    ],
    &[[262, 701], [309, 748], [251, 834]],
    // Aqueducts
    &[[-377, -41], [-455, -55]],
    &[[-237, 125], [-210, 125]],
    &[[-309, 54], [-350, 70]],
    &[[-203, -67], [-167, -123]],
    &[[52, 40], [18, 53]],
    // Air mail
    &[[-359, 217], [-419, 240]],
    &[[-207, 312], [-258, 260]],
    &[[23, 276], [38, 235]],
    &[[353, 280], [319, 317], [351, 301]],
    &[[242, 288], [221, 328]],
    // Ore transfer
    &[[-366, 533], [-409, 510], [-405, 537], [-370, 559]],
    &[[-183, 435], [-223, 452]],
    &[[-31, 534], [-66, 542], [-31, 543], [-59, 564]],
    &[[79, 483], [70, 455], [117, 429]],
    &[[415, 528], [360, 506], [347, 467]],
    // Processional walks
    &[[-387, 658], [-385, 631]],
    &[[-254, 778], [-263, 728], [-227, 775]],
    &[[-135, 724], [-118, 751], [-80, 731]],
    &[[290, 664], [313, 693]],
];

/// Leave the connecting roof clear between incoming and outgoing planks.
pub(crate) fn landing(x: f32, y: f32) -> bool {
    let Some(b) = nearby(x, y, 0.).next() else {
        return false;
    };
    spans().iter().any(|s| {
        !s.arch()
            && s.ends
                .iter()
                .any(|&[u, v, _]| (u - b.x).abs() <= b.hx && (v - b.y).abs() <= b.hy)
    })
}

pub(super) fn extend(routes: &mut Vec<Span>) {
    let mut crossing = crossings().len();
    for line in LINES {
        for pair in line.windows(2) {
            let [a, b] = [pair[0], pair[1]].map(|[x, y]| {
                nearby(f32::from(x), f32::from(y), 0.)
                    .next()
                    .expect("missing landing; fix: move the survey mark inside a ledge")
            });
            let (x, y) = (b.x - a.x, b.y - a.y);
            let length = sqrt(x * x + y * y);
            let (u, v) = (x / length, y / length);
            // Stop each end just inside the lip. Extending the curve all
            // the way to the centre would bury its first planks in rock.
            let end = |block: &Block, dir: f32| {
                // A short link reaches the sill at a steeper grade. Trim
                // its bearing so the roof lip is below one step on approach.
                let bearing = if block.kind >= super::wards::FIRST {
                    0.43
                } else {
                    1.1
                };
                let t =
                    (block.hx / u.abs().max(0.001)).min(block.hy / v.abs().max(0.001)) - bearing;
                [block.x + dir * t * u, block.y + dir * t * v, block.top]
            };
            let ends = [end(a, 1.), end(b, -1.)];
            let [[x, y, z], [p, q, h]] = ends;
            let half = 0.5 * ((p - x) * u + (q - y) * v);
            let height = 0.5 * (z + h) + 0.20;
            routes.push(Span {
                crossing,
                ends,
                center: [(x + p) * 0.5, (y + q) * 0.5, height],
                axis: [u, v],
                half,
                height,
                rise: (h - z) * 0.5,
                depth: 0.,
            });
            crossing += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use crate::motion::{Control, Motion};

    #[test]
    fn run_each_new_crossing_both_ways_without_jumping_or_stepping_off() {
        let mut links = [0; 4];
        let first = crossings().len();
        for span in spans().iter().filter(|s| s.crossing >= first) {
            let [x, y, z] = span.center;
            links[sector(x, y)] += 1;
            assert!(!span.arch() && z - floor(x, y) > 7.);
            for i in 0..=50 {
                let along = span.half * (i as f32 / 25. - 1.);
                let x = x + along * span.axis[0];
                let y = y + along * span.axis[1];
                assert!(!reserved(x, y, 10.));
                if (5..=45).contains(&i) {
                    assert!(
                        span.top_at(x, y).unwrap() > floor(x, y) + 3.,
                        "blocked {span:?}"
                    );
                }
            }
            for (i, dir) in [(0, 1.), (1, -1.)] {
                let [x, y, z] = span.ends[i];
                let block = nearby(x, y, 0.).next().expect("missing landing");
                assert_eq!(z, block.top);
                assert!(landing(block.x, block.y));
                let [gx, gy] = span.grade();
                let [cx, cy, cz] = span.center;
                let plank = cz + gx * (x - cx) + gy * (y - cy) + 1.12 * 0.056;
                assert!((span.top_at(x, y).unwrap() - plank).abs() < 0.001);
                let [u, v, _] = span.ends[1 - i];
                let destination = nearby(u, v, 0.).next().expect("missing exit");
                let [side, forward] = span.axis.map(|d| d * dir);
                let control = Control {
                    side,
                    forward,
                    tactical: true,
                    ..Control::default()
                };
                let mut p = Motion::default();
                (p.x, p.y, p.z) = (block.x, block.y, block.top);
                for _ in 0..640 {
                    p.step(control);
                    assert!(
                        p.grounded,
                        "lost contact {span:?} from {i} at {:?}",
                        [p.x, p.y, p.z]
                    );
                    if (destination.x - p.x) * side + (destination.y - p.y) * forward <= 0.2 {
                        break;
                    }
                }
                assert!(
                    (p.x - destination.x).abs() < 0.5 && (p.y - destination.y).abs() < 0.5,
                    "could not cross {span:?} from {i} at {:?}",
                    [p.x, p.y, p.z]
                );
            }
        }
        assert!(links.iter().all(|&n| n >= 4), "unserved district {links:?}");
    }
}

#[test]
fn every_plank_bridge_has_a_clear_corridor_through_the_terrain() {
    use super::floor;
    for s in spans().iter().filter(|s| !s.arch()) {
        let [x, y, _] = s.center;
        let [u, v] = s.axis;
        let steps = (s.half * 8.).ceil() as usize;
        for i in 0..=steps {
            let t = s.half * (i as f32 * 2. / steps as f32 - 1.);
            for across in [-0.79, 0., 0.79] {
                let px = x + t * u - across * v;
                let py = y + t * v + across * u;
                let top = s.top_at(px, py).unwrap();
                if s.ends.iter().any(|&[a, b, z]| {
                    let host = nearby(a, b, 0.).next().unwrap();
                    (px - host.x).abs() <= host.hx
                        && (py - host.y).abs() <= host.hy
                        && z == host.top
                }) {
                    continue;
                }
                assert!(
                    top > floor(px, py) + 1.8,
                    "crossing {} hits a cliff at {px},{py}",
                    s.crossing
                );
            }
        }
    }
}

#[test]
fn stone_arches_have_their_own_rock_or_basalt_supports() {
    use super::reserved;
    let mut seen = Vec::new();
    for a in spans().iter().filter(|s| s.arch()) {
        for p in a.ends {
            let b = nearby(p[0], p[1], 0.).next().unwrap();
            assert!(
                matches!(b.kind, 0 | 3) && !landing(b.x, b.y) && !seen.contains(&p),
                "arch {} shares an occupied support {b:?}",
                a.crossing
            );
            assert!(!reserved(b.x, b.y, b.hx.max(b.hy)));
            seen.push(p);
        }
    }
    assert_eq!(seen.len(), 42);
}
