//! The dry side of a working spillway vents pressure up the rock.
//! Each turbine is seated on a level shelf four metres behind the wall.
use super::*;

const SITES: [usize; 12] = [0, 1, 3, 4, 5, 7, 9, 10, 11, 12, 13, 14];

#[derive(Clone, Copy)]
pub(crate) struct Lift {
    pub plate: [f32; 3],
    pub lip: f32,
}

pub(crate) fn active(site: usize) -> bool {
    SITES.contains(&site)
}

fn station(site: usize) -> [f32; 2] {
    let [x, y] = FALLS[site];
    [x, y + 16.]
}

// At the ore tram the quarry walls originally covered the last few
// strides. Cut back the inside face, keeping the outer edge, foundation,
// roof height and its load intact. Do it after surveying all the plots
// so this local cut can't relocate the rest of the town.
pub(super) fn cut_approaches(blocks: &mut [Block]) {
    for [x, y] in SITES.map(station) {
        for b in blocks.iter_mut().filter(|b| {
            b.kind == ROCK && b.y - b.hy < y + 14. && b.y + b.hy > y && (b.x - x).abs() < b.hx + 3.8
        }) {
            let trim = (b.hx + 3.8 - (b.x - x).abs()) * 0.5;
            assert!(
                b.hx > trim + 1.,
                "narrow pier; fix: move the quarry wall off the lift approach"
            );
            b.hx -= trim;
            b.x += trim.copysign(b.x - x);
        }
    }
}

// Room for the two pump housings and a straight run from the service road.
pub(crate) fn aprons() -> impl Iterator<Item = ([f32; 2], [f32; 2])> {
    SITES
        .into_iter()
        .map(station)
        .flat_map(|[x, y]| [([x, y - 1.], [4., 3.]), ([x, y + 6.], [1.74, 4.16])])
}

pub(crate) fn on_approach(x: f32, y: f32, r: f32) -> bool {
    aprons().any(|([u, v], [w, d])| (x - u).abs() < w + r && (y - v).abs() < d + r)
}

pub(super) fn grade(grid: &mut [f32]) {
    for [x, y] in SITES.map(station) {
        let column = ((x - WEST) / STEP) as usize;
        let row = ((y - SOUTH) / STEP) as usize;
        let level = grid[row * VERTS + column];
        // Fit the whole rotor between grid vertices. Touch neither the
        // wet side nor the point from which the headwall takes its height.
        for j in row - 1..=row + 2 {
            for i in column - 2..=column + 2 {
                let weight = if i.abs_diff(column) == 2 || j == row + 2 {
                    0.42
                } else {
                    1.
                };
                let z = &mut grid[j * VERTS + i];
                *z += (level - *z) * weight;
            }
        }
    }
}

pub(crate) fn lifts() -> &'static [Lift] {
    static DATA: OnceLock<[Lift; SITES.len()]> = OnceLock::new();
    DATA.get_or_init(|| {
        SITES.map(|site| {
            let [x, y] = station(site);
            Lift {
                plate: [x, y, ground(x, y)],
                lip: foundation(x, y - 10.),
            }
        })
    })
}
