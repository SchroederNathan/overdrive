//! Ground contact for the rigid links exported by the creature kit.
use super::{world, Item};
use crate::enemies::Bot;
use exact_game_core::math::Vec2;

// Give a vertical climb a visible point of support. The line reels in
// as the shoulder passes the lip, before the feet step onto the surface.
pub(super) fn cable(b: &Bot, player: [f32; 3]) -> Option<Item> {
    if !b.climbing() {
        return None;
    }
    let from = [b.x, b.y, b.z + b.height() * 0.62];
    let anchor = Bot::target_span(player)
        .and_then(|span| span.top_at(b.x, b.y))
        .filter(|&z| z > b.z)
        .map(|z| [b.x, b.y, z])
        .or_else(|| {
            // Only a centre crossing a fixture starts a climb. A single
            // step can span several tiers of a pump or fountain.
            world::fixtures::near(b.x, b.y, 0.25)
                .filter(|s| s.top > from[2])
                .max_by(|a, b| a.top.total_cmp(&b.top))
                .map(|s| {
                    let p = s.landing(Vec2::new(b.x, b.y), 0.);
                    [p.x, p.y, s.top]
                })
        })
        .or_else(|| {
            // The leading foot can touch a wall one movement step before
            // the centre reaches it. Attach to the nearest point on its rim.
            world::nearby(b.x, b.y, b.width() * 0.3 + 0.23)
                .filter(|wall| wall.top > b.z)
                .max_by(|a, b| a.top.total_cmp(&b.top))
                .map(|wall| {
                    [
                        b.x.max(wall.x - wall.hx).min(wall.x + wall.hx),
                        b.y.max(wall.y - wall.hy).min(wall.y + wall.hy),
                        wall.top,
                    ]
                })
        })?;
    let width = (b.height() * 0.035).clamp(0.055, 0.2);
    (anchor[2] > from[2]).then(|| Item::line(from, anchor, width, 0xff962e))
}

// Sample only the surface the bot is on. A cliff edge is a discontinuity,
// not a slope, and the deck of a bridge must stay distinct from its valley.
pub(super) fn surface(x: f32, y: f32, z: f32, height: f32) -> (f32, [f32; 2]) {
    let r = (height * 0.20).clamp(0.34, 3.);
    let floor = world::floor(x, y);
    if let Some((span, top)) = world::span_below(x, y, z + 0.04).filter(|&(_, h)| h > floor) {
        let [u, v] = span.axis;
        let a = span.top_at(x - u * r, y - v * r).unwrap_or(top);
        let b = span.top_at(x + u * r, y + v * r).unwrap_or(top);
        let slope = (b - a) / (2. * r);
        return (top, [u * slope, v * slope]);
    }
    if floor > world::ground(x, y) {
        return (floor, [0.; 2]);
    }
    let sx = (world::ground(x + r, y) - world::ground(x - r, y)) / (2. * r);
    let sy = (world::ground(x, y + r) - world::ground(x, y - r)) / (2. * r);
    (floor, [sx, sy])
}

