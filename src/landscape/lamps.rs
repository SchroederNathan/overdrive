//! A packed list of light sources for each four-metre square. No per-frame
//! uploads or changes to simulation state when a street comes into view.
use super::*;
pub(crate) const SIDE: usize = 256;
pub(crate) const PER: usize = 6;
pub(crate) fn texture() -> Vec<u8> {
    // Source coordinates are relative to each cell. A cell can reference
    // the same lamp as its neighbour without any change in precision.
    let mut cells = vec![[[0u8; 4]; PER]; SIDE * SIDE];
    let emit = |cells: &mut [[[u8; 4]; PER]], x: f32, y: f32, z: f32, kind: u8| {
        let radius = [0., 8., 5., 6., 6., 4.][kind as usize];
        let (u, v) = (x + 512., y + 152.);
        for j in ((v - radius) * 0.25) as usize..=(((v + radius) * 0.25) as usize).min(SIDE - 1) {
            for i in ((u - radius) * 0.25) as usize..=(((u + radius) * 0.25) as usize).min(SIDE - 1)
            {
                let dx = u - i as f32 * 4. - 2.;
                let dy = v - j as f32 * 4. - 2.;
                let a = (dx.abs() - 2.).max(0.);
                let b = (dy.abs() - 2.).max(0.);
                if a * a + b * b > radius * radius {
                    continue;
                }
                let cell = &mut cells[i + j * SIDE];
                let slot = cell
                    .iter_mut()
                    .find(|p| p[3] == 0)
                    .expect("overlapping light volumes; fix: move a lamp or split the street cell");
                *slot = [
                    (dx * 12. + 128.).round() as u8,
                    (dy * 12. + 128.).round() as u8,
                    ((z + 40.) * 2.).round() as u8,
                    kind,
                ];
            }
        }
    };
    for d in scenery() {
        let (id, [x, y, z], [w, _, h], yaw) = d.item.placement();
        let (s, c) = sin_cos(yaw);
        let mut light =
            |u, v, h, key| emit(&mut cells, x + u * c + v * s, y + v * c - u * s, z + h, key);
        match id {
            102 | 103 => light(-1.3, -4.94, 2.25, 2),
            105 => light(0.49, -3.15, 2.21, 2),
            106 | 107 => light(0., -5.21, 2.78, 2),
            109 => light(0., -3.16, 3.11, 2),
            110 | 111 => {
                for k in [-1., 1.] {
                    light(0., k * 5.31, 1.12, 1);
                }
            }
            112 => {
                for k in [-1., 1.] {
                    light(0., k * 6.91, 2.32, 1);
                }
            }
            114 | 115 => {
                for k in [-1., 1.] {
                    light(0., k * 4.97, 2.56, 3);
                }
            }
            116 => {
                for k in [-1., 1.] {
                    light(0., k * 6.7, 13.32, 3);
                    light(0., k * 5.74, 2.14, 4);
                }
            }
            117 => {
                for k in [-1., 1.] {
                    light(0., k * 3.29, 2.28, 4);
                }
            }
            15 | 137 => light(0., 0., 0.76, 5),
            138 => light(0., 1.46, 2., 3),
            mains::LAMP => light(0., 0., -0.54, 2),
            132 => light(0., -0.77, 3.816 * h, 2),
            133 => light(-0.362 * w, -0.72, 3.112 * h, 2),
            _ => {}
        }
    }
    cells.into_flattened().into_flattened()
}

#[test]
fn every_operating_furnace_lights_both_aprons() {
    let pixels = texture();
    let mut furnaces = 0;
    for b in blocks()
        .iter()
        .filter(|b| b.kind >= wards::FIRST && sector(b.x, b.y) == 2)
    {
        let (shape, side, _) = wards::plan(b);
        if shape != 2 {
            continue;
        }
        let (s, c) = sin_cos(f32::from(side) * std::f32::consts::FRAC_PI_2);
        for sign in [-1., 1.] {
            let i = ((b.x + sign * 7. * s + 512.) * 0.25) as usize;
            let j = ((b.y + sign * 7. * c + 152.) * 0.25) as usize;
            let k = (i + j * SIDE) * PER * 4;
            assert!(
                pixels[k..k + PER * 4]
                    .chunks_exact(4)
                    .any(|lamp| lamp[3] == 1),
                "dark furnace {b:?}"
            );
        }
        furnaces += 1;
    }
    assert!(furnaces >= 4);
}
