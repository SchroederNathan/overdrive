//! Check the baked geometry at the actual scale and orientation used in play.
//! A centre point on a roof doesn't guarantee that any of the legs touch it.
use super::*;

fn vertices(item: Item) -> impl Iterator<Item = [f32; 3]> {
    let (id, [x, y, z], [w, d, h], yaw) = item.placement();
    let (s, c) = sin_cos(yaw);
    let [gx, gy] = item.grade();
    field_parts()
        .nth(id)
        .unwrap()
        .0
        .chunks_exact(16)
        .map(move |p| {
            let [u, v, t] = [0, 4, 8].map(|i| f32::from_le_bytes(p[i..i + 4].try_into().unwrap()));
            let dx = w * u * c + d * v * s;
            let dy = d * v * c - w * u * s;
            [x + dx, y + dy, z + h * t + gx * dx + gy * dy]
        })
}

fn bounds(item: Item) -> [[f32; 3]; 2] {
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for p in vertices(item) {
        for j in 0..3 {
            lo[j] = lo[j].min(p[j]);
            hi[j] = hi[j].max(p[j]);
        }
    }
    [lo, hi]
}

#[test]
fn weather_masts_fly_the_local_colours_with_room_to_turn() {
    let mut seen = [0; 4];
    let (points, faces) = field_parts().nth(59).unwrap();
    for d in scenery().iter().filter(|d| d.id == 59) {
        let (_, [x, y, z], [w, h, k], yaw) = d.item.placement();
        let area = sector(x, y);
        seen[area] += 1;
        assert_eq!(d.item.style(), area as f32);
        let (s, c) = sin_cos(yaw);
        for i in 1..=10 {
            let u = 0.263 * w * i as f32;
            // The cloth bows across the wind, never along the pole-to-tip
            // axis. Adding its full flutter to the length overestimates reach.
            for j in -2..=2 {
                let v = 0.53 * h * (i as f32 * 0.1) * (j as f32 * 0.5);
                for b in nearby(x + u * c + v * s, y - u * s + v * c, 0.14) {
                    assert!(
                        b.top < z + 5.43 * k || b.base > z + 7.04 * k,
                        "streamer on {x},{y} blows through {b:?}"
                    );
                }
            }
        }
    }
    assert!(seen.iter().all(|&n| n >= 25));
    let heights = |link| {
        faces
            .chunks_exact(10)
            .filter(move |f| f[9] == link)
            .flat_map(corners)
            .map(|i| f32::from_le_bytes(points[i * 16 + 8..i * 16 + 12].try_into().unwrap()))
    };
    let cloth = heights(1).reduce(f32::max).unwrap();
    let rotor = heights(2).reduce(f32::min).unwrap();
    // Even at full vertical flutter neither tail can catch a cup.
    assert!(cloth + 0.15 < rotor);
    let collar = heights(3).reduce(f32::max).unwrap();
    assert!(collar + 0.15 < heights(1).reduce(f32::min).unwrap());
}

#[test]
fn dispatch_booths_keep_a_flush_skylight_and_clear_radio_masts() {
    let (verts, faces) = field_parts().nth(29).unwrap();
    let mut panes = 0;
    let mut lights = [false; 3];
    for f in faces.as_chunks::<10>().0 {
        for i in corners(f) {
            let p = &verts[i * 16..];
            let [x, y, z] = [0, 4, 8].map(|k| f32::from_le_bytes(p[k..k + 4].try_into().unwrap()));
            if f[9] == 1 && z > 3.125 {
                panes += 1;
                assert!(z < 3.17 && y < 1.);
            }
            if z > 3.18 {
                let j = ((2. - x) / 0.72).round() as usize;
                assert!(
                    j < 3 && (x - 2. + 0.72 * j as f32).abs() < 0.227 && (y - 1.6).abs() < 0.227
                );
                if f[9] == 2 && z > 5.8 + j as f32 {
                    lights[j] = true;
                }
            }
        }
    }
    assert!(
        panes >= 6 && lights == [true; 3],
        "missing skylight or beacons {panes}, {lights:?}"
    );
    assert!(faces.len() < 2800 * 10);
}

#[test]
fn roof_plant_has_service_lids_and_separate_instrument_surfaces() {
    for (id, height, radius, gauge) in [(87, 9.86, 0.79, 1.91), (28, 22.22, 1.49, 1.37)] {
        let (verts, faces) = field_parts().nth(id).unwrap();
        let mut marks = [0; 5];
        let mut lid = 0;
        let mut feet = 0;
        for f in faces.as_chunks::<10>().0 {
            marks[f[9] as usize] += 1;
            for i in corners(f) {
                let p = &verts[i * 16..];
                let [x, y, z] =
                    [0, 4, 8].map(|k| f32::from_le_bytes(p[k..k + 4].try_into().unwrap()));
                assert!(z <= height + 0.002 && z > -0.065, "plant {id} height {z}");
                if z < 0.01 {
                    feet += 1;
                }
                let r = x.hypot(y);
                if (z - height).abs() < 0.002 && r >= radius {
                    lid += 1;
                }
                if f[9] == 2 {
                    assert!(r > gauge, "buried level glass or furnace lens {id}");
                }
            }
        }
        assert!(
            marks.iter().all(|&n| n >= 8) && lid >= 18 && feet >= 24,
            "plant {id}: {marks:?}, {lid} lid corners, {feet} feet"
        );
        assert!(faces.len() <= 3000 * 10, "plant {id} detail budget");
    }
}

#[test]
fn depot_roof_equipment_has_footing_and_separate_bays() {
    let mut cabins = 0;
    let mut tanks = 0;
    for b in blocks().iter().filter(|b| b.kind == 1) {
        let mut bays = Vec::new();
        for d in scenery()
            .iter()
            .filter(|d| matches!(d.id, 28 | 29 | 59 | 78 | 87))
        {
            let (id, [x, y, z], ..) = d.item.placement();
            if z != b.top || (x - b.x).abs() > b.hx || (y - b.y).abs() > b.hy {
                continue;
            }
            cabins += usize::from(id == 29);
            tanks += usize::from(id == 87);
            for [u, v, t] in vertices(d.item).filter(|p| p[2] <= z + 0.16) {
                assert!(
                    (u - b.x).abs() < b.hx - 0.03 && (v - b.y).abs() < b.hy - 0.03,
                    "mesh {id} at {x},{y} has an unsupported foot at {u},{v},{t} on {b:?}"
                );
            }
            let [lo, hi] = bounds(d.item);
            bays.push((id, lo, hi));
        }
        for (i, (id, lo, hi)) in bays.iter().enumerate() {
            for (other, a, c) in &bays[..i] {
                assert!(
                    (0..2).any(|j| hi[j] + 0.08 < a[j] || c[j] + 0.08 < lo[j]),
                    "roof meshes {id} and {other} overlap on {b:?}"
                );
            }
        }
    }
    assert!(cabins >= 45 && tanks >= 20);
}

#[test]
fn the_old_road_crews_bed_their_repairs_in_the_trail() {
    let mut counts = [[0; 2]; 4];
    for d in scenery().iter().filter(|d| matches!(d.id, 135 | 136)) {
        let (id, [x, y, _], _, yaw) = d.item.placement();
        counts[sector(x, y)][id - 135] += 1;
        if id == 135 {
            let (s, c) = sin_cos(yaw);
            let [gx, gy] = d.item.grade();
            assert!((gx * c - gy * s).abs() < 0.242, "sideways stair at {x},{y}");
            for side in [-2.65, 2.65] {
                assert!(
                    path(x + side * c, y - side * s) > 0.16,
                    "repairs block a junction at {x},{y}"
                );
            }
        }
        let mut buried = false;
        let mut exposed = false;
        for [a, b, z] in vertices(d.item) {
            let rise = z - ground(a, b);
            assert!(water(a, b).is_none() && nearby(a, b, 0.1).next().is_none());
            if id == 135 {
                assert!(
                    path(a, b) < 0.0 && rise < 0.102,
                    "raised plank at {a},{b} by {rise}"
                );
            } else {
                assert!(
                    path(a, b) > 0. && rise < 0.25,
                    "slate across road at {a},{b} by {rise}"
                );
            }
            buried |= rise < -0.06;
            exposed |= rise > 0.011;
        }
        assert!(buried && exposed, "lost contact {id} at {x},{y}");
    }
    assert!(
        counts
            .iter()
            .all(|&[boards, rocks]| boards >= 40 && rocks >= 15),
        "{counts:?}"
    );
}

#[test]
fn depot_doors_are_dry_clear_of_signs_and_bedded_in_the_street() {
    let fixed: Vec<_> = scenery()
        .iter()
        .filter(|d| matches!(d.id, 36 | 85 | 86))
        .map(|d| bounds(d.item))
        .collect();
    let mut counts = [0; 3];
    let mut depots = std::collections::BTreeSet::new();
    for d in scenery().iter().filter(|d| matches!(d.id, 132..=134)) {
        let (id, [x, y, z], [w, depth, k], yaw) = d.item.placement();
        counts[id - 132] += 1;
        let [lo, hi] = bounds(d.item);
        for [a, b] in &fixed {
            assert!(
                (0..3).any(|j| hi[j] + 0.029 < a[j] || b[j] + 0.029 < lo[j]),
                "service panel {id} obscures a sign or vent at {x},{y}"
            );
        }
        let (s, c) = sin_cos(yaw);
        let host = nearby(x + s * 0.47, y + c * 0.47, 0.)
            .find(|b| b.kind == 1)
            .unwrap();
        assert!(hi[2] < host.top);
        assert!(
            vertices(d.item).all(|p| { (p[0] - x) * s + (p[1] - y) * c > -0.39 }),
            "protrudes into the wall run {x},{y}"
        );
        if id == 134 {
            assert!(vertices(d.item).all(|[a, b, z]| z > ground(a, b)));
            continue;
        }
        depots.insert(d.item.style() as u32);
        if id == 132 {
            // Room to back a cart up to the roller, even on the side of
            // a depot that faces another block.
            for i in -4..=4 {
                let u = i as f32 * 0.48 * w;
                for j in 1..=10 {
                    let v = j as f32 * 0.4;
                    let (a, b) = (x + c * u - s * v, y - s * u - c * v);
                    assert!(
                        nearby(a, b, 0.18).next().is_none()
                            && water(a, b).is_none()
                            && (ground(a, b) - z).abs() < 0.56 + 0.38 * v,
                        "freight approach blocked at {a},{b} facing {x},{y}"
                    );
                }
            }
        }
        let half = if id == 132 { 2.61 } else { 1.15 };
        let sill = if id == 132 { 0.84 } else { 2. };
        for i in -8..=8 {
            let u = half * w * i as f32 / 8.;
            let v = -0.32 * depth;
            let (a, b) = (x + c * u + s * v, y - s * u + c * v);
            let h = ground(a, b);
            assert!(
                water(a, b).is_none() && h >= z - sill * k && h <= z + 0.12 * k,
                "unseated threshold {id} on ({a},{b}), height {h} vs {z}"
            );
            assert!(nearby(a - 0.63 * s, b - 0.63 * c, 0.31).next().is_none());
        }
    }
    let sites = blocks().iter().filter(|b| b.kind == 1).count();
    assert_eq!(depots.len(), sites, "door coverage {counts:?}");
    assert!(
        counts[0] >= 32 && counts[1] >= 32 && counts[2] >= sites,
        "{counts:?}"
    );
}

