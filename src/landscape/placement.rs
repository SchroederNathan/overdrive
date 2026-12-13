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
