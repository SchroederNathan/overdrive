//! Retarget the Blender glove squeeze onto a reaching arm. Only the support
//! hand and its sleeve move independently of the active first-person clip.
mod arsenal;
use crate::{motion::REACH_TICKS, render::Item, State};
use exact_game_core::math::{Lerp, Pose, Quat, Vec3};

const SIZE: usize = 38 * 48;
// Zero-based slots in the palette baked by art/rig.py.
const PALM: usize = 3;
const CUFF: usize = 35;
const WRIST: Vec3 = Vec3::new(0., -5.4, 0.);

fn joint(frame: &[u8], index: usize) -> Pose {
    let words = frame[48 * index..][..48].as_chunks::<4>().0;
    let column = |i: usize| {
        let [x, y, z] = [i, i + 4, i + 8].map(|j| f32::from_le_bytes(words[j]));
        Vec3::new(x, y, z)
    };
    let [x, y, z] = [0, 1, 2].map(column);
    let scale = Vec3::new(x.length(), y.length(), z.length());
    Pose {
        translation: column(3),
        rotation: Quat::from_columns(x / scale.x, y / scale.y, z / scale.z),
        scale,
    }
}

fn write(frame: &mut [u8], index: usize, p: Pose) {
    let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(|axis| p.rotation.rotate(axis * p.scale));
    let t = p.translation;
    let rows = [x.x, y.x, z.x, t.x, x.y, y.y, z.y, t.y, x.z, y.z, z.z, t.z];
    for (dst, value) in frame[48 * index..][..48].chunks_exact_mut(4).zip(rows) {
        dst.copy_from_slice(&value.to_le_bytes());
    }
}

