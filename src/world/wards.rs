//! Street frontages surveyed in metres, ordered from the water to the Court.
//! Each house has a collision roof, wall-run faces and a dry threshold. Its
//! foundation continues down the hill, without grading the roads around it.
use super::{ground, Block, DECK};

pub(crate) const FIRST: u8 = DECK + 1;
const H: u8 = 0; // Two-storey house
const T: u8 = 1; // Narrow watch house
const F: u8 = 2; // District works
const S: u8 = 3; // Street shop
const SOUTH: u8 = 0;
const WEST: u8 = 1;
const NORTH: u8 = 2;
const EAST: u8 = 3;

type Site = (u8, i16, i16, u8);
pub(crate) struct Neighborhood {
    pub name: &'static str,
    sites: &'static [Site],
}

// Preserve the order of the survey. It also determines the placement
// order in the terrain grade and the collision index.
pub(crate) const NEIGHBORHOODS: &[Neighborhood] = &[
    Neighborhood {
        name: "GREENWASH FERRY",
        sites: &[
            (F, -442, -38, EAST),
            (T, -377, -41, WEST),
            (H, -431, -13, WEST),
            (S, -409, -86, NORTH),
            (H, -455, -55, EAST),
            (H, -357, -45, WEST),
            (T, -433, 8, WEST),
        ],
    },
    Neighborhood {
        name: "THE CATCH",
        sites: &[
            (T, -270, 101, SOUTH),
            (H, -237, 125, SOUTH),
            (F, -325, 74, EAST),
            (S, -287, 58, NORTH),
            (H, -309, 54, EAST),
            (S, -332, 45, EAST),
            (T, -350, 70, EAST),
            (T, -210, 125, SOUTH),
            (H, -376, 70, EAST),
        ],
    },
    Neighborhood {
        name: "SALT STAIR",
        sites: &[
            (H, -203, -67, EAST),
            (F, -139, -76, NORTH),
            (T, -167, -123, NORTH),
            (H, -119, -26, WEST),
            (S, -102, -89, WEST),
            (S, -141, -102, NORTH),
        ],
    },
    Neighborhood {
        name: "THE BATH EXCHANGE",
        sites: &[
            (H, 13, 31, SOUTH),
            (T, -46, 10, EAST),
            (F, 39, 67, SOUTH),
            (H, -65, -3, EAST),
            (T, 14, 62, WEST),
            (S, 41, 10, WEST),
            (S, -30, 16, EAST),
            (H, 52, 40, WEST),
            (T, 13, 39, EAST),
            (S, -65, 18, EAST),
            (H, 18, 53, WEST),
            (T, 67, 40, WEST),
        ],
    },
    Neighborhood {
        name: "EAST CISTERN",
        sites: &[
            (F, 215, 23, EAST),
            (T, 216, 37, EAST),
            (S, 215, 3, NORTH),
            (H, 268, 63, WEST),
            (H, 286, 31, WEST),
            (T, 264, 72, WEST),
        ],
    },
    Neighborhood {
        name: "THE GREENS",
        sites: &[
            (T, 423, 0, SOUTH),
            (H, 359, 26, EAST),
            (F, 425, -34, NORTH),
            (S, 385, -49, NORTH),
            (S, 420, 13, WEST),
            (S, 361, 42, EAST),
        ],
    },
    Neighborhood {
        name: "WEATHERVANE",
        sites: &[
            (T, -360, 275, SOUTH),
            (H, -421, 249, EAST),
            (T, -359, 217, WEST),
            (S, -432, 229, EAST),
            (H, -351, 271, SOUTH),
            (T, -419, 240, EAST),
        ],
    },
    Neighborhood {
        name: "KITE MARKET",
        sites: &[
            (H, -207, 312, EAST),
            (S, -203, 263, NORTH),
            (H, -124, 283, NORTH),
            (T, -220, 318, NORTH),
            (T, -258, 251, EAST),
            (T, -103, 279, NORTH),
            (H, -269, 320, SOUTH),
            (H, -258, 260, EAST),
        ],
    },
    Neighborhood {
        name: "CROW'S NEST",
        sites: &[
            (H, 23, 276, EAST),
            (F, 46, 297, SOUTH),
            (S, 97, 227, WEST),
            (T, 110, 263, WEST),
            (H, 22, 231, NORTH),
            (T, 63, 174, NORTH),
            (S, 46, 312, SOUTH),
            (T, 38, 235, NORTH),
        ],
    },
    Neighborhood {
        name: "STORM PORT",
        sites: &[
            (H, 310, 317, SOUTH),
            (F, 256, 286, NORTH),
            (T, 241, 328, EAST),
            (H, 353, 280, WEST),
            (S, 321, 304, NORTH),
            (H, 242, 288, EAST),
            (S, 242, 316, EAST),
            (T, 319, 317, SOUTH),
            (H, 221, 328, EAST),
            (T, 351, 301, WEST),
            (T, 242, 279, EAST),
        ],
    },
    Neighborhood {
        name: "CAPE RIBBON",
        sites: &[
            (T, 401, 289, SOUTH),
            (F, 441, 257, WEST),
            (H, 374, 239, EAST),
            (S, 418, 212, NORTH),
            (H, 410, 291, SOUTH),
            (T, 374, 230, EAST),
        ],
    },
    Neighborhood {
        name: "BELLOWS",
        sites: &[
            (H, -405, 471, EAST),
            (S, -355, 499, WEST),
            (T, -366, 533, SOUTH),
            (H, -409, 510, EAST),
            (T, -316, 476, NORTH),
            (S, -316, 459, WEST),
            (H, -434, 458, EAST),
            (H, -370, 559, SOUTH),
            (T, -405, 537, EAST),
            (T, -436, 449, EAST),
        ],
    },
    Neighborhood {
        name: "SWITCHBACK",
        sites: &[
            (F, -220, 501, SOUTH),
            (S, -256, 511, EAST),
            (T, -241, 452, NORTH),
            (T, -183, 435, NORTH),
            (H, -223, 452, NORTH),
            (S, -236, 499, SOUTH),
            (H, -260, 502, EAST),
        ],
    },
    Neighborhood {
        name: "SHIFT CHANGE",
        sites: &[
            (H, -31, 534, WEST),
            (F, -73, 577, SOUTH),
            (T, -59, 573, EAST),
            (H, -66, 542, EAST),
            (S, -26, 571, SOUTH),
            (T, -31, 543, WEST),
            (S, -73, 596, SOUTH),
            (H, -59, 564, EAST),
        ],
    },
    Neighborhood {
        name: "WASTE HEAT",
        sites: &[
            (F, 119, 449, WEST),
            (H, 79, 483, SOUTH),
            (T, 70, 455, NORTH),
            (H, 117, 429, WEST),
            (S, 95, 478, WEST),
            (S, 134, 453, WEST),
        ],
    },
    Neighborhood {
        name: "SLUICE YARD",
        sites: &[
            (H, 213, 533, EAST),
            (S, 225, 467, NORTH),
            (F, 277, 504, WEST),
            (H, 236, 561, WEST),
            (T, 178, 454, EAST),
            (T, 168, 500, EAST),
            (S, 203, 464, NORTH),
            (T, 236, 570, WEST),
            (H, 164, 509, EAST),
        ],
    },
    Neighborhood {
        name: "THE SIDING",
        sites: &[
            (H, 362, 467, EAST),
            (T, 415, 528, WEST),
            (H, 360, 506, EAST),
            (F, 438, 479, WEST),
            (S, 407, 539, SOUTH),
            (T, 347, 467, EAST),
            (H, 411, 501, WEST),
        ],
    },
    Neighborhood {
        name: "SUMMER STAIR",
        sites: &[
            (F, -426, 670, EAST),
            (T, -387, 726, SOUTH),
            (S, -423, 656, NORTH),
            (H, -458, 659, EAST),
            (H, -387, 658, WEST),
            (H, -396, 728, SOUTH),
            (T, -385, 631, WEST),
        ],
    },
    Neighborhood {
        name: "VESPER",
        sites: &[
            (T, -254, 778, SOUTH),
            (H, -263, 728, NORTH),
            (S, -270, 788, SOUTH),
            (H, -227, 775, WEST),
            (T, -289, 722, EAST),
            (S, -308, 747, EAST),
            (H, -245, 774, SOUTH),
            (T, -272, 728, NORTH),
        ],
    },
    Neighborhood {
        name: "WESTERN VIGIL",
        sites: &[
            (F, -123, 656, EAST),
            (T, -135, 724, EAST),
            (H, -80, 722, WEST),
            (S, -142, 703, EAST),
            (H, -118, 751, SOUTH),
            (S, -121, 640, EAST),
            (T, -80, 731, WEST),
        ],
    },
    Neighborhood {
        name: "EASTERN VIGIL",
        sites: &[
            (F, 144, 677, WEST),
            (H, 100, 691, EAST),
            (T, 153, 729, NORTH),
            (S, 129, 716, WEST),
            (H, 128, 738, SOUTH),
            (T, 137, 734, SOUTH),
        ],
    },
    Neighborhood {
        name: "THE PILGRIMAGE",
        sites: &[
            (T, 290, 664, NORTH),
            (H, 313, 693, WEST),
            (S, 230, 649, NORTH),
            (T, 260, 731, SOUTH),
            (H, 305, 724, WEST),
            (S, 325, 662, WEST),
            (T, 303, 715, WEST),
        ],
    },
    Neighborhood {
        name: "MOONWELL",
        sites: &[
            (T, 405, 737, SOUTH),
            (H, 392, 695, EAST),
            (T, 388, 686, EAST),
        ],
    },
];

