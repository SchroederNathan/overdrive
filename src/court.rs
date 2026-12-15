//! The threshold, sliding seal and suspended machinery of the Hollow Court.
//! Everything is driven by the saved clocks, including both stages of the lock.
use crate::{arena, render::Item, State};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The grapple and the renderer share the ramparts, beacons and seal.
/// Only the scripted crossing moves the two leaves, with traversal suspended.
pub(crate) fn walls(aperture: f32, mut add: impl FnMut(usize, Item)) {
    let mut put = |id, at, scale, yaw| {
        add(id, Item::place(id, at, scale, yaw, 0.));
    };
    for offset in [-46.5, -15.5, 15.5, 46.5] {
        if offset == 46.5 || offset == -46.5 {
            put(128, [offset, 814., 18.], [31. / 23., 1., 1.], 0.);
        } else {
            put(62, [offset, 814., 18.], [1.; 3], 0.);
        }
        for x in [-62., 62.] {
            put(62, [x, 752. + offset, 18.], [1.; 3], FRAC_PI_2);
        }
    }
    for side in [-1., 1.] {
        put(128, [side * 27.5, 690., 18.], [1.; 3], 0.);
        put(62, [side * 50.5, 690., 18.], [23. / 31., 1., 1.], 0.);
        for y in [690., 752., 814.] {
            put(63, [side * 62., y, 18.], [1.; 3], 0.);
        }
        put(63, [side * 19., 689., 18.], [1., 1., 1.12], 0.);
        put(
            61,
            [side * 16.12 * aperture, 690., 18.],
            [1.; 3],
            if side > 0. { 0. } else { PI },
        );
    }
    put(129, [0., 690., 59.8], [1.; 3], 0.);
    // A stepped lintel over the two leaves, with its own fixed crown.
    for i in 0..3 {
        let k = i as f32;
        put(
            21,
            [0., 690., 48. + 2.28 * k],
            [36. - 8. * k, 6.2 - k, 2.34],
            0.,
        );
    }
}