pub(super) fn creature(b: &Bot, id: usize) -> Item {
    // Creature geometry is uniformly scaled. Use the other two scale
    // channels for the world-space grade, leaving the status data intact.
    let mut t = Item::place(id, [b.x, b.y, b.z], [b.height(), 0., 0.], b.yaw, 0.);
    t.0[8..12].copy_from_slice(&b.animation());
    if b.climbing() {
        t.0[8] += (1 << 22) as f32;
    } else if !b.flies() {
        let (floor, grade) = surface(b.x, b.y, b.z, b.height());
        if (b.z - floor).abs() < 0.04 {
            t.0[5..7].copy_from_slice(&grade);
        }
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose(kind: u8, [x, y, z]: [f32; 3]) -> Item {
        let mut b = Bot::default();
        (b.kind, b.x, b.y, b.z) = (kind, x, y, z);
        creature(&b, kind as usize)
    }

    #[test]
    fn a_climber_winches_to_the_deck_then_releases_the_cable() {
        let span = world::spans().iter().find(|s| !s.arch()).unwrap();
        let [x, y, _] = span.center;
        let [u, v] = span.axis;
        let player = [x, y, span.top_at(x, y).unwrap()];
        let mut pack = crate::enemies::Horde::default();
        let b = &mut pack.bots[0];
        (b.kind, b.hp, b.x, b.y) = (4, 100, x + 5. * u, y + 5. * v);
        b.z = world::floor(b.x, b.y);
        assert!(cable(b, player).is_none());
        pack.tick(player, 0);
        let b = &pack.bots[0];
        let line = cable(b, player).expect("a climbing bot needs a visible support");
        assert_eq!(line.0[4..6], [b.x, b.y]);
        assert_eq!(line.0[6], span.top_at(b.x, b.y).unwrap());
        for t in 1..200 {
            pack.tick(player, t);
        }
        assert!(cable(&pack.bots[0], player).is_none());
    }

    #[test]
    fn a_climber_hooks_the_rotated_fountain_rim_instead_of_hanging_in_air() {
        // The high finial has a much smaller footprint than the basin.
        let (x, y) = (211.66, 90.42);
        let player = [x, y, world::floor(x, y)];
        let mut pack = crate::enemies::Horde::default();
        let b = &mut pack.bots[0];
        (b.kind, b.hp, b.x, b.y) = (4, 100, x - 0.4, y);
        b.z = world::floor(b.x, b.y);
        let mut hooks = 0;
        for tick in 0..30 {
            pack.tick(player, tick);
            let b = &pack.bots[0];
            let line = cable(b, player);
            if b.climbing() && b.z + b.height() * 0.62 < player[2] {
                let line = line.expect("missing fountain tether");
                let [u, v, z] = [line.0[4], line.0[5], line.0[6]];
                assert_eq!(z, player[2]);
                assert!((x - u).abs() < (x - b.x).abs());
                assert!(world::fixtures::near(u, v, 0.0001).any(|s| s.top == z));
                hooks += 1;
            } else {
                assert!(line.is_none());
            }
        }
        assert!(hooks >= 4);
    }

    #[test]
    fn a_cistern_climb_anchors_on_its_outer_band_then_crosses_the_shoulders() {
        let (x, y) = (-55.973434, -111.11152);
        let player = [x, y, world::floor(x, y)];
        let mut pack = crate::enemies::Horde::default();
        let b = &mut pack.bots[0];
        (b.kind, b.hp, b.x, b.y) = (4, 100, x, y + 2.16);
        b.z = world::floor(b.x, b.y);
        let band = world::floor(x, y + 1.5);
        assert!(band > b.z + 6. && band < player[2] - 1.);
        let mut tethered = 0;
        for tick in 0..110 {
            pack.tick(player, tick);
            let b = &pack.bots[0];
            if b.climbing() && b.z + b.height() * 0.62 < band {
                let line = cable(b, player).expect("cistern tether");
                assert_eq!(line.0[6], band);
                assert!((line.0[5] - y).abs() < 1.67);
                tethered += 1;
            }
            if b.z == player[2] {
                break;
            }
        }
        assert!(tethered > 20);
        assert!(pack.bots[0].z >= band);
    }

    #[test]
    fn waiting_for_the_rim_never_leaves_a_climber_suspended_without_a_cable() {
        for (x, y) in [
            (211.66, 90.42),
            (-432.13275, 186.90903),
            (23.38373, 375.01294),
            (109.38206, 389.8974),
        ] {
            let player = [x, y, world::floor(x, y)];
            let mut held = 0;
            for seed in 0..6 {
                let mut pack = crate::enemies::Horde::default();
                pack.spawn(21, player, seed);
                for tick in 0..1100 {
                    let prev = pack.bots;
                    pack.tick(player, tick);
                    for (b, old) in pack.bots.iter().zip(prev) {
                        if b.climbing() && b.z == old.z {
                            let line = cable(b, player).unwrap_or_else(|| {
                                panic!(
                                    "unsupported wait {x},{y}, tick {tick} gap {} kind {} at {},{}",
                                    player[2] - b.z,
                                    b.kind,
                                    b.x,
                                    b.y
                                )
                            });
                            assert!(line.0[6] > line.0[2]);
                            held += 1;
                        }
                    }
                }
            }
            assert!(held > 0, "no cable wait at {x},{y}");
        }
    }

    #[test]
    fn all_four_spider_chassis_track_the_bank_but_airborne_units_stay_level() {
        // First junction, wave 1, seed 0, crawler standing on the bank.
        let (x, y) = (-16.80288, 8.869231);
        let z = world::ground(x, y);
        for kind in [5, 6, 10, 11] {
            let t = pose(kind, [x, y, z]);
            let [u, v] = [t.0[5], t.0[6]];
            assert!(u.abs() + v.abs() > 0.02, "level rig {kind} on bank");
            for (dx, dy) in [(0.2, 0.), (0., 0.2), (-0.2, -0.2)] {
                let actual = world::ground(x + dx, y + dy);
                assert!((actual - (z + u * dx + v * dy)).abs() < 0.01);
            }
        }
        for kind in [0, 1, 5, 7, 10, 11, 14] {
            assert_eq!(pose(kind, [x, y, z + 2.]).0[5..7], [0., 0.]);
        }
    }

    #[test]
    fn a_bridge_carries_the_feet_and_shadow_but_not_the_valley() {
        let span = world::spans().iter().find(|s| !s.arch()).unwrap();
        let [u, v] = span.axis;
        let x = span.center[0] + u * span.half * 0.5;
        let y = span.center[1] + v * span.half * 0.5;
        let z = span.top_at(x, y).unwrap();
        let (top, grade) = surface(x, y, z, 1.95);
        assert_eq!(top, z);
        assert!(grade[0] * u + grade[1] * v > 0.01);
        assert_eq!(pose(2, [x, y, z]).0[5..7], grade);
        assert_eq!(surface(x, y, z - 1., 1.95).0, world::floor(x, y));
        assert_eq!(pose(9, [6., 14., world::floor(6., 14.)]).0[5..7], [0.; 2]);
    }
}
