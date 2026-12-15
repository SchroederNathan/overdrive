//! Static terrain and instance placements. Ground vertices are the same samples as collision.
use crate::{
    render::{Item, LAYOUT},
    world::*,
};
use exact_game_core::math::{atan2, sin_cos, Vec3};
use exact_game_render_core::{Batch, GeometryId, PipelineId, Registrar};

pub(crate) mod archive;
mod detail;
mod districts;
pub(crate) mod lamps;
pub(crate) mod light;
mod loading;
mod mains;
mod roads;
mod skyline;
mod strand;
pub(crate) mod streets;
pub(crate) mod swifts;
mod trail;
use roads::Strip;
#[cfg(test)]
mod placement;
use districts::*;

pub(crate) const SWIFT: usize = 89;

fn vertex(
    bytes: &mut Vec<u8>,
    pos: [f32; 3],
    joint: f32,
    normal: [f32; 3],
    rgb: u32,
    hull: [f32; 3],
    line: f32,
) {
    for v in pos
        .into_iter()
        .chain([joint])
        .chain(normal)
        .chain([rgb as f32])
        .chain(hull)
        .chain([line])
    {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
}

// An expanded back face can ink a solid, but would cover a whole leaf.
// For sheets, find the edges without an adjacent triangle once at import.
fn corners(face: &[u8]) -> [usize; 3] {
    [0, 2, 4].map(|i| u16::from_le_bytes([face[i], face[i + 1]]) as usize)
}

fn borders(n: usize, faces: &[u8]) -> Vec<[bool; 3]> {
    let mut edges = vec![Vec::new(); n];
    for face in faces.chunks_exact(10) {
        let [a, b, c] = corners(face);
        edges[a].push(b);
        edges[b].push(c);
        edges[c].push(a);
    }
    faces
        .chunks_exact(10)
        .map(|face| {
            let [a, b, c] = corners(face);
            // Each coordinate goes to zero along the opposite edge.
            [
                !edges[c].contains(&b),
                !edges[a].contains(&c),
                !edges[b].contains(&a),
            ]
        })
        .collect()
}

#[test]
fn sheet_ink_skips_the_diagonal() {
    let faces = [0, 0, 1, 0, 2, 0, 0, 0, 0, 0, 0, 0, 2, 0, 3, 0, 0, 0, 0, 0];
    assert_eq!(
        borders(4, &faces),
        [[true, false, true], [true, true, false]]
    );
}

pub(crate) use detail::kit;

pub(crate) const WARD: usize = PUNT + 1;
pub(crate) const FRONTAGES: usize = 16;
const RIDGES: usize = WARD + FRONTAGES + 4;
const TURBINE: usize = trail::SLATE + 1;
const HEADGATE: usize = TURBINE + 4;
const WEIR: usize = HEADGATE + 4;
const SIGN: usize = WEIR + 7;
pub(crate) const DISTANT_WALL: usize = mains::KITE + 1;
pub(crate) const DISTANT_WARD: usize = DISTANT_WALL + 2;
pub(crate) const DISTANT_TREE: usize = DISTANT_WARD + FRONTAGES;
pub(crate) const DISTANT_MAST: usize = DISTANT_TREE + 4;
pub(crate) const DISTANT_CRANE: usize = DISTANT_MAST + 1;
const DISTANT_ARCH: usize = DISTANT_CRANE + 1;
pub(crate) const COURIER: usize = DISTANT_ARCH + 3;
// Shader tags are independent of the mesh bucket and its reduced ranges.
pub(crate) const COURIER_TAG: usize = 200;
pub(crate) const fn stone_span(id: usize) -> Option<usize> {
    match id {
        118 | 119 => Some(DISTANT_ARCH + id - 118),
        121 => Some(DISTANT_ARCH + 2),
        _ => None,
    }
}

pub fn arsenal(r: &mut Registrar<'_>) -> Vec<GeometryId> {
    let kit: Vec<_> = archive::loadouts()
        .enumerate()
        .map(|(id, model)| {
            let (vertices, indices) = model_data(&model.points(), &model.faces(), id, true);
            crate::render::ink_geometry(r, &crate::render::KIT_LAYOUT, vertices, indices)
        })
        .collect();
    assert_eq!(kit.len(), 7, "incomplete arsenal; fix: bake art/arsenal.py");
    kit
}

// Keep the original Blender streams out of the shipped library. Tests
// compare them against the packed archive and check every placement.
#[cfg(test)]
fn parts(mut data: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    std::iter::from_fn(move || {
        if data.is_empty() {
            return None;
        }
        let count = |i| u32::from_le_bytes(data[i..i + 4].try_into().unwrap()) as usize;
        let (n, m) = (count(0), count(4));
        let (source, rest) = data[8..].split_at(n * 16);
        let (faces, rest) = rest.split_at(m * 10);
        data = rest;
        Some((source, faces))
    })
}

// Held meshes use positive joint IDs in the shared palette. World meshes
// use negative IDs to select the corresponding local animation channel.
#[cfg(test)]
pub(crate) fn field_parts() -> impl Iterator<Item = (&'static [u8], &'static [u8])> {
    parts(include_bytes!("../assets/frontier.bin"))
        .chain(parts(include_bytes!("../assets/basin.bin")))
        .chain(parts(include_bytes!("../assets/wards.bin")))
        .chain(parts(include_bytes!("../assets/passages.bin")))
        .chain(parts(include_bytes!("../assets/skyline.bin")))
        .chain(parts(include_bytes!("../assets/sanctum.bin")))
        .chain(parts(include_bytes!("../assets/exchange.bin")))
        .chain(parts(include_bytes!("../assets/freight.bin")))
        .chain(parts(include_bytes!("../assets/trail.bin")))
        .chain(parts(include_bytes!("../assets/updraft.bin")))
        .chain(parts(include_bytes!("../assets/headgates.bin")))
        .chain(parts(include_bytes!("../assets/sluices.bin")))
        .chain(parts(include_bytes!("../assets/borough.bin")))
        .chain(parts(include_bytes!("../assets/strand.bin")))
        .chain(parts(include_bytes!("../assets/mains.bin")))
}

// Store world and alternate rig meshes in 24 bytes per corner. The source
// index fixes the position and smooth hull, but different links, hard face
// normals, paint and exposed sheet edges still need independent vertices.
fn model_data(source: &[u8], faces: &[u8], id: usize, held: bool) -> (Vec<u8>, Vec<u32>) {
    let (n, m) = (source.len() / 16, faces.len() / 10);
    let sheets =
        !held && matches!(id, 23 | 37 | 38 | 42..=45 | 47 | 59 | 88..=97 | 157 | 158 | 163);
    let borders = sheets.then(|| borders(n, faces));
    let mut dst = Vec::with_capacity(m * 24 * 2);
    let mut indices = Vec::with_capacity(m * 3);
    let mut last = vec![u32::MAX; n];
    for (i, f) in faces.chunks_exact(10).enumerate() {
        let corners = corners(f);
        let [a, b, c] = corners.map(|index| {
            let p = &source[index * 16..];
            let at = |j| f32::from_le_bytes(p[j..j + 4].try_into().unwrap());
            Vec3::new(at(0), at(4), at(8))
        });
        let normal = (b - a).cross(c - a).normalize_or_zero();
        let face = [normal.x, normal.y, normal.z].map(|n| (n * 127.).round() as i8 as u8);
        let open = borders.as_ref().map_or([false; 3], |edges| edges[i]);
        // The last group of each crown has UVs in the normal slot. Its
        // outline comes from the leaves, never the outside of the quad.
        let leaf_patch = (90..=93).contains(&id) && f[9] == 5;
        let sheet = open.contains(&true) && !leaf_patch;
        for (k, src) in corners.into_iter().enumerate() {
            let p = &source[src * 16..];
            let mut attr = [0u8; 12];
            attr[..3].copy_from_slice(&face);
            attr[3] = u8::from(sheet);
            attr[4..8].copy_from_slice(&f[6..10]);
            if sheet {
                attr[8..11].copy_from_slice(&[0, 1, 2].map(|j| {
                    if j == k || !open[j] {
                        127
                    } else {
                        0
                    }
                }));
            } else {
                attr[8..11].copy_from_slice(&p[12..15]);
            }
            attr[11] = u8::from(held);
            // Blender emits the two halves of a quad consecutively. Caching
            // the last corner avoids a hash table per mesh at web startup.
            let prev = last[src];
            if prev != u32::MAX && dst[prev as usize * 24 + 12..prev as usize * 24 + 24] == attr {
                indices.push(prev);
                continue;
            }
            last[src] = (dst.len() / 24) as u32;
            indices.push(last[src]);
            dst.extend_from_slice(&p[..12]);
            dst.extend_from_slice(&attr);
        }
    }
    (dst, indices)
}

#[test]
fn indexed_corners_retain_each_link_and_material() {
    let mut before = 0;
    let mut after = 0;
    let mut drawn = 0;
    let mut unique = 0;
    for (id, (source, faces)) in field_parts().enumerate() {
        let (vertices, indices) = model_data(source, faces, id, false);
        assert_eq!(indices.len(), faces.len() / 10 * 3);
        for (tri, f) in indices.chunks_exact(3).zip(faces.chunks_exact(10)) {
            for (&index, original) in tri.iter().zip(corners(f)) {
                let v = &vertices[index as usize * 24..][..24];
                assert_eq!(&v[..12], &source[original * 16..][..12]);
                assert_eq!(&v[16..20], &f[6..10]);
                if (90..=93).contains(&id) && f[9] == 5 {
                    assert_eq!(&v[20..23], &source[original * 16 + 12..original * 16 + 15]);
                    assert_eq!(v[15], 0, "leaf brush re-inked around its quad");
                }
                assert_eq!(v[23], 0);
            }
        }
        drawn += indices.len();
        unique += vertices.len() / 24;
        before += indices.len() * 48;
        after += vertices.len() + 4 * indices.len();
    }
    println!("Basin vertices {drawn} to {unique}, buffers {before} to {after} bytes");
    assert!(unique * 10 < drawn * 9);
    assert!(after * 2 < before);
}

const TILE: u32 = 25;
const TILES: u32 = (VERTS as u32 - 1) / TILE;
const TILE_INDICES: u32 = TILE * TILE * 6;
const HALF_TILE: f32 = STEP * TILE as f32 * 0.5;

pub(crate) struct Terrain {
    geometry: GeometryId,
    bounds: Vec<([f32; 3], f32)>,
    count: u32,
}

impl Terrain {
    pub(crate) fn draw(
        &self,
        pipeline: PipelineId,
        visible: impl Fn(Item, f32) -> bool,
        batches: &mut Vec<Batch>,
    ) {
        let batch = Batch::new(pipeline, self.geometry).keys(0..1);
        let mut first = 0;
        for (tile, &(centre, radius)) in self.bounds.iter().enumerate() {
            if visible(Item::place(0, centre, [1.; 3], 0., 0.), radius) {
                continue;
            }
            let end = tile as u32 * TILE_INDICES;
            if first < end {
                batches.push(batch.clone().range(first, end - first));
            }
            first = end + TILE_INDICES;
        }
        // The gorge wraps the whole map and always follows the last visible run.
        batches.push(batch.range(first, self.count - first));
    }
}

pub(crate) fn terrain(r: &mut Registrar<'_>) -> Terrain {
    let (verts, indices) = terrain_data();
    let grid = heights();
    let mut bounds = Vec::with_capacity((TILES * TILES) as usize);
    for tile in 0..TILES * TILES {
        let (x, y) = ((tile % TILES) * TILE, (tile / TILES) * TILE);
        let mut lo = f32::INFINITY;
        let mut hi = f32::NEG_INFINITY;
        for row in y..=y + TILE {
            for col in x..=x + TILE {
                let z = grid[row as usize * VERTS + col as usize];
                lo = lo.min(z);
                hi = hi.max(z);
            }
        }
        let z = (lo + hi) * 0.5;
        let centre = [
            WEST + x as f32 * STEP + HALF_TILE,
            SOUTH + y as f32 * STEP + HALF_TILE,
            z,
        ];
        bounds.push((
            centre,
            (2. * HALF_TILE.powi(2) + (hi - z).powi(2)).sqrt() + 0.01,
        ));
    }
    Terrain {
        bounds,
        count: indices.len() as u32,
        geometry: r.geometry(&LAYOUT, verts, Some(indices)),
    }
}

fn terrain_data() -> (Vec<u8>, Vec<u32>) {
    let mut verts = Vec::with_capacity((251 * 251 + 6_000) * 48);
    let mut indices = Vec::with_capacity((250 * 250 + 6_000) * 6);
    for j in 0..VERTS {
        for i in 0..VERTS {
            let x = i as f32 * STEP + WEST;
            let y = j as f32 * STEP + SOUTH;
            let z = ground(x, y);
            let n = Vec3::new(
                ground(x - 2., y) - ground(x + 2., y),
                ground(x, y - 2.) - ground(x, y + 2.),
                4.,
            )
            .normalize_or_zero();
            // Terrain has no silhouette hull. Reuse those three floats for
            // the survey instead of evaluating ten sine waves per fragment.
            let [u, v] = survey(x, y);
            let belt = y + 34. * (0.016 * x).sin() + 13. * (0.041 * x).sin();
            vertex(
                &mut verts,
                [x, y, z],
                0.,
                [n.x, n.y, n.z],
                0xeab174,
                [u, v, belt],
                0.,
            );
        }
    }
    // Tile just the indices. Collision, survey normals and the shared seams
    // use the original lattice. Consecutive visible tiles share a draw.
    for tile in 0..TILES * TILES {
        let (x, y) = ((tile % TILES) * TILE, (tile / TILES) * TILE);
        for j in y..y + TILE {
            for i in x..x + TILE {
                let a = i + 251 * j;
                indices.extend_from_slice(&[a, a + 1, a + 252, a, a + 252, a + 251]);
            }
        }
    }
    valley(&mut verts, &mut indices);
    (verts, indices)
}

// Beyond the last collision sample the land falls away into the gorge.
// Share the outermost edges of the ground mesh so even a look straight down
// from a grapple can't reveal the sky between the floor and the backdrop.
fn valley(verts: &mut Vec<u8>, indices: &mut Vec<u32>) {
    use exact_game_core::math::sin;
    const LOOP: usize = 1000;
    let edge = |i: usize| {
        let t = i % 250;
        match i / 250 {
            0 => (t, 0),
            1 => (250, t),
            2 => (250 - t, 250),
            _ => (0, 250 - t),
        }
    };
    let mut strip = Vec::with_capacity(LOOP);
    for i in 0..LOOP {
        let (u, v) = edge(i);
        let x = u as f32 * 4. - 500.;
        let y = v as f32 * 4. - 140.;
        let z = ground(x, y);
        let crag = sin(0.31 * x + 0.17 * y) * sin(0.43 * x - 0.55 * y);
        let ridge = sin(0.071 * x - 0.046 * y) * sin(0.038 * x + 0.085 * y);
        // Concentric squares give the corners the same join as a side.
        strip.push(
            [
                (0., z),
                (2.7 + 1.2 * crag, z - 2.1 + crag),
                (14. + 3.7 * ridge, 0.32 * z - 4. + 2.9 * crag),
                (31. + 5.9 * crag, -4.4 + 5.3 * ridge),
                (89. + 17. * ridge, 2. + 8.1 * ridge),
                (221. + 31. * ridge, -2. + 6. * crag),
                (810., -14.),
            ]
            .map(|(r, h)| Vec3::new(x + x * r / 500., y + (y - 360.) * r / 500., h)),
        );
    }
    let base = (verts.len() / 48) as u32;
    let index = |i: usize, j: usize| {
        if j == 0 {
            let (x, y) = edge(i);
            (x + y * 251) as u32
        } else {
            base + (i * 6 + j - 1) as u32
        }
    };
    for (i, row) in strip.iter().enumerate() {
        let next = (i + 1) % LOOP;
        let prev = (i + LOOP - 1) % LOOP;
        for j in 1..=6 {
            let p = row[j];
            let n = (p - row[j - 1])
                .cross(strip[next][j] - strip[prev][j])
                .normalize_or_zero();
            vertex(
                verts,
                [p.x, p.y, p.z],
                0.,
                [n.x, n.y, n.z],
                0xeab174,
                [0.; 3],
                0.,
            );
            let (a, b) = (index(i, j - 1), index(next, j - 1));
            let (c, d) = (index(i, j), index(next, j));
            indices.extend_from_slice(&[a, c, d, a, d, b]);
        }
    }
}

pub struct Decor {
    pub id: usize,
    pub item: Item,
    pub distance: f32,
    pub radius: f32,
}

// Outlet centre and width in metres, measured along each lip in FALLS.
// The falling sheets, splash particles and foam atlas share this survey.
#[expect(clippy::approx_constant, reason = "3.14 m is an outlet width")]
const SPILLWAYS: [&[[f32; 2]]; FALLS.len()] = [
    &[[0., 7.7]],
    &[[-1.41, 5.1], [3.11, 1.89]],
    &[[-0.49, 6.25]],
    &[[-3.38, 1.38], [0., 3.56], [3.38, 1.38]],
    &[[-3.36, 1.66], [1.51, 5.26]],
    &[[0., 8.42]],
    &[[-2.2, 3.14], [2.13, 3.4]],
    &[[0., 3.87]],
    &[[-3.26, 1.29], [0., 2.37], [3.26, 1.29]],
    &[[-2.71, 2.45], [2.53, 2.76]],
    &[[0., 6.42]],
    &[[-1.95, 4.07], [3., 1.44]],
    &[[-3., 2.], [0., 2.], [3., 2.]],
    &[[0., 7.24]],
    &[[-2.76, 2.6], [2.76, 2.6]],
    &[[0., 5.78]],
    &[[-3.4, 1.15], [0., 3.2], [3.4, 1.15]],
    &[[-2.51, 2.99], [2.51, 2.99]],
];

/// Generated once in deterministic world coordinates. The render batches
/// and the grapple spatial index consume the same placement records.
pub fn scenery() -> &'static [Decor] {
    static SCENE: std::sync::OnceLock<Vec<Decor>> = std::sync::OnceLock::new();
    SCENE.get_or_init(place_scenery)
}

