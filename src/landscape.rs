//! Static terrain and instance placements. Ground vertices are the same samples as collision.
use crate::{
    render::{Item, LAYOUT},
    world::*,
};
use exact_game_core::math::{atan2, sin_cos, Vec3};
use exact_game_render_core::{GeometryId, Registrar};

mod districts;
#[cfg(test)]
mod placement;
use districts::*;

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

pub fn kit(r: &mut Registrar<'_>) -> Vec<GeometryId> {
    let mut kit = models(r, field_parts(), false);
    assert!(
        kit.len() == 101,
        "incomplete field kit; fix: bake the full Blender library"
    );
    // Keep the painted corners and coping at range. The corrugations
    // between them become subpixel lines long before the building fades.
    for (offset, (source, faces)) in field_parts().skip(19).take(2).enumerate() {
        let stripped = shell(faces, offset);
        kit.extend(models(
            r,
            [(source, stripped.as_slice())].into_iter(),
            false,
        ));
    }
    kit
}

pub(crate) const DISTANT_WALL: usize = 101;

fn shell(faces: &[u8], offset: usize) -> Vec<u8> {
    let paint = [[0x84, 0x96, 0x9c], [0xe2, 0x65, 0x2f]][offset];
    faces
        .chunks_exact(10)
        .filter(|face| face[6..9] != paint)
        .flatten()
        .copied()
        .collect()
}

#[test]
fn distant_walls_keep_their_frame_and_drop_their_ribs() {
    for (i, (_, faces)) in field_parts().skip(19).take(2).enumerate() {
        let simple = shell(faces, i);
        assert_eq!(&simple[..28 * 10], &faces[..28 * 10]);
        assert!(simple.len() * 2 < faces.len() && simple.len() > 28 * 10);
    }
}

pub fn arsenal(r: &mut Registrar<'_>) -> Vec<GeometryId> {
    let kit = models(r, parts(include_bytes!("../assets/arsenal.bin")), true);
    assert_eq!(kit.len(), 7, "incomplete arsenal; fix: bake art/arsenal.py");
    kit
}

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
pub(crate) fn field_parts() -> impl Iterator<Item = (&'static [u8], &'static [u8])> {
    parts(include_bytes!("../assets/frontier.bin"))
        .chain(parts(include_bytes!("../assets/basin.bin")))
}

fn models<'a>(
    r: &mut Registrar<'_>,
    data: impl Iterator<Item = (&'a [u8], &'a [u8])>,
    held: bool,
) -> Vec<GeometryId> {
    let mut kit = Vec::new();
    for (source, faces) in data {
        let (n, m) = (source.len() / 16, faces.len() / 10);
        let mut dst = Vec::with_capacity(m * 144);
        let sheets = !held && matches!(kit.len(), 23 | 37 | 38 | 42..=45 | 47 | 59 | 88..=97);
        let borders = sheets.then(|| borders(n, faces));
        for (i, f) in faces.chunks_exact(10).enumerate() {
            let tri = corners(f).map(|index| {
                let p = &source[index * 16..];
                let at = |j| f32::from_le_bytes(p[j..j + 4].try_into().unwrap());
                (
                    Vec3::new(at(0), at(4), at(8)),
                    [12, 13, 14].map(|j| p[j] as i8 as f32 / 127.),
                )
            });
            let n = (tri[1].0 - tri[0].0)
                .cross(tri[2].0 - tri[0].0)
                .normalize_or_zero();
            let color = u32::from_be_bytes([0, f[6], f[7], f[8]]);
            let open = borders.as_ref().map_or([false; 3], |edges| edges[i]);
            for (k, (p, normal)) in tri.into_iter().enumerate() {
                // Reuse the hull attribute for barycentric distances. A shared
                // edge stays at one across the triangle and never gets ink.
                let (hull, line) = if open.contains(&true) {
                    ([0, 1, 2].map(|j| u8::from(j == k || !open[j]) as f32), -1.)
                } else {
                    (normal, 1.)
                };
                vertex(
                    &mut dst,
                    [p.x, p.y, p.z],
                    if held {
                        1. + f[9] as f32
                    } else {
                        -1. - f[9] as f32
                    },
                    [n.x, n.y, n.z],
                    color,
                    hull,
                    if held { 0.088 } else { line },
                );
            }
        }
        kit.push(r.geometry(&LAYOUT, dst, None));
    }
    kit
}

