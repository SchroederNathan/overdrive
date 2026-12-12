//! Instanced comic plates ride the saved orb path and real terrain.
//! None of the visual noise feeds back into the cast or combat clock.
use super::*;
use crate::render::Item;
use std::f32::consts::TAU;

pub(crate) fn uniform(s: &State) -> [f32; 4] {
    let c = s.cast;
    if c.impact == 0 {
        return [0.; 4];
    }
    let t = c.impact - 1;
    let pulse = if c.echo && c.kind == STORM && t >= ECHO {
        t - ECHO
    } else {
        t
    };
    let stamp = pulse * 8 + u32::from(c.wide) * 4 + c.kind;
    [c.center.x, c.center.y, c.center.z, stamp as f32]
}

fn on_surface(p: Vec3, origin: Vec3) -> Option<Vec3> {
    let mut z = world::floor(p.x, p.y);
    if let Some(h) = world::water(p.x, p.y) {
        z = z.max(h);
    }
    if let Some(h) = world::span_support(p.x, p.y, origin.z + 1.) {
        z = z.max(h);
    }
    let hit = Vec3::new(p.x, p.y, z + 0.08);
    ((hit.z - origin.z).abs() < 6. && world::clear(point(origin), point(hit))).then_some(hit)
}

// The start and end of a strip use the same two vectors as a mesh transform.
// Its vertex shader gives the strip a facing normal, so the coloured core and
// black outline stay visible even when looking almost along a lightning bolt.
struct Paint<'a> {
    items: &'a mut Vec<Item>,
    kind: u32,
}
impl Paint<'_> {
    fn plate(&mut self, style: f32, at: Vec3, size: f32, phase: f32) {
        if size > 0.001 {
            self.items.push(
                Item::place(30, point(at), [size; 3], 0., style).slope(self.kind as f32, phase),
            );
        }
    }
    fn strip(&mut self, a: Vec3, b: Vec3, width: f32, taper: f32) {
        self.items
            .push(Item::place(30, point(a), point(b), width, 36.).slope(self.kind as f32, taper));
    }

    fn gravity(&mut self, c: Cast, age: f32) {
        let opening = (age / 9.).min(1.);
        let collapse = ((age - 57.) / 15.).max(0.);
        let size = opening * (1. - collapse * collapse);
        let center = c.center + Vec3::Z * (0.78 + 0.18 * (age * 0.15).sin());
        self.plate(32., center, (3.2 + age * 0.019) * size, age);
        // Angular velocity climbs near the event horizon. The oldest part of
        // each ribbon is furthest from the well and narrows into a fine tail.
        for i in 0..3 {
            let spin = i as f32 * TAU / 3. + age * 0.066 + collapse * collapse * 1.7;
            let mut last = center;
            for j in 0..=20 {
                let v = j as f32 / 20.;
                let angle = spin - 3.8 * (1.65 - 0.65 * v) * v;
                let reach = (0.3 + v * v * c.radius() * 0.84) * size;
                let z = 0.17 * (2. * angle + age * 0.038).sin() + i as f32 * 0.108;
                let next = center + Vec3::new(angle.cos(), angle.sin(), z) * reach;
                if j > 0 {
                    let w = (0.02 + 0.084 * (1. - v)) * (v * 4.).min(1.) * size;
                    self.strip(last, next, w, 0.92);
                }
                last = next;
            }
        }
        for i in 0..28 {
            let u = i as f32;
            let f = (0.025 * age + u * 0.382).fract();
            let (sn, cs) = (u * 2.4 + age * 0.055 + f * f * 3.5).sin_cos();
            let reach = (1. - f * f) * c.radius() * size;
            let at = center + Vec3::new(cs * reach, sn * reach, (u * 4.7).cos() * 2.7 * f);
            let r = (0.11 + 0.12 * (u * 1.3).cos().abs()) * (f * 6.).min(1.) * size;
            self.plate(if i % 3 == 0 { 35. } else { 38. }, at, r, u + age * 0.12);
        }
    }

    fn fire(&mut self, s: &State, c: Cast, age: f32, pulse: f32) {
        let fade = ((180. - age) / 22.).min(1.);
        // Fan out from the impact. Secondary jets flare on the same 30 tick
        // beat as burning damage, with the outside edge igniting last.
        for i in 0..23 {
            let u = i as f32;
            let (sn, cs) = (u * 2.4).sin_cos();
            let d = ((u + 0.4) / 23.).sqrt() * c.radius() * 0.9;
            let t = age - d * 1.4;
            if t <= 0. {
                continue;
            }
            let foot = c.center + Vec3::new(cs, sn, 0.) * d;
            let Some(at) = on_surface(foot, c.center) else {
                continue;
            };
            let seed = (u * 0.618).fract();
            let cycle = (age * (0.024 + 0.014 * seed) + seed).fract();
            let beat = 1. - ((t % 30.) / 10.).min(1.);
            let wave = 0.5 + 0.5 * (cycle * TAU).sin();
            let start = (t * 0.18).min(1.);
            let eruption = (1. - (pulse - d * 1.4).abs() / 24.).max(0.);
            let h = (0.36 + 0.34 * wave + 0.23 * beat + (0.7 + seed * 1.2) * eruption)
                * (0.69 + 0.47 * seed)
                * fade
                * start;
            self.plate(33., at, h, u + cycle);
            // Each jet sheds an ember which crosses the front and rises
            // into the convection column rather than repeating in place.
            let drift = cycle * (0.36 + seed * 0.52);
            let lift = 0.36 + cycle * (2.2 + 2.6 * seed);
            let spark = at + Vec3::new(cs * drift + wave * 0.32, sn * drift, lift);
            self.plate(38., spark, 0.23 * (1. - cycle) * fade, u + cycle * 3.);
        }
        if pulse < 46. {
            // Ballistic ejecta go up first. The darker rolling caps only
            // form as the plumes cool, opening the centre for the reticle.
            for i in 0..14 {
                let u = i as f32;
                let seed = (u * 0.614).fract();
                let (sn, cs) = (u * 2.4).sin_cos();
                let f = pulse / (30. + 16. * seed);
                if f >= 1. {
                    continue;
                }
                let at = |f: f32| {
                    let reach = f * c.radius() * (0.56 + 0.42 * seed);
                    c.center
                        + Vec3::new(
                            cs * reach,
                            sn * reach,
                            4. * f * (1. - f) * (2.1 + 4.2 * seed),
                        )
                };
                let tip = at(f);
                self.strip(tip, at((f - 0.125).max(0.)), 0.092 * (1. - f), 0.06);
                self.plate(38., tip, (0.16 + seed * 0.21) * (1. - f), u + f * 7.);
                if i % 2 == 0 && f > 0.21 {
                    let life = (f - 0.21) / 0.79;
                    let pos = c.center
                        + Vec3::new(
                            cs * (1.6 + f * 3.4),
                            sn * (1.6 + f * 3.4),
                            0.8 + f * (1.3 + seed * 4.9),
                        );
                    self.plate(
                        37.,
                        pos,
                        (0.63 + seed * 0.57) * (life * std::f32::consts::PI).sin(),
                        life,
                    );
                }
            }
        }
        // A flame licks the lower silhouette of each affected enemy.
        for (i, b) in s
            .horde
            .bots
            .iter()
            .enumerate()
            .filter(|(_, b)| b.hp > 0 && b.burn != 0)
            .take(10)
        {
            let p = Vec3::new(b.x, b.y, b.z + 0.11);
            if (p - c.center).length_squared() < c.radius() * c.radius() {
                self.plate(
                    33.,
                    p,
                    (b.width() * 0.75).min(1.2) * fade,
                    i as f32 + (age * 0.048 + 0.7 * i as f32).fract(),
                );
            }
        }
    }

    fn bolt(&mut self, a: Vec3, b: Vec3, t: f32, height: bool, strength: f32) {
        let along = b - a;
        let side = along
            .cross(if height { Vec3::Y } else { Vec3::Z })
            .normalize_or_zero();
        let normal = side.cross(along).normalize_or_zero();
        let magnitude = (along.length() * 0.16).min(if height { 1.55 } else { 0.76 });
        let n = if height { 13 } else { 5 };
        let width = if height { 0.19 } else { 0.111 };
        let mut last = a;
        for j in 1..=n {
            let v = j as f32 / n as f32;
            // Hold the spine for three frames. A continuous fine tremor
            // keeps the forks alive without a full-screen strobe.
            let phase = (t / 3.).floor() * 2.7 + j as f32 * 9.7 + t * 0.08;
            let bend = magnitude * 4. * v * (1. - v);
            let next = a + along * v + (normal * phase.cos() + side * (phase * 1.7).sin()) * bend;
            let w = width * strength;
            self.strip(last, next, w, 0.88);
            if j == 2 || height && j % 4 == 0 {
                let branch = (side * phase.sin() + normal * phase.cos()) * magnitude;
                let mid = next + along * 0.095 + branch * 0.79;
                let end = next + along * 0.21 + branch * 1.85 + normal * (0.2 * phase).sin();
                self.strip(next, mid, w * 0.6, 0.68);
                self.strip(mid, end, w * 0.42, 0.03);
            }
            last = next;
        }
    }

    fn storm(&mut self, c: Cast, pulse: f32) {
        if pulse < 22. {
            let (sn, cs) = (pulse * 0.13).sin_cos();
            let strength = 0.54 + 0.46 * (pulse * 0.39).cos().abs();
            let fade = ((22. - pulse) / 8.).min(1.);
            self.bolt(
                c.center,
                c.center + Vec3::new(cs, sn, 23.),
                pulse,
                true,
                strength * fade,
            );
            for i in 0..3 {
                let angle = i as f32 * (TAU / 3.) + 0.52;
                let top = c.center + Vec3::new(angle.cos() * 4., angle.sin() * 4., 6.7);
                self.bolt(c.center, top, pulse + i as f32, false, 0.66 * fade);
            }
        }
        let mut last = c.center;
        for (i, &end) in c.chain.iter().take(c.links as usize).enumerate() {
            let t = pulse - i as f32 * 3.;
            if t < 14. {
                let strength = 1. - t / 14.;
                self.bolt(last, end, t + i as f32, false, strength.sqrt());
                self.plate(39., end, 1.76 * strength.sqrt(), t / 14.);
            }
            last = end;
        }
    }
}

