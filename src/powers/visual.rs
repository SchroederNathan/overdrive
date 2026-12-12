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
    let pulse = if c.echo && c.kind != GRAVITY && t >= ECHO {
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

fn bolt(lines: &mut Vec<Item>, a: Vec3, b: Vec3, t: f32) {
    let along = b - a;
    let side = along.cross(Vec3::Z).normalize_or_zero();
    let magnitude = (along.length() * 0.12).min(0.68);
    let mut last = a;
    for n in 1..=6 {
        let v = n as f32 / 6.;
        let phase = t * 2.7 + n as f32 * 9.7;
        let bend = magnitude * 4. * v * (1. - v);
        let next = a + along * v + (Vec3::Z * phase.cos() + side * (phase * 1.7).sin()) * bend;
        lines.push(Item::line(point(last), point(next), 0.092, 0x1eddff));
        lines.push(Item::line(point(last), point(next), 0.054, 0xe2ffff));
        last = next;
    }
}

pub(crate) fn draw(s: &State, sorted: &mut [Vec<Item>]) {
    let c = s.cast;
    if c.kind == 0 {
        return;
    }
    let origin = c.center;
    let mut plate = |style: f32, at: Vec3, size: f32, phase: f32| {
        sorted[30]
            .push(Item::place(30, point(at), [size; 3], 0., style).slope(c.kind as f32, phase));
    };
    if c.impact == 0 {
        let age = c.age as f32;
        if c.age < RELEASE {
            if c.age >= 4 {
                plate(30., origin, 0.105, age);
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
            plate(if k == 0 { 30. } else { 31. }, prior, size, age - lag);
        }
        return;
    }
    let time = c.impact - 1;
    let age = time as f32;
    let detonation = if c.kind == GRAVITY { COLLAPSE } else { 0 };
    let echo = c.echo && time >= detonation + ECHO;
    if time >= detonation {
        let elapsed = time - detonation - if echo { ECHO } else { 0 };
        if elapsed < 19 {
            let t = elapsed as f32 / 19.;
            let scale = if echo { 0.71 } else { 1. };
            plate(34., origin, (0.8 + c.radius() * 0.61 * t.sqrt()) * scale, t);
        }
    }
    match c.kind {
        GRAVITY if time < COLLAPSE => {
            let swell = (age / 10.).min(1.) * ((COLLAPSE as f32 - age) / 9.).min(1.);
            plate(32., origin + Vec3::Z * 0.5, 2.8 * swell, age);
            for i in 0..26 {
                let u = i as f32;
                let f = (0.029 * age + u * 0.382).fract();
                let (sn, cs) = (u * 2.4 + age * 0.086 + f * f * 2.7).sin_cos();
                let at =
                    origin + Vec3::new(cs, sn, 0.28 * f) * ((1. - f) * c.radius()) + Vec3::Z * 0.23;
                plate(35., at, swell * (0.045 + f * 0.13), age + u);
            }
        }
        FIRE => {
            for i in 0..26 {
                let u = i as f32;
                let cycle = (age * 0.027 + u * 0.618).fract();
                let (sn, cs) = (u * 2.4).sin_cos();
                let d = ((u + 0.4) / 26.).sqrt() * c.radius() * 0.94;
                if age < d {
                    continue;
                }
                let foot = origin + Vec3::new(cs, sn, 0.) * d;
                if let Some(at) = on_surface(foot, origin) {
                    let wave = (cycle * TAU).sin();
                    let scale = ((180. - age) / 18.).min(1.);
                    let plume = 0.24 + 0.17 * (u * 4.1).sin() + 0.16 * (wave + 1.);
                    let h = (plume + 0.62 * (1. - age / 18.).max(0.)) * scale;
                    plate(33., at + Vec3::Z * (0.61 * h), h, cycle);
                    plate(
                        35.,
                        at + Vec3::new(wave * 0.25, 0., 1. + cycle * 2.7),
                        0.095 * (1. - cycle) * scale,
                        u,
                    );
                }
            }
        }
        STORM => {
            let pulse = if echo { time - ECHO } else { time };
            if pulse < 18 {
                let (sn, cs) = (pulse as f32 * 0.67).sin_cos();
                bolt(
                    &mut sorted[31],
                    origin,
                    origin + Vec3::new(cs, sn, 10.),
                    age,
                );
            }
            let mut last = origin;
            for (i, &end) in c.chain.iter().take(c.links as usize).enumerate() {
                if pulse < 14 + i as u32 * 3 {
                    bolt(&mut sorted[31], last, end, age + i as f32);
                }
                last = end;
            }
        }
        _ => {}
    }
}