#[test]
fn route_boards_are_readable_across_the_whole_face() {
    let panels: Vec<_> = scenery()
        .iter()
        .filter(|d| matches!(d.id, 85 | 86))
        .map(|d| bounds(d.item))
        .collect();
    let mut count = 0;
    for d in scenery().iter().filter(|d| d.id == 36) {
        let [lo, hi] = bounds(d.item);
        for [a, b] in &panels {
            assert!(
                (0..3).any(|j| hi[j] + 0.09 < a[j] || b[j] + 0.09 < lo[j]),
                "shutter or vent obscures route board at {lo:?}"
            );
        }
        count += 1;
    }
    assert_eq!(count, blocks().iter().filter(|b| b.kind == 1).count());
    assert_eq!(panels.len(), 4 * count);
}

#[test]
fn recessed_guardians_stay_behind_the_playable_floor_and_the_gate_aperture() {
    let mut bays = 0;
    crate::court::walls(0., |id, item| {
        if id != 128 {
            return;
        }
        let (_, [x, y, _], ..) = item.placement();
        let [lo, hi] = bounds(item);
        assert!(
            lo[1] >= y - 4.19 && hi[1] <= y + 4.19,
            "statue touches a wall runner at {x} {y}"
        );
        assert!(hi[2] < 62., "lost the clear route over the parapet");
        if y == 690. {
            assert!(lo[0] >= 15.8 || hi[0] <= -15.8, "blocked the door");
            let hit = anchor(x, 659., 33., [0., 1., 0.]).unwrap();
            assert!(
                (685.5..686.2).contains(&hit[1]),
                "no grapple on the rim at {hit:?}"
            );
        }
        bays += 1;
    });
    assert_eq!(bays, 4);
}

#[test]
fn mooring_lines_reach_both_keel_rings_through_the_entire_roll() {
    let mut ships = 0;
    let (points, faces) = field_parts().nth(74).unwrap();
    for d in scenery().iter().filter(|d| d.id == 74) {
        let (_, [x, y, z], [k, ..], yaw) = d.item.placement();
        let (s, c) = sin_cos(yaw);
        let mut ring = [false; 2];
        for cable in scenery().iter().filter(|item| item.id == 31) {
            let (_, [u, v, w], [a, b, h], _) = cable.item.placement();
            if (a - x).hypot(b - y) > 3. * k {
                continue;
            }
            assert!(
                scenery().iter().any(|mast| {
                    let (id, [i, j, t], _, _) = mast.item.placement();
                    id == 75 && (u - i).hypot(v - j) < 0.01 && (w - t - 9.4).abs() < 0.01
                }),
                "orphan cable at {u},{v}"
            );
            let local = ((a - x) * c - (b - y) * s) / k;
            assert!(
                cable.distance + (x - u).hypot(y - v) < FADE_START * d.distance,
                "mooring cable outlives the hull"
            );
            assert!((local.abs() - 2.2).abs() < 0.001);
            assert!(((a - x) * s + (b - y) * c).abs() < 0.001);
            assert!(
                (z - h - 8.52 * k).abs() < 0.001,
                "socket must lie on roll axis"
            );
            // 14 cm brass fairlead surrounds the attachment point.
            let close = points
                .chunks_exact(16)
                .filter(|p| {
                    let [i, j, t] =
                        [0, 4, 8].map(|o| f32::from_le_bytes(p[o..o + 4].try_into().unwrap()));
                    (i - local).hypot(j).hypot(t + 8.52) < 0.25
                })
                .count();
            assert!(close >= 12, "no fairlead at {local}");
            ring[usize::from(local > 0.)] = true;
        }
        assert_eq!(ring, [true; 2]);
        ships += 1;
    }
    assert_eq!(ships, 3);
    for group in 1..=4 {
        assert!(
            faces.chunks_exact(10).any(|p| p[9] == group),
            "missing airship joint {group}"
        );
    }
}

// Trace the whole suspended load, including its width and the swing of the
// wheels. Checking just the centre of the cable missed the eastern intake.
#[test]
fn ore_carts_clear_the_machinery_along_both_lines() {
    let mut lines = 0;
    for d in scenery().iter().filter(|d| d.id == 31) {
        let (_, a, b, _) = d.item.placement();
        // Mooring ropes share the line mesh.
        if a[1] < 400. {
            continue;
        }
        lines += 1;
        let delta = Vec3::new(b[0] - a[0], b[1] - a[1], b[2] - a[2]);
        let len = (delta.x * delta.x + delta.y * delta.y).sqrt();
        for p in scenery()
            .iter()
            .filter(|p| matches!(p.id, 27 | 28 | 29 | 37 | 54 | 58 | 77 | 90..=93 | 141..=144))
        {
            let (id, [x, y, z], scale, yaw) = p.item.placement();
            if (x - a[0]).abs().max((y - a[1]).abs()) > len + 26. {
                continue;
            }
            let (s, c) = sin_cos(yaw);
            // Use each mesh's actual asymmetric bounds. Account for
            // the full sweep of the animated excavator teeth.
            let [mut lo, mut hi] = bounds(Item::place(id, [0.; 3], scale, 0., 0.));
            if id == 77 {
                lo[0] = -9.4 * scale[0];
                hi[0] = 9.4 * scale[0];
                hi[2] = 18.81 * scale[2];
            }
            for j in 0..=120 {
                let t = 0.056 + 0.888 * j as f32 / 120.;
                let u = a[0] + delta.x * t;
                let v = a[1] + delta.y * t;
                let h = a[2] + delta.z * t;
                assert!(
                    h - floor(u, v) > 4.2,
                    "ore hopper strikes ground at {u},{v}"
                );
                let dx = (u - x) * c - (v - y) * s;
                let dy = (u - x) * s + (v - y) * c;
                let dz = h - z;
                assert!(
                    dx < lo[0] - 2.15
                        || dx > hi[0] + 2.15
                        || dy < lo[1] - 2.15
                        || dy > hi[1] + 2.15
                        || dz > hi[2] + 4.1
                        || dz < lo[2] - 0.8,
                    "cart at {u},{v},{h} intersects mesh {id} at {x},{y},{z}"
                );
            }
        }
    }
    assert_eq!(lines, 4);
}

#[test]
fn no_landmark_or_bridge_outlives_its_support_at_distance() {
    let mut anchors = 0;
    let check = |x: f32, y: f32, reach: f32, id: usize| {
        let b = nearby(x, y, 0.).next().expect("missing foundation");
        let base = if b.kind >= wards::FIRST {
            wards::plan(b).2
        } else {
            b.base
        };
        let host = scenery()
            .iter()
            .find(|d| {
                matches!(d.id,19..=21|48..=50|102..=117) && d.item.placement().1 == [b.x, b.y, base]
            })
            .expect("missing base mesh");
        let need = reach + (x - b.x).hypot(y - b.y);
        assert!(
            host.distance + 0.01 >= need,
            "mesh {id} at {x},{y} needs its ledge to {need}m but it stops at {}m",
            host.distance
        );
    };
    for d in scenery() {
        let (id, [x, y, _], ..) = d.item.placement();
        if matches!(id, 27..=29 | 37 | 58 | 75 | 77 | 79 | 81 | 82 | 87 | 98 | 141..=144) {
            check(x, y, d.distance, id);
            anchors += 1;
        }
    }
    assert!(anchors > 200);
    for s in spans() {
        let id = if s.arch() { s.arch_mesh() } else { 35 };
        let deck = scenery()
            .iter()
            .find(|d| d.id == id && d.item.placement().1 == s.center)
            .unwrap();
        for [x, y, _] in s.ends {
            check(x, y, deck.distance + s.half, id);
        }
    }
}

#[test]
fn shelters_and_landmarks_stand_on_the_flat_part_of_the_ledge() {
    let mut checked = 0;
    for d in scenery() {
        let (id, [x, y, z], ..) = d.item.placement();
        if !matches!(id,27|28|37|58|59|69|72|73|75..=79|81..=84|87|98|FOUNTAIN|CITRUS|141..=144) {
            continue;
        }
        let Some(b) = nearby(x, y, 0.).find(|b| b.top == z) else {
            continue;
        };
        if b.kind == 1 {
            continue;
        }
        let rock = matches!(b.kind, 0 | 4);
        for [u, v, _] in vertices(d.item).filter(|p| p[2] <= z + 0.16) {
            let a = (u - b.x).abs() / b.hx;
            let c = (v - b.y).abs() / b.hy;
            // Stay inside the inset, chamfered top ring of all three
            // baked cliff variants. Steel decks have square corners.
            let supported = if rock {
                a.max(c) < 0.89 && a + c < 1.59
            } else {
                a.max(c) < 0.99
            };
            assert!(
                supported,
                "mesh {id} at {x},{y} has an unsupported foot at {u},{v} on {b:?}"
            );
        }
        checked += 1;
    }
    assert!(checked > 330);
}

#[test]
fn each_oasis_exchange_has_a_stone_basin_clear_of_the_freight_steps() {
    let mut stations = 0;
    for [x, y] in OUTPOSTS
        .into_iter()
        .skip(2)
        .filter(|&[x, y]| sector(x, y) == 0)
    {
        let deck = floor(x, y);
        let mut count = 0;
        for d in scenery().iter().filter(|d| d.id == FOUNTAIN) {
            let (_, [u, v, z], ..) = d.item.placement();
            if (x - u).abs() > 3.65 || (v - y).abs() > 3.48 {
                continue;
            }
            assert_eq!(z, deck);
            let [lo, hi] = bounds(d.item);
            assert!((lo[2] - deck).abs() < 0.02 && hi[2] > deck + 3.);
            assert!(lo[0] > x - 3.53 && hi[0] < x + 3.53 && lo[1] > y - 3.36);
            assert!(hi[0] < x - 1. || lo[0] > x + 1.);
            assert!(hi[1] < y - 0.28);
            count += 1;
        }
        assert_eq!(count, 1, "lost the fountain at {x},{y}");
        stations += 1;
    }
    assert_eq!(stations, 8);
}