pub(crate) fn draw(s: &State, sorted: &mut [Vec<Item>]) {
    let c = s.cast;
    if c.kind == 0 {
        return;
    }
    let origin = c.center;
    let mut fx = Paint {
        items: &mut sorted[30],
        kind: c.kind,
    };
    if c.impact == 0 {
        let age = c.age as f32;
        if c.age < RELEASE {
            if c.age >= 4 {
                fx.plate(30., origin, 0.105, age);
            }
            return;
        }
        // Short afterimages trace the *same* parabola back to the wrist.
        let flight = age - RELEASE as f32;
        for k in 0..=5 {
            let lag = k as f32 * 0.48;
            if lag > flight {
                break;
            }
            let prior = origin - c.velocity * lag - Vec3::Z * (FALL * lag * (lag + 1.) * 0.5);
            let size = (0.15 + flight.min(14.) * 0.024) * (1. - 0.145 * k as f32);
            fx.plate(if k == 0 { 30. } else { 31. }, prior, size, age - lag);
        }
        return;
    }
    let time = c.impact - 1;
    if c.kind == GRAVITY && time < COLLAPSE {
        fx.gravity(c, time as f32);
        return;
    }
    let elapsed = if c.kind == GRAVITY {
        time - COLLAPSE
    } else {
        time
    };
    let echo = c.echo && elapsed >= ECHO;
    let pulse = if echo { elapsed - ECHO } else { elapsed } as f32;
    if pulse < 19. {
        let t = pulse / 19.;
        let scale = if echo { 0.71 } else { 1. };
        fx.plate(34., origin, (0.8 + c.radius() * 0.61 * t.sqrt()) * scale, t);
        fx.plate(39., origin, 2.9 * (1. - t) * scale, t);
    }
    match c.kind {
        FIRE => fx.fire(s, c, time as f32, pulse),
        STORM => fx.storm(c, pulse),
        _ => {}
    }
}