pub fn terrain(r: &mut Registrar<'_>) -> GeometryId {
    let mut verts = Vec::with_capacity(251 * 251 * 48);
    let mut indices = Vec::with_capacity(250 * 250 * 6);
    for j in 0..=250 {
        for i in 0..=250 {
            let x = i as f32 * 4. - 500.;
            let y = j as f32 * 4. - 140.;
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
            if i < 250 && j < 250 {
                let a = i + 251 * j;
                indices.extend_from_slice(&[a, a + 1, a + 252, a, a + 252, a + 251]);
            }
        }
    }
    r.geometry(&LAYOUT, verts, Some(indices))
}

pub struct Decor {
    pub id: usize,
    pub item: Item,
    pub distance: f32,
    pub radius: f32,
}

// Outlet centre and width in metres, measured along each lip in FALLS.
// The falling sheets, splash particles and foam atlas share this survey.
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

fn place_scenery() -> Vec<Decor> {
    let mut seed = 761u32;
    let mut rand = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    };
    let mut scene = Scenery(Vec::new());
    let foundations = scene.cliffs_and_roofs(&mut rand);
    scene.spillways(&mut rand);
    scene.settlements(&mut rand);
    scene.landmarks();
    scene.launch_plates();
    scene.districts();
    scene.support_ranges(foundations);
    scene.skyline(&mut rand);
    scene.0.extend(furnishings());
    scene.0
}