pub(crate) fn fill(s: &State, meshes: &mut [Vec<Item>]) {
    let distance = s.distance(arena::CENTRE);
    if distance > 470. {
        return;
    }
    let gate = s.gate as f32;
    let clock = s.time as f32 / 60.;
    let aperture = arena::aperture(gate);
    walls(aperture, |id, item| meshes[id].push(item));
    let mut put = |id: usize, at, scale, yaw, style| {
        meshes[id].push(Item::place(id, at, scale, yaw, style));
    };
    put(
        64,
        [0., 690., 59.8 + 0.53 * (clock * 1.4).sin()],
        [0.85; 3],
        clock * 0.27,
        0.,
    );
    for (y, scale, rate) in [(805., 1.38, 0.085), (798., 1.02, -0.14), (792., 0.71, 0.24)] {
        put(65, [0., y, 61.], [scale; 3], 0., rate);
    }
    if distance > 215. {
        return;
    }
    // Keystones conduct the rift into the orrery high above the fight.
    // Keep every suspended piece clear of the entire playable floor.
    let mut prev = None;
    for i in 0..=12 {
        let phase = TAU * (i % 12) as f32 / 12. + 0.19;
        let (a, b) = phase.sin_cos();
        let r = 49. + 4. * (phase * 4.).sin();
        let z = 57. + 6. * (phase * 5.).cos() + 2.3 * (clock * 0.89 + phase).sin();
        let point = [a * r, 752. + b * r, z];
        if i < 12 {
            let size = 0.92 + 0.41 * (phase * 3.).cos();
            meshes[64].push(Item::place(64, point, [size; 3], phase + clock * 0.25, 0.));
            meshes[31].push(Item::line(
                point,
                [point[0], point[1], z + 87.],
                0.22,
                0x72faff,
            ));
        }
        if let Some(from) = prev {
            meshes[31].push(Item::line(from, point, 0.145, 0xa8fbff));
        }
        prev = Some(point);
    }
    if !s.in_court() && gate < 22. {
        return;
    }
    if (49. ..105.).contains(&gate) {
        // A single comet from each bowl meets the eye just as the first
        // catch releases. Sweep in front of the projecting gate piers.
        let progress = arena::ease(gate, 49., 91.);
        let heat = arena::ease(gate, 49., 64.) * (1. - arena::ease(gate, 88., 105.));
        for side in [-1., 1.] {
            let path = |t: f32| {
                let arc = (t * PI).sin();
                [
                    27.5 * side * (1. - t),
                    686.64 - 4.5 * arc,
                    35.752 - 2.752 * t + 6.34 * arc,
                ]
            };
            for i in 0..13 {
                let r = i as f32 / 13.;
                let t = progress - 0.038 * i as f32;
                if t <= 0. {
                    break;
                }
                meshes[31].push(Item::line(
                    path(t),
                    path((t - 0.038).max(0.)),
                    heat * 0.279 * (1. - r),
                    if i < 4 { 0xe5ffff } else { 0x4cddff },
                ));
            }
        }
    }
    if (77. ..155.).contains(&gate) {
        // The paired contacts arc across the widening gap, twice with
        // the latch strikes, then break apart as the doors accelerate.
        let gap = aperture * 16.12 + 0.7;
        let power = arena::ease(gate, 77., 82.) * (1. - arena::ease(gate, 131., 155.));
        for side in [-1., 1.] {
            let mut last = [-gap, 686., 33.];
            for i in 1..=10 {
                let u = i as f32 * 0.1;
                let bend = (u * PI).sin();
                let ripple = (gate * 0.3 + side * u * 26.).sin();
                let next = [
                    (u * 2. - 1.) * gap,
                    686. - bend * gap * 0.18,
                    33. + side * bend * (0.27 + gap * (0.22 + ripple * 0.16)),
                ];
                meshes[31].push(Item::line(last, next, 0.185 * power, 0xffeb94));
                last = next;
            }
        }
    }
    if (237. ..324.).contains(&gate) {
        // Parallax over the molten rim, with the tallest tongues of
        // flame kept behind the silhouette as the iris rises.
        let open = arena::ease(gate, 237., 268.) * (1. - arena::ease(gate, 297., 324.));
        for i in 0..96 {
            let j = i as f32;
            let age = (j * 0.619 + gate * (0.018 + 0.009 * j.sin())).fract();
            let angle = j * 2.39996 + age * 0.36;
            let (sx, sy) = angle.sin_cos();
            let r = (15.5 + age * 3.8) * open;
            let height = (7. + sy * 5.5) * age * open;
            let k = (PI * age).sin() * open;
            meshes[66].push(Item::place(
                66,
                [r * sx, 757. + r * sy, 18. + height],
                [0.72 * k, 0.72 * k, k * (1.4 + sy)],
                angle,
                0.,
            ));
        }
    }
    // Incandescent chips rise from the broken seal, then the inner rings.
    let release = arena::ease(gate, 89., 161.) * (1. - arena::ease(gate, 209., 249.));
    for i in 0..168 {
        let j = i as f32;
        let a = j * 2.39996;
        let age = (j * 0.739 + clock * (0.129 + 0.064 * a.cos())).fract();
        let r = 13. + 43. * (j * 0.321).fract();
        let size = (0.17 + 0.22 * (a * 4.).cos().abs()) * (age * PI).sin();
        let mut point = [a.cos() * r + age * 3., 752. + a.sin() * r, 18. + age * 28.];
        if i < 62 && release > 0. {
            point = [
                a.cos() * (16. * aperture + age * 7.),
                686. - 9. * age,
                18. + age * release * 35.,
            ];
        }
        meshes[66].push(Item::place(66, point, [size; 3], a, 0.));
    }
}