fn random(mut seed: u32) -> impl FnMut() -> f32 {
    move || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    }
}

fn place_scenery() -> Vec<Decor> {
    let mut rand = random(761);
    let mut scene = Scenery(Vec::new());
    let foundations = scene.cliffs_and_roofs(&mut rand);
    let mut occupied = roads::plots();
    occupied.extend(streets::lanes(&scene.0));
    scene.spillways(&mut rand, &mut occupied);
    scene.settlements(&mut rand, &mut occupied);
    scene.trail_repairs(&mut occupied);
    scene.landmarks();
    scene.launch_plates();
    scene.districts();
    scene.waterline();
    scene.string_lights();
    scene.support_ranges(foundations);
    // Keep the distant silhouette independent of how many sites fit.
    scene.skyline(&mut random(0xd172_c95e));
    scene.0.extend(roads::furnishings());
    scene.0
}

// Bound the entire baked model about its base. A footprint alone loses
// crane booms and turbine blades when looking up from below the landmark.
pub(crate) fn radius(id: usize, [w, d, h]: [f32; 3]) -> f32 {
    static RADII: std::sync::OnceLock<Vec<f32>> = std::sync::OnceLock::new();
    let sizes = RADII.get_or_init(|| {
        archive::field()
            .map(|model| {
                model
                    .points()
                    .chunks_exact(16)
                    .map(|v| {
                        let [x, y, z] =
                            [0, 4, 8].map(|i| f32::from_le_bytes(v[i..i + 4].try_into().unwrap()));
                        x * x + y * y + z * z
                    })
                    .fold(0., f32::max)
                    .sqrt()
            })
            .collect()
    });
    // Allow for the swept rotor, spray, fabric, wind and ink expansion.
    let extra = match id {
        37 => 2.,
        55 => 3.,
        ORRERY => 1.,
        _ => 0.5,
    };
    (sizes[id] + extra) * w.max(d).max(h) + 0.25
}

