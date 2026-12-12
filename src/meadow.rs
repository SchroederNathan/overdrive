//! A moving window of deterministic vegetation. Tile contents depend on
//! world coordinates alone. The cache belongs to presentation, never saves.
use crate::{motion::Motion, render::Item, world};
use exact_game_core::math::{floor, sin, sqrt};
use std::cell::RefCell;

const GRASS: usize = 42;
const FLOWERS: usize = 43;
const FERN: usize = 44;
const TREE: usize = 45;
const FIELD: usize = 46;
const SHRUB: usize = 47;
const STONE: usize = 24;
const LIMIT: usize = 1860;
const LANDMARK_TREE: f32 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Plant {
    id: usize,
    at: [f32; 3],
    size: [f32; 3],
    yaw: f32,
    style: f32,
    slope: [f32; 2],
}

fn spine(y: f32) -> f32 {
    -116. * ((y - 82.) / 208.).clamp(0., 1.) + 212. * ((y - 290.) / 224.).clamp(0., 1.)
        - 104. * ((y - 514.) / 234.).clamp(0., 1.)
}

/// Signed distance across the trail from its edge, negative on dirt. Kept
/// in step with the ground material so the grass starts at the painted bank.
pub(crate) fn path(x: f32, y: f32) -> f32 {
    let center = spine(y) + 1.4 * sin(0.075 * y) - 0.65 * sin(0.176 * y);
    (x - center).abs() - (1.75 + 0.22 * sin(0.223 * y) + 0.13 * sin(0.53 * y))
}

struct Seeds(u32);
impl Seeds {
    fn at(i: i32, j: i32, layer: u32) -> Self {
        let h = (i as u32).wrapping_mul(0x51ed270b) ^ (j as u32).wrapping_mul(0x68bc21eb) ^ layer;
        let h = (h ^ (h >> 16)).wrapping_mul(0x7feb352d);
        Self((h ^ (h >> 15)).wrapping_mul(0x846ca68b))
    }
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / 16_777_216.
    }
}

fn shoreline(x: f32, y: f32) -> bool {
    world::FALLS
        .iter()
        .any(|[u, v]| (x - u).abs() < 32. && y > *v - 86. && y < *v + 3.)
        && [(2., 0.), (-2., 0.), (0., 2.), (0., -2.)]
            .into_iter()
            .any(|(dx, dy)| world::water(x + dx, y + dy).is_some())
}

fn populate(out: &mut Vec<Plant>, id: usize, x: f32, y: f32, growth: f32, mut seed: Seeds) {
    let edge = path(x, y);
    let tree = id == TREE;
    if edge < 0.16
        || (tree && (edge <= 2.8 || (x - spine(y)).abs() < 4.7))
        || x.abs() > 500.
        || !(-140. ..=860.).contains(&y)
    {
        return;
    }
    let z = world::ground(x, y);
    let pad = if tree { 4. } else { 1.53 };
    if world::pads()
        .iter()
        .any(|&[px, py, _]| (x - px).abs() < pad && (y - py).abs() < pad)
        || world::GOALS.iter().any(|&[px, py]| {
            let r = if tree { 11. } else { 1.5 };
            (x - px).abs() < r && (y - py).abs() < r
        })
        || world::CHESTS.iter().any(|&[px, py]| {
            let r = if tree { 3. } else { 0.86 };
            (x - px).abs() < r && (y - py).abs() < r
        })
        || world::water(x, y).is_some()
    {
        return;
    }
    let clearance = if tree { 1.1 } else { 0.04 };
    let mut cliff = false;
    for b in world::nearby(x, y, 1.9) {
        if (x - b.x).abs() < b.hx + clearance && (y - b.y).abs() < b.hy + clearance {
            return;
        }
        cliff |= matches!(b.kind, 0 | 3 | 4);
    }
    let wet = shoreline(x, y);
    let sector = if wet { 0 } else { world::sector(x, y) };
    let patch = 0.84 + 0.13 * sin(0.43 * x + 0.37 * y) + 0.09 * sin(0.69 * y - 0.8 * x);
    let lush = if wet || edge < 2.1 || cliff {
        1.
    } else {
        patch
    };
    let density = match id {
        TREE => [0.7, 0.47, 0.08, 0.2][sector],
        STONE => {
            if cliff || wet {
                0.95
            } else {
                0.11
            }
        }
        SHRUB => [0.72, 0.58, 0.11, 0.32][sector],
        _ => [1., 0.87, 0.23, 0.46][sector],
    };
    if seed.next() > density * lush && growth != LANDMARK_TREE {
        return;
    }

    let size = growth.min(1.45) * (0.83 + seed.next() * 0.42);
    let radius = match id {
        GRASS => 0.82,
        FIELD => 1.60,
        SHRUB => 0.77,
        FERN => 0.5,
        FLOWERS => 0.31,
        TREE => 0.27,
        _ => 0.52,
    };
    let size = size.min((edge + 0.32) / radius);
    let r = (size * radius).max(0.2);
    let dx = world::ground(x + r, y);
    let nx = world::ground(x - r, y);
    let dy = world::ground(x, y + r);
    let ny = world::ground(x, y - r);
    let slope = [(dx - nx) / (2. * r), (dy - ny) / (2. * r)];
    // Follow the supporting plane on hills. On crests tuck the roots into
    // the lower triangle instead of suspending half a clump in midair.
    let crest = (z - 0.5 * (dx + nx).min(dy + ny)).max(0.);
    if crest > 0.24 || slope[0].abs().max(slope[1].abs()) > 1.15 {
        return;
    }
    let sink = if tree { 0.13 } else { 0.025 + crest };
    let style = if id == STONE {
        u8::from(cliff || wet) as f32
    } else {
        sector as f32 + seed.next() * 0.95
    };
    let height = match id {
        GRASS | FIELD => 0.82 + seed.next() * 0.43,
        STONE => 0.62,
        FERN => 1.72,
        FLOWERS => 1.28,
        _ => 1.,
    };
    out.push(Plant {
        id,
        at: [x, y, z - sink],
        size: [size, size, size * height],
        yaw: seed.next() * std::f32::consts::TAU,
        style,
        slope,
    });
}

