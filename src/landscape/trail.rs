//! Washouts on the freight roads. Lay short flights of pegged ironwood
//! across the grade, and bed the broken retaining stones outside the ruts.
use super::*;
use std::f32::consts::{FRAC_PI_2, PI};

const TIMBER: usize = 135;
pub(super) const SLATE: usize = 136;

struct Cut {
    x: f32,
    y: f32,
    yaw: f32,
    s: f32,
    c: f32,
}

impl Cut {
    fn new(x: f32, y: f32, yaw: f32) -> Self {
        let (s, c) = sin_cos(yaw);
        Self { x, y, yaw, s, c }
    }

    fn at(&self, u: f32, v: f32) -> (f32, f32) {
        (
            self.x + u * self.c + v * self.s,
            self.y - u * self.s + v * self.c,
        )
    }

    // Fit along and across the grain. Sink the uphill edge slightly, with
    // at most eight centimetres of timber above grade on the downhill side.
    fn inlay(&self, width: f32, depth: f32, paint: f32) -> Option<Decor> {
        let h = |u, v| {
            let (x, y) = self.at(u, v);
            ground(x, y)
        };
        let a = width * 1.19;
        let b = depth * 0.144;
        let side = (h(a, 0.) - h(-a, 0.)) / (2. * a);
        // A runner needs both shoulders and an even tread across the
        // hillside. Leave junctions and the steepest side slopes bare.
        if side.abs() > 0.24
            || [-2.65, 2.65].into_iter().any(|r| {
                let (x, y) = self.at(r, 0.);
                path(x, y) <= 0.17
            })
        {
            return None;
        }
        let rise = (h(0., b) - h(0., -b)) / (2. * b) * 0.51;
        let (gx, gy) = (side * self.c + rise * self.s, rise * self.c - side * self.s);
        let mut low = f32::INFINITY;
        let mut high = f32::NEG_INFINITY;
        for i in -4..=4 {
            let u = a * i as f32 * 0.25;
            for v in [-b, 0., b] {
                let (x, y) = self.at(u, v);
                if path(x, y) > -0.034 || water(x, y).is_some() {
                    return None;
                }
                let residual = ground(x, y) - side * u - rise * v;
                low = low.min(residual);
                high = high.max(residual);
            }
        }
        if high - low > 0.126 {
            return None;
        }
        let z = ((high + low) * 0.5 + 0.029).min(low + 0.068);
        Some(self.piece(TIMBER, z, [width, depth, 1.], [gx, gy], paint))
    }

    fn piece(&self, id: usize, z: f32, size: [f32; 3], grade: [f32; 2], paint: f32) -> Decor {
        let item =
            Item::place(id, [self.x, self.y, z], size, self.yaw, paint).slope(grade[0], grade[1]);
        Decor {
            id,
            item,
            radius: 3.,
            distance: 47.,
        }
    }

    fn verge(&self, k: f32, paint: f32) -> Option<Decor> {
        let (x, y) = (self.x, self.y);
        if !verge(x, y, 0.46 * k) {
            return None;
        }
        let [gx, gy] = gradient(x, y, 0.63 * k);
        let z = ground(x, y);
        let mut base = z - 0.017;
        for i in -2..=2 {
            for side in [-1., 0., 1.] {
                let (u, v) = self.at(i as f32 * 0.34 * k, side * 0.281 * k);
                if path(u, v) < 0.04 || water(u, v).is_some() {
                    return None;
                }
                let bed = ground(u, v) - gx * (u - x) - gy * (v - y);
                base = base.min(bed - 0.012);
            }
        }
        (z - base < 0.073 * k).then(|| self.piece(SLATE, base, [k; 3], [gx, gy], paint))
    }
}

impl Scenery {
    pub(super) fn trail_repairs(&mut self, occupied: &mut Vec<Strip>) {
        for (n, &node) in crossings().iter().enumerate() {
            for arm in 0..4 {
                // Changes to one shoulder must not move downstream repairs.
                let mut rand =
                    random(0xb0f0_2bcc ^ ((4 * n + arm) as u32).wrapping_mul(0x2a1a_1299));
                let phase = 14. + 4. * rand();
                for offset in [phase + 8., phase + 21., phase] {
                    let (x, y, yaw) = roads::approach(node, arm, offset);
                    if x.abs() > 494.
                        || !(-134. ..854.).contains(&y)
                        || reserved(x, y, 6.)
                        || nearby(x, y, 5.3).next().is_some()
                    {
                        continue;
                    }
                    let cut = Cut::new(x, y, yaw);
                    let (x0, y0) = cut.at(0., -1.7);
                    let (x1, y1) = cut.at(0., 1.7);
                    let grade = (ground(x0, y0) - ground(x1, y1)).abs() / 3.4;
                    if !(0.127..0.63).contains(&grade) {
                        continue;
                    }
                    let lane = Strip::new(x, y, yaw, 3.91, 2.75);
                    if occupied.iter().any(|&p| lane.overlaps(p)) {
                        continue;
                    }
                    let start = self.0.len();
                    let count = 3 + (rand() * 4.) as usize;
                    let spacing = 0.435 + 0.105 * rand();
                    let color = sector(x, y) as f32;
                    for i in 0..count {
                        let t = (i as f32 - (count - 1) as f32 * 0.5) * spacing;
                        let (u, v) = cut.at((rand() - 0.5) * 0.17, t);
                        let turn = if i % 2 == 0 { PI } else { 0. };
                        let plank = Cut::new(u, v, yaw + turn + (rand() - 0.5) * 0.055);
                        if let Some(d) = plank.inlay(
                            0.79 + rand() * 0.29,
                            0.79 + rand() * 0.32,
                            color + 0.94 * rand(),
                        ) {
                            self.0.push(d);
                        }
                    }
                    if self.0.len() - start < 3 {
                        self.0.truncate(start);
                        continue;
                    }
                    for side in [-1., 1.] {
                        let (a, b) = cut.at(2.25 * side, 0.);
                        // Find the edge in road space so the stones follow even
                        // the outside of a bend where the warp stretches a rut.
                        let bank = (2.92 - path(a, b)).clamp(1.89, 2.92) * side;
                        for j in -1..=1 {
                            let (u, v) = cut.at(bank + 0.15 * (rand() - 0.5), 1.32 * j as f32);
                            let yaw = yaw + side * FRAC_PI_2 + 0.4 * (rand() - 0.5);
                            let rock = Cut::new(u, v, yaw);
                            if let Some(d) = rock.verge(0.56 + rand() * 0.43, color + rand() * 0.94)
                            {
                                self.0.push(d);
                            }
                        }
                    }
                    occupied.push(lane);
                    break;
                }
            }
        }
    }
}