// Fully opaque inside this fraction of the draw distance.
pub(crate) const FADE_START: f32 = 0.85;

struct Scenery(Vec<Decor>);

impl Scenery {
    fn put(&mut self, id: usize, at: [f32; 3], size: [f32; 3], angle: f32, limit: f32) {
        let style = if id == 59 {
            sector(at[0], at[1]) as f32
        } else {
            0.
        };
        self.styled(id, at, size, angle, style, limit)
    }
    fn styled(
        &mut self,
        id: usize,
        [x, y, z]: [f32; 3],
        [w, d, h]: [f32; 3],
        angle: f32,
        style: f32,
        limit: f32,
    ) {
        let mut item = Item::place(id, [x, y, z], [w, d, h], angle, style);
        if id == 44 && (z - ground(x, y)).abs() < 0.1 {
            item = item.slope(
                (ground(x + 1., y) - ground(x - 1., y)) * 0.5,
                (ground(x, y + 1.) - ground(x, y - 1.)) * 0.5,
            );
        }
        self.0.push(Decor {
            id,
            item,
            distance: limit,
            radius: radius(id, [w, d, h]),
        });
    }

    // A child's cull circle, including its fade, must fit inside the
    // foundation's circle. Bake this once instead of grouping draws or
    // increasing the view distance of unrelated parts of the valley.
    fn support_ranges(&mut self, foundations: Vec<usize>) {
        let mut anchors = Vec::new();
        for d in &self.0 {
            let (id, [x, y, _], ..) = d.item.placement();
            match id {
                27..=29
                | 37
                | 54
                | 57..=59
                | 67..=70
                | 72..=73
                | 75..=79
                | 81..=84
                | 87
                | 90..=93
                | 98
                | 141..=144 => anchors.push((x, y, d.distance)),
                35 | 56 | 118..=121 => {
                    if let Some(s) = spans().iter().find(|s| s.center[..2] == [x, y]) {
                        for [u, v, _] in s.ends {
                            anchors.push((u, v, d.distance + s.half / FADE_START));
                        }
                    }
                }
                _ => {}
            }
        }
        anchors.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        for (b, i) in blocks().iter().zip(foundations) {
            let start = anchors.partition_point(|p| p.0 < b.x - b.hx);
            let host = &mut self.0[i];
            if b.kind == 4 {
                host.distance = host.distance.max(288.);
            }
            for &(x, y, reach) in &anchors[start..] {
                if x > b.x + b.hx {
                    break;
                }
                if (y - b.y).abs() <= b.hy {
                    host.distance = host
                        .distance
                        .max(reach + Vec3::new(x - b.x, y - b.y, 0.).length() / FADE_START);
                }
            }
        }
    }

