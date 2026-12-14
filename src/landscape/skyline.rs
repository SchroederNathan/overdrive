//! A near rim with readable landmarks and a more distant mountain range.
//! Each work is unique. A player looking through the aqueduct faces south,
//! and the hanging clock stands over the east end of Cloud Reach.
use super::*;
use std::f32::consts::{FRAC_PI_2, PI};

const ORCHARD: usize = RIDGES;
const FIN: usize = RIDGES + 1;
const FLUTES: usize = RIDGES + 2;
const GLACIER: usize = RIDGES + 3;
const HIGH_LINE: usize = RIDGES + 4;
const CLOCK: usize = RIDGES + 5;

// Position along an edge, cross section and relief. Lower outcrops on
// each side of a landmark leave open sky behind the crown and trestles.
type Profile = (usize, f32, f32, f32);
const SOUTH: &[Profile] = &[
    (FIN, -580., 0.92, 0.81),
    (ORCHARD, -460., 1.14, 1.12),
    (FLUTES, -336., 0.82, 0.62),
    (HIGH_LINE, -97., 1.23, 1.23),
    (FLUTES, 128., 0.89, 0.83),
    (FIN, 235., 1.16, 1.28),
    (ORCHARD, 369., 0.83, 0.72),
    (FIN, 462., 0.65, 0.86),
    (ORCHARD, 563., 1.02, 1.3),
];
const EAST: &[Profile] = &[
    (FIN, -100., 1.13, 1.17),
    (ORCHARD, 37., 1.18, 0.92),
    (CLOCK, 268., 1.04, 1.04),
    (FLUTES, 460., 0.86, 0.75),
    (FLUTES, 569., 1.11, 1.24),
    (FIN, 680., 0.96, 0.91),
    (GLACIER, 781., 1.2, 1.39),
    (PEAKS, 909., 0.91, 0.83),
];
const NORTH: &[Profile] = &[
    (PEAKS, -573., 1.12, 0.74),
    (GLACIER, -462., 1.26, 1.1),
    (MESA, -360., 0.72, 0.9),
    (GLACIER, -212., 0.71, 1.33),
    (PEAKS, -106., 0.88, 0.59),
    (FIN, 26., 0.91, 0.62),
    (FIN, 146., 0.92, 1.18),
    (GLACIER, 254., 1.21, 1.36),
    (PEAKS, 387., 1.33, 0.79),
    (MESA, 523., 0.99, 1.05),
];
const WEST: &[Profile] = &[
    (ORCHARD, -105., 1., 0.9),
    (FIN, 12., 1.2, 1.35),
    (ORCHARD, 147., 1.08, 0.9),
    (FIN, 266., 1.15, 1.31),
    (FIN, 376., 0.86, 0.73),
    (FLUTES, 461., 0.71, 1.14),
    (FLUTES, 548., 0.97, 0.87),
    (FLUTES, 642., 0.74, 1.41),
    (GLACIER, 771., 1.11, 0.94),
    (PEAKS, 897., 1.21, 1.18),
];

