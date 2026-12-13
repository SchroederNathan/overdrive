//! Cut benches under the old freight roads, including the diagonal cuts and
//! ring trails. The same grade drives the terrain, feet, spawn and rope tests.
use super::*;

#[derive(Clone, Copy)]
struct Bed {
    free: f32,
    rise: f32,
}

fn point(i: usize) -> (f32, f32) {
    (
        WEST + (i % VERTS) as f32 * STEP,
        SOUTH + (i / VERTS) as f32 * STEP,
    )
}

// Leave the receiving pools, freight stairs and Court foundations alone.
fn bed(i: usize) -> Bed {
    let (x, y) = point(i);
    let mut free = if reserved(x, y, 4.) || in_pool(x, y, 0.02) {
        0.
    } else {
        1.
    };
    for &[u, v] in &OUTPOSTS[9..] {
        let ledge = ((x - u).abs() - 18.).max((y - v).abs() - 8.);
        free = f32::min(free, smooth(0., 4., ledge));
    }
    // At the two east rim hairpins a stall only fits on a narrow
    // shelf. Preserve the original bench and blend back by the verge.
    for (u, v) in [(496., -8.), (446., 359.)] {
        free = free.min(smooth(5.9, 10., (x - u).abs().max((y - v).abs())));
    }
    let rise = STEP * (0.36 + 0.78 * smooth(3.5, 8.5, path(x, y)));
    Bed { free, rise }
}

// Exchange earth between adjacent samples only above the grade limit.
// Apply the diagonal bound as well so an oblique road gets the same climb.
fn shape(grid: &mut [f32], beds: &[Bed]) {
    let shift = |g: &mut [f32], a: usize, b: usize, span: f32| {
        let limit = (beds[a].rise + beds[b].rise) * 0.5 * span;
        let h = g[b] - g[a];
        if h.abs() > limit {
            let cut = (h.abs() - limit).copysign(h) * 0.45;
            g[a] += beds[a].free * cut;
            g[b] -= beds[b].free * cut;
        }
    };
    // The road at either end of a row climbs the basin wall right beside
    // a fixed pool lip. Give the outer 96 metres more room to settle.
    for pass in 0..64 {
        let end = if pass < 12 { VERTS } else { 24 };
        for row in 0..VERTS {
            for col in (0..end).chain(end.max(VERTS - end)..VERTS) {
                let i = row * VERTS + col;
                // Alternate sweep directions to avoid biasing the shoulders.
                let a = if pass % 2 == 0 { i } else { grid.len() - 1 - i };
                let east = a % VERTS < VERTS - 1;
                if east {
                    shift(grid, a, a + 1, 1.);
                }
                if a + VERTS < grid.len() {
                    shift(grid, a, a + VERTS, 1.);
                    if east {
                        shift(grid, a, a + VERTS + 1, std::f32::consts::SQRT_2);
                        shift(grid, a + 1, a + VERTS, std::f32::consts::SQRT_2);
                    }
                }
            }
        }
    }
}