    fn cliffs_and_roofs(&mut self, rand: &mut impl FnMut() -> f32) -> Vec<usize> {
        use std::f32::consts::{FRAC_PI_2, PI};
        let mut foundations = Vec::with_capacity(blocks().len());
        let mut freight = [0; 4];
        for (i, b) in blocks().iter().enumerate() {
            let (x, y, z) = (b.x, b.y, b.top);
            if b.kind >= wards::FIRST {
                let (shape, face, sill) = wards::plan(b);
                let id = WARD + sector(x, y) * 4 + shape;
                foundations.push(self.0.len());
                let tint = ((i * 37) % 107) as f32 / 107.;
                self.styled(
                    id,
                    [x, y, sill],
                    [1.; 3],
                    f32::from(face) * FRAC_PI_2,
                    tint,
                    [321., 361., 490., 224.][shape],
                );
                continue;
            }
            let rock = 48 + (i + i / 7) % 3;
            let id = [rock, 19, 20, 21, rock, 19][b.kind as usize];
            let (w, d, h) = (2. * b.hx, 2. * b.hy, z - b.base);
            let area = sector(x, y);
            let range = (105. + 13. * h.max(w.max(d) * 0.6)).min(390.);
            // The basalt asset's crown is at 1.02. Keep every landing surface
            // flush with the collision box, even on the tallest needle.
            let high = if id == 21 { h / 1.02 } else { h };
            let bearing = spans()
                .iter()
                .any(|s| s.arch() && s.ends.contains(&[x, y, z]));
            let waymark = id == 21 && (bearing || landing(x, y));
            // A mask marks the pump faces. Only the unoccupied walks get
            // an eclipse. The old two rib heights now vary the tile patina
            // while keeping subsequent cliff and garden seeds identical.
            let mut pumps = 0u8;
            let finish = if id == 21 {
                let mut patina = 0.;
                if h > 10. {
                    for (bit, side) in [(1, -1.), (2, 1.)] {
                        if (i % 3 != 0 && side > 0.) || i % 4 == 1 {
                            if !bearing {
                                pumps |= bit;
                            }
                        } else {
                            patina += 0.24 * (rand() + rand());
                        }
                    }
                }
                (if waymark { 12. } else { 4. }) + f32::from(pumps) + patina
            } else if matches!(id, 19 | 48..=50) {
                area as f32 + (i * 37 % 97) as f32 * 0.01
            } else {
                area as f32
            };
            foundations.push(self.0.len());
            self.styled(id, [x, y, b.base], [w, d, high], 0., finish, range);

            let side = if i % 2 == 0 { 1. } else { -1. };
            if b.kind == 1 {
                freight[area] += 1;
                self.depot(b, i, area, freight[area], rand);
            }
            if id == 21 && h > 10. {
                for (bit, side, angle) in [(1, -1., 0.), (2, 1., PI)] {
                    if pumps & bit != 0 {
                        let k = (w / 6.8).min(1.23);
                        self.put(
                            39,
                            [x, y + side * b.hy, z - h * 0.32],
                            [k, 0.84, k],
                            angle,
                            182.,
                        );
                    }
                }
                if i % 3 == 0
                    && !waymark
                    && !spans()
                        .iter()
                        .any(|s| s.top_at(x, y).is_some_and(|top| top - z < 14.))
                {
                    let turn = if w > d { 0. } else { FRAC_PI_2 };
                    let r = b.hx.max(b.hy);
                    let (s, c) = sin_cos(turn);
                    for side in [-1., 1.] {
                        let shift = side * r * 0.49;
                        self.put(
                            59,
                            [x + c * shift, y - s * shift, z],
                            [0.87, 0.87, 1.4 + side * 0.16],
                            turn + if side < 0. { PI } else { 0. },
                            235.,
                        );
                    }
                }
            }
            if matches!(id, 48..=50) {
                let details = self.0.len();
                let updraft = b.kind == 4
                    && spillway::lifts()
                        .iter()
                        .any(|l| l.plate[0] == x && l.plate[1] == y + 10.);
                if h > 4. {
                    if area < 2 || b.kind == 4 || i % 4 == 1 {
                        for j in 0..5 {
                            let face = (i + j / 2) % 4;
                            let angle = face as f32 * FRAC_PI_2;
                            let (sn, cs) = sin_cos(angle);
                            let (across, depth) = if face % 2 == 0 {
                                (b.hx, b.hy)
                            } else {
                                (b.hy, b.hx)
                            };
                            let t = rand();
                            let k = (0.84 + rand() * 0.83).min(0.43 * across);
                            if b.kind == 4 && (face == 0 || (updraft && face == 2)) {
                                // The water runs down the front. On working
                                // dams the pressure lines own the dry face.
                                continue;
                            }
                            // The seven root centres span 1.38 local units.
                            // Keep paired plants apart and inside the flat
                            // part of the crown, short of the cut corners.
                            let half = 0.69 * k;
                            let reach = 0.68 * across - half;
                            let center = if j == 4 {
                                (2. * t - 1.) * reach
                            } else {
                                let gap = half + 0.09;
                                let side = if j % 2 == 0 { -1. } else { 1. };
                                side * (gap + t * (reach - gap))
                            };
                            let edge = center - half;
                            // Fold each root over the sloping bevel, from
                            // 0.85 of the half-depth to the outside face.
                            let lip = depth * 1.012 + 0.04;
                            self.put(
                                38,
                                [x + edge * cs - lip * sn, y - edge * sn - lip * cs, z],
                                [k, (lip - depth * 0.85) / 0.60, k * 1.43],
                                angle,
                                112.,
                            );
                        }
                    }
                    // Break up sheer rock faces with planted ledges, lookouts
                    // and wind stations well above the roads.
                    if landing(x, y) || site(b) {
                        continue;
                    }
                    // Spillway gates and their paired basalt fans already
                    // own their shelves. Draw the usual random sizes before
                    // filtering so an edit here cannot reshuffle the valley.
                    let occupied = bearing || sanctuary(b) || updraft;
                    let u = x + side * b.hx * 0.31;
                    if area == 1 && i % 3 == 1 {
                        let k = 0.78 + rand() * 0.65;
                        let angle = rand() * 1.2 - 0.55;
                        if !occupied && b.kind == 4 {
                            // Rear of the intake, behind the two smaller fans.
                            self.put(37, [x, y + 2.96, z], [k.min(1.03); 3], angle * 0.35, 324.);
                        } else if !occupied {
                            self.put(37, [u, y, z], [k; 3], angle, 324.);
                        }
                    } else if area == 2 && i % 3 == 0 {
                        let k = 0.81 + rand() * 0.45;
                        let mut yaw = rand() * 6.;
                        // Run the boom parallel to any deck at hook height.
                        // Its counterweight sweeps behind the tower as well.
                        for s in spans().iter().filter(|s| !s.arch()) {
                            let [u, v] = s.axis;
                            let [cx, cy, cz] = s.center;
                            let along = (x - cx) * u + (y - cy) * v;
                            let gap = (x - cx) * v - (y - cy) * u;
                            if along.abs() < s.half + 19. * k
                                && gap.abs() < 19. * k
                                && (cz - z - 18. * k).abs() < 8. * k
                            {
                                yaw = atan2(-v, u);
                            }
                        }
                        // On the rock beside the dam the hook must face
                        // the pit. The other end stops short of the tram.
                        if spillway::lifts().iter().any(|l| {
                            (l.plate[0] - x).abs() < 19. * k
                                && (l.plate[1] - 10. - y).abs() < 11.
                                && z + 12. * k < l.lip + 14.
                        }) {
                            yaw = FRAC_PI_2;
                        }
                        if !occupied {
                            self.put(27, [x, y, z], [k; 3], yaw, 314.);
                        }
                    } else if i % 5 == 2 {
                        let angle = rand();
                        if !occupied {
                            // Small shelves get a single shelter. A wider
                            // shelf also has room to anchor the guy wires.
                            let k = (b.hx * 0.30).min(b.hy * 0.32).min(1.);
                            // A runtime upper bound on f32::clamp pulls the
                            // float-formatting panic into the web build.
                            let mut shift = (b.hx * 0.86 - 2.61 * k).max(0.).min(b.hx * 0.36);
                            let mut row = y;
                            if b.kind == 4 && area == 2 {
                                // Workshops stand behind the intake stacks.
                                shift = 0.75;
                                row += 2.76;
                            }
                            self.put(
                                58,
                                [x + side * shift, row, z],
                                [1.07 * k, 1.1 * k, 1.23 * k],
                                0.2 * side,
                                136.,
                            );
                            if b.hx >= 4.65 {
                                let turn = if side < 0. { 0. } else { PI };
                                let mast = x - side * b.hx * 0.61;
                                // The adjacent intake can stand taller than
                                // the pennant. Fly down the ledge in that bay.
                                let heading = if foundation(mast - side * 2.57, row) > z + 7.3 {
                                    FRAC_PI_2
                                } else {
                                    turn + angle * 0.35
                                };
                                self.put(59, [mast, row, z], [0.94, 0.91, 1.35], heading, 178.);
                            }
                        }
                    } else {
                        let k = 0.73 + rand() * 1.03;
                        let (yaw, style) = (rand() * 6., area as f32 + rand());
                        if !occupied {
                            let (u, row) = match (b.kind, area) {
                                (4, 0) => (x, y + 1.75),
                                (4, 2) => (u, y + 2.65),
                                _ => (u, y),
                            };
                            self.styled(
                                crate::meadow::canopy(area),
                                [u, row, z],
                                [k; 3],
                                yaw,
                                style,
                                173.,
                            );
                        }
                    }
                }
                for _ in 0..if h > 4. { 5 } else { 2 } {
                    let u = x + (rand() - 0.5) * w * 0.75;
                    let v = y + (rand() - 0.5) * d * 0.75;
                    let k = 1.19 + rand() * 1.72;
                    let angle = rand() * 6.;
                    if !bearing
                        && !sanctuary(b)
                        // Reserve the entire grille and a leaf's reach from
                        // its back edge, including on the six passive dams.
                        && (b.kind != 4 || v - 0.54 * k > y - b.hy + 1.74)
                        && (!updraft || (u - x).abs() > 2.6)
                        && self.0[details..].iter().all(|d| {
                            let (id, [a, b, _], scale, _) = d.item.placement();
                            let r = match id {
                                58 => 2.65,
                                27 => 1.53,
                                37 | 59 => 0.83,
                                23 => 0.31,
                                44 | 47 | 94 | 95 => 0.53,
                                90..=93 => 0.46,
                                _ => return true,
                            };
                            let gap = r * scale[0] + k * 0.32;
                            (u - a) * (u - a) + (v - b) * (v - b) > gap * gap
                        })
                    {
                        // Sheltered cuts catch ferns, blooms, pears or gills.
                        // Leave the sun-facing gaps to the shorter aloe.
                        let region = sector(u, v);
                        if angle < 3.72 {
                            let size = k * [0.78, 0.62, 0.51, 0.69][region];
                            let height = size * [1.57, 1., 0.95, 1.12][region];
                            self.styled(
                                [44, 47, 94, 95][region],
                                [u, v, z],
                                [size, size, height.min(2.)],
                                angle,
                                region as f32 + angle * 0.26,
                                89.,
                            );
                        } else {
                            self.styled(
                                23,
                                [u, v, z],
                                [k, k, k * 0.86],
                                angle,
                                region as f32 + (angle - 3.72) * 0.41,
                                89.,
                            );
                        }
                    }
                }
            }
            // Fallen plates sit beyond the cliff boundary. Exactly on the
            // boundary their contact shadows would instead project onto the rim.
            if matches!(id, 21 | 48..=50) {
                for j in 0..5 {
                    let a = j as f32 * FRAC_PI_2;
                    let (sn, cs) = sin_cos(a);
                    let along = rand() * 1.6 - 0.8;
                    let u = x + cs * (b.hx + 0.54) + sn * b.hx * along;
                    let v = y - sn * (b.hy + 0.54) + cs * b.hy * along;
                    if !verge(u, v, 0.28) {
                        continue;
                    }
                    let k = 0.87 + rand() * 1.73;
                    self.shale(u, v, k, rand() * 6., 62.);
                }
            }
        }
        self.paint_depots(&foundations);
        foundations
    }