// The second and third horizons are broad enough to read through the fog.
// Survey along the rim from west to east or south to north, in metres.
// Leave saddles behind the broken high line, the sun clock and the Court.
type Summit = (usize, i16, i16, i16, i16, i16); // form, offset, distance, width, height, yaw°
const DELTA: &[Summit] = &[
    (PEAKS, -882, 916, 632, 134, -18),
    (GLACIER, -682, 1084, 562, 249, 8),
    (MESA, -532, 828, 366, 98, 33),
    (PEAKS, -272, 1008, 463, 168, -13),
    (MESA, 10, 841, 300, 73, -19),
    (GLACIER, 278, 1078, 643, 197, -27),
    (PEAKS, 463, 881, 497, 133, 13),
    (MESA, 682, 942, 475, 184, -12),
    (GLACIER, 914, 1097, 461, 246, 23),
];
const SUNRISE: &[Summit] = &[
    (MESA, -886, 938, 422, 176, -18),
    (PEAKS, -624, 1045, 782, 182, -15),
    (GLACIER, -378, 1121, 549, 255, 17),
    (PEAKS, -142, 835, 602, 96, 22),
    (MESA, 47, 912, 293, 111, 12),
    (GLACIER, 322, 1063, 437, 206, -14),
    (MESA, 418, 854, 407, 147, 37),
    (PEAKS, 702, 1072, 677, 261, 8),
    (GLACIER, 887, 1101, 513, 177, -26),
];
const ECLIPSE: &[Summit] = &[
    (MESA, -856, 825, 417, 106, 17),
    (GLACIER, -685, 1061, 647, 219, -22),
    (PEAKS, -449, 866, 507, 165, 12),
    (GLACIER, -258, 1104, 467, 291, 32),
    (PEAKS, -28, 912, 551, 118, -7),
    (MESA, 173, 843, 385, 112, -22),
    (GLACIER, 366, 1090, 526, 223, -19),
    (PEAKS, 608, 968, 520, 199, 38),
    (GLACIER, 856, 1052, 586, 276, 6),
];
const SUNSET: &[Summit] = &[
    (GLACIER, -891, 1001, 601, 236, 24),
    (PEAKS, -659, 912, 589, 187, -11),
    (MESA, -468, 853, 488, 118, 24),
    (GLACIER, -255, 1076, 662, 212, -27),
    (PEAKS, -51, 903, 643, 123, 8),
    (MESA, 87, 887, 474, 208, 8),
    (PEAKS, 334, 1092, 644, 181, -21),
    (GLACIER, 604, 976, 568, 237, -9),
    (MESA, 829, 893, 412, 126, 32),
];

// The original Basin meshes have unit height. Frostfall in Skyline
// uses the full width and elevation of the cirque in metres.
fn span(id: usize) -> f32 {
    match id {
        MESA => 2.4,
        PEAKS => 3.39,
        _ => 242.,
    }
}

impl Scenery {
    pub(super) fn skyline(&mut self, rand: &mut impl FnMut() -> f32) {
        for (profile, divide, angle) in [
            (SOUTH, DELTA, PI),
            (EAST, SUNRISE, FRAC_PI_2),
            (NORTH, ECLIPSE, 0.),
            (WEST, SUNSET, -FRAC_PI_2),
        ] {
            let position = |u, r| match angle {
                PI => [u, 360. - r, -18.],
                0. => [u, 360. + r, -18.],
                _ => [r * angle.signum(), u, -18.],
            };
            for &(id, u, width, h) in profile {
                let hero = matches!(id, HIGH_LINE | CLOCK);
                let turn = if hero {
                    0.
                } else {
                    (rand() - 0.5) * 0.85 + if rand() < 0.5 { PI } else { 0. }
                };
                let (width, h) = match id {
                    MESA | PEAKS => (width * 242. / span(id), h * 147.),
                    _ => (width, h),
                };
                let size = [width, if hero { width } else { width * 0.82 }, h];
                // Project the rotated mesh onto the local inward normal.
                let (s, c) = sin_cos(turn);
                let inward = archive::field()
                    .nth(id)
                    .unwrap()
                    .points()
                    .chunks_exact(16)
                    .map(|v| {
                        let x = f32::from_le_bytes(v[..4].try_into().unwrap());
                        let y = f32::from_le_bytes(v[4..8].try_into().unwrap());
                        s * size[0] * x - c * size[1] * y
                    })
                    .fold(0., f32::max);
                let at = position(u, 536. + inward + rand() * 49.);
                self.put(id, at, size, angle + turn, 2300.);
            }
            for &(id, along, r, width, height, yaw) in divide {
                let offset = f32::from(along) + if angle.abs() == FRAC_PI_2 { 360. } else { 0. };
                let at = position(offset, f32::from(r));
                let w = f32::from(width) / span(id);
                let h = f32::from(height) / if id == GLACIER { 147. } else { 1. };
                let size = [w, w * 0.81, h];
                self.put(id, at, size, angle + f32::from(yaw).to_radians(), 2410.);
            }
        }
    }
}
