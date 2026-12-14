//! Lossless first-person vertex attributes from art/rig_data.py. Expand
//! straight into the two geometry buffers, before the first frame.
use super::LAYOUT;
use exact_game_render_core::{GeometryId, Registrar};

const DATA: &[u8] = include_bytes!("../../assets/arms.bin");

fn decode(data: &[u8]) -> [(Vec<u8>, Vec<u32>); 2] {
    assert_eq!(
        &data[..4],
        b"RIG1",
        "unexpected rig format; fix: regenerate assets/arms.bin with art/bake.py"
    );
    let read = |i| u32::from_le_bytes(data[i..i + 4].try_into().unwrap()) as usize;
    let count = read(4);
    let split = read(8);
    let mut parts =
        [split, count - split].map(|n| (vec![0u8; 48 * n], Vec::with_capacity(n * 3 / 2)));
    let mut source = &data[24..];
    for column in 0..3 {
        // Each column has its own dictionary and its own wrapping u16
        // stream. Keep the original float bits, including signed zero.
        let (table, rest) = source.split_at(read(12 + column * 4) * 16);
        let (codes, rest) = rest.split_at(count * 2);
        source = rest;
        let mut rows = codes.chunks_exact(2);
        let mut id = 0u16;
        for (bytes, _) in &mut parts {
            for vertex in bytes.chunks_exact_mut(48) {
                id = id.wrapping_add(u16::from_le_bytes(rows.next().unwrap().try_into().unwrap()));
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
            parts[0].1.push(index);
        } else {
            parts[1].1.push(index - split as u32);
        }
    }
    parts
}

pub(super) fn meshes(r: &mut Registrar<'_>) -> [GeometryId; 2] {
    decode(DATA).map(|(v, i)| super::ink_geometry(r, &LAYOUT, v, i))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_person_buffers_are_the_original_bake_bit_for_bit() {
        let parts = decode(DATA);
        let bytes = parts.iter().map(|(v, _)| v.len()).sum::<usize>();
        let mut original = (bytes as u32).to_le_bytes().to_vec();
        for (part, (v, faces)) in parts.iter().enumerate() {
            original.extend_from_slice(v);
            assert!(!faces.is_empty() && faces.len() % 3 == 0);
            assert!(faces.iter().all(|&i| (i as usize) < v.len() / 48));
            for p in v.chunks_exact(48) {
                let slot = f32::from_le_bytes(p[12..16].try_into().unwrap());
                assert_eq!(slot <= 3., part == 0);
            }
        }
        let mut offset = 0;
        for (v, faces) in parts {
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