    fn spillways(&mut self, rand: &mut impl FnMut() -> f32, occupied: &mut Vec<Strip>) {
        for (index, [x, y]) in FALLS.into_iter().enumerate() {
            let Pool {
                half_width,
                length,
                level,
            } = pool(index);
            let lip = foundation(x, y + 0.1);
            let raised = spillway::active(index);
            // One unbroken plane per reservoir. Its perimeter sits behind the
            // bank or under the headwall, including at grazing camera angles.
            self.styled(
                30,
                [x, y - length * 0.5, level],
                [2. * half_width, length, 1.],
                0.,
                3.,
                270.,
            );
            let streams = SPILLWAYS[index];
            let district = sector(x, y);
            let drop = lip - level;
            for &[offset, width] in streams {
                let u = x + offset;
                // Only the grille and the water stretch. Keep the two bronze
                // rails the same thickness on the narrow and wide outlets.
                self.styled(
                    WEIR,
                    [u, y, lip],
                    [width, 1., 1.],
                    0.,
                    district as f32,
                    270.,
                );
                for sign in [-1., 1.] {
                    self.put(
                        WEIR + 1,
                        [u + sign * (width * 0.5 + 0.063), y, lip],
                        [1.; 3],
                        0.,
                        270.,
                    );
                }
                self.styled(
                    30,
                    [u, y - 1.02, level],
                    [width, 1., drop - 0.314],
                    0.,
                    1.,
                    270.,
                );
                self.put(55, [u, y - 1.06, level], [width / 7.7, 1., 1.], 0., 100.);
                let count = 9 / streams.len();
                let step = width / count as f32;
                for i in 0..count {
                    let pos = u - width * 0.5 + (i as f32 + 0.5) * step;
                    self.styled(
                        30,
                        [pos, y - 0.83 - rand() * 0.53, level],
                        [step * 1.56, 1., 0.51 + rand()],
                        0.,
                        2.,
                        116.,
                    );
                }
            }
            // The ledge seals the small gap between the falling sheet and the
            // cut rock. Above it each district controls the water differently.
            self.put(
                [48, 19, 20, 21][district],
                [x, y + 0.04, lip - 0.81],
                [10.5, 1.61, 0.8],
                0.,
                270.,
            );
            if raised {
                // Leave room for the ore hopper to pass south of the
                // winches and for the canal palms behind the arch.
                let inset = if district == 2 { 5.12 } else { 4.47 };
                self.put(HEADGATE + district, [x, y + inset, lip], [1.; 3], 0., 342.);
                for id in [WEIR + 2, WEIR + 3 + district] {
                    self.styled(id, [x, y + 6.03, lip], [1.; 3], 0., district as f32, 191.);
                }
            }
            match district {
                0 if index % 2 != 0 => {
                    if !raised {
                        self.put(56, [x, y + 0.11, lip - 0.32], [4.78, 5.79, 3.7], 0., 246.);
                    }
                    // Work along the sill from left to right. The stream
                    // widths include the entire falling sheet.
                    let mut left = -4.85;
                    for &[offset, width] in streams.iter().chain([[4.85, 0.]].iter()) {
                        let right = offset - 0.5 * width;
                        let gap = right - left;
                        if gap > 0.56 {
                            let k = ((gap - 0.08) / 1.96).min(1.12);
                            let start = x + 0.5 * (left + right) - 0.69 * k;
                            self.put(
                                38,
                                [start, y - 0.82, lip],
                                [k, 1., 0.65 + k * 1.33],
                                0.,
                                121.,
                            );
                        }
                        left = offset + 0.5 * width;
                    }
                }
                _ if raised => {}
                3 => {
                    for j in 0..3 {
                        let step = j as f32;
                        self.put(
                            21,
                            [x, y + 0.14, lip + 2.1 + step * 0.84],
                            [12.8 - 3.16 * step, 2.06, 0.89],
                            0.,
                            250.,
                        );
                    }
                    self.put(70, [x, y + 0.14, lip + 4.65], [1.36, 1.36, 1.56], 0., 237.);
                }
                _ => self.put(
                    54,
                    [x, y + 0.36, lip - 0.3],
                    [1.37, 0.97, if district == 2 { 0.98 } else { 0.49 }],
                    0.,
                    228.,
                ),
            }
            for sign in [-1., 1.] {
                let u = x + sign * 4.99;
                let face = y - 0.42;
                let side = usize::from(sign > 0.);
                match district {
                    0 if index % 2 != 0 => {
                        let k = 0.86 + 0.10 * ((index + side) % 3) as f32;
                        self.styled(
                            crate::meadow::canopy(sector(x, y)),
                            [x + sign * 4.28, y + if raised { 8.23 } else { 3.74 }, lip],
                            [k; 3],
                            sign,
                            0.85,
                            177.,
                        );
                    }
                    0 => {
                        self.put(20, [u, face, lip - 2.32], [1.37, 1.57, 2.51], 0., 175.);
                        self.put(
                            39,
                            [u, face - 0.51, lip - 3.41],
                            [0.72, 0.8, 0.81],
                            0.,
                            182.,
                        );
                        self.put(
                            59,
                            [x + sign * 4.15, y + 2.25, lip],
                            [0.78, 0.83, 0.87 + sign * 0.2],
                            sign * 0.32,
                            175.,
                        );
                    }
                    1 => {
                        // The last beam ends at 1.0085 in the baked trestle.
                        // Keep the windmill's splayed feet on that cap, above
                        // the lintel, and plant the mast stays on the rear bank.
                        let height = drop + 4.67 + ((index + side) % 3) as f32 * 1.32;
                        let base = level - 0.47;
                        self.put(57, [u, face, base], [1., 1.04, height], 0., 228.);
                        let k = 0.78 + 0.15 * side as f32;
                        self.put(
                            68,
                            [u, face, base + 1.0085 * height],
                            [k, k, 0.83 + 0.33 * side as f32],
                            sign * 0.13,
                            240.,
                        );
                        self.put(
                            59,
                            [x + sign * 3.56, y + if raised { 8.28 } else { 3.52 }, lip],
                            [0.84, 0.84, 0.77],
                            std::f32::consts::FRAC_PI_2 * (sign - 1.),
                            145.,
                        );
                    }
                    2 => {
                        self.put(
                            19,
                            [u, face, level - 0.3],
                            [1.5, 2.14, drop + 0.3],
                            0.,
                            217.,
                        );
                        for f in [0.35, 0.77] {
                            self.put(
                                39,
                                [u, face - 1., level + drop * f],
                                [0.56, 0.8, 0.91],
                                0.,
                                168.,
                            );
                        }
                        self.put(
                            28,
                            [x + sign * 3.98, y + if raised { 8.16 } else { 3.47 }, lip],
                            [0.54, 0.54, 0.47 + side as f32 * 0.19],
                            0.,
                            245.,
                        );
                    }
                    _ => {
                        self.put(
                            21,
                            [u, face, level - 0.4],
                            [1.64, 2.28, (drop + 2.61) / 1.02],
                            0.,
                            249.,
                        );
                        self.put(
                            21,
                            [u, face, level + drop * 0.82],
                            [2.05, 2.74, 0.94],
                            0.,
                            182.,
                        );
                        self.put(
                            21,
                            [u, face - 0.63, level + drop * 0.14],
                            [2.05, 3.93, 0.94],
                            0.,
                            182.,
                        );
                        self.put(
                            70,
                            [u, face - 1.77, level + drop * 0.14 + 0.95],
                            [0.87, 1., 0.93],
                            0.,
                            168.,
                        );
                    }
                }
                // A staggered line of reed tufts, boulders and an old railing
                // follows the actual water boundary, even in sloping terrain.
                for j in 0..9 {
                    let v = y - (0.085 + 0.092 * j as f32) * length;
                    let mut r = 0.;
                    while r < half_width && water(x + sign * r, v).is_some() {
                        r += 0.4;
                    }
                    let u = x + sign * (r + 0.61);
                    if nearby(u, v, 0.71).next().is_some()
                        || path(u, v) < 0.26
                        || beside_stall(u, v)
                    {
                        continue;
                    }
                    let bank = ground(u, v);
                    let k = 0.84 + rand() * 0.92;
                    match (j + index) % 5 {
                        0 => {
                            let yaw = 1.56 + rand() * 0.19;
                            for shift in [0., 0.8, 1.6] {
                                let rail = Strip::new(u + sign * shift, v, yaw, 2.16, 0.13);
                                if self.fence(rail, occupied, 105.) {
                                    break;
                                }
                            }
                        }
                        1 => {
                            let yaw = rand() * 6.;
                            let r = 0.83 * k;
                            for shift in [0., 0.87, 1.74, 2.61] {
                                let a = u + sign * shift;
                                let roots = Strip::new(a, v, 0., r, r);
                                if verge(a, v, r)
                                    && !occupied.iter().any(|&p| roots.overlaps(p))
                                    && water(a - sign * 0.5 * k, v).is_none()
                                {
                                    self.styled(
                                        93,
                                        [a, v, ground(a, v) - 0.09],
                                        [k; 3],
                                        yaw,
                                        0.82,
                                        126.,
                                    );
                                    occupied.push(roots);
                                    break;
                                }
                            }
                        }
                        2 => self.shale(u, v, k, rand() * 6., 79.),
                        _ => self.styled(
                            44,
                            [u, v, bank],
                            [1.65 * k, 1.65 * k, 2.42 * k],
                            rand() * 6.,
                            0.76,
                            60.,
                        ),
                    }
                }
            }
        }
    }