#[test]
fn outposts_keep_the_stairs_and_the_middle_of_the_deck_open() {
    for [x, y] in OUTPOSTS.into_iter().skip(2) {
        let mut bays: Vec<(usize, [f32; 2], [f32; 2])> = Vec::new();
        for d in scenery().iter().filter(|d| {
            matches!(
                d.id,
                59 | 69 | 72 | 73 | 75 | 76 | 78 | 83 | 84 | FOUNTAIN | CITRUS
            )
        }) {
            let (id, [u, v, z], ..) = d.item.placement();
            if z != floor(x, y) || (x - u).abs() > 3.65 || (y - v).abs() > 3.48 {
                continue;
            }
            let (mut lo, mut hi) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
            for p in vertices(d.item).filter(|p| p[2] < z + 2.) {
                for j in 0..2 {
                    lo[j] = lo[j].min(p[j]);
                    hi[j] = hi[j].max(p[j]);
                }
            }
            assert!(
                x - 0.5 > hi[0] || x + 0.5 < lo[0] || y - 0.25 > hi[1] || y + 0.25 < lo[1],
                "blocked deck at {x},{y}, mesh {id}"
            );
            for (other, a, b) in &bays {
                assert!(
                    (0..2).any(|j| hi[j] + 0.08 < a[j] || b[j] + 0.08 < lo[j]),
                    "overlap between {other} and {id} at {x},{y}"
                );
            }
            bays.push((id, lo, hi));
        }
        assert_eq!(bays.len(), 3);
    }
}

#[test]
fn court_waterfall_gates_have_no_camps_or_trees_inside() {
    for (i, [x, y]) in FALLS.into_iter().enumerate().skip(14) {
        let side = if i % 2 == 0 { 11. } else { -11. };
        for (u, expect) in [
            (x, if spillway::active(i) { 144 } else { 81 }),
            (x + side, 98),
        ] {
            let b = nearby(u, y + 6., 0.).next().unwrap();
            let props = scenery()
                .iter()
                .filter_map(|d| {
                    let (id, [px, py, z], ..) = d.item.placement();
                    ((px - b.x).abs() <= b.hx
                        && (py - b.y).abs() <= b.hy
                        && z == b.top
                        && matches!(id, 58 | 59 | 81 | 90..=93 | 98 | 144))
                    .then_some(id)
                })
                .collect::<Vec<_>>();
            assert_eq!(props, [expect], "overlapping decorations at {u},{y}");
        }
    }
}

#[test]
fn each_shale_cluster_is_bedded_into_its_bank_and_off_the_road() {
    let mut rocks = 0;
    for d in scenery().iter().filter(|d| d.id == 51) {
        let (_, [x, y, z], [_, _, h], ..) = d.item.placement();
        let [gx, gy] = d.item.grade();
        for [a, b, c] in vertices(d.item) {
            let local = (c - z - (a - x) * gx - (b - y) * gy) / h;
            if local >= -0.015 {
                continue;
            }
            assert!(
                c <= ground(a, b) + 0.015,
                "unsupported shale at {a},{b},{c} near {x},{y}"
            );
            assert!(path(a, b) > 0., "shale blocks trail at {a},{b}");
        }
        rocks += 1;
    }
    assert!(rocks > 2600);
}

#[test]
fn each_spillway_has_a_connected_lip_and_a_walkable_maintenance_deck() {
    for (i, [x, y]) in FALLS.into_iter().enumerate() {
        let z = floor(x, y + 1.);
        for &[dx, width] in SPILLWAYS[i] {
            let item = |id, x, y| {
                scenery()
                    .iter()
                    .find(|d| {
                        let (_, p, ..) = d.item.placement();
                        d.id == id && p[0] == x && p[1] == y
                    })
                    .unwrap_or_else(|| panic!("missing {id} at {x},{y}"))
                    .item
            };
            let u = x + dx;
            let sill = item(WEIR, u, y);
            let sheet = item(30, u, y - 1.02);
            let (_, p, size, _) = sheet.placement();
            assert_eq!(sill.placement().1[2], z);
            assert_eq!(size[0], width);
            for sign in [-1., 1.] {
                let rail = item(WEIR + 1, u + sign * (width * 0.5 + 0.063), y);
                assert_eq!(rail.placement().1[2], z);
                let edge = u + sign * width * 0.5;
                assert!(
                    vertices(sill).any(|[a, b, c]| (a - edge).abs() < 0.001
                        && (b - p[1]).abs() < 0.001
                        && (c - (p[2] + size[2])).abs() < 0.001),
                    "gap at stream {i} edge {edge}"
                );
            }
        }
        if spillway::active(i) {
            for id in [WEIR + 2, WEIR + 3 + sector(x, y)] {
                let deck = scenery()
                    .iter()
                    .find(|d| d.id == id && d.item.placement().1 == [x, y + 6.03, z])
                    .unwrap();
                for [a, b, c] in vertices(deck.item) {
                    assert!(
                        (floor(a, b) - z).abs() < 0.01 && (c - z).abs() < 0.125,
                        "unsupported tile {id} at {a},{b},{c}"
                    );
                }
            }
        }
    }
}

#[test]
fn the_outlet_grilles_stay_free_of_underbrush() {
    for (i, [x, y]) in FALLS.into_iter().enumerate() {
        let top = floor(x, y + 1.);
        for d in scenery()
            .iter()
            .filter(|d| matches!(d.id, 23 | 44 | 47 | 94 | 95))
        {
            let (id, [a, b, z], ..) = d.item.placement();
            if (a - x).abs() > 8. || (b - y).abs() > 4. || (z - top).abs() > 0.1 {
                continue;
            }
            for [u, v, h] in vertices(d.item) {
                let overlaps = SPILLWAYS[i]
                    .iter()
                    .any(|[offset, w]| (u - x - offset).abs() < w * 0.5 + 0.16);
                assert!(
                    !overlaps || !(y - 0.7..=y + 1.74).contains(&v) || h > top + 0.29,
                    "plant {id} at {a},{b} crosses the grate on fall {i}"
                );
            }
        }
    }
}

#[test]
fn the_updraft_carries_a_clear_lane_for_the_player_and_rope() {
    for lift in spillway::lifts() {
        let [x, y, z] = lift.plate;
        for offset in [-1., 0., 1.] {
            let h = lift.lip + 1.48;
            assert!(
                crate::world::line_clear([x + offset, y, h], [x + offset, y - 13., h]),
                "blocked crest at {x},{y}"
            );
        }
        assert!(
            scenery()
                .iter()
                .any(|d| d.id == 137 && d.item.placement().1 == [x, y, z]),
            "missing turbine {x},{y}"
        );
    }
}

#[test]
fn spillways_clear_the_entire_flight_envelope_from_lip_to_pool() {
    let mut blocked = Vec::new();
    for lift in spillway::lifts() {
        let [x, y, _] = lift.plate;
        for lane in -3..=3 {
            let u = x + lane as f32 * 0.5;
            for j in 0..=32 {
                let h = lift.lip + 0.45 + j as f32 * 0.245;
                if !crate::world::line_clear([u, y - 3.75, h], [u, y - 18.9, h]) {
                    blocked.push((x, y, lane, h - lift.lip));
                    break;
                }
            }
        }
    }
    assert!(
        blocked.is_empty(),
        "blocked exits (x,y,half-metre lane,height) {blocked:?}"
    );
}

#[test]
fn arch_braces_and_lintels_clear_five_metres_across_at_full_height() {
    // Clip the three triangle edges against both sides of the opening.
    // An edge can be too low even when both endpoints lie outside.
    let mut gates = [0; 4];
    for d in scenery()
        .iter()
        .filter(|d| (HEADGATE..HEADGATE + 4).contains(&d.id))
    {
        let (id, [x, y, z], ..) = d.item.placement();
        let area = sector(x, y);
        assert_eq!(id, HEADGATE + area);
        gates[area] += 1;
        let points: Vec<_> = vertices(d.item).collect();
        let (_, faces) = field_parts().nth(id).unwrap();
        for face in faces.chunks_exact(10) {
            let [a, b, c] = corners(face).map(|i| points[i]);
            for ([u, _, lo], [v, _, hi]) in [(a, b), (b, c), (c, a)] {
                if (u - x).abs() <= 2.5 {
                    assert!(lo - z >= 8.5, "low vertex in {id} at {x},{y}");
                }
                for edge in [x - 2.5, x + 2.5] {
                    if u.min(v) < edge && edge < u.max(v) {
                        let h = lo + (hi - lo) * (edge - u) / (v - u);
                        assert!(h - z >= 8.5, "low brace in {id} at {x},{y}");
                    }
                }
            }
        }
    }
    assert_eq!(gates, [5, 4, 2, 1]);
}

#[test]
fn lift_approaches_are_clear_of_fences_rocks_and_stall_foundations() {
    for lift in spillway::lifts() {
        let [x, y, z] = lift.plate;
        for d in scenery()
            .iter()
            .filter(|d| matches!(d.id, 51 | 53 | 19..=21 | 52))
        {
            let (id, [u, v, h], ..) = d.item.placement();
            if (u - x).abs() > 10. || (v - y).abs() > 16. || (h - z).abs() > 10. {
                continue;
            }
            for [a, b, _] in vertices(d.item) {
                let (dx, dy) = ((x - a).abs(), b - y);
                assert!(
                    !(dx < 3.93 && (-3.87..2.).contains(&dy)
                        || dx < 1.68 && (2.0..10.).contains(&dy)),
                    "mesh {id} at {u},{v} in path to {x},{y}"
                );
            }
        }
    }
}

#[test]
fn turbine_shoes_are_buried_and_the_risers_meet_both_fittings() {
    let mut shafts = 0;
    for lift in spillway::lifts() {
        let [x, y, z] = lift.plate;
        let mut next = z;
        let mut parts = 0;
        for d in scenery()
            .iter()
            .filter(|d| (TURBINE..TURBINE + 4).contains(&d.id))
        {
            let (part, [u, v, h], [_, _, scale], _) = d.item.placement();
            if x != u || (y - v).abs() > 4. {
                continue;
            }
            assert_eq!(v, if part == TURBINE { y } else { y - 4. });
            let step = part - TURBINE;
            if step < 2 {
                for [px, py, pz] in vertices(d.item).filter(|p| p[2] < h - 0.015) {
                    assert!(pz <= ground(px, py) + 0.015, "floating shoe at {px},{py}");
                }
            }
            // The straight pieces include a flange below their local
            // origin. Check tube continuity independently of the flange.
            match step {
                0 => assert_eq!(h, z),
                1 => {
                    assert_eq!(h, z);
                    next = h + 4.;
                }
                2 => {
                    assert!((h - next).abs() < 0.001);
                    assert!((0.75..1.26).contains(&scale));
                    next = h + 4. * scale;
                    shafts += 1;
                }
                3 => {
                    assert_eq!(h, lift.lip);
                    assert!((0.01..0.05).contains(&(next - (h - 1.993))));
                }
                _ => unreachable!(),
            }
            parts |= 1 << step;
        }
        assert_eq!(parts, 0b1111);
    }
    assert!(shafts >= 54);
}

