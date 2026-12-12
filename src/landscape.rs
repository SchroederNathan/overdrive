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

/// Keep decorative objects off usable road surfaces, platforms and pads.
fn verge(x: f32, y: f32, r: f32) -> bool {
    x.abs() + r < 499.
        && y - r > -139.
        && y + r < 859.
        && !reserved(x, y, r + 1.)
        && water(x, y).is_none()
        && nearby(x, y, r).next().is_none()
        && path(x, y) > r
        && !pads()
            .iter()
            .any(|&[u, v, _]| (x - u).abs() < r + 1.68 && (y - v).abs() < r + 1.68)
}

pub fn scenery() -> Vec<Decor> {
    let mut list = Vec::new();
    use std::f32::consts::{FRAC_PI_2, PI};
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
            radius: match id {
                27 => w * 19.,
                35 => w * 12.2,
                37 => w * 7.3,
                52 => w * 8.9,
                54 => w * 4.4,
                _ => w.max(d).max(h) * 1.6 + 4.,
            },
        });
    };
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
        put(id, x, y, b.base, w, d, high, 0., area as f32, range);

        let turn = if w > d { -FRAC_PI_2 } else { 0. };
        let span = w.max(d);
        let side = if i % 2 == 0 { 1. } else { -1. };
        if id == 19 && b.kind == 1 {
            // Face the chevrons along the longest wall-run surface.
            let (sn, cs) = turn.sin_cos();
            let inset = 0.514 * w.min(d);
            let reach = inset + 4.;
            let west = path(x - reach * cs, y + reach * sn);
            let east = path(x + reach * cs, y - reach * sn);
            let sign = turn + if west < east { 0. } else { PI };
            let (sn, cs) = sign.sin_cos();
            put(
                36,
                x - inset * cs,
                y + inset * sn,
                z - h * 0.45,
                1.,
                (span / 11.).min(1.8),
                1.08,
                sign,
                0.,
                109.,
            );
            put(40, x, y, b.base, w, d, h, 0., 0., 136.);
            if i % 4 != 0 {
                let k = 0.77 + rand() * 0.33;
                put(29, x, y, z, k, k, k, turn + FRAC_PI_2, 0., 212.);
            }
            for offset in [-0.37, 0.37] {
                let u = x + offset * w;
                let v = y + offset * d;
                if area == 2 {
                    let k = 0.56 + rand() * 0.25;
                    put(28, u, v, z, k, k, k * (1. + rand()), 0., 0., 275.);
                } else {
                    put(
                        59,
                        u,
                        v,
                        z,
                        0.76,
                        0.81,
                        0.74 + rand() * 0.46,
                        turn,
                        0.,
                        165.,
                    );
                }
            }
        }
        if id == 21 {
            // Bronze collars and inset ribs wrap the tall pylons. The same
            // coolant impeller that feeds the falls reappears in the court.
            let foot = (h * 0.31).min(5.8);
            put(21, x, y, b.base, w + 0.53, d + 0.53, foot, 0., 0., 148.);
            put(
                21,
                x,
                y,
                z - h * 0.15,
                w + 0.32,
                d + 0.32,
                (h * 0.045).min(1.25),
                0.,
                0.,
                176.,
            );
            if h > 10. {
                for s in [-1., 1.] {
                    let angle = if s > 0. { 0. } else { PI };
                    if (i % 3 != 0 && s < 0.) || i % 4 == 1 {
                        let k = (w / 6.8).min(1.23);
                        put(
                            39,
                            x,
                            y - s * b.hy,
                            z - h * 0.32,
                            k,
                            0.84,
                            k,
                            angle,
                            0.,
                            182.,
                        );
                    } else {
                        for j in [-1., 1.] {
                            put(
                                21,
                                x + j * w * 0.31,
                                y - s * b.hy,
                                b.base + foot * 0.33,
                                0.72,
                                0.63,
                                h * (0.55 + 0.18 * rand()),
                                angle,
                                0.,
                                143.,
                            );
                        }
                    }
                }
                if i % 3 == 0 {
                    put(59, x - b.hx * 0.63, y, z, 1.1, 1., 1.23, 0.38, 0., 235.);
                    put(59, x + b.hx * 0.63, y, z, 1.1, 1., 1.58, 0.31, 0., 235.);
                }
            }
        }
        if matches!(id, 48..=50) {
            if h > 4. {
                if area < 2 || b.kind == 4 || i % 4 == 1 {
                    for j in 0..5 {
                        let face = (i + j / 2) % 4;
                        let angle = face as f32 * FRAC_PI_2;
                        let (sn, cs) = angle.sin_cos();
                        let (a, b) = if face % 2 == 0 {
                            (b.hx, b.hy)
                        } else {
                            (b.hy, b.hx)
                        };
                        let edge = (rand() - 0.5) * 1.3 * a - 0.67;
                        let k = 0.84 + rand() * 0.83;
                        put(
                            38,
                            x + edge * cs - b * sn,
                            y - edge * sn - b * cs,
                            z,
                            k,
                            1.,
                            k * 1.43,
                            angle,
                            0.,
                            112.,
                        );
                    }
                }
                // Break up sheer rock faces with planted ledges, lookouts
                // and wind stations well above the roads.
                let u = x + side * b.hx * 0.4;
                if area == 1 && i % 3 == 1 {
                    let k = 0.78 + rand() * 0.65;
                    put(37, u, y, z, k, k, k, rand() * 1.2 - 0.55, 0., 324.);
                } else if area == 2 && i % 3 == 0 {
                    let k = 0.81 + rand() * 0.45;
                    put(27, x, y, z, k, k, k, rand() * 6., 0., 314.);
                } else if i % 5 == 2 {
                    put(58, u, y, z, 1.07, 1.1, 1.23, 0.2 * side, 0., 136.);
                    put(
                        59,
                        x - side * b.hx * 0.69,
                        y,
                        z,
                        1.,
                        1.,
                        1.35,
                        rand(),
                        0.,
                        178.,
                    );
                } else {
                    let k = 0.73 + rand() * 1.03;
                    put(
                        45,
                        u,
                        y,
                        z,
                        k,
                        k,
                        k,
                        rand() * 6.,
                        area as f32 + rand(),
                        173.,
                    );
                }
            }
            for _ in 0..if h > 4. { 5 } else { 2 } {
                let u = x + (rand() - 0.5) * w * 0.75;
                let v = y + (rand() - 0.5) * d * 0.75;
                let k = 1.19 + rand() * 1.72;
                put(23, u, v, z, k, k, k * 0.86, rand() * 6., 0., 89.);
            }
        }
        // Fallen plates sit beyond the cliff boundary. Exactly on the
        // boundary their contact shadows would instead project onto the rim.
        if matches!(id, 21 | 48..=50) {
            for j in 0..5 {
                let a = j as f32 * FRAC_PI_2;
                let (sn, cs) = a.sin_cos();
                let along = rand() * 1.6 - 0.8;
                let u = x + cs * (b.hx + 0.54) + sn * b.hx * along;
                let v = y - sn * (b.hy + 0.54) + cs * b.hy * along;
                if !verge(u, v, 0.28) {
                    continue;
                }
                let k = 0.87 + rand() * 1.73;
                put(
                    51,
                    u,
                    v,
                    ground(u, v) - 0.06,
                    k,
                    k,
                    k * 1.3,
                    rand() * 6.,
                    0.,
                    62.,
                );
            }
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
                let (sn, cs) = a.sin_cos();
                let (u, v) = (x + offset * sn, y + offset * cs);
                let at = |t: f32| (u + t * cs, v - t * sn);
                let (l, m) = at(-span);
                let (r, n) = at(span);
                if !reserved(u, v, span + 1.)
                    && verge(l, m, 0.63)
                    && verge(r, n, 0.63)
                    && nearby(u, v, 2.).next().is_none()
                    && water(u, v).is_none()
                {
                    let z = ground(l, m).min(ground(r, n));
                    if z + 2.7 > ground(u, v) && (ground(l, m) - ground(r, n)).abs() < 2.4 {
                        if industrial {
                            put(54, u, v, z - 0.24, span / 3.36, 1.32, 1.23, a, 0., 194.);
                        } else {
                            put(52, u, v, z + 6.42, span / 8.5, 1., 1., a, 0., 119.);
                        }
                        for sign in [-1., 1.] {
                            let (px, py) = at(sign * span);
                            // Rails continue away from the poles, framing the
                            // shoulder without drawing a wall across the road.
                            let rail = a + FRAC_PI_2 + rand() * 0.31 - 0.15;
                            for k in 0..=choice % 3 {
                                let t = 2.34 + k as f32 * 4.17;
                                let (ox, oy) = (px + t * rail.cos(), py - t * rail.sin());
                                if !verge(ox, oy, 0.83) {
                                    break;
                                }
                                put(53, ox, oy, ground(ox, oy), 1., 1., 1., rail, 0., 84.);
                            }
                            if sign > 0. && industrial {
                                put(59, px, py, z + 9.2, 1., 1., 1.21, a, 0., 178.);
                            }
                        }
                        break;
                    }
                }
                offset += 1.34;
                a += if i % 2 == 0 { 0.14 } else { -0.14 };
            }
        }

        // Tie the skyline to pairs of actual raised ledges. Arch feet cut
        // into the shelf, cable trestles rise from its surveyed roof height.
        if choice < 5 && !reserved(x, y, 54.) {
            let angle = rand() * PI;
            let (sn, cs) = angle.sin_cos();
            let side = |sign: f32| {
                nearby(x, y, 45.)
                    .filter(|b| {
                        b.top - b.base > 7.
                            && b.hx.min(b.hy) > 2.
                            && (b.x - x) * cs * sign - (b.y - y) * sn * sign > 12.
                    })
                    .min_by(|p, q| {
                        let distance = |b: &Block| {
                            ((b.x - x) - sign * 27. * cs).abs()
                                + ((b.y - y) + sign * 27. * sn).abs()
                        };
                        distance(p).total_cmp(&distance(q))
                    })
            };
            if let (Some(a), Some(b)) = (side(-1.), side(1.)) {
                let (u, v) = ((a.x + b.x) * 0.5, (a.y + b.y) * 0.5);
                let (dx, dy) = (b.x - a.x, b.y - a.y);
                let w = 0.5 * dx.hypot(dy);
                let yaw = (-dy).atan2(dx);
                if area == 2 || area == 1 && choice < 3 {
                    let z = a.top.max(b.top) + 6. + rand() * 8.;
                    put(35, u, v, z, w / 11.94, 0.85, 1.12, yaw, 0., 242.);
                    for end in [a, b] {
                        put(
                            57,
                            end.x,
                            end.y,
                            end.top - 0.1,
                            1.14,
                            1.14,
                            z - end.top + 0.1,
                            yaw,
                            0.,
                            242.,
                        );
                    }
                } else {
                    let z = a.top.min(b.top) - 3.6;
                    let height = w * (0.64 + rand() * 0.58) + (a.top - b.top).abs() * 0.57;
                    put(56, u, v, z, w, 11. + rand() * 12., height, yaw, 0., 377.);
                }
            }
        }
    }

    // Pennants are a constant landmark for vaults. The backdrop changes
    // from merchant stalls to hoists, mining headframes and shrine gates.
    for (i, [x, y]) in CHESTS.into_iter().enumerate().skip(2) {
        let z = floor(x, y);
        let side = if x > 0. { -1. } else { 1. };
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
            178.,
        );
        match sector(x, y) {
            0 => {
                put(
                    58,
                    x - side * 0.61,
                    y + 1.8,
                    z,
                    1.,
                    0.93,
                    1.,
                    0.09 * side,
                    0.,
                    133.,
                );
                put(
                    45,
                    x + side * 2.78,
                    y + 1.05,
                    z,
                    0.78,
                    0.79,
                    0.89,
                    1.24,
                    0.7,
                    133.,
                );
            }
            1 => {
                put(
                    58,
                    x - side * 0.44,
                    y + 1.81,
                    z,
                    0.91,
                    0.88,
                    1.,
                    -0.1 * side,
                    0.,
                    135.,
                );
                put(
                    37,
                    x + side * 2.72,
                    y + 2.51,
                    z,
                    0.84,
                    0.84,
                    0.84,
                    0.33 * side,
                    0.,
                    243.,
                );
            }
            2 => {
                put(54, x, y + 2.14, z, 0.89, 0.93, 0.78, 0., 0., 160.);
                put(53, x, y + 2.91, z, 1., 1., 1., 0., 0., 91.);
            }
            _ => {
                put(
                    59,
                    x - side * 2.99,
                    y - 2.74,
                    z,
                    1.,
                    1.,
                    0.98,
                    -0.18,
                    0.,
                    168.,
                );
                put(54, x, y + 2.14, z, 0.91, 0.93, 0.97, 0., 0., 167.);
            }
        }
    }
    for &[x, y, z] in pads() {
        put(15, x, y, z, 1., 1., 1., 0., 0., 140.);
    }
    for &[x, y, z] in anchors() {
        put(16, x, y, z, 0.79, 0.79, 0.79, 0., 1., 140.);
    }

    // Shattered needles and the machinery of the next valley carry the
    // silhouette beyond all four edges of the playable basin.
    for i in 0..163 {
        let a = i as f32 * 2.39996;
        let (s, c) = a.sin_cos();
        let t = (554. + rand() * 88.) / s.abs().max(c.abs());
        let w = 19. + rand() * 43.;
        let (x, y) = (s * t, 360. + c * t);
        let area = sector(x, y);
        let h = 87. + rand() * 153.;
        let id = if area == 3 && i % 3 == 1 { 21 } else { 25 };
        put(id, x, y, -14., w, w, h, a, 0., 1050.);
        if i % 4 == 1 && area < 3 {
            let feature = [22, 37, 28][area];
            let k = [3.5, 2.8, 3.3][area];
            put(feature, x, y, h - 19., k, k, k, a, 0., 820.);
        }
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

#[test]
fn the_whole_basin_has_working_settlements() {
    let props = scenery();
    let count = |id| props.iter().filter(|p| p.id == id).count();
    assert_eq!(count(55), FALLS.len());
    assert!(count(52) >= 50, "sparse market lighting");
    assert!(count(37) >= 24, "wind farm lost its turbines");
    assert!(count(27) >= 12, "ore valley lost its cranes");
    assert!(
        count(39) >= FALLS.len() * 2 + 16,
        "missing caldera machinery"
    );
    assert!(count(56) >= 15, "no natural skyline");
}
