//! Blender mesh archive. Skip entire models without unpacking them. Only
//! draw registration and the two triangle queries need to decode faces.
const FIELD: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/field"));
const LOADOUTS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/loadouts"));

pub(crate) struct Model {
    n: usize,
    m: usize,
    vertices: &'static [u8],
    triangles: &'static [u8],
}

fn count(data: &mut &[u8]) -> usize {
    u32::from_le_bytes(data.split_off(..4).unwrap().try_into().unwrap()) as usize
}

fn models(mut data: &'static [u8]) -> impl Iterator<Item = Model> {
    std::iter::from_fn(move || {
        if data.is_empty() {
            return None;
        }
        let n = count(&mut data);
        let m = count(&mut data);
        let len = count(&mut data);
        let vertices = data.split_off(..len).unwrap();
        let len = count(&mut data);
        let triangles = data.split_off(..len).unwrap();
        Some(Model {
            n,
            m,
            vertices,
            triangles,
        })
    })
}

pub(crate) fn field() -> impl Iterator<Item = Model> {
    models(FIELD)
}
pub(super) fn couriers() -> impl Iterator<Item = Model> {
    models(include_bytes!(concat!(env!("OUT_DIR"), "/couriers")))
}
pub(super) fn loadouts() -> impl Iterator<Item = Model> {
    models(LOADOUTS)
}

impl Model {
    pub(crate) fn points(&self) -> Vec<u8> {
        let mut data = self.vertices;
        let mut points = vec![0; self.n * 16];
        let mut table = Vec::new();
        for k in [0, 4, 8] {
            let n = count(&mut data);
            let planes = data.split_off(..n * 4).unwrap();
            table.clear();
            let mut bits = 0u32;
            for i in 0..n {
                let delta = u32::from_le_bytes([
                    planes[i],
                    planes[i + n],
                    planes[i + 2 * n],
                    planes[i + 3 * n],
                ]);
                bits = bits.wrapping_add(delta);
                table.push(bits.to_le_bytes());
            }
            let codes = data.split_off(..self.n * 2).unwrap();
            let mut slot = 0u16;
            for (p, code) in points.chunks_exact_mut(16).zip(codes.chunks_exact(2)) {
                slot = slot.wrapping_add(u16::from_le_bytes([code[0], code[1]]));
                p[k..k + 4].copy_from_slice(&table[slot as usize]);
            }
        }
        for (i, p) in points.chunks_exact_mut(16).enumerate() {
            for j in 0..4 {
                p[12 + j] = data[i + self.n * j];
            }
        }
        points
    }

    pub(crate) fn faces(&self) -> Vec<u8> {
        let mut data = self.triangles;
        let n = count(&mut data);
        let patterns = data.split_off(..n * 6).unwrap();
        let stride = if n <= 256 { 1 } else { 2 };
        let codes = data.split_off(..self.m * stride).unwrap();
        let mut faces = vec![0; self.m * 10];
        let mut a = 0u16;
        for (f, code) in faces.chunks_exact_mut(10).zip(codes.chunks_exact(stride)) {
            let slot = if stride == 1 {
                code[0] as usize
            } else {
                u16::from_le_bytes([code[0], code[1]]) as usize
            };
            let p = &patterns[6 * slot..][..6];
            let [x, y, z] = [0, 2, 4].map(|i| u16::from_le_bytes([p[i], p[i + 1]]));
            a = a.wrapping_add(x);
            f[..2].copy_from_slice(&a.to_le_bytes());
            f[2..4].copy_from_slice(&a.wrapping_add(y).to_le_bytes());
            f[4..6].copy_from_slice(&a.wrapping_add(z).to_le_bytes());
        }
        let mut rows = faces.chunks_exact_mut(10);
        for run in data.chunks_exact(6) {
            let len = u16::from_le_bytes([run[0], run[1]]);
            for _ in 0..len {
                rows.next().unwrap()[6..].copy_from_slice(&run[2..]);
            }
        }
        debug_assert!(rows.next().is_none());
        faces
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eight_distinct_couriers_keep_their_rigid_joint_assignments() {
        let mut items = couriers();
        let mut shapes = Vec::new();
        let mut finishes = Vec::new();
        for (points, faces) in super::super::parts(include_bytes!("../../assets/couriers.bin"))
            .chain(super::super::parts(include_bytes!(
                "../../assets/racers.bin"
            )))
        {
            let model = items.next().unwrap();
            let paint: Vec<_> = faces.as_chunks::<10>().0.iter().map(|f| &f[6..9]).collect();
            let helmet: Vec<_> = faces
                .as_chunks::<10>()
                .0
                .iter()
                .filter(|f| f[9] == 2)
                .map(|f| &f[6..9])
                .collect();
            assert!(paint.len() > helmet.len() && !helmet.is_empty());
            assert!(!shapes.contains(&points));
            assert!(!finishes.contains(&helmet));
            shapes.push(points);
            finishes.push(helmet);
            assert!(points == model.points() && faces == model.faces());
            let mut groups = vec![None; points.len() / 16];
            let mut used = [false; 20];
            for face in faces.as_chunks::<10>().0 {
                let joint = face[9];
                used[joint as usize] = true;
                for vertex in super::super::corners(face) {
                    assert_eq!(*groups[vertex].get_or_insert(joint), joint);
                }
            }
            assert!(used.iter().all(|&b| b));
            assert!(groups.iter().all(Option::is_some));
        }
        assert_eq!(couriers().count(), crate::crosswind::MAX);
        assert!(items.next().is_none());
    }

    #[test]
    fn loadout_models_match_the_bake() {
        let mut packed = loadouts();
        for (points, faces) in super::super::parts(include_bytes!("../../assets/arsenal.bin")) {
            let model = packed.next().unwrap();
            assert!(points == model.points() && faces == model.faces());
        }
        assert!(packed.next().is_none());
    }
    #[test]
    fn blender_archive_retains_float_bits_indices_colors_and_joints() {
        let mut original = 0;
        let mut actual = field();
        for (id, (points, faces)) in super::super::field_parts().enumerate() {
            let model = actual
                .next()
                .expect("absent model; fix: rebuild the field archive");
            assert!(
                points == model.points(),
                "model {id} lost position or hull bits"
            );
            assert!(
                faces == model.faces(),
                "model {id} changed face order, paint or joint"
            );
            original += 8 + points.len() + faces.len();
        }
        assert!(actual.next().is_none());
        println!("Mesh archive {} of {original} bytes", FIELD.len());
        assert!(
            FIELD.len() * 3 < original * 2,
            "unpacked Blender data in the game"
        );
    }
}