#[test]
fn every_launch_pad_is_seated_on_the_terrain() {
    for d in scenery().iter().filter(|d| d.id == 15) {
        let (_, [x, y, z], ..) = d.item.placement();
        let [gx, gy] = d.item.grade();
        for [u, v, h] in vertices(d.item) {
            if h - z - gx * (u - x) - gy * (v - y) < -0.075 {
                assert!(h < ground(u, v) + 0.015, "pad at {x},{y} floats at {u},{v}");
            }
        }
    }
}

#[test]
fn roadside_stalls_are_dry_with_feet_inside_the_plinth() {
    for lot in lots() {
        let (s, c) = sin_cos(lot.yaw);
        for i in -12..=12 {
            for j in -12..=12 {
                let u = i as f32 * lot.width / 24.;
                let v = j as f32 * lot.depth / 24.;
                let x = lot.x + c * u + s * v;
                let y = lot.y - s * u + c * v;
                assert!(
                    water(x, y).is_none() && path(x, y) > 0.,
                    "wet or obstructed lot at {x},{y}"
                );
                assert!(
                    (lot.base..lot.top).contains(&ground(x, y)),
                    "exposed plinth at {x},{y}"
                );
            }
        }
        let d = scenery()
            .iter()
            .find(|d| d.item.placement().1 == [lot.x, lot.y, lot.top])
            .unwrap();
        for [x, y, _] in vertices(d.item).filter(|p| p[2] < lot.top + 0.08) {
            let (u, v) = (x - lot.x, y - lot.y);
            assert!(
                (u * c - v * s).abs() < lot.width * 0.5 - 0.04
                    && (u * s + v * c).abs() < lot.depth * 0.5 - 0.04,
                "mesh {} overhangs the stall at {x},{y}",
                d.id
            );
        }
    }
}

#[test]
fn roadside_leaf_tips_stay_outside_the_plinth_even_in_the_wind() {
    let mut shrubs = 0;
    for d in roads::furnishings().iter().filter(|d| d.id == 23) {
        let (_, [x, y, z], [w, _, h], _) = d.item.placement();
        let lot = lots()
            .iter()
            .find(|lot| (lot.x - x).abs() < 3. && (lot.y - y).abs() < 3.)
            .unwrap();
        let (s, c) = sin_cos(lot.yaw);
        for [u, v, t] in vertices(d.item) {
            // ink.wgsl bends a blade in its local X before scaling it.
            let reach = (t - z) * 0.035 * w / h;
            let side = (u - lot.x) * c - (v - lot.y) * s;
            assert!(
                side.abs() - reach > lot.width * 0.5 + 0.035,
                "leaf crosses the stall at {x},{y}"
            );
        }
        shrubs += 1;
    }
    assert!(shrubs > 135);
}

#[test]
fn floating_sunbursts_touch_the_water_across_the_whole_cluster() {
    let mut patches = 0;
    for d in scenery().iter().filter(|d| d.id == 97) {
        let (_, [x, y, _], ..) = d.item.placement();
        let level = water(x, y).unwrap();
        let mut low = f32::INFINITY;
        for [u, v, z] in vertices(d.item) {
            assert_eq!(water(u, v), Some(level), "stranded leaf at {u},{v}");
            low = low.min(z);
        }
        assert!(
            (level..=level + 0.004).contains(&low),
            "unsupported flower at {x},{y} sits {} m above the water",
            low - level
        );
        patches += 1;
    }
    assert_eq!(patches, 44);
}

#[test]
fn moored_stalls_ride_above_the_water_and_keep_the_crossing_open() {
    let mut boats = 0;
    for d in scenery().iter().filter(|d| d.id == MARKET) {
        let (_, [x, y, z], size, yaw) = d.item.placement();
        let Some(level) = water(x, y) else {
            continue;
        };
        assert!(z > level + 0.2, "deck submerged at {x},{y}");
        let hull = scenery()
            .iter()
            .find(|d| d.item.placement() == (PUNT, [x, y, z], size, yaw))
            .expect("floating market has no hull");
        assert!(hull.distance >= d.distance);
        let mut post = false;
        let mut keel = false;
        for [u, v, h] in vertices(hull.item) {
            assert_eq!(water(u, v), Some(level), "beached punt at {u},{v}");
            assert!(path(u, v) > 0.12, "market across a ford at {u},{v}");
            if h < level - 1. {
                post = true;
                assert!(h < ground(u, v), "unsupported mooring at {u},{v}");
            } else if h < level - 0.1 {
                keel = true;
                assert!(h > ground(u, v) + 0.08, "grounded hull at {u},{v}");
            }
        }
        assert!(post && keel);
        boats += 1;
    }
    assert_eq!(boats, 4);
}

#[test]
fn a_pair_of_legible_local_signs_shares_each_mount_and_clears_the_street() {
    let mut names = [0; wards::NEIGHBORHOODS.len()];
    let mut gantries = 0;
    let mut wires = 0;
    let mut signs = 0;
    let plates: Vec<_> = scenery()
        .iter()
        .filter(|d| (152..=155).contains(&d.id))
        .collect();
    for line in scenery() {
        let (id, [x, y, z], [w, _, _], yaw) = line.item.placement();
        let (s, c) = sin_cos(yaw);
        let (height, offsets) = match id {
            54 if w > 1.6 => {
                gantries += 1;
                (z + 6.89 * 1.23, [-1.436, 1.36])
            }
            156 => {
                wires += 1;
                assert!(
                    nearby(x, y, 55.).any(|b| b.kind >= wards::FIRST
                        && (x - b.x).powi(2) + (y - b.y).powi(2) < 55. * 55.),
                    "isolated sign at {x},{y}"
                );
                assert!(
                    scenery().iter().any(|d| {
                        let (kind, [u, v, h], [scale, ..], a) = d.item.placement();
                        kind == 52
                            && x == u
                            && y == v
                            && h + 0.35 == z
                            && w == scale
                            && a == yaw
                            && d.item.grade() == line.item.grade()
                    }),
                    "cable missing poles at {x},{y}"
                );
                (z, [0.; 2])
            }
            _ => continue,
        };
        let name = wards::neighborhood(x, y);
        for (i, offset) in offsets.into_iter().enumerate() {
            let a = yaw + std::f32::consts::PI * i as f32;
            let plate = plates
                .iter()
                .find(|p| {
                    let (_, at, _, angle) = p.item.placement();
                    at == [x + s * offset, y + c * offset, height] && angle == a
                })
                .unwrap_or_else(|| panic!("missing face {i} at {x},{y}"));
            assert_eq!(plate.id, 152 + sector(x, y));
            assert_eq!(plate.item.style(), name as f32);
            assert_eq!(plate.item.grade(), line.item.grade());
            assert!(plate.distance <= line.distance);
            for [u, v, h] in vertices(plate.item) {
                assert!(h >= floor(u, v) + 4.5, "low sign at {u},{v},{h}");
                assert!(!beside_stall(u, v), "sign intersects stall at {u},{v}");
            }
            signs += 1;
        }
        names[name] += 1;
    }
    assert_eq!(gantries, 27);
    assert_eq!(signs, plates.len());
    assert!(wires >= 22);
    for (n, place) in names.into_iter().zip(wards::NEIGHBORHOODS) {
        assert!((2..=4).contains(&n), "{n} signs for {}", place.name);
    }
}

#[test]
fn lamps_and_pennants_have_headroom_from_post_to_post() {
    let mut flags = 0;
    for d in scenery().iter().filter(|d| matches!(d.id, 52 | 88)) {
        let (id, [x, y, z], ..) = d.item.placement();
        let [gx, gy] = d.item.grade();
        for [u, v, h] in vertices(d.item) {
            if id == 52 && h - z - gx * (u - x) - gy * (v - y) < -4. {
                assert!(
                    h < ground(u, v) && path(u, v) > 0.,
                    "unsupported post at {u},{v}"
                );
            } else {
                assert!(
                    h >= floor(u, v) + 3.,
                    "low hanging mesh {id} at {u},{v},{h}"
                );
            }
            assert!(!beside_stall(u, v), "line crosses stall at {u},{v}");
        }
        flags += usize::from(id == 88);
    }
    assert!(flags >= 44);
}

#[test]
fn each_fence_stays_on_the_bank_along_its_entire_length() {
    let mut rails = 0;
    for d in scenery().iter().filter(|d| d.id == 53) {
        let (_, [x, y, z], ..) = d.item.placement();
        let [gx, gy] = d.item.grade();
        for [u, v, h] in vertices(d.item) {
            assert!(
                path(u, v) > 0.
                    && water(u, v).is_none()
                    && !beside_stall(u, v)
                    && nearby(u, v, 0.).next().is_none(),
                "fence crosses a road, water or stall at {u},{v}"
            );
            if h - z - gx * (u - x) - gy * (v - y) < -0.20 {
                assert!(h <= ground(u, v), "floating fence post at {u},{v}");
            }
        }
        rails += 1;
    }
    assert!(rails > 240);
}

#[test]
fn roadside_gates_frame_separate_approaches_with_feet_off_track() {
    let mut gates = Vec::new();
    let mut freight = 0;
    for d in scenery() {
        let (id, [x, y, z], [w, _, _], ..) = d.item.placement();
        if id != 52 && !(id == 54 && w > 1.6) {
            continue;
        }
        assert!(path(x, y) <= 0., "off-road gate at {x},{y}");
        for &(u, v) in &gates {
            assert!(
                (x - u) * (x - u) + (y - v) * (y - v) > 81.,
                "crowded gates at {x},{y}"
            );
        }
        gates.push((x, y));
        if id == 54 {
            freight += 1;
            for [u, v, h] in vertices(d.item).filter(|p| p[2] < z + 0.2) {
                assert!(
                    h <= ground(u, v) && path(u, v) > 0. && water(u, v).is_none(),
                    "misplaced gantry foot at {u},{v}"
                );
            }
        }
    }
    assert!(freight >= 20 && gates.len() > 130);
}

#[test]
fn windmill_feet_land_on_the_trestle_caps_at_each_dam() {
    let mut towers = 0;
    for d in scenery().iter().filter(|d| d.id == 68) {
        let (_, [x, y, z], ..) = d.item.placement();
        let Some(trestle) = scenery()
            .iter()
            .find(|p| p.id == 57 && p.item.placement().1[..2] == [x, y])
        else {
            continue;
        };
        let (_, [_, _, base], [w, depth, h], ..) = trestle.item.placement();
        for [u, v, t] in vertices(d.item).filter(|p| p[2] < z - 0.04) {
            assert!(
                (u - x).abs() < 1.31 * w
                    && (v - y).abs() < 1.20 * depth
                    && t < base + 1.009 * h
                    && t > base + 1.009 * h - 0.24,
                "windmill leg misses trestle at {x},{y}"
            );
        }
        towers += 1;
    }
    assert_eq!(towers, 10);
}