/// Only the renderer's copy rides this rail. The saved approach, the two
/// door motors, and the time until the first attack still run on one clock.
pub(crate) fn camera(s: &mut State) {
    use arena::ease;
    if s.gate <= 22 || s.gate >= arena::HANDOFF - 5 {
        return;
    }
    let t = s.gate as f32;
    let align = 1. - ease(t, 22., 101.);
    let through = ease(t, 108., 214.);
    let rise = ease(t, 248., 302.);
    let arc = ease(t, 202., 293.);
    let back = ease(t, 303., 345.);
    let blend = |rail: f32, player: f32| rail + (player - rail) * back;
    // Descend to the latch, skim under the lintel, then bank left to
    // separate the crown from the stationary rings in the background.
    let court = 1. - ease(t, 40., 115.);
    let x = 4.2 * align - 7. * arc + 5.2 * court;
    let y = 654. - 2. * align + 80. * ease(t, 117., 306.) - 49. * court;
    let lift = 3.4 * align + 6.4 * rise + 31. * court;
    let aim_y = 690. + 67. * through;
    // Dip toward the summoning circle before the first prongs emerge.
    let dip = ease(t, 207., 254.) * (1. - ease(t, 271., 299.));
    let aim_z = 33.2 - 6. * through - 5.6 * dip + 9.1 * rise + 18.5 * court;
    let s = &mut s.runner;
    let p = &mut s.body;
    let distance = x.hypot(aim_y - y);
    s.yaw = blend((-x).atan2(aim_y - y), s.yaw);
    s.pitch = blend((aim_z - p.eye() - lift).atan2(distance), s.pitch);
    p.x = blend(x, p.x);
    p.y = blend(y, p.y);
    p.z += lift * (1. - back);
    p.roll += (0.078 * arc - 0.06 * align) * (1. - back);
    p.fov = blend(-0.255 + 0.13 * through - 0.22 * rise + 0.191 * court, p.fov);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_clears_the_seal_frames_the_king_and_returns_before_combat() {
        let mut run = State::run(16, 7);
        run.wave = 30;
        run.gate = 1;
        run.wait = 0;
        let mut previous: Option<State> = None;
        let mut passed = false;
        let mut close = false;
        for _ in 0..arena::HANDOFF {
            run.cross_gate();
            let mut frame = run;
            camera(&mut frame);
            if frame.gate <= 22 || frame.gate >= 345 {
                assert_eq!(frame, run);
            }
            if frame.gate <= 22 {
                continue;
            }
            let p = frame.body;
            if frame.gate == 53 {
                // The blackout has cleared. Include both crescents and the
                // threshold inside the 74-pixel cinematic bars.
                let mut lens = frame;
                lens.body.fov += 1.166 - f32::from(lens.prefs.fov).to_radians();
                for at in [[-11., 690., 87.4], [11., 690., 87.4], [0., 686., 18.]] {
                    let pixel = crate::render::project(&lens, 16. / 9., at).unwrap();
                    assert!(
                        (74. ..826.).contains(&pixel[1]),
                        "clipped eclipse or threshold at {pixel:?}"
                    );
                }
            }
            if (p.y - 690.).abs() < 3. {
                passed = true;
                assert!(arena::aperture(frame.gate as f32) > 0.90);
                assert!(p.x.abs() < 5.);
            }
            if p.y > 731. && p.x < -5. && p.eye() > 24. && frame.gate >= 292 {
                close = true;
                assert!(frame.body.fov < -0.2);
                let head = crate::render::project(&frame, 16. / 9., [0., 757., 39.]).unwrap();
                assert!((640. ..960.).contains(&head[0]) && (110. ..650.).contains(&head[1]));
            }
            if let Some(old) = previous {
                let q = old.body;
                assert!(p.eye() > 18.7);
                assert!((p.y - q.y).abs() < 1.9);
                assert!((p.x - q.x).abs() < 0.6);
                assert!((frame.yaw - old.yaw).abs() < 0.035);
                assert!((frame.pitch - old.pitch).abs() < 0.036);
                assert!((p.fov - q.fov).abs() < 0.03);
            }
            previous = Some(frame);
        }
        assert!(passed && close);
    }
}