pub(super) fn grade(grid: &mut [f32]) {
    let beds: Vec<_> = (0..grid.len()).map(bed).collect();
    shape(grid, &beds);
    // Lower the uphill shoulder and carry the earth to the downhill side.
    // Sample an immutable centreline, sharing the work at junctions.
    let rough = grid.to_vec();
    let height = |x, y| interpolate(&rough, x, y);
    let signed = |t: f32, p: f32| t - p * down(t / p + 0.5);
    for (i, z) in grid.iter_mut().enumerate() {
        if beds[i].free == 0. {
            continue;
        }
        let (x, y) = point(i);
        let [u, v] = survey(x, y);
        let radius = sqrt(u * u + (v - 360.) * (v - 360.));
        let mut samples = None;
        let mut weight = 0.;
        let mut sum = 0.;
        let mut bench = |offset: f32, nx: f32, ny: f32, width: f32| {
            if offset.abs() >= width {
                return;
            }
            // Project along the actual road normal. A survey metre can
            // span a different world distance on either side of a bend.
            let &[e, w, n, s] = &*samples.get_or_insert_with(|| {
                [
                    survey(x + 1., y),
                    survey(x - 1., y),
                    survey(x, y + 1.),
                    survey(x, y - 1.),
                ]
            });
            let across = |[a, b]: [f32; 2]| a * nx + b * ny;
            let dx = (across(e) - across(w)) * 0.5;
            let dy = (across(n) - across(s)) * 0.5;
            let norm = dx * dx + dy * dy;
            let (a, b) = (dx / norm, dy / norm);
            let (cx, cy) = (x - a * offset, y - b * offset);
            let slope =
                (height(cx + STEP * a, cy + STEP * b) - height(cx - STEP * a, cy - STEP * b)).abs()
                    * sqrt(norm)
                    / (2. * STEP);
            let w = 1. - smooth(0., width, offset.abs());
            sum += w * smooth(0.19, 0.39, slope) * (height(cx, cy) - rough[i]);
            weight += w;
        };
        let k = std::f32::consts::FRAC_1_SQRT_2;
        bench(signed(u, 96.), 1., 0., 11.6);
        bench(signed(v, 96.), 0., 1., 11.6);
        bench(signed(u - v + 96., 288.) * k, k, -k, 9.5);
        bench(signed(u + v - 96., 384.) * k, k, k, 9.5);
        if radius > 1. {
            bench(
                signed(radius - 109., 163.),
                u / radius,
                (v - 360.) / radius,
                9.5,
            );
        }
        *z += 0.67 * beds[i].free * sum / weight.max(1.);
    }
}

#[test]
fn the_tracks_hold_both_shoulders_and_a_runnable_grade() {
    let mut samples = 0;
    let mut steep = 0;
    let mut across = (0., 0., 0.);
    let mut along = (0., 0., 0.);
    let mut check = |u: f32, v: f32, nx: f32, ny: f32, width: f32| {
        if u.abs() > 522. || (v - 360.).abs() > 522. {
            return;
        }
        let (mut x, mut y) = (u, v);
        for _ in 0..12 {
            let [a, b] = survey(x, y);
            x += u - a;
            y += v - b;
        }
        if x.abs() > 495. || (y - 360.).abs() > 495. || reserved(x, y, 10.) {
            return;
        }
        let offset = |x, y| {
            let [a, b] = survey(x, y);
            nx * a + ny * b
        };
        let dx = offset(x + 1., y) - offset(x - 1., y);
        let dy = offset(x, y + 1.) - offset(x, y - 1.);
        let k = 1. / dx.hypot(dy);
        let slope = |a: f32, b: f32, span: f32| {
            let (a, b) = (a * k * span, b * k * span);
            (ground(x + a, y + b) - ground(x - a, y - b)).abs() / (2. * span)
        };
        let camber = slope(dx, dy, width);
        let pitch = slope(-dy, dx, 1.7);
        if camber > across.0 {
            across = (camber, x, y)
        }
        if pitch > along.0 {
            along = (pitch, x, y)
        }
        steep += usize::from(camber > 0.6);
        samples += 1;
    };
    for row in -5..=9 {
        let h = row as f32;
        for k in -522..=882 {
            let t = k as f32;
            check(h * 96., t, 1., 0., 1.7);
            check(t, h * 96., 0., 1., 1.7);
            check(t, t + 96. - h * 288., 1., -1., 1.);
            check(t, 96. - t + h * 384., 1., 1., 1.);
        }
    }
    for ring in 0..4 {
        let r = 109. + 163. * ring as f32;
        for k in 0..(r * std::f32::consts::TAU).ceil() as usize {
            let (s, c) = (k as f32 / r).sin_cos();
            check(r * c, 360. + r * s, c, s, 1.36);
        }
    }
    assert!(samples>31_000 && steep*1000<samples && across.0<0.73 && along.0<0.89,
        "{steep} severe side slopes in {samples} sections, worst across {across:?}, along {along:?}");
}