#[test]
fn every_spillway_arch_is_clear_of_the_palms_behind_it() {
    for i in [1, 3, 5] {
        let [x, y] = FALLS[i];
        let lip = floor(x, y + 1.);
        let arch = scenery()
            .iter()
            .find(|d| d.id == HEADGATE && d.item.placement().1[0] == x)
            .unwrap();
        let [_, hi] = bounds(arch.item);
        let mut palms = 0;
        for d in scenery().iter().filter(|d| d.id == 93) {
            let (_, [u, v, z], ..) = d.item.placement();
            if (u - x).abs() < 6. && (v - y).abs() < 10. && (z - lip).abs() < 0.25 {
                assert!(
                    vertices(d.item)
                        .filter(|p| p[2] < lip + 2.25)
                        .all(|p| p[1] > hi[1] + 0.15),
                    "palm grows through arch at {x},{y}"
                );
                palms += 1;
            }
        }
        assert_eq!(palms, 2);
    }
}

#[test]
fn bank_trees_have_room_for_their_roots_beside_fences() {
    for d in scenery().iter().filter(|d| d.id == 93) {
        let (_, [x, y, z], [k, _, _], ..) = d.item.placement();
        if (z - ground(x, y)).abs() > 0.3 {
            continue;
        }
        for f in scenery().iter().filter(|p| p.id == 53) {
            let (_, [u, v, _], _, a) = f.item.placement();
            let (s, c) = sin_cos(a);
            let (dx, dy) = (x - u, y - v);
            assert!(
                (dx * c - dy * s).abs() > 2.16 + 0.55 * k
                    || (dx * s + dy * c).abs() > 0.12 + 0.55 * k,
                "fence through trunk at {x},{y}"
            );
        }
    }
}

#[test]
fn trailing_vines_have_seven_buried_roots_on_the_actual_rock_crown() {
    let mut crown = Vec::new();
    let mut top = 0.;
    let mut patches = 0;
    let mut sill = false;
    let input = Item::place(38, [0.; 3], [1.; 3], 0., 0.);
    let roots: Vec<_> = vertices(input)
        .enumerate()
        .filter_map(|(i, p)| (p[1] > 0.55).then_some(i))
        .collect();
    // Each stem starts with a triangular cross section, buried in the ledge.
    assert_eq!(roots.len(), 7 * 3);
    for d in scenery() {
        let (id, [x, y, z], [w, _, h], _) = d.item.placement();
        if matches!(id, 48..=50) {
            top = z + h;
            sill = h < 1.;
            let rock: Vec<_> = vertices(d.item).collect();
            crown.clear();
            for f in field_parts().nth(id).unwrap().1.chunks_exact(10) {
                let triangle = corners(f).map(|i| rock[i]);
                if triangle.iter().all(|p| (p[2] - top).abs() < 0.001) {
                    crown.push(triangle);
                }
            }
        }
        if id != 38 {
            continue;
        }
        assert!((z - top).abs() < 0.02);
        let plant: Vec<_> = vertices(d.item).collect();
        for &i in &roots {
            let [u, v, t] = plant[i];
            let side =
                |a: [f32; 3], b: [f32; 3]| (b[0] - a[0]) * (v - a[1]) - (b[1] - a[1]) * (u - a[0]);
            assert!(
                t < top
                    && crown.iter().any(|&[a, b, c]| {
                        let edges = [side(a, b), side(b, c), side(c, a)];
                        edges.iter().all(|&e| e >= -0.0001) || edges.iter().all(|&e| e <= 0.0001)
                    }),
                "detached vine root {u},{v},{t} at {x},{y},{z}"
            );
        }
        if sill {
            let index = FALLS
                .iter()
                .position(|[u, v]| (u - x).abs() < 6. && (v - y).abs() < 1.)
                .unwrap();
            for &[offset, width] in SPILLWAYS[index] {
                let middle = FALLS[index][0] + offset;
                assert!(
                    plant.iter().all(|p| (p[0] - middle).abs() >= width * 0.5),
                    "foliage across waterfall {index} at {x},{y}, scale {w}"
                );
            }
        }
        patches += 1;
    }
    assert!(patches > 1500);
}

#[test]
fn all_depot_signs_and_window_sills_are_above_the_hillside() {
    let mut count = 0;
    for d in scenery().iter().filter(|d| matches!(d.id, 36 | 85 | 86)) {
        let (id, [x, y, z], [_, w, h], yaw) = d.item.placement();
        for [u, v, t] in vertices(d.item) {
            assert!(
                t > ground(u, v) + 0.10,
                "mesh {id} on {x},{y} meets terrain at {u},{v},{t}"
            );
        }
        if id == 36 {
            assert!(
                (0.86..=1.25).contains(&(w / h)),
                "distorted lettering at {x},{y} with scale {w}/{h}"
            );
            // Leave viewing room along the whole sign, even at the lower
            // corners and on the uphill side of a road cut.
            let (s, c) = sin_cos(yaw);
            for i in -16..=16 {
                let edge = i as f32 * 3.25 * w / 16.;
                for step in 1..=16 {
                    let offset = step as f32 * 0.16;
                    let (u, v) = (x + edge * s - offset * c, y + edge * c + offset * s);
                    assert!(
                        z - 1.09 * h > floor(u, v) + 0.23,
                        "blocked sign at {x},{y} from {u},{v}"
                    );
                }
            }
            count += 1;
        }
    }
    assert_eq!(count, blocks().iter().filter(|b| b.kind == 1).count());
}

#[test]
fn every_board_points_along_the_wall_to_a_real_launch_pad_at_the_printed_distance() {
    let mut directions = [0; 2];
    for d in scenery().iter().filter(|d| d.id == 36) {
        let (_, [x, y, _], _, yaw) = d.item.placement();
        let (s, c) = sin_cos(yaw);
        let signed = d.item.style();
        assert!(
            (1.0..=999.).contains(&signed.abs()),
            "missing distance at {x},{y}"
        );
        directions[usize::from(signed > 0.)] += 1;
        assert!(
            pads().iter().any(|&[u, v, _]| {
                let (dx, dy) = (u - x, v - y);
                let dist = exact_game_core::math::sqrt(dx * dx + dy * dy);
                let right = -dx * s - dy * c;
                let out = -dx * c + dy * s;
                (dist - signed.abs()).abs() <= 0.5
                    && right * signed.signum() >= dist * 0.35
                    && out >= -dist * 0.4
            }),
            "incorrect arrow at {x},{y} for {signed}"
        );
    }
    assert!(directions.into_iter().all(|n| n > 30));
}

#[test]
fn backdrop_stays_beyond_the_walkable_rim_even_at_the_foot_of_a_mesa() {
    let mut checked = [0; 8];
    let mut quarters = [0; 4];
    for d in scenery()
        .iter()
        .filter(|d| matches!(d.id, MESA | PEAKS | 122..=127))
    {
        let (_, [x, y, _], ..) = d.item.placement();
        // All three corners of every face must clear the same map edge.
        let axis = if x.abs() > (y - 360.).abs() {
            [x.signum(), 0.]
        } else {
            [0., (y - 360.).signum()]
        };
        for [u, v, _] in vertices(d.item) {
            let gap = axis[0] * u + axis[1] * (v - 360.) - 500.;
            assert!(
                gap > 30.,
                "skyline mesh {} intrudes on the rim at {u},{v}",
                d.id
            );
        }
        let shape = if d.id < 122 { d.id - MESA } else { d.id - 120 };
        checked[shape] += 1;
        if shape >= 2 {
            quarters[sector(x, y)] += 1;
        }
        // The far side of a mountain must never appear when moving
        // diagonally across the map, even on the shortest draw setting.
        assert!(d.distance > (x.abs() + 500.).hypot((y - 360.).abs() + 500.));
    }
    assert!(
        checked[..6].iter().all(|&n| n >= 4),
        "missing formation {checked:?}"
    );
    assert_eq!(
        checked[6..],
        [1, 1],
        "the arch and sky clock must be unique"
    );
    assert!(quarters.iter().all(|&n| n >= 3), "bare rim {quarters:?}");
}

#[test]
fn every_edge_of_the_basin_continues_down_to_the_distant_valley() {
    let (v, indices) = terrain_data();
    let point = |i: u32| {
        let start = i as usize * 48;
        [0, 4, 8].map(|off| {
            let k = start + off;
            f32::from_le_bytes(v[k..k + 4].try_into().unwrap())
        })
    };
    let grid = 251 * 251;
    assert!(v.len() / 48 > grid as usize, "bare map edge above the sky");
    let mut seams = 0;
    let mut reach = 0.;
    for face in indices.as_chunks::<3>().0 {
        if face.iter().all(|&i| i < grid) {
            continue;
        }
        let [a, b, c] = face.map(point);
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        assert!(area > 0., "folded cliff at {a:?}");
        let mut rim = 0;
        for [x, y, z] in [a, b, c] {
            let extent = x.abs().max((y - 360.).abs());
            assert!(extent >= 500. && z > -18.);
            if extent == 500. {
                assert_eq!(z, ground(x, y));
                rim += 1;
            }
            if extent > reach {
                reach = extent;
            }
        }
        seams += usize::from(rim == 2);
    }
    assert_eq!(seams, 4 * 250);
    assert!(reach > 1100.);
}

#[test]
fn rock_faces_have_recessed_cuts_and_a_landable_crown() {
    for id in 48..=50 {
        let (source, faces) = field_parts().nth(id).unwrap();
        let points: Vec<_> = source
            .chunks_exact(16)
            .map(|p| [0, 4, 8].map(|i| f32::from_le_bytes(p[i..i + 4].try_into().unwrap())))
            .collect();
        let mut grooves = 0;
        let mut crown = 0.;
        for f in faces.chunks_exact(10) {
            let [a, b, c] = corners(f).map(|i| points[i]);
            if f[6] < 110 && [a, b, c].iter().all(|v| v[0].abs().max(v[1].abs()) < 0.502) {
                grooves += 1;
            }
            if [a, b, c].iter().all(|v| v[2] == 1.) {
                crown +=
                    ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs() * 0.5;
            }
        }
        assert!(grooves > 24, "missing rock fracture recesses on {id}");
        assert!(
            crown > 0.83 && crown <= 1.,
            "lost flat landing on {id} ({crown})"
        );
        assert!(points
            .iter()
            .all(|p| p[0].abs().max(p[1].abs()) <= 0.56 && p[2] <= 1.));
    }
}

