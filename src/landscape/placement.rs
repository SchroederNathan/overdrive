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
            .filter(|p| matches!(p.id, 27 | 28 | 29 | 37 | 54 | 58 | 77 | 90..=93))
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
        let host = scenery()
            .iter()
            .find(|d| matches!(d.id,19..=21|48..=50) && d.item.placement().1 == [b.x, b.y, b.base])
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
        if matches!(id, 27..=29 | 37 | 58 | 75 | 77 | 79 | 81 | 82 | 87 | 98) {
            check(x, y, d.distance, id);
            anchors += 1;
        }
    }
    assert!(anchors > 200);
    for s in spans() {
        let id = if s.arch() { 56 } else { 35 };
        let deck = scenery()
            .iter()
            .find(|d| d.id == id && d.item.placement().1 == s.center)
            .unwrap();
        for [x, y, _] in s.ends {
            check(x, y, deck.distance + s.half, id);
        }
    }
}
