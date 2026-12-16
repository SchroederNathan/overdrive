//! Lossless first-person vertex attributes from art/rig_data.py. Expand
//! straight into the two geometry buffers, before the first frame.
use super::LAYOUT;
use exact_game_render_core::{Batch, GeometryId, PipelineId, Registrar};

const DATA: &[u8] = include_bytes!("../../assets/arms.bin");

struct Part {
    vertices: Vec<u8>,
    faces: Vec<u32>,
    positions: Vec<u16>,
}

fn decode(data: &[u8]) -> [Part; 2] {
    assert_eq!(
        &data[..4],
        b"RIG1",
        "unexpected rig format; fix: regenerate assets/arms.bin with art/bake.py"
    );
    let read = |i| u32::from_le_bytes(data[i..i + 4].try_into().unwrap()) as usize;
    let count = read(4);
    let split = read(8);
    let mut parts = [split, count - split].map(|n| Part {
        vertices: vec![0u8; 48 * n],
        faces: Vec::with_capacity(n * 3 / 2),
        positions: Vec::with_capacity(n),
    });
    let mut source = &data[24..];
    for column in 0..3 {
        // Each column has its own dictionary and its own wrapping u16
        // stream. Keep the original float bits, including signed zero.
        let (table, rest) = source.split_at(read(12 + column * 4) * 16);
        let (codes, rest) = rest.split_at(count * 2);
        source = rest;
        let mut rows = codes.chunks_exact(2);
        let mut id = 0u16;
        for part in &mut parts {
            for vertex in part.vertices.chunks_exact_mut(48) {
                id = id.wrapping_add(u16::from_le_bytes(rows.next().unwrap().try_into().unwrap()));
                if column == 0 {
                    part.positions.push(id);
                }
                let start = usize::from(id) * 16;
                vertex[column * 16..column * 16 + 16].copy_from_slice(&table[start..start + 16]);
            }
        }
    }
    // Face indices are signed deltas. All three corners of a triangle
    // belong to the same part, with the starter prop preceding the hands.
    let mut index = 0u32;
    for code in source.chunks_exact(2) {
        let delta = i16::from_le_bytes(code.try_into().unwrap());
        index = index.wrapping_add_signed(i32::from(delta));
        if index < split as u32 {
            parts[0].faces.push(index);
        } else {
            parts[1].faces.push(index - split as u32);
        }
    }
    parts
}

// A paint seam splits normals and colors but the silhouette needs only a
// joint, position and hull. Match the packed position dictionary first,
// then compare the hull bits. Keep the original corner order and winding.
fn strokes(part: &Part) -> Vec<u32> {
    let vertex = |i: u32| &part.vertices[i as usize * 48..][..48];
    let mut last = vec![u32::MAX; usize::from(*part.positions.iter().max().unwrap()) + 1];
    let mut lines = Vec::with_capacity(part.faces.len());
    for face in part.faces.as_chunks::<3>().0 {
        // Width is flat across the face. Zero width formerly discarded
        // every fragment after running the joint and projection shaders.
        if f32::from_le_bytes(vertex(face[0])[44..].try_into().unwrap()) <= 0. {
            continue;
        }
        for &i in face {
            let id = &mut last[usize::from(part.positions[i as usize])];
            if *id == u32::MAX || vertex(*id)[32..] != vertex(i)[32..] {
                *id = i;
            }
            lines.push(*id);
        }
    }
    lines
}

pub(super) struct Mesh {
    geometry: GeometryId,
    paint: u32,
    ink: u32,
}

impl Mesh {
    pub(super) fn batches(self, ink: PipelineId, paint: PipelineId) -> [Batch; 2] {
        [
            Batch::new(ink, self.geometry)
                .range(self.paint, self.ink)
                .keys(0..1),
            Batch::new(paint, self.geometry)
                .range(0, self.paint)
                .keys(0..1),
        ]
    }
}

pub(super) fn meshes(r: &mut Registrar<'_>) -> [Mesh; 2] {
    decode(DATA).map(|part| {
        let lines = strokes(&part);
        let mut faces = part.faces;
        let paint = faces.len() as u32;
        let ink = lines.len() as u32;
        faces.extend(lines);
        Mesh {
            geometry: super::ink_geometry(r, &LAYOUT, part.vertices, faces),
            paint,
            ink,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strokes_keep_all_visible_corners_and_share_transforms_across_paint_seams() {
        let parts = decode(DATA);
        for part in parts {
            let stroke = strokes(&part);
            let Part {
                vertices, faces, ..
            } = part;
            let count = vertices.len() / 48;
            let corner = |i: u32| {
                let base = 48 * i as usize;
                (&vertices[base..base + 16], &vertices[base + 32..base + 48])
            };
            let width = |i| f32::from_le_bytes(corner(i).1[12..].try_into().unwrap());
            let visible = faces.as_chunks::<3>().0.iter().filter(|tri| {
                assert!(tri.iter().all(|&v| width(v) == width(tri[0])));
                width(tri[0]) > 0.
            });
            assert!(visible
                .flatten()
                .copied()
                .map(corner)
                .eq(stroke.iter().copied().map(corner)));
            let points: std::collections::BTreeSet<_> = stroke.iter().collect();
            assert!(points.len() * 3 < count && stroke.len() < faces.len());
        }
    }

    #[test]
    fn first_person_buffers_are_the_original_bake_bit_for_bit() {
        let parts = decode(DATA);
        let bytes = parts.iter().map(|p| p.vertices.len()).sum::<usize>();
        let mut original = (bytes as u32).to_le_bytes().to_vec();
        for (
            part,
            Part {
                vertices: v, faces, ..
            },
        ) in parts.iter().enumerate()
        {
            original.extend_from_slice(v);
            assert!(!faces.is_empty() && faces.len() % 3 == 0);
            assert!(faces.iter().all(|&i| (i as usize) < v.len() / 48));
            for p in v.chunks_exact(48) {
                let slot = f32::from_le_bytes(p[12..16].try_into().unwrap());
                assert!(slot > 0.);
                assert_eq!(slot <= 3., part == 0);
            }
        }
        let mut offset = 0;
        for Part {
            vertices: v, faces, ..
        } in parts
        {
            for index in faces {
                original.extend_from_slice(&(index + offset).to_le_bytes());
            }
            offset += (v.len() / 48) as u32;
        }
        let digest = original.iter().fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
        });
        assert_eq!(digest, 0x451bd63a1913d09c);
        assert!(DATA.len() * 2 < original.len());
    }
}