#[test]
fn terrace_inlays_follow_the_landing_height_and_leave_the_route_level() {
    for (i, (points, faces)) in field_parts().skip(WARD).take(FRONTAGES).enumerate() {
        let h = [9., 12., 21., 4.5][i % 4];
        let mut links = [0; 6];
        for f in faces.as_chunks::<10>().0 {
            let tri = corners(f).map(|j| {
                let p = &points[j * 16..][..16];
                [0, 4, 8].map(|k| f32::from_le_bytes(p[k..k + 4].try_into().unwrap()))
            });
            if f[9] < 8 {
                // A cap spanning the landing can hide an entire mosaic even
                // when all of its vertices sit outside the playable centre.
                if tri.iter().any(|p| p[2] > h + 0.005) {
                    let outside = (0..2).any(|dim| {
                        [-1., 1.]
                            .into_iter()
                            .any(|s| tri.iter().all(|p| p[dim] * s > 2.1))
                    });
                    assert!(outside, "obstructed terrace on {} at {tri:?}", WARD + i);
                }
                continue;
            }
            links[usize::from(f[9] - 8)] += 1;
            for [x, y, z] in tri {
                assert!(
                    (-0.01..=0.048).contains(&(z - h)),
                    "raised trim {} at {x}, {y}, {z}",
                    WARD + i
                );
                if i % 4 == 2 && i >= 4 {
                    let radius = [0., 3.18, 3.62, 3.02][i / 4];
                    assert!(x * x + y * y <= radius * radius, "overhang on {}", WARD + i);
                } else {
                    assert!(
                        x.abs() < [5., 4., 5., 3.5][i % 4] && y.abs() < [4., 4., 5., 2.5][i % 4]
                    );
                }
            }
        }
        assert!(links[0] > 16, "no terrace inlay on {}", WARD + i);
        assert_eq!(links[1] != 0, i / 4 == 2, "cooling fan");
        assert_eq!(links[2] != 0, i / 4 == 1, "north needle");
        assert!(
            links.iter().sum::<usize>() < 640,
            "too many fittings on {}",
            WARD + i
        );
    }
}

#[test]
fn ward_landings_match_the_baked_roofs_and_the_sails_clear_their_neighbours() {
    let mut seen = [0; FRONTAGES];
    for d in scenery()
        .iter()
        .filter(|d| (WARD..WARD + FRONTAGES).contains(&d.id))
    {
        let (id, [x, y, z], _, yaw) = d.item.placement();
        let b = nearby(x, y, 0.).next().unwrap();
        assert!(b.kind >= wards::FIRST);
        let (shape, side, sill) = wards::plan(b);
        assert_eq!(id, WARD + sector(x, y) * 4 + shape);
        assert_eq!(yaw, f32::from(side) * std::f32::consts::FRAC_PI_2);
        assert_eq!(sill, z);
        seen[id - WARD] += 1;
        let mut roof = [false; 4];
        for [u, v, t] in vertices(d.item) {
            if (t - b.top).abs() < 0.025 && (u - x).abs() > 1.75 && (v - y).abs() > 1.75 {
                roof[usize::from(u > x) * 2 + usize::from(v > y)] = true;
            }
        }
        assert!(roof.into_iter().all(|p| p), "landing at {b:?} has gaps");
        if id == 108 {
            let (s, c) = sin_cos(yaw);
            for q in nearby(x, y, 16.).filter(|q| *q != b) {
                let side = ((q.x - x) * c - (q.y - y) * s).abs() - q.hx * c.abs() - q.hy * s.abs();
                let depth =
                    ((q.x - x) * s + (q.y - y) * c + 7.).abs() - q.hx * s.abs() - q.hy * c.abs();
                let below = (z + 16.04 - q.top).max(0.);
                assert!(
                    depth > 0.91 || side.max(0.).powi(2) + below * below > 11.3 * 11.3,
                    "windmill {b:?} hits {q:?}"
                );
            }
        }
    }
    assert!(seen.iter().all(|&n| n >= 2), "{seen:?}");
    assert_eq!(
        seen.iter().sum::<usize>(),
        blocks().iter().filter(|b| b.kind >= wards::FIRST).count()
    );
}

#[test]
fn there_is_paving_in_front_of_every_house() {
    let data = shade();
    for b in blocks().iter().filter(|b| b.kind >= wards::FIRST) {
        let (_, q, _) = wards::plan(b);
        let (s, c) = sin_cos(f32::from(q) * std::f32::consts::FRAC_PI_2);
        let x = b.x - (b.hx + 1.25) * s;
        let y = b.y - (b.hy + 1.25) * c;
        let i = ((x + 500.) * 1.536) as usize;
        let j = ((y + 140.) * 1.536) as usize;
        assert!(data[(i + j * 1536) * 4] < 50, "no street under {b:?}");
    }
}

#[test]
fn orchard_keeps_branch_and_crown_silhouettes_after_shedding_close_leaves() {
    let mut previous = Vec::new();
    for (offset, (verts, faces)) in field_parts().skip(90).take(4).enumerate() {
        let mut bounds = [[0_f32; 3]; 2];
        let mut trunk = 0;
        let mut fringe = 0;
        let mut outline = Vec::new();
        for face in faces.chunks_exact(10) {
            let far = face[9] < 2;
            if !far {
                fringe += 1;
            }
            if face[9] == 0 {
                trunk += 1;
            }
            for i in corners(face) {
                let p = &verts[i * 16..i * 16 + 12];
                if far {
                    outline.extend_from_slice(p);
                }
                for (n, dim) in p.chunks_exact(4).enumerate() {
                    let d = f32::from_le_bytes(dim.try_into().unwrap()).abs();
                    bounds[0][n] = bounds[0][n].max(d);
                    if far {
                        bounds[1][n] = bounds[1][n].max(d);
                    }
                }
            }
        }
        assert!(
            fringe > 0 && trunk > 0,
            "missing small leaf or trunk group on tree {offset}"
        );
        for n in 0..3 {
            assert!(
                bounds[1][n] > bounds[0][n] * 0.78,
                "distant tree lost its spread {offset} {bounds:?}"
            );
        }
        assert!(!previous.contains(&outline), "two regions sharing one tree");
        previous.push(outline);
    }
}

#[test]
fn rock_crossings_offer_a_continuous_route_between_the_two_shores() {
    for bridge in spans().iter().filter(|b| b.arch()) {
        let [x, y, _] = bridge.center;
        let [u, v] = bridge.axis;
        for [a, b, h] in bridge.ends {
            let z = bridge.top_at(a, b).expect("support at the summit");
            assert!(
                (z - h).abs() < 0.014,
                "missing access {bridge:?} ({a} {b} at {z})"
            );
        }
        for j in -15..=15 {
            for side in [-0.076, 0., 0.076] {
                let offset = j as f32 / 16. * bridge.half;
                let a = x + u * offset - v * side * bridge.depth;
                let b = y + v * offset + u * side * bridge.depth;
                let z = bridge.top_at(a, b).expect("support over the gap");
                if z < floor(a, b) + 0.18 {
                    continue;
                }
                let hit = anchor(a, b, z + 3., [0., 0., -1.]);
                assert!(
                    hit.is_some_and(|p| (p[2] - z).abs() < 0.046),
                    "walking and grapple surfaces differ at crossing {} t={j}, {z} vs {hit:?}",
                    bridge.crossing
                );
            }
        }
    }
}

#[test]
fn ridge_gardens_match_the_trees_overhead() {
    let mut gardens = [0_usize; 4];
    for d in scenery() {
        let (id, [x, y, z], scale, _) = d.item.placement();
        if !matches!(id, 44 | 47 | 94 | 95) || ground(x, y) + 1. >= z {
            continue;
        }
        let region = sector(x, y);
        if id == [44, 47, 94, 95][region] {
            gardens[region] += 1;
            assert!(scale[2] < 2.1, "plant over the running line {x},{y}");
        }
    }
    assert!(
        gardens.iter().all(|&n| n > 18),
        "lost rock gardens {gardens:?}"
    );
}

#[test]
fn meridian_columns_have_one_flush_body_and_clear_sockets_for_the_pumps() {
    let (points, faces) = field_parts().nth(21).unwrap();
    let mut crown = 0.;
    for f in faces.chunks_exact(10) {
        let tri = corners(f).map(|i| {
            let p = &points[i * 16..];
            [0, 4, 8].map(|i| f32::from_le_bytes(p[i..i + 4].try_into().unwrap()))
        });
        for [x, y, z] in tri {
            assert!(
                x.abs().max(y.abs()) <= 0.5 && (0.0..=1.02).contains(&z),
                "column projects over the wall run at {x},{y},{z}"
            );
        }
        if tri.iter().all(|p| p[2] == 1.02) {
            let [a, b, c] = tri;
            crown += ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) * 0.5;
        }
    }
    assert!((0.91..=1.).contains(&crown) && faces.len() <= 2560);
    let mut count = 0;
    let mut walks = 0;
    for b in blocks().iter().filter(|b| b.kind == 3) {
        let mut body = scenery()
            .iter()
            .filter(|p| p.id == 21 && p.item.placement().1[..2] == [b.x, b.y]);
        let column = body.next().unwrap();
        assert!(
            body.next().is_none(),
            "stacked copies of the tower at {b:?}"
        );
        let height = bounds(column.item)[1][2];
        assert!((height - b.top).abs() < 0.001);
        let approach = landing(b.x, b.y)
            || spans()
                .iter()
                .any(|s| s.arch() && s.ends.contains(&[b.x, b.y, b.top]));
        assert_eq!(
            approach,
            column.item.style() as u32 & 8 != 0,
            "waymark on {b:?}"
        );
        walks += usize::from(approach);
        for (bit, side) in [(1, -1.), (2, 1.)] {
            let pump = scenery()
                .iter()
                .any(|p| p.id == 39 && p.item.placement().1[..2] == [b.x, b.y + side * b.hy]);
            assert_eq!(
                pump,
                (column.item.style() as u32 & bit) != 0,
                "occupied carving on {b:?}"
            );
            count += usize::from(pump);
        }
    }
    assert!(count > 32 && walks >= 12);
    println!("{walks} marked landings, {count} pumps");
}

#[test]
fn the_quarry_cranes_support_the_counterweight_and_both_hoist_lines() {
    let (points, faces) = field_parts().nth(27).unwrap();
    let mut ballast = [false; 2];
    let mut tackle = [false; 2];
    let mut glass = 0;
    let mut near = 0;
    for face in faces.chunks_exact(10) {
        let tri = corners(face).map(|i| {
            let p = &points[i * 16..];
            [0, 4, 8].map(|j| f32::from_le_bytes(p[j..j + 4].try_into().unwrap()))
        });
        // Solid hangers on both sides bridge the old air gap. They must
        // reach through the weight all the way up to the lower chord.
        for (i, s) in [-1., 1.].into_iter().enumerate() {
            if tri.iter().all(|p| p[0] < -4.5 && s * p[1] > 0.7) {
                ballast[i] |= tri.iter().any(|p| p[2] <= 19.4) && tri.iter().any(|p| p[2] >= 22.);
            }
            if face[9] == 3 && tri.iter().all(|p| s * (p[0] - 14.) > 0.2) {
                tackle[i] |= tri.iter().any(|p| p[2] <= 13.2) && tri.iter().any(|p| p[2] >= 21.6);
            }
        }
        match face[9] {
            1 => {
                glass += 1;
                assert!(tri.iter().all(|p| p[0] > -0.6 && p[0] < 2.8 && p[2] > 20.));
            }
            2 => near += 1,
            3 => assert!(tri
                .iter()
                .all(|p| (p[0] - 14.).abs() <= 0.81 && p[2] > 11.39 && p[2] < 21.86)),
            _ => {}
        }
    }
    assert_eq!(ballast, [true; 2], "floating counterweight");
    assert_eq!(tackle, [true; 2], "missing hook support");
    assert!(glass >= 8 && near > 0);
    let count = faces.len() / 10;
    assert!(
        count < 5000 && count - near < 2500,
        "{count} triangles, {} on the horizon",
        count - near
    );
    let mut cranes = 0;
    for d in scenery().iter().filter(|d| d.id == 27) {
        let (_, [x, y, z], ..) = d.item.placement();
        assert!(nearby(x, y, 0.).any(|b| b.top == z));
        let feet = vertices(d.item).filter(|p| (p[2] - z).abs() < 0.01).count();
        assert!(feet >= 16, "not all four feet touch at {x},{y}");
        cranes += 1;
    }
    assert_eq!(cranes, 24);
}

