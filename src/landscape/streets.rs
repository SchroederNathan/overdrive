//! Footpaths to the nearest road, stone thresholds and loading aprons.
//! Both the planted beds and the terrain shader follow this same survey.
use super::*;
use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::OnceLock;

pub(crate) struct Paving {
    pub center: [f32; 2],
    pub half: [f32; 2],
    pub yaw: f32,
    // One in a stone court, lower on a worn footpath.
    finish: f32,
}

// Keep the entire approach available for a cart or a runner. The rail
// survey runs while the scenery is still being placed, so take the doors
// from the caller instead of initializing the scene again.
fn aprons(items: &[Decor]) -> impl Iterator<Item = Paving> + '_ {
    items.iter().filter_map(|d| {
        let (width, depth, finish) = match d.id {
            132 => (2.39, 2.13, 0.96),
            133 => (1.09, 1.12, 0.77),
            _ => return None,
        };
        let (_, [x, y, _], [scale, ..], yaw) = d.item.placement();
        let (s, c) = sin_cos(yaw);
        Some(Paving {
            center: [x - s * depth, y - c * depth],
            half: [width * scale, depth],
            yaw,
            finish,
        })
    })
}

pub(super) fn lanes(items: &[Decor]) -> impl Iterator<Item = Strip> + '_ {
    aprons(items).map(|p| {
        let [x, y] = p.center;
        Strip::new(x, y, p.yaw, p.half[0], p.half[1])
    })
}

pub(super) fn lift_aprons() -> impl Iterator<Item = Paving> {
    spillway::lifts().iter().flat_map(|l| {
        let [x, y, _] = l.plate;
        [
            Paving {
                center: [x, y - 1.],
                half: [4., 3.],
                yaw: 0.,
                finish: 0.96,
            },
            Paving {
                center: [x, y + 3.5],
                half: [1.65, 1.8],
                yaw: 0.,
                finish: 0.62,
            },
        ]
    })
}

fn lay() -> Vec<Paving> {
    let mut paving: Vec<_> = lift_aprons().collect();
    for b in blocks() {
        if b.kind == 1 || b.kind == 5 {
            paving.push(Paving {
                center: [b.x, b.y],
                half: [b.hx + 1.38, b.hy + 1.36],
                yaw: 0.,
                finish: 0.81,
            });
        }
        if b.kind < wards::FIRST {
            continue;
        }
        let (shape, side, _) = wards::plan(b);
        let yaw = f32::from(side) * FRAC_PI_2;
        let (s, c) = sin_cos(yaw);
        let (w, d) = if side % 2 == 0 {
            (b.hx, b.hy)
        } else {
            (b.hy, b.hx)
        };
        let apron = if shape == 2 { 4.3 } else { 3.2 };
        paving.push(Paving {
            center: [b.x - s, b.y - c],
            half: [w + 1.76, d + apron - 1.],
            yaw,
            finish: 1.,
        });
        let x = b.x - s * (d + 1.63);
        let y = b.y - c * (d + 1.63);
        // Fan out from the entrance. Don't draw a shortcut through a
        // wall, a pool or a precipitous bank, even if it's closer.
        let mut best = 36.;
        let mut run = None;
        for i in -10i32..=10 {
            let angle = yaw + i as f32 * PI * 0.05;
            let (dx, dy) = sin_cos(angle);
            let turn = (i.abs() as f32) * 0.33;
            let mut last = ground(x, y);
            for j in 1..=32 {
                let metres = j as f32;
                if metres + turn >= best {
                    break;
                }
                let (u, v) = (x - metres * dx, y - metres * dy);
                let z = ground(u, v);
                if nearby(u, v, 0.89).next().is_some()
                    || water(u, v).is_some()
                    || (z - last).abs() > 0.72
                {
                    break;
                }
                if path(u, v) < 0. {
                    best = metres + turn;
                    let length = metres * 0.5;
                    run = Some(Paving {
                        center: [x - length * dx, y - length * dy],
                        half: [1.18, length + 0.12],
                        yaw: angle,
                        finish: 0.66,
                    });
                    break;
                }
                last = z;
            }
        }
        paving.extend(run);
    }
    paving.extend(aprons(scenery()));
    paving
}

pub(crate) fn paving() -> &'static [Paving] {
    static PLAN: OnceLock<Vec<Paving>> = OnceLock::new();
    PLAN.get_or_init(lay)
}

pub(super) fn imprint(data: &mut [u8], side: i32) {
    for walk in paving() {
        walk.stamp(data, side, 0, 0.48);
    }
    // Dust around the timbers and slate also receives contact shade. The
    // denser marks erase old paving courses under the repaired sections.
    for d in scenery().iter().filter(|d| matches!(d.id, 135 | 136)) {
        let (id, [x, y, _], [w, d, _], yaw) = d.item.placement();
        let (u, v, strength) = if id == 135 {
            (1.11, 0.157, 0.174)
        } else {
            (0.581, 0.226, 0.23)
        };
        let footprint = Paving {
            center: [x, y],
            half: [u * w, v * d],
            yaw,
            finish: strength,
        };
        footprint.stamp(data, side, 3, 1.16);
    }
}

impl Paving {
    fn stamp(&self, data: &mut [u8], side: i32, channel: usize, falloff: f32) {
        let scale = side as f32 / 1000.;
        let Paving {
            center: [x, y],
            half: [w, h],
            yaw,
            finish,
        } = self;
        let (s, c) = sin_cos(*yaw);
        let (i, j) = (x + 500., y + 140.);
        let bound = [
            w * c.abs() + h * s.abs() + 2.,
            h * c.abs() + w * s.abs() + 2.,
        ];
        for row in ((j - bound[1]) * scale).max(0.) as i32
            ..((j + bound[1]) * scale).ceil().min(side as f32) as i32
        {
            let dy = (row as f32 + 0.5) / scale - j;
            for col in ((i - bound[0]) * scale).max(0.) as i32
                ..((i + bound[0]) * scale).ceil().min(side as f32) as i32
            {
                let dx = (col as f32 + 0.5) / scale - i;
                let u = ((dx * c - dy * s).abs() - w).max(0.);
                let v = ((dx * s + dy * c).abs() - h).max(0.);
                let mask = finish * (1. - falloff * (u * u + v * v)).max(0.);
                let k = 4 * (row * side + col) as usize + channel;
                data[k] = data[k].min((255. * (1. - mask)) as u8);
            }
        }
    }
}
