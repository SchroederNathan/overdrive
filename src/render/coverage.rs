//! Route full surfaces separately from materials with holes.
use super::{append, Batch, Item};
use std::ops::Range;

// Keep Blender order within both passes. Borrow the spare space at the
// end of the upload list for the second run, even on the largest meadows.
fn split(items: &mut Vec<Item>, range: Range<usize>, first: impl Fn(&Item) -> bool) -> usize {
    let len = items.len();
    let mut next = range.start;
    for i in range {
        if first(&items[i]) {
            if i != next {
                items[next] = items[i];
            }
            next += 1;
        } else {
            items.push(items[i]);
        }
    }
    items.copy_within(len.., next);
    items.truncate(len);
    next
}

// A crown can fade around the eye when passing through it. Only take
// the fast path outside its wind-expanded bounds plus the 73 cm fade.
fn tree_layer(tree: &Item, eye: [f32; 3]) -> usize {
    let (centre, radius) = super::visibility::canopy(*tree);
    let d2 = (centre.0[0] - eye[0]).powi(2)
        + (centre.0[1] - eye[1]).powi(2)
        + (centre.0[2] - eye[2]).powi(2);
    if tree.0[11] < 0. || d2 <= (radius + 0.73).powi(2) {
        0
    } else if tree.0[9] < 0. {
        1
    } else {
        2
    }
}

pub(super) fn trees(
    batches: &mut Vec<Batch>,
    masks: &mut Vec<Batch>,
    [solid, cut]: &[Batch; 2],
    [wood, painted, end]: [u32; 3],
    items: &mut Vec<Item>,
    mut start: usize,
    eye: [f32; 3],
) {
    let len = items.len();
    for (band, edge) in [0, wood, painted].into_iter().enumerate() {
        let last = if band == 2 {
            len
        } else {
            split(items, start..len, |t| tree_layer(t, eye) == band)
        };
        if last > start {
            if edge > 0 {
                batches.push(solid.clone().range(0, edge).keys(start as u64..last as u64));
            }
            masks.push(
                cut.clone()
                    .range(edge, end - edge)
                    .keys(start as u64..last as u64),
            );
        }
        start = last;
    }
}

// These meshes have animated cutouts even at full instance opacity. The
// distant tree and mast ranges omit their fine, fading parts at import.
fn covered(mesh: usize, items: &mut Vec<Item>, range: Range<usize>) -> usize {
    if matches!(mesh, 0..=13 | 30 | 59 | 60 | 90..=93 | 145 | 158) {
        return range.start;
    }
    let arch = crate::landscape::stone_span(mesh).is_some();
    split(items, range, |i| i.0[11] >= 0. && (!arch || i.0[8] >= 0.))
}

// A rim uses the same item indices as its surface. Keep that prefix
// together, and merge the two runs on either side if both are solid.
pub(super) fn draw(
    batches: &mut Vec<Batch>,
    masks: &mut Vec<Batch>,
    paints: &[[Batch; 2]],
    mesh: usize,
    items: &mut Vec<Item>,
    start: usize,
    rim_end: usize,
) {
    if start == items.len() {
        return;
    }
    let [solid, cut] = &paints[mesh];
    let first = covered(mesh, items, start..rim_end);
    let last = covered(mesh, items, rim_end..items.len());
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
    fn grouping_only_visits_the_requested_run_once_and_preserves_paint_order() {
        let mut items: Vec<_> = (0..428)
            .map(|i| Item::place(19, [0.; 3], [1.; 3], 0., i as f32))
            .collect();
        let seen = std::cell::Cell::new(0);
        let end = split(&mut items, 14..414, |t| {
            seen.set(seen.get() + 1);
            (t.style() as usize) % 2 == 0
        });
        assert_eq!(end, 214);
        assert_eq!(seen.get(), 400);
        let expected = (0..14)
            .chain((14..414).step_by(2))
            .chain((15..414).step_by(2))
            .chain(414..428);
        assert!(items.iter().map(|t| t.style() as usize).eq(expected));
    }

    #[test]
    fn a_camera_inside_the_leaves_or_a_fading_tree_keeps_the_cutout_shader() {
        let tree = |x| Item::place(90, [x, 0., 0.], [1.; 3], 0., 0.);
        let eye = [0., 0., 2.];
        assert_eq!(tree_layer(&tree(1.), eye), 0);
        assert_eq!(tree_layer(&tree(36.).coverage(0.98), eye), 0);
        assert_eq!(tree_layer(&tree(36.), eye), 2);
        let mut outer = tree(64.);
        outer.0[9] = -0.3;
        assert_eq!(tree_layer(&outer, eye), 1);
    }

    #[test]
    fn opaque_ink_keeps_the_painted_order_without_swallowing_fades() {
        let post = |slot: u8| Item::place(19, [0.; 3], [1.; 3], 0., slot as f32);
        let mut wall = vec![
            post(0),
            post(1).coverage(0.82),
            post(2),
            post(3).coverage(0.14),
        ];
        assert_eq!(covered(19, &mut wall, 0..4), 2);
        assert_eq!(
            wall.iter().map(|i| i.style()).collect::<Vec<_>>(),
            [0., 2., 1., 3.]
        );
        assert_eq!(covered(19, &mut wall, 2..4), 2);
        assert_eq!(covered(19, &mut wall, 0..2), 2);
        assert_eq!(covered(19, &mut wall, 0..0), 0);
        for mesh in [118, 119, 121] {
            let mut crossing = vec![Item::place(mesh, [0.; 3], [1.; 3], 0., -0.65), post(0)];
            assert_eq!(covered(mesh, &mut crossing, 0..2), 1);
            assert_eq!(crossing[0].style(), 0.);
        }
        // Dynamic holes come from the shader even when no CPU fade is present.
        for mesh in [0, 7, 13, 30, 59, 60, 90, 91, 92, 93, 145, 158] {
            assert_eq!(covered(mesh, &mut vec![post(0)], 0..1), 0, "mesh {mesh}");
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
            assert_eq!(covered(mesh, &mut vec![post(0)], 0..1), 1, "mesh {mesh}");
        }
    }
}