#[test]
fn the_shell_beds_are_continuous_around_every_cliff() {
    for id in 48..=50 {
        let (verts, faces) = field_parts().nth(id).unwrap();
        let mut sides = [0_u8; 6];
        let mut lows = [1_f32; 6];
        let mut highs = [0_f32; 6];
        for f in faces.chunks_exact(10) {
            let layer = usize::from(f[9]);
            assert!((1..=6).contains(&layer), "unknown rock bed {layer} on {id}");
            let i = layer - 1;
            for j in corners(f) {
                let p = &verts[j * 16..];
                let [x, y, z] =
                    [0, 4, 8].map(|k| f32::from_le_bytes(p[k..k + 4].try_into().unwrap()));
                lows[i] = lows[i].min(z);
                highs[i] = highs[i].max(z);
                for (b, d) in [x, y, -x, -y].into_iter().enumerate() {
                    if d > 0.46 {
                        sides[i] |= 1 << b;
                    }
                }
            }
        }
        let n = if id == 50 { 5 } else { 6 };
        assert!(sides[..n].iter().all(|&s| s == 15));
        for i in 1..n {
            assert!(
                lows[i] > lows[i - 1] && lows[i] < highs[i - 1] && highs[i] > highs[i - 1],
                "missing strata on {id}, layer {i}"
            );
        }
        assert!(highs[n - 1] == 1. && lows[0] <= 0.);
        assert!(faces.len() <= 16000);
    }
}

#[test]
fn plant_the_pools_on_the_wet_side_and_keep_the_swimming_lane_clear() {
    let mut census = [[0; 3]; FALLS.len()];
    for d in scenery().iter().filter(|d| matches!(d.id, 157..=159)) {
        let (id, [x, y, z], [w, _, _], _) = d.item.placement();
        let index = FALLS
            .iter()
            .enumerate()
            .position(|(i, &[a, b])| {
                (x - a).abs() < pool(i).half_width && y <= b && b - y < pool(i).length
            })
            .unwrap();
        let level = pool(index).level;
        census[index][id - 157] += 1;
        let bank = FALLS[index][0];
        assert!((x - bank).abs() > 2. + 0.73 * w, "center lane {index}");
        assert!(!spillway::on_approach(x, y, 0.7 * w));
        if id == 157 {
            assert_eq!(level, z);
            for [u, v, h] in vertices(d.item) {
                assert_eq!(water(u, v), Some(level), "beached leaf at {u} {v}");
                assert!(
                    h >= level - 0.01 && h < level + 0.55,
                    "detached bloom {h} from {level}"
                );
            }
        } else {
            assert!(water(x, y).is_some(), "dry bank at {x} {y}");
            assert!((ground(x, y) - z).abs() < 0.06);
            let mut above = false;
            let (mesh, _) = field_parts().nth(id).unwrap();
            for ([u, v, h], rest) in vertices(d.item).zip(mesh.chunks_exact(16)) {
                // Test the actual buried ring. On steeper shores the
                // entire crown of a downhill stone may sit below the origin.
                if f32::from_le_bytes(rest[8..12].try_into().unwrap()) < -0.082 {
                    assert!(h <= ground(u, v), "suspended root {id} at {x},{y}");
                }
                above |= h > level + 0.02;
            }
            assert!(above, "buried detail {id} at {x},{y}");
        }
    }

    for (i, counts) in census.into_iter().enumerate() {
        assert!(
            counts.into_iter().all(|n| n > 0),
            "missing habitat in pool {i} {counts:?}"
        );
    }
}

#[test]
fn district_murals_clear_the_tinwork_and_loading_lanes() {
    let mounts: Vec<_> = scenery()
        .iter()
        .filter(|d| matches!(d.id, 36 | 85 | 86 | 132..=134))
        .map(|d| (d.id, bounds(d.item)))
        .collect();
    let mut seen = [[0; 2]; 4];
    let mut addresses: Vec<[f32; 2]> = Vec::new();
    for d in scenery().iter().filter(|d| d.id == 19) {
        let (_, [x, y, z], [w, h, k], _) = d.item.placement();
        let [r, a] = d.item.grade();
        if r == 0. {
            continue;
        }
        let (normal, width, depth) = if a < 0. {
            ([r.signum(), 0.], h, w)
        } else {
            ([0., r.signum()], w, h)
        };
        let b = nearby(x, y, 0.).find(|b| b.x == x && b.y == y).unwrap();
        let district = sector(x, y);
        assert!(matches!(b.kind, 1 | 5));
        assert_eq!(d.item.style() as usize, district);
        seen[district][usize::from(b.kind == 5)] += 1;
        for &[a, b] in &addresses {
            assert!(
                (x - a) * (x - a) + (y - b) * (y - b) >= 20. * 20.,
                "repeated stencil near {x} {y}"
            );
        }
        addresses.push([x, y]);
        let [nx, ny] = normal;
        let (radius, center) = (r.abs(), z + a.abs());
        assert!(radius >= 1. && radius <= width * 0.41);
        assert!(center - radius > z + k * 0.10 && center + radius < z + k * 0.85);
        let cx = x + nx * depth * 0.513;
        let cy = y + ny * depth * 0.513;
        for i in -14..=14 {
            let u = radius * i as f32 / 14.;
            for v in [0.01, 0.3, 0.72, 1.35, 1.87] {
                let (tx, ty) = (cx - ny * u + nx * v, cy + nx * u + ny * v);
                assert!(
                    foundation(tx, ty) < center - radius,
                    "hidden stencil at {tx} {ty}"
                );
            }
        }
        for &(id, [lo, hi]) in &mounts {
            let dx = 0.41 * nx.abs() + radius * ny.abs();
            let dy = 0.41 * ny.abs() + radius * nx.abs();
            assert!(
                cx + dx < lo[0]
                    || cx - dx > hi[0]
                    || cy + dy < lo[1]
                    || cy - dy > hi[1]
                    || center + radius < lo[2]
                    || center - radius > hi[2],
                "mural meets fitting {id} near {x} {y}"
            );
        }
    }
    assert!(
        seen.iter().all(|&[depot, deck]| depot >= 4 && deck >= 3),
        "missing district livery {seen:?}"
    );
}

#[test]
fn street_lights_hang_from_the_roofs_and_leave_the_crossings_open() {
    let spans: Vec<_> = scenery().iter().filter(|d| d.id == 161).collect();
    let mut seen = [0; 4];
    let mut ends = 0;
    let mut drops = 0;
    for d in scenery().iter().filter(|d| matches!(d.id, 160 | 162 | 163)) {
        let (id, [x, y, z], _, yaw) = d.item.placement();
        if id == 160 {
            ends += 1;
            let b = nearby(x, y, 0.).find(|b| b.kind >= wards::FIRST).unwrap();
            assert_eq!(z, b.top);
            assert!(
                (x - b.x).hypot(y - b.y) > 2.75,
                "blocks roof landing {x} {y}"
            );
            let feet: Vec<_> = vertices(d.item).filter(|p| p[2] < z + 0.008).collect();
            // Two octagonal shoes and the collar at the foot of the lead.
            assert_eq!(feet.len(), 24);
            for [a, b_y, h] in feet {
                assert!(
                    (a - b.x).abs() < b.hx - 0.3
                        && (b_y - b.y).abs() < b.hy - 0.3
                        && (h - z).abs() < 0.002,
                    "overhanging bracket at {a} {b_y} {h}"
                );
            }
        } else {
            drops += 1;
        }
        let mut fitted = 0;
        for span in &spans {
            let (_, [u, v, h], [w, _, _], angle) = span.item.placement();
            if yaw != angle {
                continue;
            }
            let [rise, sag] = span.item.grade();
            let (s, c) = sin_cos(yaw);
            let t = ((x - u) * c - (y - v) * s) / w + 0.5;
            let across = (x - u) * s + (y - v) * c;
            if !(-0.001..=1.001).contains(&t) {
                continue;
            }
            let center = h + rise * (t - 0.5);
            if id == 160 {
                if (t * (1. - t)).abs() < 0.001
                    && across.abs() < 0.001
                    && (center - z - 1.44).abs() < 0.001
                {
                    fitted += 1;
                    assert!(d.distance * FADE_START > span.distance + w * 0.5);
                }
            } else {
                let offset = if id == 162 { -0.402 } else { 0.402 };
                let hang = if id == 162 { sag } else { sag * 1.17 };
                let pin = center - 4. * t * (1. - t) * hang;
                if (across - offset).abs() < 0.001 && (pin - z).abs() < 0.001 {
                    fitted += 1;
                    assert!(
                        (t * 32. - (t * 32.).round()).abs() < 0.001,
                        "clamp between samples"
                    );
                    assert!(z - floor(x, y) > 4.2, "low light at {x} {y}");
                    assert!(span.distance * FADE_START > d.distance + (t - 0.5).abs() * w);
                }
            }
        }
        assert_eq!(fitted, 1, "detached {id} at {x} {y}");
    }
    for span in &spans {
        let (_, [x, y, z], [len, _, _], yaw) = span.item.placement();
        seen[sector(x, y)] += 1;
        let [rise, sag] = span.item.grade();
        let (s, c) = sin_cos(yaw);
        for i in 0..=128 {
            let t = i as f32 / 128.;
            let a = x + c * len * (t - 0.5);
            let b = y - s * len * (t - 0.5);
            let h = z + rise * (t - 0.5) - 4. * t * (1. - t) * 1.17 * sag;
            // On an angled crossing the wire can run along the eave
            // before leaving its host. Allow only the two mounting roofs.
            let end = if t < 0.5 { -0.5 } else { 0.5 };
            let above_mount = t.min(1. - t) * len < 2.5
                && nearby(a, b, 0.).any(|roof| {
                    roof.kind >= wards::FIRST
                        && (roof.x - x - c * len * end).abs() < roof.hx
                        && (roof.y - y + s * len * end).abs() < roof.hy
                });
            let margin = if above_mount { 0.52 } else { 2.9 };
            assert!(
                h - floor(a, b) > margin,
                "line meets a crossing at {a} {b} {h}"
            );
        }
    }
    assert_eq!(ends, 2 * spans.len());
    assert!(drops >= spans.len() * 3);
    assert!(seen.into_iter().all(|n| n >= 3), "missing lights {seen:?}");
}

