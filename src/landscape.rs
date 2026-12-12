//! Static terrain and instance placements. Ground vertices are the same samples as collision.
use crate::{
    render::{Item, LAYOUT},
    world::*,
};
use exact_game_core::math::Vec3;
use exact_game_render_core::{GeometryId, Registrar};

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
    let mut data = &include_bytes!("../assets/frontier.bin")[..];
    let mut kit = Vec::new();
    while !data.is_empty() {
        let count = |i| u32::from_le_bytes(data[i..i + 4].try_into().unwrap()) as usize;
        let (n, m) = (count(0), count(4));
        let (source, rest) = data[8..].split_at(n * 16);
        let (faces, rest) = rest.split_at(m * 10);
        data = rest;
        let mut dst = Vec::with_capacity(m * 144);
        let sheets = matches!(kit.len(), 23 | 37 | 38 | 42..=45 | 47 | 59);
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
                    -1. - f[9] as f32,
                    [n.x, n.y, n.z],
                    color,
                    hull,
                    line,
                );
            }
        }
        kit.push(r.geometry(&LAYOUT, dst, None));
    }
    assert!(
        kit.len() >= 60,
        "incomplete field kit; fix: bake the full Blender library"
    );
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
            vertex(
                &mut verts,
                [x, y, z],
                0.,
                [n.x, n.y, n.z],
                0xeab174,
                [0.; 3],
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
pub fn scenery() -> Vec<Decor> {
    let mut list = Vec::new();
    let mut seed = 761u32;
    let mut rand = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    };
    let mut put = |id, x, y, z, w: f32, d: f32, h: f32, angle: f32, style: f32, limit: f32| {
        let mut item = Item::place(id, [x, y, z], [w, d, h], angle, style);
        if matches!(id, 15 | 44 | 53) && (z - ground(x, y)).abs() < 0.1 {
            item = item.slope(
                (ground(x + 1., y) - ground(x - 1., y)) * 0.5,
                (ground(x, y + 1.) - ground(x, y - 1.)) * 0.5,
            );
        }
        list.push(Decor {
            id,
            item,
            distance: limit,
            radius: w.max(d).max(h) * 1.6 + 4.,
        });
    };
    for (i, b) in blocks().iter().enumerate() {
        let (x, y, z) = (b.x, b.y, b.top);
        let rock = 48 + (i + i / 7) % 3;
        let id = [rock, 19, 20, 21, rock, 19][b.kind as usize];
        let height = z - b.base;
        put(
            id,
            x,
            y,
            b.base,
            2. * b.hx,
            2. * b.hy,
            height,
            0.,
            sector(x, y) as f32,
            390.,
        );
        if b.kind == 1 {
            put(40, x, y, b.base, 2. * b.hx, 2. * b.hy, height, 0., 0., 130.);
            if b.hy > 4. {
                put(
                    36,
                    x - b.hx * 1.05 - 0.03,
                    y,
                    b.base + height * 0.56,
                    1.,
                    (b.hy / 5.).min(1.65),
                    1.05,
                    0.,
                    0.,
                    95.,
                );
            }
        }
        if b.kind == 0 || b.kind == 4 {
            if y < 357. || b.kind == 4 {
                for j in 0..4 {
                    let k = (i * 5 + j * 13) % 29;
                    let a = 0.78 + k as f32 * 0.025;
                    let u = x - b.hx * 0.78 + (1.3 * b.hx * (j as f32 / 3.));
                    put(38, u, y - b.hy - 0.055, z, a, 1., a * 1.35, 0., 0., 128.);
                }
            }
            if y < 400. && (i % 3 != 0 || b.kind == 4) {
                let scale = 0.8 + rand();
                put(45, x, y, z, scale, scale, scale, rand() * 6., 0., 170.);
                for _ in 0..6 {
                    let u = x + (rand() - 0.5) * b.hx * 1.5;
                    let v = y + (rand() - 0.5) * b.hy * 1.5;
                    put(23, u, v, z, 3., 3., 2., rand() * 6., 0., 95.);
                }
            }
            // Fallen plates at the foot of each shelf break up the straight wall.
            for j in 0..4 {
                let (u, v) = if j < 2 {
                    (
                        x + b.hx * (rand() * 1.8 - 0.9),
                        y + (2. * j as f32 - 1.) * b.hy,
                    )
                } else {
                    (
                        x + (2. * (j - 2) as f32 - 1.) * b.hx,
                        y + b.hy * (rand() * 1.8 - 0.9),
                    )
                };
                let k = 1.1 + rand() * 1.9;
                put(
                    51,
                    u,
                    v,
                    ground(u, v) - 0.04,
                    k,
                    k,
                    k * 1.32,
                    rand() * 6.,
                    0.,
                    64.,
                );
            }
            if b.kind == 0 && height > 13. {
                put(
                    25,
                    x + 0.12 * b.hx,
                    y,
                    b.base,
                    0.8 * b.hx,
                    0.8 * b.hy,
                    height * (1.14 + rand() * 0.52),
                    rand() * 6.,
                    0.,
                    400.,
                );
            }
        }
        if (b.kind == 5 && height > 4. && i % 2 == 0 || b.kind == 1 && i % 4 == 1 && y > 40.)
            && CHESTS
                .iter()
                .all(|c| (c[0] - x).abs() > 3.5 || (c[1] - y).abs() > 3.)
        {
            put(29, x, y, z, 0.76, 0.76, 0.85, 0., 0., 240.);
        }
        if sector(x, y) == 2 && height > 7. && i % 6 == 0 {
            put(28, x, y, z, 1., 1., 1. + rand(), 0., 0., 310.);
        }
    }
    for (index, [x, y]) in FALLS.into_iter().enumerate() {
        let Pool {
            half_width,
            length,
            level,
        } = pool(index);
        let lip = floor(x, y + 0.1);
        let width = 7.7;
        // One unbroken plane per reservoir. Its perimeter sits behind the
        // bank or under the headwall, including at grazing camera angles.
        put(
            30,
            x,
            y - length * 0.5,
            level,
            2. * half_width,
            length,
            1.,
            0.,
            3.,
            270.,
        );
        put(30, x, y - 0.78, level, width, 1., lip - level, 0., 1., 280.);
        put(55, x, y - 1.06, level, 1., 1., 1., 0., 0., 100.);
        // The upper edge pours from the mouth of the sluice. Its frame
        // hides the gap where the hand-cut face recedes behind the drop.
        put(19, x, y + 0.04, lip - 0.8, 9.5, 1.49, 0.78, 0., 0., 210.);
        put(54, x, y + 0.36, lip - 0.3, 1.37, 0.97, 0.49, 0., 0., 225.);
        for sign in [-1., 1.] {
            put(
                20,
                x + sign * 4.48,
                y - 0.17,
                lip - 2.32,
                1.18,
                1.57,
                2.51,
                0.,
                0.,
                175.,
            );
            put(
                39,
                x + sign * 4.66,
                y - 0.61,
                lip - 3.41,
                0.72,
                0.8,
                0.81,
                0.,
                0.,
                182.,
            );
            // A staggered line of reed tufts, boulders and an old railing
            // follows the actual water boundary, even in sloping terrain.
            for j in 0..9 {
                let v = y - (0.085 + 0.092 * j as f32) * length;
                let mut r = 0.;
                while r < half_width && water(x + sign * r, v).is_some() {
                    r += 0.4;
                }
                let u = x + sign * (r + 0.61);
                if nearby(u, v, 0.71).next().is_some() || path(u, v) < 0.26 {
                    continue;
                }
                let bank = ground(u, v);
                let k = 0.84 + rand() * 0.92;
                match (j + index) % 5 {
                    0 => put(53, u, v, bank, 0.91, 1., 1., 1.56 + rand() * 0.19, 0., 105.),
                    1 => put(45, u, v, bank, k, k, k, rand() * 6., 0.82, 126.),
                    2 => put(51, u, v, bank - 0.09, k, k, 1.34 * k, rand() * 6., 0., 79.),
                    _ => put(
                        44,
                        u,
                        v,
                        bank,
                        1.65 * k,
                        1.65 * k,
                        2.42 * k,
                        rand() * 6.,
                        0.76,
                        60.,
                    ),
                }
            }
        }
        for i in 0..9 {
            let u = x + (i as f32 - 4.) * 0.89;
            put(
                30,
                u,
                y - 0.83 - rand() * 0.53,
                level,
                1.39,
                1.,
                0.51 + rand(),
                0.,
                2.,
                120.,
            );
        }
    }

    // Service spans and rotor towers give the high route its own skyline.
    for [x, y, z, w, angle] in [
        [-1., 40., 21., 1.6, -0.15],
        [-25., 118., 17., 2.1, 0.28],
        [-109., 250., 83., 3.36, -0.25],
        [-78., 310., 76., 2.99, 0.19],
        [-13., 400., 33., 3.1, 0.08],
        [86., 490., 21., 4.3, 0.24],
    ] {
        put(35, x, y, z, w, 1., 1.2, angle, 0., 240.);
        // Same rotation and cable endpoints as the suspended deck mesh.
        for sign in [-1., 1.] {
            let u = x + sign * 11.94 * w * angle.cos();
            let v = y - sign * 11.94 * w * angle.sin();
            let base = floor(u, v) - 0.17;
            if z > base + 0.3 {
                put(57, u, v, base, 1.17, 1.15, z - base, angle, 0., 240.);
            }
        }
    }
    for [x, y, k] in [
        [26., 26., 1.],
        [-18., 44., 0.68],
        [-38., 64., 1.],
        [-60., 245., 1.65],
        [-162., 334., 1.24],
        [39., 272., 1.13],
        [19., 424., 0.79],
        [134., 498., 1.67],
        [164., 473., 1.14],
        [-154., 704., 1.47],
    ] {
        put(37, x, y, floor(x, y), k, k, k, -0.17, 0., 340.);
    }
    // The flag and an open-front shelter mark each distant salvage deck.
    // Leave the south approach open and keep the chest in front of the awning.
    for (i, [x, y]) in CHESTS.into_iter().enumerate().skip(2) {
        let z = floor(x, y);
        let side = if i % 2 == 0 { 1. } else { -1. };
        put(
            59,
            x + side * 2.99,
            y - 2.74,
            z,
            1.,
            1.,
            1. + (i % 3) as f32 * 0.12,
            0.29 * side,
            0.,
            205.,
        );
        put(
            58,
            x - side * 0.67,
            y + 1.81,
            z,
            1.,
            0.93,
            1.,
            0.09 * side,
            0.,
            133.,
        );
        if i % 3 == 0 {
            put(53, x + side * 3.08, y + 0.6, z, 1., 1., 1., 1.57, 0., 100.);
        }
    }
    // Keep the first vault visible from both ends of the approach.
    put(29, 5.94, 13.92, 6., 0.86, 0.68, 0.86, 1.57, 0., 190.);
    for &p in pads() {
        put(15, p[0], p[1], p[2], 1., 1., 1., 0., 0., 140.);
    }
    for &p in anchors() {
        put(16, p[0], p[1], p[2], 0.79, 0.79, 0.79, 0., 1., 140.);
    }
    // Broad, distant silhouettes continue behind the playable rim.
    for i in 0..188 {
        let a = i as f32 * 2.39996;
        let (s, c) = a.sin_cos();
        let t = (543. + rand() * 85.) / s.abs().max(c.abs());
        let w = 14. + rand() * 45.;
        put(
            25,
            s * t,
            360. + c * t,
            -14.,
            w,
            w,
            97. + rand() * 163.,
            a,
            0.,
            1050.,
        );
    }
    for [x, y, w, h] in [
        [1., 43., 18., 16.],
        [-22., 147., 31., 30.],
        [-112., 267., 28., 36.],
        [53., 432., 32., 27.],
        [-4., 677., 38., 40.],
    ] {
        put(56, x, y, ground(x, y) - 0.6, w, 17., h + 1.6, 0., 0., 400.);
    }
    for (x, y, turn) in [
        (55., 464., 0.4),
        (143., 494., 2.9),
        (69., 558., -0.4),
        (24., 416., 2.2),
        (127., 590., 1.8),
    ] {
        put(27, x, y, floor(x, y), 1.36, 1.36, 1.36, turn, 0., 380.);
    }
    put(
        16,
        -8.,
        780.,
        ground(-8., 780.) + 19.,
        14.,
        14.,
        14.,
        0.,
        2.,
        480.,
    );
    // Lanterns mark the inhabited parts of the basin. The first line
    // spans the cargo landing and the outside of the wall-run lane.
    for (x, y, h, w, angle) in [
        (-1.1, 12.2, 5.7, 0.87, -0.105),
        (1., 61., 5.8, 1.3, 0.12),
        (-3., 91., 6.1, 1.1, -0.45),
        (-110., 276., 5.7, 1.23, -0.38),
        (-102., 304., 6., 1.15, 0.58),
        (95., 492., 5.7, 1.13, 0.1),
        (111., 535., 6., 1.04, -0.27),
        (-1., 735., 5.7, 1.11, -0.39),
    ] {
        put(52, x, y, ground(x, y) + h, w, 1., 1., angle, 0., 130.);
    }
    for (x, y, a) in [
        (-4.9, 10.7, 1.38),
        (-5.3, 15., 1.57),
        (-5.7, 19.1, 1.49),
        (18., 61., 1.9),
        (17., 65., 1.7),
        (17., 69., 1.5),
        (-30., 246., 1.6),
        (-30.4, 250., 1.7),
        (-8., 57., 0.1),
        (11., 62., 0.),
        (15., 62., 0.),
        (76., 495., 0.13),
        (80., 494.5, 0.13),
        (115., 507., 1.47),
        (115.4, 511., 1.47),
    ] {
        put(53, x, y, ground(x, y), 1., 1., 1., a, 0., 93.);
    }
    for (x, y, a, k) in [
        (2., 74., -0.08, 1.53),
        (-110., 281., -0.47, 1.71),
        (89., 504., 0.71, 1.88),
        (98., 542., -0.25, 1.65),
        (65., 513., 1.57, 1.18),
        (126., 513., 1.57, 1.18),
        (9., 707., -0.45, 1.78),
    ] {
        put(54, x, y, ground(x, y), k, 1.3, 1.26, a, 0., 240.);
    }
    for (x, y) in [
        (-2.7, 4.),
        (-3.7, 8.5),
        (-3.45, 16.),
        (3.2, 12.),
        (3.8, 21.),
        (-5., 25.),
    ] {
        put(
            51,
            x,
            y,
            ground(x, y),
            0.75,
            0.67,
            0.85,
            rand() * 6.,
            0.,
            51.,
        );
    }
    list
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
        for j in coord(y - b.hy - 1.).max(0)..coord(y + b.hy + h * 0.54 + 1.).min(SIDE) {
            for i in coord(x - b.hx - 1.).max(0)..coord(x + b.hx + h * 0.78 + 1.).min(SIDE) {
                let u = i as f32 / scale - x;
                let v = j as f32 / scale - y;
                let enter = ((u - b.hx) / 0.78).max((v - b.hy) / 0.54).max(0.);
                let exit = ((u + b.hx) / 0.78).min((v + b.hy) / 0.54).min(h);
                let occlusion = (exit - enter + 0.5).clamp(0., 1.);
                let k = ((i + j * SIDE) * 4) as usize;
                rgba[k] = rgba[k].min((255. - occlusion * 80.) as u8);
            }
        }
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
                let dx = ((u - x).abs() - 3.6).max(0.);
                let dy = v - y + 0.87;
                rgba[k + 1] = ((level - ground(u, v)) * 255.).clamp(0., 255.) as u8;
                rgba[k + 2] = ((dx * dx + dy * dy) * 19.).min(255.) as u8;
            }
        }
    }
    rgba
}
