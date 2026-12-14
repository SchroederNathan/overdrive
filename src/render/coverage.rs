//! Route full surfaces separately from materials with holes.
use super::{append, Batch, Item};

// These meshes have animated cutouts even at full instance opacity. The
// distant tree and mast ranges omit their fine, fading parts at import.
fn covered(mesh: usize, items: &mut [Item]) -> usize {
    if matches!(mesh, 0..=13 | 30 | 59 | 60 | 90..=93 | 145 | 158) {
        return 0;
    }
    let arch = crate::landscape::stone_span(mesh).is_some();
    let faded = |i: &Item| i.0[11] < 0. || (arch && i.0[8] < 0.);
    let Some(first) = items.iter().position(faded) else {
        return items.len();
    };
    // Equal-depth decals still follow Blender order within each pass.
    items[first..].sort_by_key(faded);
    first + items[first..].partition_point(|i| !faded(i))
}

// A rim uses the same item indices as its surface. Keep that prefix
// together, and merge the two runs on either side if both are solid.
pub(super) fn draw(
    batches: &mut Vec<Batch>,
    masks: &mut Vec<Batch>,
    paints: &[[Batch; 2]],
    mesh: usize,
    items: &mut [Item],
    start: usize,
    rim_end: usize,
) {
    if start == items.len() {
        return;
    }
    let [solid, cut] = &paints[mesh];
    let first = start + covered(mesh, &mut items[start..rim_end]);
    let last = rim_end + covered(mesh, &mut items[rim_end..]);
    if first < rim_end {
        append(batches, solid, start, first);
        append(masks, cut, first, rim_end);
        append(batches, solid, rim_end, last);
    } else {
        append(batches, solid, start, last);
    }
    append(masks, cut, last, items.len());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::landscape;

    #[test]
    fn opaque_ink_keeps_the_painted_order_without_swallowing_fades() {
        let post = |slot: u8| Item::place(19, [0.; 3], [1.; 3], 0., slot as f32);
        let mut wall = [
            post(0),
            post(1).coverage(0.82),
            post(2),
            post(3).coverage(0.14),
        ];
        assert_eq!(covered(19, &mut wall), 2);
        assert_eq!(wall.map(|i| i.style()), [0., 2., 1., 3.]);
        assert_eq!(covered(19, &mut wall[2..]), 0);
        assert_eq!(covered(19, &mut wall[..2]), 2);
        assert_eq!(covered(19, &mut []), 0);
        for mesh in [118, 119, 121] {
            let mut crossing = [Item::place(mesh, [0.; 3], [1.; 3], 0., -0.65), post(0)];
            assert_eq!(covered(mesh, &mut crossing), 1);
            assert_eq!(crossing[0].style(), 0.);
        }
        // Dynamic holes come from the shader even when no CPU fade is present.
        for mesh in [0, 7, 13, 30, 59, 60, 90, 91, 92, 93, 145, 158] {
            assert_eq!(covered(mesh, &mut [post(0)]), 0, "mesh {mesh}");
        }
        for mesh in [
            19,
            42,
            47,
            79,
            118,
            landscape::DISTANT_MAST,
            landscape::DISTANT_TREE,
        ] {
            assert_eq!(covered(mesh, &mut [post(0)]), 1, "mesh {mesh}");
        }
    }
}