    fn landmarks(&mut self) {
        for span in spans() {
            let [u, v] = span.axis;
            let yaw = atan2(-v, u);
            if span.arch() {
                let [dx, dy] = span.grade();
                let size = [span.half, span.depth, span.height];
                let id = span.arch_mesh();
                let item = Item::place(id, span.center, size, yaw, 0.).slope(dx, dy);
                self.0.push(Decor {
                    id,
                    item,
                    radius: radius(id, size) + (span.ends[1][2] - span.ends[0][2]).abs() * 0.5,
                    distance: 377.,
                });
                continue;
            }
            if span.crossing < crossings().len() {
                self.put(35, span.center, [span.half / 11.94, 0.85, 1.12], yaw, 242.);
                for [x, y, top] in span.ends {
                    self.put(
                        57,
                        [x, y, top - 0.1],
                        [1.14, 1.14, span.center[2] - top + 0.1],
                        yaw,
                        242. + span.half / FADE_START,
                    );
                }
                continue;
            }
            let [dx, dy] = span.grade();
            let item = Item::place(35, span.center, [span.half / 11.94, 0.85, 1.12], yaw, 0.)
                .slope(dx, dy);
            self.0.push(Decor {
                item,
                id: 35,
                radius: span.half + (span.ends[0][2] - span.ends[1][2]).abs() * 0.5 + 3.,
                distance: 314.,
            });
        }
    }
}

