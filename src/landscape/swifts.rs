//! Coppercollars catch the rising air above town, dipping low over open
//! water. A route is an inclined oval whose north end rises with the draft.
//! The camera can cross it at grapple speed. Test each moving body at its
//! own position and leave a small clear bubble around the lens.
use super::*;
use crate::{arena::ease, State};
use exact_game_core::math::sqrt;

// Centre in world metres followed by the two horizontal radii. The smaller
// circuits fit underneath the suspended crossings and mooring lines.
pub(super) const ROUTES: &[[i16; 5]] = &[
    [-415, -62, 25, 43, 27], // Greenwash Ferry
    [-300, 69, 49, 43, 27],
    [-157, -80, 34, 33, 31],
    [32, 9, 22, 43, 27],
    [216, 15, 29, 43, 27],
    [396, 0, 19, 43, 27],
    [-10, 15, 8, 8, 7],
    [396, -9, 3, 11, 10],
    [-390, 236, 52, 33, 31], // Cloud-Reach
    [-193, 286, 55, 30, 18],
    [56, 280, 59, 43, 27],
    [254, 293, 53, 43, 27],
    [403, 230, 40, 16, 12],
    [-444, 278, 35, 7, 9],
    [60, 248, 42, 11, 7],
    [263, 323, 39, 8, 7],
    [-381, 495, 22, 43, 27], // Rust Ridge
    [-231, 456, 32, 43, 27],
    [-24, 562, 25, 33, 31],
    [114, 486, 6, 24, 21],
    [223, 496, 21, 43, 27],
    [391, 498, 20, 33, 31],
    [-336, 502, -4, 9, 8],
    [-421, 675, 36, 30, 18], // Titan Gate
    [-278, 769, 34, 30, 18],
    [-102, 693, 39, 43, 27],
    [132, 742, 40, 43, 27],
    [301, 668, 42, 33, 31],
    [423, 683, 26, 16, 12],
    [-304, 782, 22, 7, 11],
];

fn formation(i: usize, time: f32, mut emit: impl FnMut(Item)) {
    let [x, y, z, rx, ry] = ROUTES[i].map(f32::from);
    let sign = if i % 3 == 0 { -1. } else { 1. };
    let speed = 8.3 + (i * 13 % 7) as f32 * 0.41;
    let rate = sign * 2. * speed / (rx + ry);
    let step = 3.05 / rx.min(ry) + 0.046;
    let phase = i as f32 * 2.39996;
    let flock = if rx < 12. { 3 } else { 4 + i % 3 };
    for lane in 0..flock {
        let k = lane as f32;
        let lag = k * step * sign;
        let q = phase + k * 3.51;
        let (s, c) = sin_cos(phase + time * rate - lag);
        let (drift, bob) = sin_cos(time * 0.84 + q);
        let offset = drift * 0.87;
        let (w, h) = (rx + offset, ry + offset);
        let lift = ry * 0.30;
        let pos = [x + w * c, y + h * s, z + lift * s + 0.43 * k + 0.38 * bob];
        let vx = -w * rate * s + (0.87 * 0.84) * bob * c;
        let vy = h * rate * c + (0.87 * 0.84) * bob * s;
        let vz = lift * rate * c - (0.38 * 0.84) * drift;
        let flat = sqrt(vx * vx + vy * vy);
        let pitch = atan2(vz, flat);
        let bank = atan2(rate * rate * rate * w * h, 9.81 * flat);
        let scale = 0.86 + 0.01 * ((i * 3 + lane * 5) % 14) as f32;
        emit(Item::place(SWIFT, pos, [scale; 3], atan2(vx, vy), q).slope(bank, pitch));
    }
}

pub(crate) fn fill(
    s: &State,
    time: f32,
    out: &mut Vec<Item>,
    visible: &impl Fn(Item, f32) -> bool,
) {
    let p = s.eye();
    let reach = [115., 164., 201.][s.prefs.detail as usize];
    for (i, route) in ROUTES.iter().enumerate() {
        let [x, y, _, rx, ry] = route.map(f32::from);
        let r = rx.max(ry) + reach + 1.;
        if (x - p[0]).powi(2) + (y - p[1]).powi(2) > r * r {
            continue;
        }
        formation(i, time, |bird| {
            let (_, [u, v, h], ..) = bird.placement();
            let d2 = (u - p[0]).powi(2) + (v - p[1]).powi(2) + (h - p[2]).powi(2);
            if d2 > reach * reach || d2 < 4. || !visible(bird, 1.1) {
                return;
            }
            let d = sqrt(d2);
            let visible = ease(d, 2., 4.3) * (1. - ease(d, 0.76 * reach, reach));
            out.push(bird.coverage(visible));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swifts_follow_their_tangents_and_keep_their_wingspan() {
        for i in 0..ROUTES.len() {
            let sample = |t| {
                let mut items = Vec::new();
                formation(i, t, |bird| items.push(bird));
                items
            };
            let start = sample(0.);
            for frame in 1..=256 {
                let t = frame as f32 * 0.19;
                let before = sample(t - 1. / 60.);
                let after = sample(t + 1. / 60.);
                for (k, bird) in sample(t).iter().enumerate() {
                    let (_, _, size, yaw) = bird.placement();
                    assert_eq!(size, start[k].placement().2, "swelling on route {i}");
                    let [bank, pitch] = bird.grade();
                    let (s, c) = sin_cos(yaw);
                    let (lift, flat) = sin_cos(pitch);
                    let [u, v, h] = before[k].placement().1;
                    let [x, y, z] = after[k].placement().1;
                    let (dx, dy, dz) = (x - u, y - v, z - h);
                    let travel = sqrt(dx * dx + dy * dy + dz * dz);
                    assert!(travel > 0.1 && travel < 0.55);
                    assert!(bank.abs() < 1.28 && pitch.abs() < 0.57);
                    let forward = (dx * s + dy * c) * flat + dz * lift;
                    assert!(forward > 0.999 * travel, "off course on {i} lane {k}");
                }
            }
        }
    }
}