fn sites() -> impl Iterator<Item = &'static Site> {
    NEIGHBORHOODS.iter().flat_map(|area| area.sites)
}

// Assign the streets between houses to the closest address on their
// side of the district boundary. Sign faces and the map agree on ties.
pub(crate) fn neighborhood(x: f32, y: f32) -> usize {
    closest_address(x, y).1
}

/// Squared distance and neighborhood index of the closest local building.
pub(crate) fn closest_address(x: f32, y: f32) -> (f32, usize) {
    let district = super::sector(x, y);
    let mut nearest = (f32::INFINITY, 0);
    for (i, n) in NEIGHBORHOODS.iter().enumerate() {
        let (_, u, v, _) = n.sites[0];
        if super::sector(f32::from(u), f32::from(v)) != district {
            continue;
        }
        for &(_, a, b, _) in n.sites {
            let d = (x - f32::from(a)).powi(2) + (y - f32::from(b)).powi(2);
            if d < nearest.0 {
                nearest = (d, i);
            }
        }
    }
    nearest
}

// Full-size thresholds, doorways and roof landings in art/wards.py.
// Yaw turns clockwise in quarter turns from a south-facing entrance.
pub(crate) fn plan(b: &Block) -> (usize, u8, f32) {
    let shape = (b.kind - FIRST) / 4;
    let direction = (b.kind - FIRST) % 4;
    (shape as usize, direction, b.top - DIMS[shape as usize][2])
}

