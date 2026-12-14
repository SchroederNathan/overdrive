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
    if s.punch != 0 {
        jab(&mut result, poses, s.punch, frame, s.hit_age);
        return result;
    }
    let body = s.body;
    if let Some((tick, release)) = body.brace() {
        if s.gloves == 0 && s.inspect == 0 {
            let lip = 1. - ease(body.rim() - s.pitch * 0.38, -0.22, 0.92);
            brace(&mut result, poses, tick, release, frame, lip);
        }
    }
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
    let elbow = Vec3::new(-34., 2., -31.) + dip * (1. - detach);
    support_arm(
        &mut result,
        original,
        poses,
        Reach {
            wrist,
            rotation,
            elbow,
            detach,
            squeeze,
        },
    );
    result
}

struct Reach {
    wrist: Vec3,
    rotation: Quat,
    elbow: Vec3,
    detach: f32,
    squeeze: usize,
}

// Pull away from the current grip, drive the elbow forward behind the
// knuckles, then relax the fingers only as the hand finds its way back.
// Keep the belt and any loose parts with the right arm during a reload.
fn jab(result: &mut [u8; SIZE], poses: &[u8], age: u8, frame: usize, hit_age: u32) {
    use crate::punch::{CONTACT, END};
    let tick = f32::from(age);
    let impact = f32::from(CONTACT);
    let detach = ease(tick, 0., 5.) * (1. - ease(tick, 15., f32::from(END)));
    if detach == 0. {
        return;
    }
    let reload = ease(frame as f32, 10., 31.) * (1. - ease(frame as f32, 84., 109.));
    let thrust = ease(tick, 4., impact) * (1. - ease(tick, impact + 2., 18.));
    let recoil = if age >= CONTACT && hit_age == u32::from(age - CONTACT) {
        ease(tick, impact, impact + 2.) * (1. - ease(tick, impact + 2., 16.))
    } else {
        0.
    };
    let return_arc = ease(tick, 11., 17.) * (1. - ease(tick, 17., 23.));
    let dip = Vec3::new(8. + 4. * thrust, -2., -10. - 5. * thrust - 34. * reload) * detach;
    for m in result.chunks_exact_mut(48) {
        let words = m.as_chunks_mut::<4>().0;
        for (i, delta) in [(3, dip.x), (7, dip.y), (11, dip.z)] {
            words[i] = (f32::from_le_bytes(words[i]) + delta).to_le_bytes();
        }
    }
    let held = *result;
    let guard = Vec3::new(-16., 33., -10.);
    let contact = Vec3::new(-7.1, 54., -1.5);
    let aim = guard.lerp(contact, thrust)
        + Vec3::new(-1.2, -5.5, 1.6) * recoil
        + Vec3::new(-2., 4., -3.) * return_arc;
    let wrist = joint(&held, CUFF).translation.lerp(aim, detach);
    let turn = Quat::from_axis_angle(Vec3::Z, -0.46 + 0.13 * thrust)
        * Quat::from_axis_angle(Vec3::X, 0.26 - 0.03 * thrust)
        * Quat::from_axis_angle(Vec3::Y, 0.2 + 1.15 * thrust - 0.35 * return_arc);
    let rotation = joint(&held, PALM).rotation.lerp(turn, detach);
    let elbow = Vec3::new(-34., 2., -28.).lerp(Vec3::new(-29., 10., -18.), thrust);
    let squeeze = (30. * ease(tick, 0., 5.) * (1. - ease(tick, 16., 23.))) as usize;
    support_arm(
        result,
        &held,
        poses,
        Reach {
            wrist,
            rotation,
            elbow,
            detach,
            squeeze,
        },
    );
}

// Two short hand plants. Open the fingers on the reach, push down the face,
// then sweep the wrist out to clear the next hold. Keep the other arm and
// its equipment together, even during an interrupted action.
fn brace(result: &mut [u8; SIZE], poses: &[u8], tick: f32, release: f32, frame: usize, lip: f32) {
    let detach = ease(tick, 0., 9.) * release;
    let down = ease(tick, 9., 17.) - ease(tick, 17., 26.) + ease(tick, 26., 36.);
    let sweep = ease(tick, 12., 19.) * (1. - ease(tick, 19., 25.));
    let reload = ease(frame as f32, 10., 31.) * (1. - ease(frame as f32, 84., 109.));
    let lower = Vec3::new(4. + reload * 8., -1.2, -7. - 3. * down - 28. * reload);
    for matrix in result.chunks_exact_mut(48) {
        let rows = matrix.as_chunks_mut::<4>().0;
        for (i, delta) in [(3, lower.x), (7, lower.y), (11, lower.z)] {
            rows[i] = (f32::from_le_bytes(rows[i]) + delta * detach).to_le_bytes();
        }
    }
    let held = *result;
    let cuff = joint(&held, CUFF);
    let hand = joint(&held, PALM);
    let at = Vec3::new(
        -17. - 4. * sweep,
        39. - 5. * sweep,
        -3.8 - (16. * down).max(17. * lip),
    );
    let wrist = cuff.translation.lerp(at, detach);
    // Palm normal +X, fingers +Y, thumb +Z in the Blender rest pose.
    let upright = Quat::from_columns(Vec3::Y, Vec3::Z, Vec3::X);
    let contact = Quat::from_axis_angle(Vec3::Y, 0.2 - 0.32 * sweep)
        * Quat::from_axis_angle(Vec3::X, -0.16 - (0.44 * sweep).max(0.98 * lip))
        * upright;
    let rotation = hand.rotation.lerp(contact, detach);
    let elbow = wrist + Vec3::new(-9., -22., -34. + 16. * sweep);
    let squeeze = (sweep * 10.) as usize;
    support_arm(
        result,
        &held,
        poses,
        Reach {
            wrist,
            rotation,
            elbow,
            detach,
            squeeze,
        },
    );
}