fn ease(t: f32, start: f32, end: f32) -> f32 {
    let u = ((t - start) / (end - start)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}

pub fn palette(s: &State, poses: &[u8], frame: usize) -> [u8; SIZE] {
    let original = &poses[frame * SIZE..][..SIZE];
    let mut result: [u8; SIZE] = original.try_into().unwrap();
    if s.weapon != 0 {
        arsenal::apply(s, poses, frame, &mut result);
    }
    let body = s.body;
    // An attached line owns the glove. While swinging, powers can still
    // launch from that exact socket without moving the end of the cable.
    let casting = body.reach == 0 && crate::powers::casting(s);
    if !casting && body.reach == 0 {
        return result;
    }
    // Retarget the actual held pose so each hand peels away from its
    // authored grip. Keep this snapshot unchanged through the solo dip.
    let held = result;
    let original = &held;
    let tick = if casting {
        s.cast.age as f32
    } else {
        body.reach as f32
    };
    let release = if casting {
        1. - ease(tick, 18., 30.)
    } else {
        1.
    };
    // While the support hand is busy, dip the reload to the belt on its
    // existing clock. Keep the grip until the loose cassette is out of view.
    let f = frame as f32;
    let reload = ease(f, 10., 31.) * (1. - ease(f, 84., 109.));
    let delay = 5. * reload;
    let dip = Vec3::new(12., 0., -36.) * (ease(tick, 0., 5.) * reload * release);
    if reload > 0. {
        for matrix in result.chunks_exact_mut(48) {
            let rows = matrix.as_chunks_mut::<4>().0;
            for (i, delta) in [(3, dip.x), (11, dip.z)] {
                rows[i] = (f32::from_le_bytes(rows[i]) + delta).to_le_bytes();
            }
        }
    }
    let detach = ease(tick, delay, 9. + delay * 0.4) * release;
    let turn = ease(tick, 1. + delay, 15.);
    let punch = ease(tick, 6., 15.);
    let settle = ease(tick, 15., REACH_TICKS as f32);
    let [x, y, z] = body.cast_at;
    let dir = Vec3::new(x - body.x, y - body.y, z - body.eye()).normalize_or_zero();
    let (sy, cy) = s.yaw.sin_cos();
    let (sp, cp) = s.pitch.sin_cos();
    let side = dir.x * cy - dir.y * sy;
    let up = dir.z * cp - (dir.x * sy + dir.y * cy) * sp;

    // Clear the guard, roll the wrist, then lead with the knuckles. The
    // shoulder absorbs the throw as the line takes the player's weight.
    let hand = joint(original, PALM);
    let cuff = joint(&result, CUFF);
    let windup = Vec3::new(-18., 35., -13.2);
    let aim = Vec3::new(-15.7 + side * 3.1, 49., -7.6 + up * 4.7);
    let (wrist, rotation, squeeze) = if casting {
        // Cradle a heavy well, scoop a flare upwards or snap a bolt
        // sideways. Let the index lead the release and the thumb follow.
        let (windup, roll) = match s.cast.kind {
            1 => (Vec3::new(-17., 33., -8.2), -1.58),
            2 => (Vec3::new(-13., 31., -13.6), -1.21),
            _ => (Vec3::new(-23., 35., -7.3), -0.84),
        };
        let toss = ease(tick, 8., 16.);
        let wrist = cuff
            .translation
            .lerp(windup.lerp(Vec3::new(-11.5, 49., -7.), toss), detach);
        let palm_up = Quat::from_axis_angle(Vec3::Z, -0.51 + 0.14 * toss)
            * Quat::from_axis_angle(Vec3::X, 0.44 - 0.28 * toss)
            * Quat::from_axis_angle(Vec3::Y, roll + 0.35 * toss);
        let squeeze = 21. - 21. * ease(tick, 10., 16.);
        (wrist, hand.rotation.lerp(palm_up, detach), squeeze as usize)
    } else {
        let wrist = cuff.translation.lerp(windup, detach).lerp(aim, punch)
            + Vec3::new(-1.2, -3.7, -1.1) * settle;
        let target = Quat::from_axis_angle(Vec3::Z, -0.58 - side * 0.21)
            * Quat::from_axis_angle(Vec3::X, 0.33 + up * 0.235)
            * Quat::from_axis_angle(Vec3::Y, 0.11);
        (
            wrist,
            hand.rotation.lerp(target, turn),
            (body.reach as usize * 2).min(30),
        )
    };
    let palm = Pose {
        translation: wrist - rotation.rotate(WRIST * hand.scale),
        rotation,
        scale: hand.scale,
    };
    write(&mut result, PALM, palm);

    let elbow = Vec3::new(-34., 2., -31.) + dip * (1. - detach);
    let back = (elbow - wrist).normalize_or_zero();
    let across = Vec3::Z.cross(back).normalize_or_zero();
    let arm = Quat::from_columns(across, back.cross(across), back);
    write(
        &mut result,
        CUFF,
        Pose {
            translation: wrist,
            rotation: cuff.rotation.lerp(arm, detach),
            scale: cuff.scale,
        },
    );

    // Sample the existing open palm through clenched fist, including the
    // thumb's delayed opposition. Blend in parent space so joints stay joined.
    let sample = &poses[(256 + 47 + squeeze) * SIZE..];
    let reference = joint(sample, PALM);
    for digit in 0..5 {
        let (mut src, mut dst, mut parent) = (hand, reference, palm);
        for segment in 0..3 {
            let slot = 5 + digit * 3 + segment;
            let a = joint(original, slot);
            let b = joint(sample, slot);
            let local = src
                .rotation
                .inverse()
                .rotate(a.translation - src.translation);
            let flex = (src.rotation.inverse() * a.rotation)
                .lerp(dst.rotation.inverse() * b.rotation, detach);
            parent = Pose {
                translation: parent.translation + parent.rotation.rotate(local),
                rotation: parent.rotation * flex,
                scale: a.scale,
            };
            write(&mut result, slot, parent);
            src = a;
            dst = b;
        }
    }
    result
}

/// A negative line width tags the animated cable. Each segment carries its
/// two fractions along the cable so the shader can use the actual palm slot.
pub fn cable(s: &State, items: &mut Vec<Item>) {
    let p = s.body;
    let reach = ease(p.reach as f32, 9., 14.);
    if reach <= 0. {
        return;
    }
    let mut strand = |a: f32, b: f32, width: f32, color: u32, coil: f32| {
        items.push(Item::place(31, [a, b, reach], p.cast_at, 0., -width).slope(color as f32, coil));
    };
    strand(0., 1., 1., 0x2adefa, 0.);
    for n in 0..24 {
        strand(
            (n as f32 / 24.).powi(2),
            ((n + 1) as f32 / 24.).powi(2),
            0.53,
            0xeeffff,
            1.,
        );
    }
    // The charge returns to the gauntlet along the core.
    let pulse = 1. - (s.time % 28) as f32 / 28.;
    strand((pulse - 0.063).max(0.), pulse, 1.29, 0xfff9d8, 0.);
    strand(0.986, 1., 2., 0xfbffff, 0.);
}

#[cfg(test)]
mod tests {
    use super::*;
    const FRAMES: &[u8] = include_bytes!("../assets/poses.bin");

    #[test]
    fn the_seven_new_grips_have_distinct_stances_and_follow_both_wrists() {
        let mut s = State::default();
        let mut prior = vec![joint(FRAMES, 0).translation];
        for weapon in 1..8 {
            s.weapon = weapon;
            let rest = palette(&s, FRAMES, 0);
            let p = joint(&rest, 0).translation;
            assert!(!prior.contains(&p), "duplicate stance {weapon}");
            prior.push(p);
            let check = |s: &State, frame| {
                let sample = palette(s, FRAMES, frame);
                for (hand, sleeve) in [(3, 35), (4, 36)] {
                    let palm = joint(&sample, hand);
                    let cuff = joint(&sample, sleeve);
                    let gap = (palm.transform(WRIST) - cuff.translation).length();
                    assert!(
                        gap < 0.001,
                        "grip {weapon}, frame {frame}, hand {hand}, gap {gap}"
                    );
                }
                sample
            };
            // Long attacks outlast the original seven-frame finger motion.
            for tier in [1, 3] {
                s.tier[weapon as usize] = tier;
                let period = s.fire_period();
                for age in 0..=period {
                    s.flash = age;
                    let sample = check(&s, if age < 7 { (1 + age) as usize } else { 0 });
                    if age == period {
                        assert_eq!(sample, rest, "grip {weapon} failed to settle");
                    }
                }
            }
            for frame in 9..413 {
                match frame {
                    9..=112 => s.reload = frame as u32 - 8,
                    113..=256 => s.inspect = frame as u32 - 112,
                    257..=412 => s.gloves = frame as u32 - 256,
                    _ => unreachable!(),
                }
                check(&s, frame);
                s = State::default();
                s.weapon = weapon;
            }
            s.body.cast_at = [0., 28., 12.];
            s.body.reach = REACH_TICKS;
            let reached = palette(&s, FRAMES, 0);
            assert!((joint(&reached, CUFF).translation.x + 16.9).abs() < 0.01);
            assert_eq!(joint(&reached, 4), joint(&rest, 4));
            s.body.reach = 0;
        }
    }

    #[test]
    fn power_throw_keeps_the_cuff_joined_then_returns_to_the_grip() {
        let mut s = State::default();
        let grip = joint(FRAMES, CUFF).translation;
        for kind in 1..=3 {
            s.cast.kind = kind;
            for frame in [0, 4, 41, 71] {
                let mut last = joint(&FRAMES[frame * SIZE..], CUFF).translation;
                for tick in 1..=30 {
                    s.cast.age = tick;
                    let out = palette(&s, FRAMES, frame);
                    let wrist = joint(&out, CUFF).translation;
                    let palm = joint(&out, PALM);
                    assert!((palm.transform(WRIST) - wrist).length() < 0.001);
                    if frame == 0 {
                        assert!((last - wrist).length() < 7., "wrist jumped at tick {tick}");
                        if tick == 15 {
                            assert!(wrist.x < -9. && wrist.y > 43.);
                        }
                        if tick == 30 {
                            assert_eq!(wrist, grip);
                        }
                    }
                    last = wrist;
                }
            }
        }
    }

    #[test]
    fn the_sleeve_and_fingertips_follow_the_turn_without_crossing() {
        let mut s = State::default();
        for frame in 0..=112 {
            for tick in 0..=REACH_TICKS {
                s.body.reach = tick;
                s.body.cast_at = [0., 28., 12.];
                let pose = palette(&s, FRAMES, frame);
                let hand = joint(&pose, PALM);
                let sleeve = joint(&pose, CUFF);
                let gap = hand.transform(WRIST) - sleeve.translation;
                assert!(gap.length() < 0.001);
                let bend = hand
                    .rotation
                    .rotate(Vec3::Y)
                    .dot(sleeve.rotation.rotate(-Vec3::Z));
                assert!(
                    bend > 42f32.to_radians().cos(),
                    "frame {frame}, tick {tick}, bend {}",
                    bend.acos().to_degrees()
                );
                let [base, mid, tip, hinge, thumb] =
                    [5, 6, 7, 18, 19].map(|slot| joint(&pose, slot));
                let index = [
                    base.translation,
                    mid.translation,
                    tip.translation,
                    tip.transform(Vec3::Y * 1.8),
                ];
                let pads = [
                    hinge.translation,
                    hinge.translation.lerp(thumb.translation, 0.5),
                    thumb.translation,
                    thumb.transform(Vec3::Y * 1.3),
                    thumb.transform(Vec3::Y * 2.6),
                ];
                for pad in pads {
                    for edge in index.windows(2) {
                        let axis = edge[1] - edge[0];
                        let t = ((pad - edge[0]).dot(axis) / axis.length_squared()).clamp(0., 1.);
                        let d = (pad - edge[0] - axis * t).length() / hand.scale.y;
                        assert!(
                            d > 1.75,
                            "thumb intersects index at frame {frame}, tick {tick}, clearance {d}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_solo_reload_keeps_the_loose_cassette_off_screen() {
        let mut s = State::default();
        for frame in 38..78 {
            let source = &FRAMES[frame * SIZE..];
            let grip = joint(source, PALM).translation - joint(source, 1).translation;
            for tick in 1..=REACH_TICKS {
                s.body.reach = tick;
                let pose = palette(&s, FRAMES, frame);
                let cassette = joint(&pose, 1).translation;
                if cassette.z + 12. >= -cassette.y / 1.98 {
                    let held = joint(&pose, PALM).translation - cassette;
                    assert!(
                        (held - grip).length() < 0.01,
                        "separated at frame {frame}, tick {tick}"
                    );
                }
            }
        }
    }

    #[test]
    fn casting_while_firing_keeps_the_other_arm_and_action_live() {
        let mut s = State::default();
        let mut lines = Vec::new();
        cable(&s, &mut lines);
        assert!(lines.is_empty());
        for frame in 0..=8 {
            s.body.reach = 0;
            let original = palette(&s, FRAMES, frame);
            assert_eq!(&original, &FRAMES[SIZE * frame..][..SIZE]);
            s.body.reach = REACH_TICKS;
            s.body.cast_at = [0., 24., 9.];
            s.body.tether = Some(s.body.cast_at);
            let extended = palette(&s, FRAMES, frame);
            assert_ne!(&original[3 * 48..4 * 48], &extended[3 * 48..4 * 48]);
            for i in [0, 1, 2, 4, 20, 34, 36, 37] {
                assert_eq!(&extended[i * 48..][..48], &original[i * 48..][..48]);
            }
        }
        cable(&s, &mut lines);
        assert!(!lines.is_empty());
    }
}