const DIMS: [[f32; 3]; 4] = [[5., 4., 9.], [4., 4., 12.], [5., 5., 21.], [3.5, 2.5, 4.5]];

const NORMALS: [[f32; 2]; 4] = [[0., -1.], [-1., 0.], [0., 1.], [1., 0.]];

// Grade the doorstep on the very triangles used by physics. Blend back
// within two grid cells and leave the retaining lip of each pool alone.
pub(super) fn grade(grid: &mut [f32]) {
    use super::{interpolate, smooth, SOUTH as Y0, STEP, VERTS, WEST as X0};
    // Adjoining row houses share a level stoop. Average the original
    // surface before moving any vertices so the last house has no priority.
    let steps: Vec<_> = sites()
        .map(|&(kind, x, y, side)| {
            let [dx, dy] = NORMALS[side as usize];
            let front = DIMS[kind as usize][1] + 1.;
            let x = f32::from(x) + front * dx;
            let y = f32::from(y) + front * dy;
            let level = interpolate(grid, x, y);
            (x, y, dx, dy, level)
        })
        .collect();
    for &(x, y, dx, dy, _) in &steps {
        let mut sum = 0.;
        let mut n = 0.;
        for &(a, b, _, _, z) in &steps {
            if (x - a) * (x - a) + (y - b) * (y - b) <= 12. * 12. {
                sum += z;
                n += 1.;
            }
        }
        let level = sum / n;
        let i = ((x - X0) / STEP) as usize;
        let j = ((y - Y0) / STEP) as usize;
        for row in j - 2..=(j + 3).min(VERTS - 1) {
            for col in i - 2..=(i + 3).min(VERTS - 1) {
                let u = X0 + col as f32 * STEP;
                let v = Y0 + row as f32 * STEP;
                let cross = ((u - x) * dy - (v - y) * dx).abs();
                let along = ((u - x) * dx + (v - y) * dy).abs();
                let w = 1. - smooth(0., 3.2, (cross - 6.).max(along - 3.3));
                if w > 0. && !super::in_pool(u, v, 0.01) && !super::reserved(u, v, 1.) {
                    let point = &mut grid[row * VERTS + col];
                    *point += (level - *point) * w;
                }
            }
        }
    }
}

