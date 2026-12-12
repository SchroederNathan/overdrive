//! Playback of the eight rigid tracks per pose from art/arsenal_motion.py.
//! The two hands share the 30 digit bones from the original Blender bake.
use super::{joint, write, Pose, Quat, State, Vec3, SIZE, WRIST};
use crate::arsenal::FANG;

const STRIDE: usize = 8 * 16;
const FRAMES: usize = 430;
const POSES: &[u8; 7 * FRAMES * STRIDE] = include_bytes!("../../assets/arsenal-poses.bin");

fn sample(s: &State) -> usize {
    let period = s.fire_period();
    let frame = if s.reload > 0 {
        25 + s.reload
    } else if s.inspect > 0 {
        129 + s.inspect
    } else if s.gloves > 0 {
        273 + s.gloves
    } else if s.flash < period {
        1 + (24 * s.flash + period / 2) / period
    } else {
        0
    };
    (s.weapon as usize - 1) * FRAMES + frame as usize
}

fn unpack(bytes: &[u8]) -> Pose {
    let [x, y, z, w, qx, qy, qz, k] =
        std::array::from_fn(|i| i16::from_le_bytes([bytes[i * 2], bytes[i * 2 + 1]]) as f32);
    Pose {
        translation: Vec3::new(x, y, z) / 128.,
        rotation: Quat {
            x: qx,
            y: qy,
            z: qz,
            w,
        }
        .unit(),
        scale: Vec3::ONE * (k / 16384.),
    }
}

pub(super) fn apply(s: &State, poses: &[u8], frame: usize, out: &mut [u8; SIZE]) {
    let data = &POSES[sample(s) * STRIDE..][..STRIDE];
    // Arc's cycle ends a tick before the starter's finger clip.
    let frame = if frame <= 7 && s.flash >= s.fire_period() {
        0
    } else {
        frame
    };
    for (i, track) in data.chunks_exact(16).enumerate() {
        let mut p = unpack(track);
        if i < 3 {
            write(out, i, p);
        } else if i < 5 {
            // Fang keeps its guard hand loose. Only the two cell swaps
            // need the pinch gesture during a recharge.
            let source = if s.weapon as usize == FANG && s.gloves == 0 {
                if i == 3 {
                    256 + 67
                } else {
                    0
                }
            } else if s.reload > 0 && !matches!(s.weapon, 1 | 4) {
                0
            } else {
                frame
            };
            let src = &poses[source * SIZE..][..SIZE];
            let base = joint(src, i);
            let turn = p.rotation * base.rotation.inverse();
            let start = if i == 3 { 5 } else { 20 };
            for slot in start..start + 15 {
                let mut link = joint(src, slot);
                link.translation = p.translation + turn.rotate(link.translation - base.translation);
                link.rotation = turn * link.rotation;
                write(out, slot, link);
            }
            write(out, i, p);
        } else {
            if i < 7 {
                // Compute the contact again after decoding to keep both
                // pieces joined even at the smallest screen distances.
                p.translation = joint(out, i - 2).transform(WRIST);
                p.scale = Vec3::new(0.94, 0.94, 1.);
            }
            write(out, i + 30, p);
        }
    }
}