// Bound the entire baked model about its base. A footprint alone loses
// crane booms and turbine blades when looking up from below the landmark.
pub(crate) fn radius(id: usize, [w, d, h]: [f32; 3]) -> f32 {
    static RADII: std::sync::OnceLock<Vec<f32>> = std::sync::OnceLock::new();
    let sizes = RADII.get_or_init(|| {
        field_parts()
            .map(|(vertices, _)| {
                vertices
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
        IBIS => 11.,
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
        self.styled(id, at, size, angle, 0., limit)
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
        if matches!(id, 44 | 53) && (z - ground(x, y)).abs() < 0.1 {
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
                | 98 => anchors.push((x, y, d.distance)),
                35 | 56 => {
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
        for (i, b) in blocks().iter().enumerate() {
            let (x, y, z) = (b.x, b.y, b.top);
            let rock = 48 + (i + i / 7) % 3;
            let id = [rock, 19, 20, 21, rock, 19][b.kind as usize];
            let (w, d, h) = (2. * b.hx, 2. * b.hy, z - b.base);
            let area = sector(x, y);
            let range = (105. + 13. * h.max(w.max(d) * 0.6)).min(390.);
            // The basalt asset's crown is at 1.02. Keep every landing surface
            // flush with the collision box, even on the tallest needle.
            let high = if id == 21 { h / 1.02 } else { h };
            let finish = if id == 19 {
                area as f32 + (i * 37 % 97) as f32 * 0.01
            } else {
                area as f32
            };
            foundations.push(self.0.len());
            self.styled(id, [x, y, b.base], [w, d, high], 0., finish, range);

            let bearing = spans()
                .iter()
                .any(|s| s.arch() && s.ends.contains(&[x, y, z]));
            let side = if i % 2 == 0 { 1. } else { -1. };
            if b.kind == 1 {
                self.depot(b, i, area, rand);
            }
            if id == 21 {
                // Bronze collars and inset ribs wrap the tall pylons. The same
                // coolant impeller that feeds the falls reappears in the court.
                let foot = (h * 0.31).min(5.8);
                self.put(21, [x, y, b.base], [w + 0.53, d + 0.53, foot], 0., 148.);
                self.put(
                    21,
                    [x, y, z - h * 0.15],
                    [w + 0.32, d + 0.32, (h * 0.045).min(1.25)],
                    0.,
                    176.,
                );
                if h > 10. {
                    for s in [-1., 1.] {
                        let angle = if s > 0. { 0. } else { PI };
                        if (i % 3 != 0 && s < 0.) || i % 4 == 1 {
                            if bearing {
                                continue;
                            }
                            let k = (w / 6.8).min(1.23);
                            self.put(
                                39,
                                [x, y - s * b.hy, z - h * 0.32],
                                [k, 0.84, k],
                                angle,
                                182.,
                            );
                        } else {
                            for j in [-1., 1.] {
                                self.put(
                                    21,
                                    [x + j * w * 0.31, y - s * b.hy, b.base + foot * 0.33],
                                    [0.72, 0.63, h * (0.55 + 0.18 * rand())],
                                    angle,
                                    143.,
                                );
                            }
                        }
                    }
                    if i % 3 == 0
                        && !bearing
                        && !landing(x, y)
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
            }
            if matches!(id, 48..=50) {
                let details = self.0.len();
                if h > 4. {
                    if area < 2 || b.kind == 4 || i % 4 == 1 {
                        for j in 0..5 {
                            let face = (i + j / 2) % 4;
                            let angle = face as f32 * FRAC_PI_2;
                            let (sn, cs) = sin_cos(angle);
                            let (a, b) = if face % 2 == 0 {
                                (b.hx, b.hy)
                            } else {
                                (b.hy, b.hx)
                            };
                            let edge = (rand() - 0.5) * 1.3 * a - 0.67;
                            let k = 0.84 + rand() * 0.83;
                            self.put(
                                38,
                                [x + edge * cs - b * sn, y - edge * sn - b * cs, z],
                                [k, 1., k * 1.43],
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
                    let occupied = bearing || sanctuary(b);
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
                        if !occupied {
                            self.put(27, [x, y, z], [k; 3], yaw, 314.);
                        }
                    } else if i % 5 == 2 {
                        let angle = rand();
                        if !occupied {
                            // Small shelves get a single shelter. A wider
                            // shelf also has room to anchor the guy wires.
                            let k = (b.hx * 0.30).min(b.hy * 0.32).min(1.);
                            let mut shift = (b.hx * 0.86 - 2.61 * k).clamp(0., b.hx * 0.36);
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
                                self.put(
                                    59,
                                    [x - side * b.hx * 0.61, row, z],
                                    [0.94, 0.91, 1.35],
                                    turn + angle * 0.35,
                                    178.,
                                );
                            }
                        }
                    } else {
                        let k = 0.73 + rand() * 1.03;
                        let (yaw, style) = (rand() * 6., area as f32 + rand());
                        if !occupied {
                            let row = if b.kind == 4 && area == 2 {
                                y + 2.65
                            } else {
                                y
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
                        && self.0[details..].iter().all(|d| {
                            let (id, [a, b, _], scale, _) = d.item.placement();
                            let r = match id {
                                58 => 2.65,
                                27 => 1.53,
                                37 | 59 => 0.83,
                                23 => 0.31,
                                90..=93 => 0.46,
                                _ => return true,
                            };
                            let gap = r * scale[0] + k * 0.32;
                            (u - a) * (u - a) + (v - b) * (v - b) > gap * gap
                        })
                    {
                        self.put(23, [u, v, z], [k, k, k * 0.86], angle, 89.);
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
        foundations
    }

    fn spillways(&mut self, rand: &mut impl FnMut() -> f32) {
        for (index, [x, y]) in FALLS.into_iter().enumerate() {
            let Pool {
                half_width,
                length,
                level,
            } = pool(index);
            let lip = floor(x, y + 0.1);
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
                self.styled(30, [u, y - 0.78, level], [width, 1., drop], 0., 1., 270.);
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
            match district {
                0 if index % 2 != 0 => {
                    self.put(56, [x, y + 0.11, lip - 0.32], [4.78, 5.79, 3.7], 0., 246.);
                    for j in 0..6 {
                        let u = x + j as f32 * 1.62 - 4.96;
                        let k = 1. + (j * 7 % 4) as f32 * 0.21;
                        self.put(38, [u, y - 0.65, lip], [1.04, 1., k], 0., 112.);
                    }
                }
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
                        let k = 0.83 + 0.18 * ((index + side) % 3) as f32;
                        self.styled(
                            crate::meadow::canopy(sector(x, y)),
                            [u, y + 0.93, lip],
                            [k; 3],
                            sign,
                            0.85,
                            177.,
                        );
                        self.put(38, [u - 0.73, face - 0.21, lip], [1.2, 1.1, 2.31], 0., 121.);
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
                        let height = drop + 4.13 + ((index + side) % 3) as f32 * 1.32;
                        self.put(57, [u, face, level - 0.47], [0.72, 0.77, height], 0., 228.);
                        let k = 0.83 + 0.33 * side as f32;
                        self.put(
                            68,
                            [u, face, level + height - 0.52],
                            [k; 3],
                            sign * 0.17,
                            240.,
                        );
                        self.put(
                            59,
                            [u, face - 0.66, level + drop * 0.39],
                            [0.84, 0.84, 0.77],
                            1.57 * (sign - 1.),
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
                            [x + sign * 3.98, y + 3.47, lip],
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
                        0 => self.put(53, [u, v, bank], [0.91, 1., 1.], 1.56 + rand() * 0.19, 105.),
                        1 => self.styled(93, [u, v, bank], [k; 3], rand() * 6., 0.82, 126.),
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

    fn settlements(&mut self, rand: &mut impl FnMut() -> f32) {
        use std::f32::consts::{FRAC_PI_2, PI};
        // A crossing is the shared address of a small roadside settlement.
        // Hang the light strands across an open approach, with both uprights
        // grounded. In the mine, freight portals straddle the rails instead.
        for (i, &[x, y]) in crossings().iter().enumerate() {
            let area = sector(x, y);
            let choice = (17 * i + i / 5) % 11;
            for j in 0..if choice % 3 == 0 { 3 } else { 2 } {
                let industrial = (area == 2 || (area == 3 && choice % 2 == 0)) && j == 0;
                let span = if industrial {
                    5.72
                } else {
                    7.67 + rand() * 4.48
                };
                let mut a = if (i + j) % 2 == 0 { 0. } else { FRAC_PI_2 };
                if j == 2 {
                    a += PI;
                }
                let mut offset = 5. + rand() * 9.;
                for _ in 0..12 {
                    let (sn, cs) = sin_cos(a);
                    let (u, v) = (x + offset * sn, y + offset * cs);
                    let at = |t: f32| (u + t * cs, v - t * sn);
                    let (l, m) = at(-span);
                    let (r, n) = at(span);
                    if !reserved(u, v, span + 1.)
                        && verge(l, m, 0.63)
                        && verge(r, n, 0.63)
                        && !beside_stall(l, m)
                        && !beside_stall(r, n)
                        && nearby(u, v, 2.).next().is_none()
                        && water(u, v).is_none()
                    {
                        let z = ground(l, m).min(ground(r, n));
                        if z + 2.7 > ground(u, v) && (ground(l, m) - ground(r, n)).abs() < 2.4 {
                            if industrial {
                                self.put(54, [u, v, z - 0.24], [span / 3.36, 1.32, 1.23], a, 194.);
                            } else {
                                self.put(52, [u, v, z + 6.42], [span / 8.5, 1., 1.], a, 158.);
                                if (area < 2 && j == 0) || choice % 4 == 2 {
                                    self.put(
                                        FLAGS,
                                        [u, v, z + 5.88],
                                        [span / 5.5, 1., 1.],
                                        a,
                                        149.,
                                    );
                                }
                            }
                            for sign in [-1., 1.] {
                                let (px, py) = at(sign * span);
                                // Rails continue away from the poles, framing the
                                // shoulder without drawing a wall across the road.
                                let rail = a + FRAC_PI_2 + rand() * 0.31 - 0.15;
                                let (sin, cos) = sin_cos(rail);
                                for k in 0..=choice % 3 {
                                    let t = 2.34 + k as f32 * 4.17;
                                    let (ox, oy) = (px + t * cos, py - t * sin);
                                    if !verge(ox, oy, 0.83)
                                        || beside_stall(ox, oy)
                                        || beside_stall(ox + 2. * cos, oy - 2. * sin)
                                    {
                                        break;
                                    }
                                    self.put(53, [ox, oy, ground(ox, oy)], [1.; 3], rail, 84.);
                                }
                                if sign > 0. && industrial {
                                    self.put(59, [px, py, z + 9.2], [1., 1., 1.21], a, 178.);
                                }
                            }
                            break;
                        }
                    }
                    offset += 1.34;
                    a += if i % 2 == 0 { 0.14 } else { -0.14 };
                }
            }

            // Preserve the seeded lanterns and rails at subsequent junctions.
            // The original survey used one draw for direction, one for height
            // and a third only on stone arches for the course thickness.
            if choice < 5 && !reserved(x, y, 54.) {
                rand();
                if let Some(s) = spans().iter().find(|s| s.crossing == i) {
                    rand();
                    let [u, v] = s.axis;
                    let yaw = atan2(-v, u);
                    if s.arch() {
                        rand();
                        self.put(56, s.center, [s.half, s.depth, s.height], yaw, 377.);
                    } else {
                        self.put(35, s.center, [s.half / 11.94, 0.85, 1.12], yaw, 242.);
                        for [x, y, top] in s.ends {
                            self.put(
                                57,
                                [x, y, top - 0.1],
                                [1.14, 1.14, s.center[2] - top + 0.1],
                                yaw,
                                242. + s.half / FADE_START,
                            );
                        }
                    }
                }
            }
        }
    }

    fn landmarks(&mut self) {
        for span in spans().iter().filter(|s| s.crossing >= crossings().len()) {
            let [u, v] = span.axis;
            let yaw = atan2(-v, u);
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

    fn skyline(&mut self, rand: &mut impl FnMut() -> f32) {
        // Shattered needles and the machinery of the next valley carry the
        // silhouette beyond all four edges of the playable basin.
        for i in 0..142 {
            let a = i as f32 * 2.39996;
            let (s, c) = sin_cos(a);
            let t = (554. + rand() * 88.) / s.abs().max(c.abs());
            let w = 19. + rand() * 43.;
            let (x, y) = (s * t, 360. + c * t);
            let area = sector(x, y);
            let h = 54. + rand() * 72. + 41. * (a * 5.).sin() + 19. * (a * 13.).sin();
            let id = if (area == 1 || area == 3) && i % 4 != 1 {
                PEAKS
            } else {
                MESA
            };
            let width = w * if id == MESA { 2.45 } else { 1.86 };
            self.styled(
                id,
                [x, y, -18.],
                [width, width * 1.07, h.max(47.)],
                a,
                area as f32,
                1590.,
            );
        }
    }
}

// Bottom vertices of the baked mesh, shared by every instance. The shale
// mesh contains six separate stones. A single centre sample leaves the
// downhill stones suspended, particularly at the edge of a triangle.
fn contact_points(id: usize) -> Vec<[f32; 3]> {
    field_parts()
        .nth(id)
        .unwrap()
        .0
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

    fn launch_plates(&mut self) {
        let feet = contact_points(15);
        for &[x, y, z] in pads() {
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

fn furnishings() -> Vec<Decor> {
    let mut items = Vec::new();
    let mut put = |id, at, size, yaw, distance| {
        items.push(Decor {
            id,
            item: Item::place(
                id,
                at,
                size,
                yaw,
                if id == 19 {
                    sector(at[0], at[1]) as f32
                } else {
                    0.
                },
            ),
            distance,
            radius: radius(id, size),
        })
    };
    for (
        i,
        &Lot {
            x,
            y,
            yaw,
            base,
            top,
            width,
            depth,
            ..
        },
    ) in lots().iter().enumerate()
    {
        let area = sector(x, y);
        // Keep rigid wheels, rails and windmill legs on a level footing
        // even beside a sloped road. The plinth reaches the lowest corner.
        let bed = [20, 19, 19, 21][area];
        let draw = [102., 173., 116., 148.][area];
        let rise = (top - base) / if bed == 21 { 1.02 } else { 1. };
        put(bed, [x, y, base], [width, depth, rise], yaw, draw);
        let id = match (area, i % 5) {
            (0, 0 | 2 | 4) => MARKET,
            (1, 0 | 3) => TENT,
            (2, 1 | 2) => BOILER,
            (3, 0 | 3 | 4) => SHRINE,
            _ => 67 + area,
        };
        let size = match id {
            TENT => 0.65,
            MARKET => 0.85,
            _ => 1.,
        };
        put(id, [x, y, top], [size; 3], yaw, draw);
        let (s, c) = sin_cos(yaw);
        for sign in [-1., 1.] {
            let shift = sign * (width * 0.5 + 0.83);
            let u = x + shift * c + 0.64 * s;
            let v = y - shift * s + 0.64 * c;
            if !verge(u, v, 0.72)
                || [-0.62, 0.62].iter().any(|du| {
                    [-0.53, 0.53]
                        .iter()
                        .any(|dv| water(u + du, v + dv).is_some())
                })
            {
                continue;
            }
            let z = ground(u, v);
            match area {
                0 if sign > 0. => {
                    // Set the flat pump shoe into the downhill corner.
                    let mut foot = z;
                    for a in [-0.54, 0.54] {
                        for b in [-0.3, 0.3] {
                            foot = foot.min(ground(u + c * a + s * b, v - s * a + c * b));
                        }
                    }
                    put(PUMP, [u, v, foot], [0.78, 0.78, 0.71], yaw, 112.)
                }
                1 if sign < 0. && i % 2 == 0 => put(
                    59,
                    [u, v, z - 0.08],
                    [0.67; 3],
                    yaw + std::f32::consts::PI,
                    112.,
                ),
                2 => put(AGAVE, [u, v, z - 0.05], [1.12, 1.17, 1.91], yaw, 65.),
                3 => put(GLASS, [u, v, z - 0.07], [0.42; 3], yaw, 83.),
                _ => put(23, [u, v, z - 0.09], [2.31, 2.42, 1.63], yaw, 73.),
            }
        }
    }
    items
}

// Sun visibility projected on the basin floor, independent of camera distance.
pub fn shade() -> Vec<u8> {
    const SIDE: i32 = 1536;
    let mut rgba = vec![255u8; (SIDE * SIDE * 4) as usize];
    for b in blocks() {
        let h = b.top - ground(b.x, b.y);
        let scale = SIDE as f32 / 1000.;
        let coord = |x: f32| (x * scale).round() as i32;
        let x = b.x + 500.;
        let y = b.y + 140.;
        for j in coord(y - b.hy - 4.).max(0)..coord(y + b.hy + h * 0.54 + 4.).min(SIDE) {
            for i in coord(x - b.hx - 4.).max(0)..coord(x + b.hx + h * 0.78 + 4.).min(SIDE) {
                let u = i as f32 / scale - x;
                let v = j as f32 / scale - y;
                let enter = ((u - b.hx) / 0.78).max((v - b.hy) / 0.54).max(0.);
                let exit = ((u + b.hx) / 0.78).min((v + b.hy) / 0.54).min(h);
                let occlusion = (exit - enter + 0.5).clamp(0., 1.);
                let k = ((i + j * SIDE) * 4) as usize;
                rgba[k] = rgba[k].min((255. - occlusion * 80.) as u8);
                let dx = (u.abs() - b.hx).max(0.);
                let dy = (v.abs() - b.hy).max(0.);
                let falloff = 1. / (1. + (dx * dx + dy * dy) * 0.73);
                let weight = (h * 0.35).clamp(0.27, 1.);
                rgba[k + 3] = rgba[k + 3].min((255. - 112. * weight * falloff) as u8);
            }
        }
    }
    // Bake the cross-valley shadows once. Sample along the real deck,
    // so even the high crossings visibly connect their supporting cliffs.
    let mut dab = |x: f32, y: f32, r: f32, value: u8| {
        let cx = (x + 500.) * 1.536;
        let cy = (y + 140.) * 1.536;
        let radius = 1.536 * r;
        for j in ((cy - radius) as i32).max(0)..((cy + radius).ceil() as i32).min(SIDE) {
            for i in ((cx - radius) as i32).max(0)..((cx + radius).ceil() as i32).min(SIDE) {
                let dx = i as f32 + 0.5 - cx;
                let dy = j as f32 + 0.5 - cy;
                if dx * dx + dy * dy < radius * radius {
                    let k = ((j * SIDE + i) * 4) as usize;
                    rgba[k] = rgba[k].min(value);
                }
            }
        }
    };
    for span in spans() {
        let [u, v] = span.axis;
        let [a, b, _] = span.center;
        let n = (span.half * 3.).ceil() as usize;
        for i in 0..=n {
            let t = span.half * (i as f32 * 2. / n as f32 - 1.);
            let (x, y) = (a + t * u, b + t * v);
            if let Some(z) = span.top_at(x, y) {
                let h = (z - ground(x, y)).max(0.);
                let r = if span.arch() {
                    span.depth * 0.127
                } else {
                    0.86
                };
                dab(x + h * 0.78, y + h * 0.54, r, 182);
            }
        }
    }
    for lot in lots() {
        dab(lot.x + 1.15, lot.y + 0.72, lot.width * 0.57 + 0.55, 191);
    }
    // Store depth and churn in the unused channels of the same atlas.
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
                let dy = v - y + 0.87;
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
    assert!(count(56) >= 15, "no natural skyline");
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
                assert_eq!(water(u, y - 0.78), Some(pool(i).level));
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
