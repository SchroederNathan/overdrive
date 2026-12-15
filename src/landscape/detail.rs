//! Keep each painted corner once. An extra run of indices in the same
//! geometry selects only the faces used at a distance. This keeps each
//! draw in Blender order, including the ties between coplanar decals.
use super::*;
use exact_game_render_core::{Batch, PipelineId};

#[derive(Copy, Clone)]
pub(crate) struct Mesh {
    geometry: GeometryId,
    first: u32,
    count: u32,
}

impl Mesh {
    pub(crate) fn batch(self, pipeline: PipelineId) -> Batch {
        Batch::new(pipeline, self.geometry).range(self.first, self.count)
    }
}

// Wood and the main crown stay opaque while the small branches fade.
// Only the final set of leaf cards always needs a texture cutout.
fn tree_ranges(vertices: &[u8], indices: &mut [u32]) -> [u32; 3] {
    let layer = |tri: &[u32; 3]| match vertices[tri[0] as usize * 24 + 19] {
        0 | 1 => 0,
        2..=4 => 1,
        _ => 2,
    };
    let source = indices.to_vec();
    let mut end = 0;
    [0, 1, 2].map(|band| {
        for tri in source.as_chunks::<3>().0 {
            if layer(tri) == band {
                indices[end..end + 3].copy_from_slice(tri);
                end += 3;
            }
        }
        end as u32
    })
}

pub(crate) fn kit(r: &mut Registrar<'_>) -> (Vec<Mesh>, [[u32; 3]; 4]) {
    let mut meshes = Vec::with_capacity(COURIER + exact_game_net::MAX_PLAYERS);
    let mut reduced = [None; DISTANT_ARCH + 3 - DISTANT_WALL];
    let mut trees = [[0; 3]; 4];
    for (id, model) in archive::field().enumerate() {
        let faces = model.faces();
        let (vertices, mut indices) = model_data(&model.points(), &faces, id, false);
        let count = indices.len() as u32;
        let reduced_mesh = if (90..=93).contains(&id) {
            let ranges = tree_ranges(&vertices, &mut indices);
            trees[id - 90] = ranges;
            Some((DISTANT_TREE + id - 90, 0, ranges[0]))
        } else {
            add_indices(id, &faces, &mut indices)
                .map(|slot| (slot, count, indices.len() as u32 - count))
        };
        let geometry =
            crate::render::ink_geometry(r, &crate::render::KIT_LAYOUT, vertices, indices);
        meshes.push(Mesh {
            geometry,
            first: 0,
            count,
        });
        if let Some((slot, first, extra)) = reduced_mesh {
            reduced[slot - DISTANT_WALL] = Some(Mesh {
                geometry,
                first,
                count: extra,
            });
        }
    }
    assert!(
        meshes.len() == DISTANT_WALL && reduced.iter().all(Option::is_some),
        "incomplete field kit; fix: bake the full Blender library"
    );
    meshes.extend(reduced.into_iter().flatten());
    for (slot, model) in archive::couriers().enumerate() {
        let (vertices, indices) =
            model_data(&model.points(), &model.faces(), COURIER_TAG + slot, false);
        let count = indices.len() as u32;
        let geometry =
            crate::render::ink_geometry(r, &crate::render::KIT_LAYOUT, vertices, indices);
        meshes.push(Mesh {
            geometry,
            first: 0,
            count,
        });
    }
    assert_eq!(
        meshes.len(),
        COURIER + exact_game_net::MAX_PLAYERS,
        "incomplete courier roster; fix: bake art/couriers/bake.py"
    );
    (meshes, trees)
}