fn support_arm(result: &mut [u8; SIZE], original: &[u8; SIZE], poses: &[u8], reach: Reach) {
    let Reach {
        wrist,
        rotation,
        elbow,
        detach,
        squeeze,
    } = reach;
    let hand = joint(original, PALM);
    let cuff = joint(result, CUFF);
    let palm = Pose {
        translation: wrist - rotation.rotate(WRIST * hand.scale),
        rotation,
        scale: hand.scale,
    };
    write(result, PALM, palm);

    let back = (elbow - wrist).normalize_or_zero();
    let across = Vec3::Z.cross(back).normalize_or_zero();
    let arm = Quat::from_columns(across, back.cross(across), back);
    write(
        result,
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
            write(result, slot, parent);
            src = a;
            dst = b;
        }
    }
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
    fn punch_reaches_on_contact_and_rejoins_every_grip_even_mid_reload() {
        use crate::punch::{CONTACT, END};
        for weapon in 0..8 {
            for reload in [0, 23, 50, 86] {
                if weapon == crate::arsenal::FANG as u32 && reload != 0 {
                    continue;
                }
                let mut s = State::default();
                s.weapon = weapon;
                s.reload = reload;
                let frame = if reload == 0 { 0 } else { reload as usize + 8 };
                let initial = palette(&s, FRAMES, frame);
                for age in 1..=END {
                    s.punch = age;
                    s.hit_age = age.checked_sub(CONTACT).map_or(999, u32::from);
                    let pose = palette(&s, FRAMES, frame);
                    let hand = joint(&pose, PALM);
                    let cuff = joint(&pose, CUFF);
                    assert!((hand.transform(WRIST) - cuff.translation).length() < 0.001);
                    if age == CONTACT {
                        let point = cuff.translation;
                        assert!(point.x.abs() < 8. && point.z.abs() < 3. && point.y >= 53.);
                        let bend = hand
                            .rotation
                            .rotate(Vec3::Y)
                            .dot(cuff.rotation.rotate(-Vec3::Z));
                        assert!(bend > 0.94, "bent wrist during impact for {weapon}");
                    }
                    if age == END {
                        assert_eq!(pose, initial);
                    }
                }
            }
        }
    }

    #[test]
    fn wall_climb_plants_an_open_palm_and_rejoins_every_grip() {
        use crate::motion::Control;
        for weapon in 0..8 {
            let mut s = State::default();
            s.body.x = 4.18;
            s.body.y = 8.;
            s.weapon = weapon;
            let initial = palette(&s, FRAMES, 0);
            let mut last = joint(&initial, CUFF).translation;
            let mut planted = false;
            let mut rolled = false;
            for t in 0..58 {
                s.body.step(Control {
                    jump: t == 0,
                    jump_held: true,
                    forward: 1.,
                    yaw: std::f32::consts::FRAC_PI_2,
                    ..Control::default()
                });
                let sample = palette(&s, FRAMES, 0);
                let palm = joint(&sample, PALM);
                let cuff = joint(&sample, CUFF);
                let wrist = cuff.translation;
                assert!((palm.transform(WRIST) - wrist).length() < 0.001);
                let angle = palm
                    .rotation
                    .rotate(Vec3::Y)
                    .dot(cuff.rotation.rotate(-Vec3::Z));
                assert!(
                    angle > 44_f32.to_radians().cos(),
                    "weapon {weapon} tick {t} bend {}",
                    angle.acos().to_degrees()
                );
                assert!(
                    (wrist - last).length() < 8.,
                    "weapon {weapon} tick {t} wrist {}",
                    (wrist - last).length()
                );
                if let Some((tick, 1.)) = s.body.brace() {
                    if tick == 9. {
                        assert!(palm.rotation.rotate(Vec3::X).y > 0.95);
                        assert!(joint(&sample, 7).translation.z > wrist.z + 12.);
                        planted = true;
                    } else if tick == 26. {
                        assert!(palm.rotation.rotate(Vec3::X).z < -0.8);
                        assert!(wrist.z < -19.);
                        rolled = true;
                    }
                }
                last = wrist;
            }
            assert!(planted && rolled);
            assert_eq!(initial, palette(&s, FRAMES, 0));
        }
    }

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