fn grow(out: &mut Vec<Plant>, layer: usize, i: i32, j: i32, side: f32) {
    let mut seed = Seeds::at(i, j, 0x39747 + layer as u32);
    let x = i as f32 * side;
    let y = j as f32 * side;
    let mut plant = |id, px, py, size, seed: &mut Seeds| {
        seed.next();
        populate(out, id, px, py, size, Seeds(seed.0 ^ 0xc731d537));
    };
    match layer {
        0 => {
            // A jittered carpet under loosely scattered flower and fern colonies.
            for n in 0..49 {
                let u = x + (n % 7) as f32 * side / 7. + seed.next() * side / 7.;
                let v = y + (n / 7) as f32 * side / 7. + seed.next() * side / 7.;
                plant(GRASS, u, v, 1.16, &mut seed);
            }
            for id in [FLOWERS, FERN] {
                let cx = x + 1. + (side - 2.) * seed.next();
                let cy = y + 1. + (side - 2.) * seed.next();
                for _ in 0..3 {
                    let u = cx + seed.next() * 1.9 - 0.95;
                    let v = cy + seed.next() * 1.9 - 0.95;
                    plant(id, u, v, 1.04, &mut seed);
                }
            }
        }
        1 => {
            for n in 0..6 {
                let u = x + (n % 3) as f32 * 2. + seed.next() * 2.;
                let v = y + (n / 3) as f32 * 3. + seed.next() * 3.;
                plant(FIELD, u, v, 1.21, &mut seed);
            }
            for id in [SHRUB, STONE, STONE] {
                let u = x + side * seed.next();
                let v = y + side * seed.next();
                plant(id, u, v, 0.82 + 0.45 * seed.next(), &mut seed);
            }
        }
        _ => {
            let u = x + side * (0.125 + seed.next() * 0.75);
            let v = y + side * (0.125 + seed.next() * 0.75);
            if u.abs() > 15. || !(-3. ..=39.).contains(&v) {
                plant(TREE, u, v, 0.78 + seed.next() * 0.54, &mut seed);
            }
            // Frame the first waterfall while keeping the pad and vault clear.
            for (u, v) in [
                (-6.8, 11.5),
                (-6.6, 26.),
                (10.8, 27.),
                (8.1, 35.),
                (-17., 8.),
            ] {
                if u >= x && u < x + side && v >= y && v < y + side {
                    plant(TREE, u, v, LANDMARK_TREE, &mut seed);
                }
            }
        }
    }
}

#[derive(Default)]
struct Tile {
    key: Option<(i32, i32)>,
    plants: Vec<Plant>,
}

// Bounded direct-mapped windows. Only tiles entering a window require ground
// and cliff queries. Revisits after eviction reproduce the same placements.
thread_local! {
    static WINDOWS: RefCell<[Vec<Tile>; 3]> = RefCell::new(Default::default());
}

