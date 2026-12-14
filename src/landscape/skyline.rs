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
    (GLACIER, 909., 0.72, 0.8),
];
const NORTH: &[Profile] = &[
    (GLACIER, -584., 0.85, 0.65),
    (GLACIER, -462., 1.26, 1.1),
    (FIN, -340., 0.83, 0.73),
    (GLACIER, -227., 0.76, 1.43),
    (GLACIER, -106., 1.06, 0.59),
    (GLACIER, 26., 1.07, 0.7),
    (FIN, 146., 0.92, 1.18),
    (GLACIER, 254., 1.21, 1.36),
    (GLACIER, 398., 1.05, 0.94),
    (FIN, 511., 1.26, 1.31),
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
    (GLACIER, 897., 1.06, 1.28),
];

impl Scenery {
    pub(super) fn skyline(&mut self, rand: &mut impl FnMut() -> f32) {
        for (profile, angle) in [
            (SOUTH, PI),
            (EAST, FRAC_PI_2),
            (NORTH, 0.),
            (WEST, -FRAC_PI_2),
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
            // The low middle ridge and the snow line do not share a
            // rhythm with the nearer outcrops, even on opposite sides.
            for i in 0..21 {
                let range = if i % 2 == 0 { 773. } else { 982. };
                let along = i as f32 * 98. - 980. + rand() * 67.;
                let at = position(
                    if angle.abs() == FRAC_PI_2 {
                        along + 360.
                    } else {
                        along
                    },
                    range + rand() * 106.,
                );
                let turn = angle + rand() * 1.5;
                let w = 135. + rand() * 129.;
                if i % 2 == 0 {
                    let id = if sector(at[0], at[1]) % 2 == 0 {
                        MESA
                    } else {
                        PEAKS
                    };
                    self.put(id, at, [w, w * 0.61, 63. + rand() * 77.], turn, 2410.);
                } else {
                    let high = (along * 0.0058 + angle * 3.1).sin() * 81.;
                    let h = if (angle == PI && (along + 97.).abs() < 203.)
                        || (angle == FRAC_PI_2 && (along + 92.).abs() < 220.)
                    {
                        0.61
                    } else {
                        (189. + high + rand() * 84.) / 166.
                    };
                    self.put(GLACIER, at, [1.56 + rand() * 0.675, 1.57, h], turn, 2410.);
                }
            }
        }
    }
}
