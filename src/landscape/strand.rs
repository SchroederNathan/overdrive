//! The intake plants already live in the moving water. Here a second set of
//! colonies follows the quiet, shallow shelves on either side of each pool.
use super::*;
use std::f32::consts::TAU;

pub(super) const LILY: usize = SIGN + 5;
const RUSH: usize = LILY + 1;
pub(super) const STONE: usize = RUSH + 1;

#[derive(Clone, Copy)]
struct Patch {
    x: f32,
    y: f32,
    r: f32,
}

impl Patch {
    fn clear(&self, x: f32, y: f32, r: f32) -> bool {
        let separation = r + self.r;
        (self.x - x) * (self.x - x) + (self.y - y) * (self.y - y) > separation * separation
    }
}

impl Scenery {
    pub(super) fn waterline(&mut self) {
        // Old flower rafts, busy market berths and the wheel outriggers take
        // priority. A private seed keeps the bodies of water independent.
        let visitors: Vec<_> = self
            .0
            .iter()
            .filter_map(|d| {
                let (id, [x, y, _], [w, _, _], _) = d.item.placement();
                let r = match id {
                    MILL => 4.87,
                    PUNT => 4.79,
                    96 | 97 => 0.79,
                    _ => return None,
                };
                Some(Patch { x, y, r: r * w })
            })
            .collect();
        for (index, [u, v]) in FALLS.into_iter().enumerate() {
            let mut rand = random(2325667 + 17959 * index as u32);
            let Pool {
                length,
                half_width,
                level,
            } = pool(index);
            let mut occupied: Vec<_> = visitors
                .iter()
                .filter(|p| {
                    (p.x - u).abs() < half_width + 6.
                        && (p.y - v + length * 0.5).abs() < length * 0.5 + 6.
                })
                .copied()
                .collect();
            for sign in [-1., 1.] {
                let mut down = 4.4 + rand() * 1.1;
                while down < length * 0.891 {
                    let y = v - down;
                    down += 1.07 + rand() * 1.01;
                    // Find the intersection with the triangulated ground,
                    // including the narrow neck below each waterfall.
                    if water(u, y) != Some(level) {
                        continue;
                    }
                    let (mut a, mut b) = (0., half_width);
                    for _ in 0..11 {
                        let mid = (a + b) * 0.5;
                        if water(u + sign * mid, y) == Some(level) {
                            a = mid;
                        } else {
                            b = mid;
                        }
                    }
                    let yaw = TAU * rand();
                    let k = 0.76 + 0.54 * rand();
                    let variety = rand();
                    // Rushes and stones share the waterline. Float flower
                    // rafts farther out, over the deeper hollows.
                    for (id, inset) in [
                        if variety < 0.53 {
                            (RUSH, 0.39)
                        } else {
                            (STONE, 0.148)
                        },
                        (LILY, 1.32 + rand() * 1.81),
                    ] {
                        let scale = if id == LILY { k * 1.21 } else { k };
                        let r = scale
                            * match id {
                                LILY => 0.732,
                                RUSH => 0.547,
                                _ => 0.58,
                            };
                        let x = u + sign * (a - inset);
                        let h = ground(x, y);
                        let depth = level - h;
                        if a - inset < 2.01 + 0.74 * scale
                            || water(x, y) != Some(level)
                            || spillway::on_approach(x, y, 0.74 * scale)
                            || occupied.iter().any(|p| !p.clear(x, y, r))
                            || nearby(x, y, r).next().is_some()
                        {
                            continue;
                        }
                        if id == LILY {
                            if variety < 0.292
                                || depth < 0.213
                                || !(0..12).all(|i| {
                                    let (s, c) = sin_cos(i as f32 * TAU / 12.);
                                    let (a, b) = (x + s * r, y + c * r);
                                    water(a, b) == Some(level) && level - ground(a, b) > 0.057
                                })
                            {
                                continue;
                            }
                        } else if depth > scale * if id == RUSH { 0.31 } else { 0.131 } {
                            continue;
                        }
                        let [gx, gy] = if id == LILY {
                            [0.; 2]
                        } else {
                            gradient(x, y, 0.54 * scale)
                        };
                        let z = if id == LILY { level } else { h - 0.027 };
                        let style = if id == STONE {
                            level
                        } else {
                            sector(x, y) as f32 + rand() * 0.96
                        };
                        let item = Item::place(id, [x, y, z], [scale; 3], yaw, style).slope(gx, gy);
                        self.0.push(Decor {
                            id,
                            item,
                            distance: if id == LILY { 60. } else { 73. },
                            radius: radius(id, [scale; 3]) + r * (gx.abs() + gy.abs()),
                        });
                        occupied.push(Patch { x, y, r });
                    }
                }
            }
        }
    }
}