pub(super) fn build(blocks: &mut Vec<Block>) {
    for &(shape, x, y, side) in sites() {
        let (x, y) = (f32::from(x), f32::from(y));
        let [w, d, h] = DIMS[shape as usize];
        let half = if side % 2 == 0 { [w, d] } else { [d, w] };
        let [u, v] = NORMALS[side as usize];
        let sill = ground(x + u * (d + 1.), y + v * (d + 1.)) + 0.12;
        let mut b = Block::new(
            FIRST + shape * 4 + side,
            [x, y],
            half,
            sill + h - ground(x, y),
        );
        b.top = sill + h;
        blocks.push(b);
    }
}

#[test]
fn front_steps_meet_the_street_without_burying_the_doorway() {
    let mut errors = Vec::new();
    for b in super::blocks().iter().filter(|b| b.kind >= FIRST) {
        let (shape, side, sill) = plan(b);
        let [dx, dy] = NORMALS[side as usize];
        for across in -7..=7 {
            let u = across as f32 * 0.45;
            let v = DIMS[shape][1] + 0.66;
            let x = b.x + v * dx - u * dy;
            let y = b.y + v * dy + u * dx;
            let step = sill - ground(x, y);
            if !(-0.07..0.37).contains(&step) {
                errors.push((b.x, b.y, x, y, step));
            }
        }
    }
    assert!(errors.is_empty(), "misaligned steps {errors:?}");
}

#[test]
fn all_eight_crossroads_have_their_own_local_name() {
    let names = super::STARTS.map(|[x, y]| NEIGHBORHOODS[neighborhood(x, y)].name);
    assert_eq!(
        names,
        [
            "THE BATH EXCHANGE",
            "THE CATCH",
            "STORM PORT",
            "KITE MARKET",
            "BELLOWS",
            "SLUICE YARD",
            "VESPER",
            "THE PILGRIMAGE"
        ]
    );
}

#[test]
fn every_address_is_in_its_signed_neighborhood() {
    assert_eq!(sites().count(), 170);
    for (i, n) in NEIGHBORHOODS.iter().enumerate() {
        for &(_, a, b, _) in n.sites {
            assert_eq!(
                neighborhood(f32::from(a), f32::from(b)),
                i,
                "{} at {a},{b}",
                n.name
            );
        }
    }
}
