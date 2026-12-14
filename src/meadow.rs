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
// Look up full-size plants. The ink and paint passes share the same
// screen-door coverage in the band along each layer's outer edge.
const DISTANCES: [[f32; 3]; 3] = [[17., 43., 104.], [23., 64., 158.], [28., 79., 188.]];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Plant {
    id: usize,
    at: [f32; 3],
    size: [f32; 3],
    yaw: f32,
    style: f32,
    slope: [f32; 2],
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

// The tile cache can be visited in any order. Index the fixed footprints
// once, independently of which plants the camera has already seen.
fn room_to_grow([x, y, z]: [f32; 3], tree: bool, size: f32, r: f32) -> f32 {
    use world::{column, row, CELLS};
    #[derive(Clone, Copy)]
    enum Clearance {
        Bed,
        Trunk,
        Crown(f32),
        Approach(f32),
    }
    #[derive(Clone, Copy)]
    struct Plot {
        x: f32,
        y: f32,
        half: f32,
        depth: f32,
        c: f32,
        s: f32,
        keep: Clearance,
    }
    static PLOTS: std::sync::OnceLock<Vec<Vec<Plot>>> = std::sync::OnceLock::new();
    let plots = PLOTS.get_or_init(|| {
        let mut plots = vec![Vec::new(); CELLS * CELLS];
        let mut reserve = |x: f32, y: f32, yaw, half: f32, depth: f32, keep| {
            let (s, c) = exact_game_core::math::sin_cos(yaw);
            // Include the largest possible tree even across a cell edge.
            let dx = half * c.abs() + depth * s.abs() + 8.6;
            let dy = half * s.abs() + depth * c.abs() + 8.6;
            for j in row(y - dy)..=row(y + dy) {
                for i in column(x - dx)..=column(x + dx) {
                    plots[j * CELLS + i].push(Plot {
                        x,
                        y,
                        half,
                        depth,
                        c,
                        s,
                        keep,
                    });
                }
            }
        };
        for walk in crate::landscape::streets::paving() {
            let [x, y] = walk.center;
            let [w, d] = walk.half;
            reserve(x, y, walk.yaw, w, d, Clearance::Bed);
        }
        for lot in world::lots() {
            reserve(
                lot.x,
                lot.y,
                lot.yaw,
                lot.width * 0.5 + 0.17,
                lot.depth * 0.5 + 0.17,
                Clearance::Bed,
            );
        }
        // Use the baked dimensions, including hanging pipes and protruding
        // awnings. Trees below a high deck can still grow underneath it.
        let bounds: Vec<_> = crate::landscape::archive::field()
            .map(|model| {
                let mut bound = [0f32; 3];
                for p in model.points().chunks_exact(16) {
                    let [u, v, h] =
                        [0, 4, 8].map(|i| f32::from_le_bytes(p[i..i + 4].try_into().unwrap()));
                    bound[0] = bound[0].max(u.abs());
                    bound[1] = bound[1].max(v.abs());
                    bound[2] = bound[2].min(h);
                }
                bound
            })
            .collect();
        for d in crate::landscape::scenery() {
            let (id, [x, y, z], [w, depth, h], yaw) = d.item.placement();
            match id {
                15 => reserve(x, y, 0., 1.59, 1.59, Clearance::Bed),
                52 => reserve(x, y, yaw, 8.64 * w, 0.6, Clearance::Crown(z - 8.)),
                29 | 36 | 39 | 53 | 54 | 58 | 78 | 85 | 86 => {
                    let [u, v, t] = bounds[id];
                    reserve(x, y, yaw, u * w, v * depth, Clearance::Crown(z + t * h));
                    if id == 54 && w > 1.6 {
                        reserve(x, y, yaw, 1.1, 15., Clearance::Approach(z));
                    }
                }
                73 | 84 | 94 if (world::ground(x, y) - z).abs() < 0.55 => {
                    reserve(x, y, yaw, 0.6, 0.55, Clearance::Bed)
                }
                90..=93 if (world::ground(x, y) - z).abs() < 0.4 => {
                    reserve(x, y, yaw, 1.12 * w, 1.12 * w, Clearance::Trunk)
                }
                _ => {}
            }
        }
        plots
    });
    let mut allowed = size;
    for p in &plots[row(y) * CELLS + column(x)] {
        let (dx, dy) = (x - p.x, y - p.y);
        let margin = match (tree, p.keep) {
            (true, Clearance::Trunk) => 0.64 * size,
            (true, Clearance::Crown(bottom)) if z + 4.7 * size < bottom => continue,
            (true, Clearance::Approach(base)) => {
                // Keep the tree but limit the spread of its crown inside
                // the sight triangle from the carriageway to the lintel.
                let distance = (dx * p.s + dy * p.c).abs();
                if distance < p.depth && (z - base).abs() < 4.5 {
                    let width = (dx * p.c - dy * p.s).abs();
                    let room = width - p.half + 0.035 * distance;
                    allowed = allowed.min((room / 2.62).max(0.83));
                }
                continue;
            }
            (true, _) => 2.63 * size,
            (false, Clearance::Bed) => r * 0.92,
            _ => continue,
        };
        if (dx * p.c - dy * p.s).abs() < p.half + margin
            && (dx * p.s + dy * p.c).abs() < p.depth + margin
        {
            return 0.;
        }
    }
    allowed
}

fn populate(out: &mut Vec<Plant>, id: usize, x: f32, y: f32, growth: f32, mut seed: Seeds) {
    let edge = world::path(x, y);
    let tree = id == TREE;
    if edge < 0.16
        || (tree && (edge <= 2.8 || crate::landscape::beside_stall(x, y)))
        || world::reserved(x, y, if tree { 4. } else { 1.2 })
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
        || world::OUTPOSTS.iter().any(|&[px, py]| {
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
        TREE => [1.16, 1.08, 0.56, 0.91][sector],
        STONE => {
            if cliff || wet {
                0.95
            } else {
                0.11
            }
        }
        SHRUB => [0.81, 0.72, 0.56, 0.74][sector],
        FLOWERS | FERN => [1., 1., 0.76, 0.91][sector],
        _ => [1., 0.94, 0.65, 0.84][sector],
    };
    if seed.next() > density * lush {
        return;
    }

    let size = growth * (0.83 + seed.next() * 0.42);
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
    let size = room_to_grow([x, y, z], tree, size, (size * radius).max(0.2));
    if size == 0. {
        return;
    }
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
            // Occasional broad canopies break up the low scrub. Shoreline
            // ironwoods and neighbouring saplings share the same root tile.
            let size = if shoreline(u, v) || seed.next() < 0.21 {
                1.79
            } else {
                0.85 + seed.next() * 0.78
            };
            plant(TREE, u, v, size, &mut seed);
        }
    }
}

