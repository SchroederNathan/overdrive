//! Charge, flight and impact are phases of a bot's one saved attack. The
//! leading tip always arrives at the recorded mark on the damage tick.
use super::*;

fn stamp(plates: &mut Vec<Item>, pos: Vec3, r: f32, style: f32, element: f32, life: f32) {
    plates.push(Item::place(30, point(pos), [r; 3], 0., style).slope(element, life));
}

pub(super) fn draw(s: &State, sorted: &mut [Vec<Item>]) {
    let (left, right) = sorted.split_at_mut(31);
    let (plates, lines) = (&mut left[30], &mut right[0]);
    let eye = xyz(s.eye());
    for b in &s.horde.bots {
        if b.hp == 0 || b.kind >= 12 || b.strike == 0 && b.charge == 0 {
            continue;
        }
        let (sn, cs) = sin_cos(b.yaw);
        let forward = Vec3::new(sn, cs, 0.);
        let across = Vec3::new(cs, -sn, 0.);
        let source = xyz(b.center())
            + forward * (b.width() * 0.49)
            + Vec3::Z * (if b.flies() { 0. } else { b.height() * 0.14 });
        let mark = xyz(b.aim);
        let (element, edge) = match b.kind {
            0 | 2 | 4 | 6 => (1., 0xffb429),
            1 | 7 | 10 | 11 => (3., 0xff5bb3),
            _ => (2., 0xff5721),
        };
        let size = 0.16 * b.blast_radius();
        let mut line = |a: Vec3, c: Vec3, width: f32, color: u32| {
            // When the player stands inside an effect, keep the reticle
            // readable by thinning close segments and skipping eye crossings.
            let d = c - a;
            let t = (d.dot(eye - a) / d.length_squared().max(0.0001)).clamp(0., 1.);
            let distance = (eye - a - d * t).length();
            if distance > 0.37 && d.length_squared() > 0.0001 {
                lines.push(Item::line(
                    point(a),
                    point(c),
                    width.min(distance * 0.036),
                    color,
                ));
            }
        };
        if b.strike > 0 {
            let t = 1. - b.strike as f32 / 9.;
            stamp(plates, mark, size * (1.4 + 3. * t.sqrt()), 41., element, t);
            for j in 0..5 {
                let (a, c) = sin_cos(j as f32 * 2.4 + b.kind as f32);
                let ray = Vec3::new(a, c, 0.36 + 0.3 * a) * size;
                let head = mark + ray * (0.9 + 3.8 * t) - Vec3::Z * (0.75 * t * t);
                line(
                    head - ray * (1. - t),
                    head,
                    0.09 * (1. - t),
                    if j % 2 == 0 { edge } else { 0xffeb91 },
                );
            }
            continue;
        }
        // The support trio launches only after lead has locked. Short
        // melee sweeps make contact on the same clock as ranged volleys.
        let travel = [10, 13, 11, 16, 9, 10, 8, 16, 10, 22, 18, 7][b.kind as usize];
        if b.charge > travel {
            let windup = b.attack().windup;
            let t = (windup.saturating_sub(b.charge)) as f32 / (windup - travel) as f32;
            stamp(plates, source, size * (0.38 + t), 40., element, t);
            for j in 0..3 {
                let (sn, cs) = sin_cos(2.094 * j as f32 + 5. * t * t);
                let ray = (across * sn + Vec3::Z * cs) * size;
                let tip = source + ray * (2.1 - t);
                line(
                    tip,
                    tip + ray * (0.54 + 0.78 * t) - forward * 0.15,
                    0.033 + 0.025 * t,
                    edge,
                );
            }
            // A rail sight appears only once it can no longer track.
            if b.kind == 11 && b.charge <= SUPPORT_LOCK {
                line(source, mark, 0.019, 0xff1a48);
            }
            continue;
        }
        let t = 1. - b.charge as f32 / travel as f32;
        let path = |u: f32| {
            let pos = source + (mark - source) * u;
            let arc = 4. * u * (1. - u);
            match b.kind {
                1 => pos + across * (0.75 * arc), // banking seeker
                3 => pos + Vec3::Z * (1.6 * arc),
                4 => pos - Vec3::Z * (0.42 * arc),
                5 => pos + across * (0.44 * arc),
                6 => pos - (across - Vec3::Z) * (0.68 * arc),
                8 => pos + Vec3::Z * (0.96 * arc),
                9 => pos + Vec3::Z * (5.2 * arc), // high mortar
                10 => {
                    let (sn, cs) = sin_cos(u * 13.);
                    pos + (across * sn + Vec3::Z * cs) * (0.76 * arc)
                }
                _ => pos,
            }
        };
        let tip = path(t);
        stamp(plates, tip, size, 40., element, t);
        let tail = path((t - 0.19).max(0.));
        match b.kind {
            // Rollers slice low, crawlers close two pincers, stalkers
            // rake diagonally, and strikers swing overhead.
            4 | 5 | 6 | 8 => {
                let sweep = match b.kind {
                    4 => across,
                    5 => across * (1.2 - t),
                    6 => (across - Vec3::Z) * 0.76,
                    _ => Vec3::Z,
                };
                for side in [-1., 1.] {
                    let end = tip + sweep * (side * 0.75) - forward * 0.38;
                    let joint = tip + sweep * (side * 0.42) - forward * 0.06;
                    line(tip, joint, 0.078, 0xffeda6);
                    line(joint, end, 0.057, edge);
                    line(end, tail + (end - tip), 0.032, 0xff2419);
                }
            }
            7 => {
                let mut start = tip + Vec3::Z * 0.68;
                for j in 1..=6 {
                    let (a, c) = sin_cos(TAU * j as f32 / 6.);
                    let next = tip + (across * a + Vec3::Z * c) * 0.68;
                    line(start, next, 0.058, edge);
                    start = next;
                }
            }
            _ => {
                let lag = if b.kind == 11 { 0.24 } else { 0.054 };
                let mut prev = tip;
                for j in 1..=4 {
                    let u = t - lag * j as f32;
                    let next = path(u.max(0.));
                    let width = size * (0.43 - 0.085 * j as f32);
                    line(prev, next, width, if j == 1 { 0xffedac } else { edge });
                    if j % 2 == 0 && u > 0. {
                        stamp(
                            plates,
                            next,
                            size * (0.76 - 0.11 * j as f32),
                            40.,
                            element,
                            u,
                        );
                    }
                    prev = next;
                }
                if b.kind == 2 {
                    line(tail + across * 0.17, tip + across * 0.17, 0.048, edge);
                }
            }
        }
    }
}