#[test]
fn light_runs_clear_sails_cranes_trees_and_street_signs() {
    let mut fixtures: Vec<_> = scenery()
        .iter()
        .filter(|d| matches!(d.id, 27..=29 | 35..=40 | 52..=54 | 56..=59 | 71..=73 | 75..=79 | 81..=84 | 87 | 88 | 90..=93 | 98 | 101 | 104 | 108 | 112 | 116 | 118..=121 | 137..=156))
        .map(|d| d.item)
        .collect();
    crate::meadow::trees(|t| fixtures.push(t));
    let mut overlaps = vec![];
    for d in scenery().iter().filter(|d| d.id == 161) {
        let (_, [x, y, z], [len, _, _], yaw) = d.item.placement();
        let (s, c) = sin_cos(yaw);
        let [rise, sag] = d.item.grade();
        for &item in &fixtures {
            let (id, [a, b, h], scale, angle) = item.placement();
            let buffer = match id {
                35 | 56 | 88 | 118..=121 => 88.,
                27 | 37 | 77 | 108 | 152..=156 => 27.,
                _ => 14. * scale[2].max(1.),
            };
            if (a - x).abs().max((b - y).abs()) > len * 0.5 + buffer {
                continue;
            }
            // Project onto the fixture axes before applying its grade.
            // A world-aligned box would fill the gaps beside a diagonal walk.
            let [mut lo, mut hi] = bounds(Item::place(id, [0.; 3], scale, 0., 0.));
            let (sn, cs) = sin_cos(angle);
            let [gx, gy] = if matches!(id,35|52|53|88|118..=121|152..=156) {
                item.grade()
            } else {
                [0.; 2]
            };
            if id == 108 {
                // The full swept disk of the post mill reaches above its roof.
                hi[2] = hi[2].max(27.4);
            }
            if id == 27 {
                lo[2] -= scale[2] * 2.;
            }
            for j in 0..=96 {
                let t = j as f32 / 96.;
                let p = x + c * len * (t - 0.5);
                let q = y - s * len * (t - 0.5);
                let top = z + rise * (t - 0.5);
                let bottom = top - 4. * sag * 1.17 * t * (1. - t) - 1.36;
                let u = (p - a) * cs - (q - b) * sn;
                let v = (q - b) * cs + (p - a) * sn;
                let alt = h + (p - a) * gx + (q - b) * gy;
                let clearance = if id == 35 { 1.27 } else { 0.85 };
                if u >= lo[0] - clearance
                    && u <= hi[0] + clearance
                    && v >= lo[1] - clearance
                    && v <= hi[1] + clearance
                    && bottom <= alt + hi[2] + 0.12
                    && top >= alt + lo[2] - 0.12
                {
                    overlaps.push((id, [a, b, h], [p, q, bottom], lo, hi));
                    break;
                }
            }
        }
    }
    assert!(overlaps.is_empty(), "obstructed lamp runs {overlaps:?}");
}

#[test]
fn a_swift_has_two_wrist_joints_and_a_forked_tail_inside_its_culling_sphere() {
    assert_eq!(SWIFT, 89); // Blender model_id and vertex shader branch
    let (points, faces) = field_parts()
        .nth(SWIFT)
        .expect("missing swift; fix: bake art/thermal.py");
    let mut tips = [0.0f32; 2];
    let mut primaries = [0.0f32; 2];
    let mut groups = [0; 4];
    for f in faces.chunks_exact(10) {
        let joint = f[9] as usize;
        groups[joint] += 1;
        for i in corners(f) {
            let p = &points[16 * i..];
            let [x, y, z] = [0, 4, 8].map(|k| f32::from_le_bytes(p[k..k + 4].try_into().unwrap()));
            let side = usize::from(x > 0.);
            assert!(x * x + y * y + z * z < 1.05 * 1.05);
            match joint {
                1 => assert!(x.abs() <= 0.43),
                2 => {
                    assert!(x.abs() >= 0.36);
                    primaries[side] = primaries[side].max(x.abs());
                }
                3 if y < -0.49 => {
                    assert!(x.abs() > 0.094, "split tail closed up");
                    tips[side] = tips[side].max(-y);
                }
                _ => {}
            }
        }
    }
    assert!(groups.iter().all(|&n| n > 8));
    assert!(primaries[0] > 0.81 && primaries[0] == primaries[1]);
    assert!(tips[0] > 0.68 && tips[0] == tips[1]);
    assert!(faces.len() / 10 < 700, "too many triangles for a flock");
}

#[test]
fn flocks_clear_the_water_rooftops_and_moving_cable_cars() {
    let mut sites = Vec::new();
    let mut include = |item: Item| {
        let (id, a, size, yaw) = item.placement();
        let [rise, sag] = item.grade();
        // Cables store their far endpoint in the scale vector. Mural
        // indices and motion amplitudes are not ground gradients.
        let [mut lo, mut hi] = match id {
            31 => [
                std::array::from_fn(|j| a[j].min(size[j])),
                std::array::from_fn(|j| a[j].max(size[j])),
            ],
            35 | 51..=53 | 88 | 118..=121 | 152..=156 => bounds(item),
            _ => bounds(item.slope(0., 0.)),
        };
        match id {
            80 => {
                let (s, c) = sin_cos(yaw);
                for (j, r) in [item.style() * c, item.style() * s, rise]
                    .into_iter()
                    .enumerate()
                {
                    lo[j] -= r.abs();
                    hi[j] += r.abs();
                }
            }
            108 => hi[2] = hi[2].max(a[2] + 27.4),
            161 => {
                lo[2] -= rise.abs() * 0.5 + sag * 1.17;
                hi[2] += rise.abs() * 0.5;
            }
            _ => {}
        }
        let margin = match id {
            74 => 6.,
            27 | 35 | 59 | 75 => 1.3,
            90..=93 | 162 | 163 => 0.4,
            _ => 0.,
        };
        sites.push((id, lo.map(|v| v - margin), hi.map(|v| v + margin)));
    };
    for d in scenery().iter().filter(|d| !matches!(d.id, 24 | 30)) {
        include(d.item);
    }
    crate::meadow::trees(include);
    for (i, route) in swifts::ROUTES.iter().enumerate() {
        let [x, y, z, rx, ry] = route.map(f32::from);
        let near: Vec<_> = sites
            .iter()
            .filter(|(_, lo, hi)| {
                x + rx + 3. >= lo[0]
                    && x - rx - 3. <= hi[0]
                    && y + ry + 3. >= lo[1]
                    && y - ry - 3. <= hi[1]
            })
            .collect();
        for j in 0..512 {
            let (s, c) = sin_cos(j as f32 * std::f32::consts::TAU / 512.);
            let (u, v, h) = (x + c * rx, y + s * ry, z + 0.3 * ry * s);
            // Include every phase of radial drift (0.87), the wings (1.1)
            // and up to half a sample interval (0.27). The last bird can
            // be another 5 x 0.43 m above the lead.
            for &(id, lo, hi) in &near {
                if u + 2.3 >= lo[0] && u - 2.3 <= hi[0] && v + 2.3 >= lo[1] && v - 2.3 <= hi[1] {
                    assert!(
                        h - 1.65 > hi[2] || h + 3.8 < lo[2],
                        "route {i} at {u} {v} {h} meets {id} {lo:?}..{hi:?}"
                    );
                }
            }
            for a in [u - 1.9, u, u + 1.9] {
                for b in [v - 1.9, v, v + 1.9] {
                    let base = ground(a, b).max(water(a, b).unwrap_or(f32::NEG_INFINITY));
                    assert!(
                        h - 1.65 > base,
                        "route {i} dips to {h} above {base} at {a} {b}"
                    );
                }
            }
        }
    }
}

#[test]
fn outer_ranges_have_a_saddle_and_a_snow_shelf_without_a_wall_of_matching_peaks() {
    let mut sides = [[0; 3]; 4];
    let mut cost = 0;
    for d in scenery()
        .iter()
        .filter(|d| matches!(d.id, MESA | PEAKS | 122..=127))
    {
        cost += field_parts().nth(d.id).unwrap().1.len() / 10;
        let (_, [u, v, _], ..) = d.item.placement();
        let (x, y) = (u, v - 360.);
        if x.abs().max(y.abs()) <= 746. {
            continue;
        }
        let side = if x.abs() > y.abs() {
            usize::from(x < 0.)
        } else {
            2 + usize::from(y < 0.)
        };
        let slot = match d.id {
            MESA => 0,
            PEAKS => 1,
            125 => 2,
            _ => continue,
        };
        sides[side][slot] += 1;
    }
    for [buttes, passes, cornices] in sides {
        assert!(
            buttes > 0 && passes > 0 && cornices > 0 && cornices <= 5,
            "uneven range {sides:?}"
        );
    }
    assert!(cost <= 98_300, "horizon has {cost} triangles");
    // Measure the two different alpine profiles from the actual baked
    // vertices. The pass must remain open and the shelf must have a lip.
    let heights = |id| {
        let [lo, hi] = bounds(Item::place(id, [0.; 3], [1.; 3], 0., 0.));
        let mut bars = [0_f32; 24];
        for [x, _, z] in vertices(Item::place(id, [0.; 3], [1.; 3], 0., 0.)) {
            let column = (((x - lo[0]) / (hi[0] - lo[0]) * 24.) as usize).min(23);
            bars[column] = bars[column].max((z - lo[2]) / (hi[2] - lo[2]));
        }
        bars
    };
    let pass = heights(PEAKS);
    assert!(
        pass[..10].iter().any(|&z| z > 0.94)
            && pass[14..].iter().any(|&z| z > 0.61)
            && pass[10..14].iter().all(|&z| z < 0.59),
        "missing pass {pass:?}"
    );
    let shelf = heights(125);
    assert!(
        shelf.iter().filter(|&&h| h > 0.78).count() >= 5,
        "missing cornice {shelf:?}"
    );
}

#[test]
fn ground_tiles_share_the_edges_and_diagonal_of_every_collision_cell() {
    let (_, indices) = terrain_data();
    let mut cells = vec![false; 250 * 250];
    for (tile, faces) in indices[..250 * 250 * 6]
        .chunks_exact(25 * 25 * 6)
        .enumerate()
    {
        for f in faces.chunks_exact(6) {
            let a = f[0];
            let (x, y) = (a as usize % 251, a as usize / 251);
            assert!(x < 250 && y < 250);
            assert_eq!((x / 25, y / 25), (tile % 10, tile / 10));
            assert_eq!(f, [a, a + 1, a + 252, a, a + 252, a + 251]);
            assert!(!std::mem::replace(&mut cells[y * 250 + x], true));
        }
    }
    assert!(cells.into_iter().all(|drawn| drawn));
}
