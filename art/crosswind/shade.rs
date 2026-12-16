//! Orthographic height from the sun and the zenith. The web page uploads
//! the baked atlas once. Crosswind's fragment stage uses both projections.
const SIDE: usize = 1536;
const SCALE: f32 = SIDE as f32 / 96.;
type Point = [f32; 3];

fn rasterize(dst: &mut [u8], channel: usize, tri: [Point; 3]) {
    let [[x, y, z], [s, t, u], [a, b, c]] = tri.map(|[x, y, z]| {
        let k = if channel == 0 { z } else { 0. };
        [
            (x + 0.78 * k + 48.) * SCALE - 0.5,
            (y + 0.54 * k + 48.) * SCALE - 0.5,
            z,
        ]
    });
    let (dx, dy, ex, ey) = (s - x, t - y, a - x, b - y);
    let det = dx * ey - dy * ex;
    if det.abs() < 1e-6 {
        return;
    }
    let inv = 1. / det;
    let xmin = x.min(s).min(a).ceil() as usize;
    let xmax = (x.max(s).max(a).floor() as usize + 1).min(SIDE);
    for j in (y.min(t).min(b).ceil() as usize)..(y.max(t).max(b).floor() as usize + 1).min(SIDE) {
        for i in xmin..xmax {
            let (px, py) = (i as f32 - x, j as f32 - y);
            let k = (px * ey - py * ex) * inv;
            let l = (dx * py - dy * px) * inv;
            if k >= -0.0001 && l >= -0.0001 && k + l <= 1.0001 {
                let value = ((z + (u - z) * k + (c - z) * l) * 12. + 0.5) as u8;
                let pixel = &mut dst[(j * SIDE + i) * 4 + channel];
                *pixel = (*pixel).max(value);
            }
        }
    }
}

pub fn build(bytes: &[u8]) -> Vec<u8> {
    let mut dst = vec![0; SIDE * SIDE * 4];
    let mut src = &bytes[8..];
    let word = |b: &[u8]| u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
    let number = |b: &[u8]| i16::from_le_bytes(b[..2].try_into().unwrap()) as f32;
    for _ in 0..word(&bytes[4..]) {
        let (n, indices, instances) = (word(src), word(&src[4..]), word(&src[8..]));
        let (verts, tail) = src[12..].split_at(n * 12);
        let (idx, tail) = tail.split_at(indices * 4);
        let (copies, rest) = tail.split_at(instances * 10);
        src = rest;
        for t in copies.chunks_exact(10) {
            let x = number(t) / 128.;
            let y = number(&t[2..]) / 128.;
            let z = number(&t[4..]) / 128.;
            let (s, c) = (number(&t[6..]) / 8192.).sin_cos();
            let scale = number(&t[8..]) / (128. * 1024.);
            let place = |i: usize| {
                let v = &verts[i * 12..];
                let (a, b, h) = (
                    number(v) * scale,
                    number(&v[2..]) * scale,
                    number(&v[4..]) * scale,
                );
                [x + a * c - b * s, y + a * s + b * c, z + h]
            };
            for face in idx.chunks_exact(12) {
                let k = word(face);
                if matches!(verts[k*12+6],7|10..=12|14..=16|21|27) {
                    continue;
                }
                let tri = [place(k), place(word(&face[4..])), place(word(&face[8..]))];
                if tri.iter().all(|v| v[2] < 0.05) {
                    continue;
                }
                rasterize(&mut dst, 0, tri);
                rasterize(&mut dst, 1, tri);
            }
        }
    }
    let at = |x: usize, y: usize| (y * SIDE + x) * 4;
    for (x, y, sun, overhead) in [
        (8., 0., false, true),
        (0., 0., true, true),
        (0., -20., false, false),
    ] {
        let i = at(((x + 48.) * SCALE) as usize, ((y + 48.) * SCALE) as usize);
        assert_eq!(
            dst[i + 1] > 12,
            overhead,
            "unexpected roof; fix: rebake the Crosswind deck"
        );
        if sun {
            assert!(dst[i] > 12, "unshaded arcade; fix: check sun projection");
        }
    }
    dst
}