// Bottom vertices of the baked mesh, shared by every instance. The shale
// mesh contains six separate stones. A single centre sample leaves the
// downhill stones suspended, particularly at the edge of a triangle.
fn contact_points(id: usize) -> Vec<[f32; 3]> {
    archive::field()
        .nth(id)
        .unwrap()
        .points()
        .chunks_exact(16)
        .filter_map(|v| {
            let point = [0, 4, 8].map(|i| f32::from_le_bytes(v[i..i + 4].try_into().unwrap()));
            (point[2] < -0.015).then_some(point)
        })
        .collect()
}

fn gradient(x: f32, y: f32, r: f32) -> [f32; 2] {
    [
        (ground(x + r, y) - ground(x - r, y)) / (2. * r),
        (ground(x, y + r) - ground(x, y - r)) / (2. * r),
    ]
}

impl Scenery {
    fn shale(&mut self, x: f32, y: f32, mut k: f32, yaw: f32, limit: f32) {
        if spillway::on_approach(x, y, k * 1.36) {
            return;
        }
        static FEET: std::sync::OnceLock<Vec<[f32; 3]>> = std::sync::OnceLock::new();
        let feet = FEET.get_or_init(|| contact_points(51));
        let (s, c) = sin_cos(yaw);
        let z = ground(x, y);
        for _ in 0..3 {
            let [gx, gy] = gradient(x, y, k * 0.79);
            let height = 1.3 * k;
            let mut base = z - 0.06;
            let fits = feet.iter().all(|&[u, v, w]| {
                let dx = k * (u * c + v * s);
                let dy = k * (v * c - u * s);
                base = base.min(ground(x + dx, y + dy) - gx * dx - gy * dy - w * height - 0.012);
                z - base < 0.19 * k && path(x + dx, y + dy) > 0.08
            });
            if fits {
                let size = [k, k, height];
                self.0.push(Decor {
                    item: Item::place(51, [x, y, base], size, yaw, 0.).slope(gx, gy),
                    id: 51,
                    distance: limit,
                    radius: radius(51, size) + k * (gx.abs() + gy.abs()),
                });
                break;
            }
            k *= 0.66;
        }
    }

    // art/updraft.py seats the intake four metres behind the plate. Fit
    // whole sections of pipe between the couplings on each dam, allowing
    // the last pipe to run two centimetres into the return bend.
    fn pressure_lift(&mut self, lift: spillway::Lift) {
        const REACH: f32 = 168.;
        let [x, y, z] = lift.plate;
        let wall = y - 4.;
        self.put(TURBINE, lift.plate, [1.; 3], 0., REACH);
        self.put(TURBINE + 1, [x, wall, z], [1.; 3], 0., REACH);
        let run = lift.lip - z - 4. - 1.97;
        let sections = (run / 4.).round().max(1.) as usize;
        let stride = run / sections as f32;
        for i in 0..sections {
            self.put(
                TURBINE + 2,
                [x, wall, z + 4. + stride * i as f32],
                [1., 1., stride * 0.25],
                0.,
                REACH,
            );
        }
        self.put(TURBINE + 3, [x, wall, lift.lip], [1.; 3], 0., REACH);
    }

    fn launch_plates(&mut self) {
        let feet = contact_points(15);
        for &[x, y, z] in pads() {
            if let Some(&lift) = spillway::lifts().iter().find(|l| l.plate == [x, y, z]) {
                self.pressure_lift(lift);
                continue;
            }
            let [gx, gy] = gradient(x, y, 1.75);
            // Preserve the luminous ring at z+0.12. Extend the 20 cm base
            // only where the supporting plane falls away underneath it.
            let h = feet
                .iter()
                .map(|&[u, v, _]| (z + 0.12 + gx * u + gy * v - ground(x + u, y + v) + 0.01) / 0.20)
                .fold(1., f32::max);
            let size = [1., 1., h];
            self.0.push(Decor {
                id: 15,
                item: Item::place(15, [x, y, z + 0.12 * (1. - h)], size, 0., 0.).slope(gx, gy),
                distance: 140.,
                radius: radius(15, size),
            });
        }
    }
}

pub(crate) fn beside_stall(x: f32, y: f32) -> bool {
    lots()
        .iter()
        .any(|p| (p.x - x).abs() < 3.4 && (p.y - y).abs() < 3.4)
}

