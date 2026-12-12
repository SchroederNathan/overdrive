//! The threshold, sliding seal and suspended machinery of the Hollow Court.
//! Everything is driven by the saved clocks, including both stages of the lock.
use crate::{arena, render::Item, State};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub(crate) fn fill(s: &State, meshes: &mut [Vec<Item>]) {
    let distance = s.distance(arena::CENTRE);
    if distance > 470. {
        return;
    }
    let gate = s.gate as f32;
    let clock = s.time as f32 / 60.;
    let aperture = arena::aperture(gate);
    let mut put = |id: usize, at, scale, yaw, style| {
        meshes[id].push(Item::place(id, at, scale, yaw, style));
    };
    for offset in [-46.5, -15.5, 15.5, 46.5] {
        put(62, [offset, 814., 18.], [1.; 3], 0., 0.);
        for x in [-62., 62.] {
            put(62, [x, 752. + offset, 18.], [1.; 3], FRAC_PI_2, 0.);
        }
    }
    for side in [-1., 1.] {
        for x in [27.5, 50.5] {
            put(62, [side * x, 690., 18.], [23. / 31., 1., 1.], 0., 0.);
        }
        for y in [690., 752., 814.] {
            put(63, [side * 62., y, 18.], [1.; 3], 0., 0.);
        }
        put(63, [side * 19., 689., 18.], [1., 1., 1.12], 0., 0.);
        put(
            61,
            [side * 16.12 * aperture, 690., 18.],
            [1.; 3],
            if side > 0. { 0. } else { PI },
            0.,
        );
    }
    // A stepped lintel over the two leaves, with its own fixed crown.
    for i in 0..3 {
        let k = i as f32;
        put(
            21,
            [0., 690., 48. + 2.28 * k],
            [36. - 8. * k, 6.2 - k, 2.34],
            0.,
            0.,
        );
    }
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