// Keep density, trail clearance and culling keyed to the growth habit.
// Use the very same mesh and size for the rope survey and the paint pass.
pub(crate) fn canopy(region: usize) -> usize {
    [93, 90, 92, 91][region]
}
impl Plant {
    fn mesh(self) -> usize {
        let region = self.style as usize;
        match self.id {
            TREE if self.style.fract() > 0.08 => canopy(region),
            SHRUB if region == 2 && self.yaw < 4.6 => 94,
            FERN if region == 3 && self.yaw < 4.4 => 95,
            _ => self.id,
        }
    }
}

/// The same trees support the rope at every graphics setting.
/// Sample their full-size shapes once, independent of the presentation cache.
pub(crate) fn trees(mut add: impl FnMut(Item)) {
    let mut trees = Vec::new();
    for j in -12..=71 {
        for i in -42..=41 {
            grow(&mut trees, 2, i, j, 12.);
            for tree in trees.drain(..) {
                add(Item::place(
                    tree.mesh(),
                    tree.at,
                    tree.size,
                    tree.yaw,
                    tree.style,
                ));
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

fn visit([x, y, z]: [f32; 3], detail: u8, foliage: f32, mut put: impl FnMut(Plant, f32)) -> usize {
    let mut misses = 0;
    let [flowers, field, trees] = DISTANCES[detail as usize];
    // Individual blades resolve over a shorter distance at a lower pixel
    // count. Only move the overlap with the carpet. Keeping the same tile
    // window preserves flowers, grapples and the warm cache on every step.
    let grass = flowers * (0.25 + 0.75 * foliage);
    WINDOWS.with_borrow_mut(|windows| {
        for (layer, (side, reach)) in [(6., flowers), (6., field), (12., trees)]
            .into_iter()
            .enumerate()
        {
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
                    for plant in tile.plants.iter().copied() {
                        let [u, v, w] = plant.at;
                        let (dx, dy, dz) = (x - u, y - v, (z - w) * 0.54);
                        let d2 = dx * dx + dy * dy + dz * dz;
                        let end = match plant.id {
                            GRASS => grass * 0.78,
                            FLOWERS | FERN => flowers,
                            SHRUB | STONE => field * 0.87,
                            TREE => trees,
                            _ => field,
                        };
                        if d2 >= end * end {
                            continue;
                        }
                        let d = sqrt(d2);
                        let mut coverage = ramp((end - d) / (end * 0.24));
                        // The carpet overlaps the individual blades, with neither
                        // mesh stretching or receding as the camera moves past.
                        if plant.id == FIELD {
                            coverage *= ramp((d - grass * 0.42) / (grass * 0.25));
                        }
                        if plant.id == TREE {
                            coverage *= ramp((d - 0.45) / 1.2);
                        }
                        if coverage > 0.008 {
                            put(plant, coverage);
                        }
                    }
                }
            }
        }
    });
    misses
}

pub(crate) fn fill(p: &Motion, detail: u8, foliage: f32, sorted: &mut [Vec<Item>]) {
    visit([p.x, p.y, p.z], detail, foliage, |f, alpha| {
        let id = f.mesh();
        sorted[id].push(
            Item::place(id, f.at, f.size, f.yaw, f.style)
                .slope(f.slope[0], f.slope[1])
                .coverage(alpha),
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plants(x: f32, y: f32) -> Vec<Plant> {
        let mut out = Vec::new();
        visit([x, y, world::ground(x, y)], 1, 1., |p, _| out.push(p));
        out
    }

    #[test]
    fn lower_resolution_brings_the_carpet_closer_without_moving_the_plants() {
        let at = [0., 0., world::ground(0., 0.)];
        let field = |scale| {
            let mut items: [Vec<_>; 3] = Default::default();
            let misses = visit(at, 1, scale, |p, alpha| {
                let i = match p.id {
                    GRASS => 0,
                    FIELD => 1,
                    _ => 2,
                };
                items[i].push((p, alpha));
            });
            (items, misses)
        };
        let (full, _) = field(1.);
        let (low, misses) = field(0.55);
        assert_eq!(misses, 0, "a scale change evicted the warm tiles");
        assert!(low[0].len() * 3 < full[0].len() * 2);
        assert!(low[1].len() > full[1].len());
        assert_eq!(low[2], full[2]);
        for (p, alpha) in &low[0] {
            assert!(full[0].iter().any(|(other, a)| other == p && alpha <= a));
        }
        assert_eq!(field(1.), (full, 0));
    }

    #[test]
    fn every_region_has_a_distinct_canopy_and_understory() {
        let mut sorted = vec![Vec::new(); crate::landscape::DISTANT_WALL];
        let mut seen = [false; 6];
        for [x, y] in world::STARTS.into_iter().chain(world::FALLS) {
            let mut body = Motion::default();
            body.x = x;
            body.y = y;
            body.z = world::ground(x, y);
            fill(&body, 1, 1., &mut sorted);
            for (i, counts) in sorted[90..96].iter().enumerate() {
                seen[i] |= !counts.is_empty();
            }
        }
        assert!(
            seen.into_iter().all(|s| s),
            "missing regional vegetation {seen:?}"
        );
        let mut anchors = [false; 4];
        trees(|item| {
            if let 90..=93 = item.placement().0 {
                anchors[item.placement().0 - 90] = true;
            }
        });
        assert!(
            anchors.into_iter().all(|s| s),
            "missing grapples {anchors:?}"
        );
    }

    #[test]
    fn approaching_a_tree_never_inflates_its_geometry() {
        let trees = plants(0., 0.);
        let tree = trees
            .iter()
            .find(|t| t.id == TREE && t.at[1] > 10.)
            .unwrap();
        let [x, y, _] = tree.at;
        for distance in [9., 68., 120.] {
            let visible = plants(x, y - distance);
            let same = visible
                .iter()
                .find(|p| p.at == tree.at)
                .expect("missing distant tree");
            assert_eq!(same.size, tree.size, "inflating tree at {distance}");
        }
    }

    #[test]
    fn every_crossing_has_foliage_and_room_to_move() {
        for [x, y] in world::STARTS {
            let all = plants(x, y);
            let count = |id| all.iter().filter(|p| p.id == id).count();
            assert!(
                count(GRASS) > 80 && count(FIELD) > 110,
                "empty crossing at {x},{y}"
            );
            assert!(
                count(TREE) > 8 && count(FLOWERS) > 3 && count(FERN) > 3 && count(SHRUB) > 7,
                "missing canopy or understory at {x},{y}"
            );
            assert!(all.iter().all(|p| !world::reserved(p.at[0], p.at[1], 0.)));
        }
        assert!(plants(0., 752.)
            .iter()
            .all(|p| !world::reserved(p.at[0], p.at[1], 0.)));
    }

    #[test]
    fn plants_never_spawn_in_the_road_cliff_faces_or_water() {
        for [x, y] in world::STARTS.into_iter().chain(world::FALLS) {
            for p in plants(x, y) {
                let [u, v, z] = p.at;
                assert!(world::path(u, v) > 0. && world::water(u, v).is_none());
                assert!(world::nearby(u, v, 0.).next().is_none());
                assert!(z <= world::ground(u, v) + 0.001 && z >= world::ground(u, v) - 0.32);
                if p.id == TREE {
                    assert!(world::path(u, v) > 2.8);
                    assert!(!crate::landscape::beside_stall(u, v));
                }
                assert!(p.size.into_iter().all(|s| s.is_finite() && s > 0.));
            }
        }
    }

    #[test]
    fn warm_views_rebuild_no_tiles_and_teleports_preserve_the_field() {
        let start = plants(0., 0.);
        assert!(!start.is_empty());
        assert_eq!(visit([0.; 3], 1, 1., |_, _| {}), 0);
        let mut peak = 0;
        for y in (-129..860).step_by(53) {
            for x in (-481..500).step_by(69) {
                let mut count = 0;
                visit(
                    [x as f32, y as f32, world::ground(x as f32, y as f32)],
                    2,
                    1.,
                    |_, _| count += 1,
                );
                peak = peak.max(count);
            }
        }
        assert!(peak < 7200, "budget exhausted at {peak}");
        assert_eq!(plants(0., 0.), start);
    }

    #[test]
    fn cart_lanes_and_hatch_steps_are_clear_of_ground_cover() {
        for d in crate::landscape::scenery()
            .iter()
            .filter(|d| matches!(d.id, 132 | 133))
        {
            let (id, [x, y, _], [w, ..], yaw) = d.item.placement();
            let (s, c) = exact_game_core::math::sin_cos(yaw);
            let (width, reach) = if id == 132 { (1.94, 4.) } else { (0.89, 2.) };
            for i in -2..=2 {
                let u = i as f32 * 0.5 * width * w;
                for j in 1..=4 {
                    let v = reach * 0.25 * j as f32;
                    let [a, b] = [x + u * c - v * s, y - u * s - v * c];
                    assert!(
                        room_to_grow([a, b, world::ground(a, b)], false, 1., 0.1) == 0.,
                        "grass at {a},{b} in entrance to {x},{y}"
                    );
                }
            }
        }
    }

    #[test]
    fn roadside_trees_frame_the_lintel_without_covering_its_crest() {
        let mut seen = 0;
        trees(|t| {
            let (_, [x, y, _], [s, ..], _) = t.placement();
            for [u, v] in [[-21.74, 482.75], [-206.53, 753.90]] {
                if (x - u).abs() < 0.01 && (y - v).abs() < 0.01 {
                    assert!((0.99..1.25).contains(&s), "growth {s} at {x},{y}");
                    seen += 1;
                }
            }
        });
        assert_eq!(seen, 2);
    }

    #[test]
    fn trees_clear_lamps_rails_and_gantries() {
        use exact_game_core::math::sin_cos;
        let fixtures: Vec<_> = crate::landscape::scenery()
            .iter()
            .filter(|d| matches!(d.id, 52 | 53) || (d.id == 54 && d.item.placement().2[0] > 1.6))
            .map(|d| d.item.placement())
            .collect();
        let mut count = 0;
        trees(|tree| {
            count += 1;
            let (_, [x, y, _], [k, _, _], ..) = tree.placement();
            for &(id, [u, v, _], [w, _, _], a) in &fixtures {
                if (x - u).abs() > 21. || (y - v).abs() > 21. {
                    continue;
                }
                let (s, c) = sin_cos(a);
                let (dx, dy) = (x - u, y - v);
                let (reach, half, depth) = match id {
                    52 => (2.4 * k, 8.64 * w, 0.45),
                    53 => (0.54 * k, 2.16, 0.12),
                    _ => (2.4 * k, 4. * w, 2.16),
                };
                assert!(
                    (dx * c - dy * s).abs() > half + reach
                        || (dx * s + dy * c).abs() > depth + reach,
                    "tree through fixture {id} at {x},{y}"
                );
            }
        });
        assert!(count > 1700, "too few trees left, {count}");
    }

    #[test]
    fn no_understory_grows_inside_the_stall_foundations() {
        use exact_game_core::math::sin_cos;
        let mut plants = Vec::new();
        for lot in world::lots() {
            let (s, c) = sin_cos(lot.yaw);
            for i in -1..=1 {
                for j in -1..=1 {
                    for layer in 0..=1 {
                        grow(
                            &mut plants,
                            layer,
                            i + floor(lot.x / 6.) as i32,
                            j + floor(lot.y / 6.) as i32,
                            6.,
                        );
                    }
                }
            }
            for p in plants.drain(..) {
                let dx = p.at[0] - lot.x;
                let dy = p.at[1] - lot.y;
                assert!(
                    (dx * c - dy * s).abs() > lot.width * 0.5 + 0.1
                        || (dx * s + dy * c).abs() > lot.depth * 0.5 + 0.1,
                    "sprout inside stall at {},{}",
                    lot.x,
                    lot.y
                );
            }
        }
    }

    #[test]
    fn trees_no_longer_bury_the_vent_route_board_or_camp() {
        // The walls themselves were clear, but the branches went straight
        // through the projecting signs, vents and the canopy of a camp.
        let targets = [
            [21.49, 259.24],
            [482.01, 616.68],
            [-341.48, 650.77],
            [379.15, 657.21],
        ];
        trees(|tree| {
            let [x, y, _] = tree.placement().1;
            assert!(
                !targets
                    .iter()
                    .any(|[u, v]| (x - u).abs() < 0.02 && (y - v).abs() < 0.02),
                "tree buried a fixture at {x},{y}"
            );
        });
    }
}