// Ground atlas. Paving, basin depth, churn and contact occlusion.
pub fn shade() -> Vec<u8> {
    const SIDE: i32 = 1536;
    let mut rgba = vec![255u8; (SIDE * SIDE * 4) as usize];
    for b in blocks() {
        let h = b.top - ground(b.x, b.y);
        let scale = SIDE as f32 / 1000.;
        let coord = |x: f32| (x * scale).round() as i32;
        let x = b.x + 500.;
        let y = b.y + 140.;
        for j in coord(y - b.hy - 4.).max(0)..coord(y + b.hy + 4.).min(SIDE) {
            for i in coord(x - b.hx - 4.).max(0)..coord(x + b.hx + 4.).min(SIDE) {
                let u = (i as f32 + 0.5) / scale - x;
                let v = (j as f32 + 0.5) / scale - y;
                let k = ((i + j * SIDE) * 4) as usize;
                let dx = (u.abs() - b.hx).max(0.);
                let dy = (v.abs() - b.hy).max(0.);
                let falloff = 1. / (1. + (dx * dx + dy * dy) * 0.73);
                let weight = (h * 0.35).clamp(0.27, 1.);
                rgba[k + 3] = rgba[k + 3].min((255. - 112. * weight * falloff) as u8);
            }
        }
    }
    streets::imprint(&mut rgba, SIDE);
    // Store depth and churn in the same atlas.
    let scale = SIDE as f32 / 1000.;
    for (index, [x, y]) in FALLS.into_iter().enumerate() {
        let level = pool(index).level;
        let center = [((x + 500.) * scale) as i32, ((y + 140.) * scale) as i32];
        for j in (center[1] - 139).max(0)..(center[1] + 4).min(SIDE) {
            for i in (center[0] - 54).max(0)..(center[0] + 54).min(SIDE) {
                let u = (i as f32 + 0.5) / scale - 500.;
                let v = (j as f32 + 0.5) / scale - 140.;
                let k = ((i + j * SIDE) * 4) as usize;
                let dx = SPILLWAYS[index]
                    .iter()
                    .map(|&[offset, width]| ((u - x - offset).abs() - width * 0.468).max(0.))
                    .fold(f32::INFINITY, f32::min);
                let dy = v - y + 1.02;
                rgba[k + 1] = ((level - ground(u, v)) * 255.).clamp(0., 255.) as u8;
                rgba[k + 2] = ((dx * dx + dy * dy) * 19.).min(255.) as u8;
            }
        }
    }
    rgba
}

#[test]
fn the_whole_basin_has_working_settlements() {
    let props = scenery();
    let count = |id| props.iter().filter(|p| p.id == id).count();
    assert_eq!(
        count(55),
        SPILLWAYS.iter().map(|entry| entry.len()).sum::<usize>()
    );
    assert!(count(52) >= 50, "sparse market lighting");
    assert!(count(37) >= 24, "wind farm lost its turbines");
    assert!(count(27) >= 12, "ore valley lost its cranes");
    assert!(
        count(39) >= FALLS.len() * 2 + 16,
        "missing caldera machinery"
    );
    assert!(
        count(118) + count(119) + count(121) >= 15,
        "no natural skyline"
    );
    assert_eq!(count(120), 6, "lost pipe crossing");
}

#[test]
fn all_routes_reach_furnished_ground_in_every_district() {
    let mut counts = [0usize; 4];
    for lot in lots() {
        let (x, y) = (lot.x, lot.y);
        let area = sector(x, y);
        counts[area] += 1;
        assert!(verge(x, y, 2.4));
        assert!(nearby(x, y, 3.54).next().is_none());
        assert!(lot.base <= ground(x, y) && lot.top >= ground(x, y));
        assert!(lot.top - lot.base < 1.);
    }
    for count in counts {
        assert!(count >= 30, "underserved district {counts:?}");
    }
    for &[x, y] in crossings() {
        assert!(
            lots().iter().any(|lot| (x - lot.x).hypot(y - lot.y) < 49.),
            "empty crossroads {x},{y}"
        );
    }
}

#[test]
fn each_waterfall_catches_every_stream_and_its_spray() {
    let mut variety = [false; 3];
    for (i, [x, y]) in FALLS.into_iter().enumerate() {
        let channels = SPILLWAYS[i];
        variety[channels.len() - 1] = true;
        let mut edge = -5.;
        for &[offset, width] in channels {
            let left = offset - width * 0.5;
            assert!(width > 0. && left > edge && offset + width * 0.5 < 5.);
            edge = left + width;
            for k in 0..=32 {
                let u = x + left + width * k as f32 / 32.;
                assert_eq!(water(u, y - 1.02), Some(pool(i).level));
                assert_eq!(water(u, y - 1.06), Some(pool(i).level));
            }
        }
    }
    assert!(variety.into_iter().all(|v| v));
}

#[test]
fn tall_landmarks_keep_their_tops_after_the_base_leaves_the_frame() {
    for (id, height) in [
        (27, 26.5),
        (28, 22.2),
        (37, 18.9),
        (54, 7.7),
        (59, 7.5),
        (68, 8.1),
    ] {
        let mut count = 0;
        for d in scenery().iter().filter(|d| d.id == id) {
            let scale = d.item.placement().2;
            assert!(d.radius >= scale[2] * height, "clipped mesh {id}");
            count += 1;
        }
        assert!(count > 0, "missing mesh {id}");
    }
}

#[test]
fn shadows_have_footing_and_leave_open_ground() {
    let pixels = shade();
    // The unused fourth channel now carries contact darkening independently
    // of the direction of the sun, including in an existing cast shadow.
    let occlusion = |x: f32, y: f32| {
        let i = ((x + 500.) * 1.536) as usize;
        let j = ((y + 140.) * 1.536) as usize;
        pixels[(i + j * 1536) * 4 + 3]
    };
    assert!(occlusion(4.47, 14.) < 228);
    assert!(occlusion(0., 0.) > 230);
    for d in scenery().iter().filter(|d| d.id == 135) {
        let [x, y, _] = d.item.placement().1;
        assert!(occlusion(x, y) < 229, "unseated wood at {x},{y}");
    }
    assert!(pixels.chunks_exact(4).all(|p| p[3] >= 135));
}

#[test]
fn the_high_routes_match_the_physical_decks() {
    for s in spans().iter().filter(|s| !s.arch()) {
        let deck = scenery()
            .iter()
            .find(|d| d.id == 35 && d.item.placement().1 == s.center)
            .expect("missing planks; fix: draw all surveyed bridges");
        assert_eq!(deck.item.grade(), s.grade());
        assert!((deck.item.placement().2[0] * 11.94 - s.half).abs() < 0.01);
    }
}

#[test]
fn landmarks_are_rooted_in_their_own_districts() {
    for (id, region, min) in [(71, 0, 3), (74, 1, 2), (77, 2, 2), (82, 3, 3)] {
        let mut n = 0;
        for d in scenery().iter().filter(|d| d.id == id) {
            let (_, [x, y, z], _, _) = d.item.placement();
            assert_eq!(sector(x, y), region);
            assert!(!reserved(x, y, 12.));
            if id == 71 {
                assert!((water(x, y).unwrap() - z).abs() < 0.25);
            } else if id != 74 {
                assert!((floor(x, y) - z).abs() < 0.1);
                assert!(!landing(x, y));
            }
            n += 1;
        }
        assert!(n >= min, "missing district {region} landmarks, found {n}");
    }
}