fn add_indices(id: usize, faces: &[u8], indices: &mut Vec<u32>) -> Option<usize> {
    let slot = match id {
        19 | 20 => DISTANT_WALL + id - 19,
        27 => DISTANT_CRANE,
        59 => DISTANT_MAST,
        WARD..=117 => DISTANT_WARD + id - WARD,
        _ => stone_span(id)?,
    };
    indices.reserve(indices.len());
    for (i, f) in faces.chunks_exact(10).enumerate() {
        let keep = match id {
            // Omit corrugated ribs between the painted corner posts.
            19 | 20 => f[6..9] != [[0x84, 0x96, 0x9c], [0xe2, 0x65, 0x2f]][id - 19],
            27 => f[9] != 2,              // ropes, glass and load remain
            59 => f[9] < 3,               // mast, flag and moving cups
            118 | 119 | 121 => f[9] != 2, // joint 2 is planted in cracks above the stonework
            _ => f[9] != 1,               // frontages retain cloth, moving parts and lamps
        };
        if keep {
            indices.extend_from_within(i * 3..i * 3 + 3);
        }
    }
    Some(slot)
}

#[test]
fn tree_splits_preserve_all_faces_and_never_paint_across_leaf_holes() {
    for (id, (points, faces)) in field_parts().enumerate().skip(90).take(4) {
        let (vertices, mut indices) = model_data(points, faces, id, false);
        let source = indices.clone();
        let [wood, solid, end] = tree_ranges(&vertices, &mut indices).map(|n| n as usize);
        assert!(wood > 0 && wood < solid && solid < end);
        assert_eq!(end, source.len());
        for (mask, range) in [(0..=1, 0..wood), (2..=4, wood..solid), (5..=5, solid..end)] {
            let expected: Vec<_> = source
                .chunks_exact(3)
                .zip(faces.chunks_exact(10))
                .filter(|(_, f)| mask.contains(&f[9]))
                .flat_map(|(face, _)| face.iter().copied())
                .collect();
            assert_eq!(indices[range], expected);
        }
    }
}

#[test]
fn range_draws_match_every_vertex_of_the_standalone_distant_meshes() {
    let mut seen = [false; DISTANT_ARCH + 3 - DISTANT_WALL];
    let (mut previous, mut extra) = (0, 0);
    for (id, (points, faces)) in field_parts().enumerate() {
        let expected: Vec<_> = faces
            .chunks_exact(10)
            .filter(|f| match id {
                19 => f[6..9] != [0x84, 0x96, 0x9c],
                20 => f[6..9] != [0xe2, 0x65, 0x2f],
                27 => f[9] != 2,
                59 => f[9] < 3,
                90..=93 => f[9] < 2,
                102..=117 => f[9] != 1,
                118 | 119 | 121 => f[9] != 2,
                _ => false,
            })
            .flatten()
            .copied()
            .collect();
        let (vertices, mut indices) = model_data(points, faces, id, false);
        let full = indices.len();
        let (slot, first, n) = if (90..=93).contains(&id) {
            let [wood, ..] = tree_ranges(&vertices, &mut indices);
            (Some(DISTANT_TREE + id - 90), 0, wood as usize)
        } else {
            (
                add_indices(id, faces, &mut indices),
                full,
                indices.len() - full,
            )
        };
        if expected.is_empty() {
            assert_eq!(slot, None);
            assert_eq!(indices.len(), full);
            continue;
        }
        let slot = slot.unwrap_or_else(|| panic!("missing reduced mesh for {id}"));
        assert!(!std::mem::replace(&mut seen[slot - DISTANT_WALL], true));
        if matches!(id, 19 | 20) {
            assert_eq!(&expected[..28 * 10], &faces[..28 * 10]);
            assert!(expected.len() * 2 < faces.len() && expected.len() > 28 * 10);
        }
        let (old, standalone) = model_data(points, &expected, id, false);
        assert_eq!(standalone.len(), n);
        let corner = |i: u32| i as usize * 24..i as usize * 24 + 24;
        for (&a, &b) in standalone.iter().zip(&indices[first..first + n]) {
            assert_eq!(
                &old[corner(a)],
                &vertices[corner(b)],
                "mesh {id} changed at distance"
            );
        }
        previous += old.len() + 4 * standalone.len();
        extra += (indices.len() - full) * 4;
    }
    assert!(seen.into_iter().all(|yes| yes));
    println!("Distant meshes use {extra} extra bytes, down from {previous}");
    assert!(extra * 4 < previous);
}