fn ramp(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn visit([x, y, z]: [f32; 3], mut put: impl FnMut(Plant)) -> usize {
    let mut misses = 0;
    let mut count = 0;
    WINDOWS.with_borrow_mut(|windows| {
        for (layer, (side, reach)) in [(6., 16.), (6., 37.), (12., 80.)].into_iter().enumerate() {
            let tiles = &mut windows[layer];
            let span = (reach / side) as i32 * 2 + 3;
            tiles.resize_with((span * span) as usize, Tile::default);
            for j in floor((y - reach) / side) as i32..=floor((y + reach) / side) as i32 {
                for i in floor((x - reach) / side) as i32..=floor((x + reach) / side) as i32 {
                    let dx = ((i as f32 + 0.5) * side - x).abs() - side * 0.5;
                    let dy = ((j as f32 + 0.5) * side - y).abs() - side * 0.5;
                    if dx.max(0.) * dx.max(0.) + dy.max(0.) * dy.max(0.) > reach * reach {
                        continue;
                    }
                    let index = i.rem_euclid(span) + span * j.rem_euclid(span);
                    let tile = &mut tiles[index as usize];
                    if tile.key != Some((i, j)) {
                        tile.plants.clear();
                        grow(&mut tile.plants, layer, i, j, side);
                        tile.key = Some((i, j));
                        misses += 1;
                    }
                    for mut plant in tile.plants.iter().copied() {
                        let [u, v, w] = plant.at;
                        let (dx, dy, dz) = (x - u, y - v, (z - w) * 0.54);
                        let d2 = dx * dx + dy * dy + dz * dz;
                        let (end, fade) = match plant.id {
                            GRASS => (12.8, 3.3),
                            FLOWERS | FERN => (16., 4.),
                            SHRUB | STONE => (32., 7.),
                            TREE => (80., 18.),
                            _ => (37., 8.),
                        };
                        if d2 >= end * end {
                            continue;
                        }
                        let d = sqrt(d2);
                        let mut scale = ramp((end - d) / fade);
                        if plant.id == FIELD {
                            scale *= ramp((d - 8.5) / 3.5);
                        }
                        if plant.id == TREE {
                            scale *= ramp((d - 0.45) / 1.2);
                        }
                        if scale <= 0.015 {
                            continue;
                        }
                        if matches!(plant.id, TREE | STONE | SHRUB) {
                            plant.size[0] *= scale;
                            plant.size[1] *= scale;
                        }
                        plant.size[2] *= scale;
                        if count >= LIMIT {
                            return;
                        }
                        count += 1;
                        put(plant);
                    }
                }
            }
        }
    });
    misses
}

pub(crate) fn fill(p: &Motion, sorted: &mut [Vec<Item>]) {
    visit([p.x, p.y, p.z], |f| {
        sorted[f.id]
            .push(Item::place(f.id, f.at, f.size, f.yaw, f.style).slope(f.slope[0], f.slope[1]));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plants(x: f32, y: f32) -> Vec<Plant> {
        let mut out = Vec::new();
        visit([x, y, world::ground(x, y)], |p| out.push(p));
        out
    }

    #[test]
    fn landing_strip_has_two_grassy_verges_and_open_sightlines() {
        let all = plants(0., 0.);
        let count = |id| all.iter().filter(|p| p.id == id).count();
        assert!(count(GRASS) > 200 && count(FIELD) > 100);
        assert!(count(TREE) > 12 && count(FLOWERS) > 8 && count(FERN) > 7 && count(SHRUB) > 8);
        for side in [-1., 1.] {
            for y in 3..=10 {
                assert!(
                    all.iter().any(|p| p.id == GRASS
                        && p.at[0] * side > 0.
                        && path(p.at[0], p.at[1]) < 1.6
                        && (p.at[1] - y as f32).abs() < 1.2),
                    "missing grass on side {side} near y={y}"
                );
            }
        }
        let [x, y] = world::GOALS[2];
        assert!(plants(x, y).iter().filter(|p| p.id == GRASS).count() < count(GRASS));
    }

    #[test]
    fn plants_never_spawn_in_the_road_cliff_faces_or_water() {
        for [x, y] in world::GOALS.into_iter().chain(world::FALLS) {
            for p in plants(x, y) {
                let [u, v, z] = p.at;
                assert!(path(u, v) > 0. && world::water(u, v).is_none());
                assert!(world::nearby(u, v, 0.).next().is_none());
                assert!(z <= world::ground(u, v) + 0.001 && z >= world::ground(u, v) - 0.32);
                if p.id == TREE {
                    assert!(path(u, v) > 2.8);
                }
                assert!(p.size.into_iter().all(|s| s.is_finite() && s > 0.));
            }
        }
    }

    #[test]
    fn warm_views_rebuild_no_tiles_and_teleports_preserve_the_field() {
        let start = plants(0., 0.);
        assert!(!start.is_empty());
        assert_eq!(visit([0.; 3], |_| {}), 0);
        let mut peak = 0;
        for y in (-129..860).step_by(53) {
            for x in (-481..500).step_by(69) {
                let items = plants(x as f32, y as f32);
                peak = peak.max(items.len());
            }
        }
        assert!(peak < LIMIT, "budget exhausted at {peak}");
        assert_eq!(plants(0., 0.), start);
    }
}
