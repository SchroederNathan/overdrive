//! Dashed orange previews turn into solid, white-hot edges at release. Each
//! mark uses the simulation footprint; no screen-space approximation needed.
use super::*;

const EMBER: u32 = 0xff4e27;
const GOLD: u32 = 0xffb524;
const HEAT: u32 = 0xfff4b7;
const VIOLET: u32 = 0xd36bff;

impl Horde {
    /// Ground paint follows the same snapshots as collision. A negative
    /// clock counts down to contact. Only the first instant of an eruption
    /// is harmful, so the floor goes dark before the debris falls.
    pub(crate) fn imprint(&self) -> [[f32; 4]; 2] {
        let Some(h) = self.active_hazard() else {
            return [[0.; 4]; 2];
        };
        let tick = h.age.saturating_sub(h.windup).min(h.duration());
        let (kind, center, axis, radius) = match h.pattern {
            Pattern::Quake => (1., h.origin, h.axis, h.ring(tick).1),
            Pattern::Fault => (2., h.origin + h.axis * 13., h.axis, 14.),
            Pattern::Meteors => (3., h.mark, Vec2::new(1., 0.), if h.rage { 4.8 } else { 4. }),
            Pattern::Collapse => (4., h.mark, h.axis, h.ring(tick).1),
            Pattern::Crown => (5., h.origin, h.spokes(tick).next().unwrap(), 82.),
            Pattern::Cross => (6., h.mark, h.axis, 21.),
        };
        [
            [
                center.x,
                center.y,
                h.elevation,
                if h.rage { -kind } else { kind },
            ],
            [axis.x, axis.y, radius, h.age as f32 - h.windup as f32],
        ]
    }

    // Push the lens once at release. Pitch and yaw stay on the aim point.
    pub(crate) fn concussion(&self) -> f32 {
        let Some(h) = self.active_hazard() else {
            return 0.;
        };
        let t = h.age as f32 - h.windup as f32;
        if !(-10.0..16.).contains(&t) {
            return 0.;
        }
        if t < 0. {
            -0.024 * (1. + t * 0.1)
        } else {
            0.054 * (1. - t / 16.).powi(2) * (t * 0.55).cos()
        }
    }
}

struct Paint<'a> {
    lines: &'a mut Vec<Item>,
    plates: &'a mut Vec<Item>,
    hazard: Hazard,
    progress: f32,
    tick: u32,
    live: bool,
    pulse: f32,
}

pub(crate) fn draw_attacks(s: &State, sorted: &mut [Vec<Item>]) {
    strikes::draw(s, sorted);
    let hazard = s.horde.active_hazard();
    let leader = &s.horde.bots[0];
    if leader.kind >= 12 && leader.hp > 0 && s.gate == 0 {
        herald(s, leader, hazard, &mut sorted[30]);
    }
    let Some(h) = hazard else {
        return;
    };
    let (left, right) = sorted.split_at_mut(31);
    let mut paint = Paint {
        lines: &mut right[0],
        plates: &mut left[30],
        hazard: h,
        progress: (h.age as f32 / h.windup as f32).min(1.),
        tick: h.age.saturating_sub(h.windup),
        live: h.age >= h.windup,
        pulse: 0.5 + 0.5 * sin(h.age as f32 * 0.35),
    };
    match h.pattern {
        Pattern::Quake | Pattern::Collapse => paint.wave(),
        Pattern::Fault | Pattern::Cross => paint.faults(),
        Pattern::Meteors => paint.starfall(),
        Pattern::Crown => paint.crown(),
    }
}

// A mechanical aureole unfolds behind each titan. Keep the ground clear for
// the actual hazard, and let the release break the dial into flying teeth.
fn herald(s: &State, b: &Bot, hazard: Option<Hazard>, plates: &mut Vec<Item>) {
    let age = s.round_age;
    let (sn, cs) = b.yaw.sin_cos();
    let forward = Vec3::new(sn, cs, 0.);
    let height = b.height();
    let base = Vec3::new(b.x, b.y, b.z);
    // A grappling player can sweep behind a titan before it turns.
    // Never cross the eye with the plane or draw it over the chassis.
    let facing = (xyz(s.eye()) - base).dot(forward) / height;
    if facing <= 0. {
        return;
    }
    if b.kind < 14 && age < 66 && hazard.is_none() {
        landing(b, age, base, forward, facing, plates);
        return;
    }
    let phase = if let Some(h) = hazard {
        if h.age >= h.windup + 9 {
            return;
        }
        if h.age < h.windup {
            h.age as f32 / h.windup as f32
        } else {
            1. + (h.age - h.windup) as f32 / 9.
        }
    } else if age < 54 {
        // Phase in with the rising scan, letting the embers arc past the
        // shoulders as the last sliver of the chassis takes shape.
        let t = age as f32 / 54.;
        for j in 0..16 {
            let k = j as f32;
            let u = (t * 1.42 - (k * 0.618).fract() * 0.42).clamp(0., 1.);
            if u == 0. || u == 1. {
                continue;
            }
            let (a, c) = (k * 2.4 + u * 0.94).sin_cos();
            let d = 0.45 + 0.54 * u;
            let rise = u * (1.95 + 0.78 * (k * 3.9).sin().abs() - u * 1.66);
            let pos = base + Vec3::new(a * d, c * d, rise) * height;
            let radius = height * 0.094 * (u * 0.5 * TAU).sin();
            let tint = if b.kind == 14 { 1. } else { 2. };
            let style = if j % 4 == 0 { 35. } else { 38. };
            plates
                .push(Item::place(30, point(pos), [radius; 3], 0., style).slope(tint, k + u * 4.));
        }
        (t * 2.).min(1.) + ((t - 0.6) * 2.5).max(0.)
    } else {
        return;
    };
    let center = base + (Vec3::Z * 0.61 - forward * 0.31) * height;
    let r = (facing * 3.).min(1.)
        * height
        * (0.59 + 0.36 * phase.min(1.).sqrt() + 0.41 * (phase - 1.).max(0.));
    plates.push(Item::place(30, point(center), [r; 3], b.yaw, 42.).slope(b.kind as f32, phase));
}

// The arrival stays behind the shoulders and around the feet. A real attack
// takes over immediately, even if the pilot is already in range on spawn.
fn landing(b: &Bot, age: u32, base: Vec3, forward: Vec3, facing: f32, plates: &mut Vec<Item>) {
    let h = b.height();
    let giant = b.kind == 13;
    let t = age as f32 / 66.;
    let center = base + (Vec3::Z * 0.54 - forward * 0.44) * h;
    let radius = h * (facing * 3.).min(1.) * (0.80 + 0.50 * (t * 4.).min(1.).sqrt());
    let seal = Item::place(30, point(center), [radius; 3], b.yaw, 42.);
    plates.push(seal.slope(10. + b.kind as f32, t));

    // Goliath throws vertical sparks. World-Breaker's spinning drills send
    // the hot chips tangentially out through the dust. Each side mirrors
    // the other, leaving the core exposed in the middle.
    let right = Vec3::new(forward.y, -forward.x, 0.);
    for side in [-1., 1.] {
        let axis = right * side;
        let shoulder = base + (axis * 0.44 + Vec3::Z * 0.72) * h;
        let flaring = (age as f32 - 12.) / 16.;
        if (0. ..1.).contains(&flaring) {
            let r = h * 0.26 * (1. - flaring);
            plates.push(Item::place(30, point(shoulder), [r; 3], 0., 39.).slope(2., flaring));
        }
        for j in 0..5 {
            let k = j as f32;
            let u = (age as f32 - 12. - k * 1.45) / (33. + k * 3.);
            if !(0. ..1.).contains(&u) {
                continue;
            }
            let puff = (u * (1. - u) * 4.).sqrt();
            let radial = axis * (0.24 + u * 0.6) - forward * (k * 0.125 - 0.18);
            let foot = base + radial * h;
            let ground = world::floor(foot.x, foot.y);
            let z = world::span_support(foot.x, foot.y, b.z + 0.2).unwrap_or(ground);
            if (z - b.z).abs() < h * 0.23 {
                let at = [foot.x, foot.y, z + h * (0.04 + 0.22 * u)];
                let r = h * (0.12 + 0.045 * (k * 2.7).sin()) * puff;
                plates.push(Item::place(30, at, [r; 3], 0., 37.).slope(2., u));
            }
            let arc = if giant { 0.7 } else { 1.15 };
            let drift = if giant { 0.48 } else { 0.1 };
            let jet = axis * (drift + 0.11 * k) + Vec3::Z * (arc + 0.27 * (k * 2.).sin());
            let head = foot + (jet - Vec3::Z * (arc * u)) * (u * h * 2.1);
            let tail = head - (jet - Vec3::Z * (arc * u * 2.)) * (h * 0.18 * puff);
            let r = h * 0.065 * puff;
            plates.push(Item::place(30, point(head), [r; 3], 0., 38.).slope(2., k + 6. * u));
            plates.push(Item::place(30, point(head), point(tail), r * 0.23, 36.).slope(2., 0.1));
        }
    }
}

impl Paint<'_> {
    fn at(&self, p: Vec2, offset: f32) -> [f32; 3] {
        [p.x, p.y, self.hazard.floor(p) + offset]
    }

    fn spark(&mut self, p: [f32; 3], size: f32, style: f32, age: f32) {
        let tint = match self.hazard.pattern {
            Pattern::Cross | Pattern::Crown => 1.,
            _ => 2.,
        };
        self.plates
            .push(Item::place(30, p, [size; 3], 0., style).slope(tint, age));
    }

    fn arc(&mut self, center: Vec2, radius: f32, n: u32, lift: f32, width: f32, color: u32) {
        let radius = radius.max(0.14);
        let mut prev = self.at(center + Vec2::new(radius, 0.), lift);
        for i in 1..=n {
            let d = direction(i as f32 * TAU / n as f32);
            let next = self.at(center + d * radius, lift);
            // Break the line at cliffs rather than running it up a wall.
            if (prev[2] - next[2]).abs() < 2.4 {
                let bright = (i + self.hazard.age / 3).is_multiple_of(5);
                self.lines.push(Item::line(
                    prev,
                    next,
                    width,
                    if bright { HEAT } else { color },
                ));
            }
            prev = next;
        }
    }

    fn wave(&mut self) {
        let h = self.hazard;
        let (center, r) = h.ring(self.tick);
        let inward = h.pattern == Pattern::Collapse;
        let sign = if inward { -1. } else { 1. };
        if !self.live {
            let edge = if inward { r } else { 3.8 };
            let sweep = if inward {
                edge * (1. - self.progress)
            } else {
                edge + 5. * self.progress
            };
            self.arc(center, edge, 40, 0.18, 0.14 + 0.14 * self.pulse, EMBER);
            self.arc(center, sweep, 40, 0.27, 0.11, GOLD);
            for j in 0..12 {
                let n = direction(TAU * j as f32 / 12.);
                let tip = center + n * (edge + 1.4 * sign);
                let spark = center + direction(TAU * j as f32 / 12. + self.progress * sign) * sweep;
                self.spark(self.at(spark, 0.54), 0.42, 35., self.progress);
                for side in [-1., 1.] {
                    self.lines.push(Item::line(
                        self.at(tip, 0.42),
                        self.at(tip - n * sign + normal(n) * side * 0.55, 0.28),
                        0.14,
                        HEAT,
                    ));
                }
            }
        } else {
            let fade = 1. - self.tick.saturating_sub(h.duration()) as f32 / 9.;
            self.arc(center, r, 52, 0.31, 0.53 * fade, EMBER);
            self.arc(center, r, 52, 0.56, 0.14 * fade, HEAT);
            for j in 0..24 {
                let n = direction(TAU * j as f32 / 24.);
                let p = center + n * r;
                let size = 0.5 + 0.7 * sin(j as f32 * 2.6 + h.age as f32 * 0.28).abs();
                let k = j as f32;
                let lift = (0.6 + size) * fade * (r * 0.32).min(1.);
                if lift > 0.02 {
                    let root = p - n * sign * 0.54;
                    let shape = if inward { 45. } else { 43. };
                    self.column(
                        root,
                        shape,
                        [1.06 * lift, 1.26 * lift, 0.],
                        sign * 0.47 * (k * 2.4).sin(),
                        k,
                        self.tick as f32 / 48.,
                    );
                }
                if j % 3 == 0 {
                    self.spark(
                        self.at(p - n * sign * 0.62, 0.85 + size * fade),
                        0.31 * fade,
                        35.,
                        fade,
                    );
                }
                self.lines.push(Item::line(
                    self.at(p, 0.4),
                    self.at(p, 0.5 + size * fade),
                    0.17 * fade,
                    GOLD,
                ));
            }
        }
    }

    // Shape, horizontal half width, height and the slope of its spine.
    // The shader tapers the near side so a dodge through a blast stays legible.
    fn column(&mut self, p: Vec2, style: f32, size: [f32; 3], tilt: f32, seed: f32, age: f32) {
        self.plates
            .push(Item::place(30, self.at(p, -0.045), size, tilt, style).slope(seed, age));
    }

    fn faults(&mut self) {
        let h = self.hazard;
        let royal = h.pattern == Pattern::Cross;
        let accent = if royal { VIOLET } else { EMBER };
        for (i, (center, axis, half, w)) in h.lanes().enumerate() {
            let across = normal(axis) * w;
            if !self.live {
                for edge in [-1., 1.] {
                    let point = |j: f32| center + across * edge + axis * half * (j / 4. - 1.);
                    for j in 0..8 {
                        let a = self.at(point(j as f32), 0.21);
                        let b = self.at(point(j as f32 + 1.), 0.21);
                        if (a[2] - b[2]).abs() < 2.6 {
                            self.lines
                                .push(Item::line(a, b, 0.09 + 0.08 * self.pulse, accent));
                        }
                    }
                }
                // Arrowheads travel inside the actual lane. Raised gems
                // at both ends show where the strike will enter the Court.
                for j in 0..5 {
                    let u = (j as f32 + (self.progress * 3.).fract()) / 5.;
                    let p = center + axis * half * (u * 2. - 1.);
                    for side in [-1., 1.] {
                        let a = self.at(p + across * side, 0.17);
                        let b = self.at(p + axis, 0.26);
                        if (a[2] - b[2]).abs() < 2.6 {
                            self.lines.push(Item::line(a, b, 0.073, GOLD));
                        }
                    }
                }
                let height = 1.3 + 4.5 * self.progress * self.progress;
                for side in [-1., 1.] {
                    let p = center + axis * side * half;
                    if royal {
                        self.column(p, 47., [1.05, height, 0.17], 0., i as f32, self.progress);
                    } else {
                        self.spark(self.at(p, 0.51), 0.62, 35., self.progress);
                    }
                }
                continue;
            }
            let age = self.tick as f32 / 27.;
            for j in 0..5 {
                let k = (i * 5 + j) as f32;
                let tilt = (k * 4.707 + 0.6).sin();
                let p = center + axis * half * (j as f32 * 0.464 - 0.928) + across * tilt * 0.22;
                let lift = (0.22 + age * 5.6).min(1.) * (1. - age * age);
                let height = (5.8 + 4.7 * tilt.abs()) * lift;
                if royal {
                    self.column(p, 47., [w * 0.85 * lift, height, age], tilt * 0.56, k, age);
                    if self.tick < 13 && (j != 2 || i == 0) {
                        self.column(p, 46., [2.8, 22. - age * 25., 0.], tilt * 2., k, age * 2.);
                    }
                } else {
                    self.column(
                        p,
                        43.,
                        [w * 1.02 * lift, height * 0.78, 0.],
                        tilt * 1.5,
                        k,
                        age,
                    );
                    self.spark(self.at(p, 0.59 + age * 1.9), 1.46 + age, 37., age);
                }
                if self.tick < 9 {
                    self.spark(self.at(p, 0.52 + age * 3.), 1.54 + 6. * age, 34., age * 3.);
                }
                for side in [-1., 1.] {
                    let q = p + across * age * side + axis * tilt * age;
                    let z = height * 0.42 + 16. * age * (1. - age);
                    self.spark(
                        self.at(q, z),
                        (1. - age) * (0.69 + 0.24 * tilt),
                        38.,
                        k + age * 7.,
                    );
                }
            }
        }
    }

    fn starfall(&mut self) {
        for (i, (p, r)) in self.hazard.meteors().enumerate() {
            let k = i as f32;
            if !self.live {
                self.arc(p, r, 16, 0.17, 0.12 + 0.07 * self.pulse, EMBER);
                let drop = 29. * (1. - self.progress * self.progress);
                let radius = r * 0.61;
                // The nose, not the centre of the tail, meets the ground.
                self.column(
                    p,
                    44.,
                    [radius, radius * 4.1, drop],
                    r * 0.61,
                    k,
                    self.progress,
                );
                self.lines
                    .push(Item::line(self.at(p, 0.), self.at(p, drop), 0.044, GOLD));
                for j in 0..4 {
                    let n = direction(TAU * j as f32 / 4.);
                    self.lines.push(Item::line(
                        self.at(p + n * r, 0.2),
                        self.at(p + n * r * self.progress, 0.2),
                        0.14,
                        EMBER,
                    ));
                }
                continue;
            }
            let t = self.tick as f32 / 27.;
            let burst = (0.26 + t * 5.).min(1.) * (1. - t * t);
            self.column(p, 45., [r * burst, r * 2.96 * burst, 0.], 0.43, k, t);
            if self.tick < 10 {
                self.spark(self.at(p, 0.72 + 4. * t), r * (0.6 + 4.2 * t), 34., t * 2.7);
            }
            for j in 0..5 {
                let f = j as f32;
                let n = direction(k + TAU * f / 5.);
                let q = p + n * (0.51 + r * t * 1.2);
                let z = r * (4.4 + (k + f * 4.1).sin() * 2.8) * t * (1. - t);
                let high = self.at(q, z + 0.15);
                self.spark(high, (0.91 - t * 0.88) * 1.33, 38., k + f + t * 5.);
                let tail = self.at(q - n * r * 0.16, (z * 0.73).max(0.12));
                self.plates
                    .push(Item::place(30, high, tail, 0.12 * (1. - t), 36.).slope(2., 0.07));
                let cap = p + n * r * (0.25 + t * 0.7);
                self.spark(self.at(cap, 0.38 + t * 2.), r * (0.22 + t * 0.58), 37., t);
            }
        }
    }

    fn crown(&mut self) {
        let h = self.hazard;
        let origin = self.at(h.origin, 0.38);
        let t = self.tick.min(h.duration());
        let fade = 1. - (self.tick - t) as f32 / 9.;
        self.lines.push(Item::line(
            origin,
            self.at(h.origin, 15.),
            0.28 * fade,
            VIOLET,
        ));
        self.arc(h.origin, 3.1, 18, 0.35, 0.25, VIOLET);
        for n in h.spokes(t) {
            // The spokes widen with distance from the throne. Draw both
            // edges so the apparent width matches the danger at the rim.
            for side in [-1., 1.] {
                let edge = normal(n) * side;
                let start = self.at(h.origin + edge * 0.84, 0.26);
                let end = self.at(h.origin + n * 82. + edge * (0.84 + 82. * 0.024), 0.26);
                self.lines.push(Item::line(
                    start,
                    end,
                    if self.live { 0.45 * fade } else { 0.11 },
                    VIOLET,
                ));
            }
            let end = self.at(h.origin + n * 82., 0.38);
            self.lines.push(Item::line(
                origin,
                end,
                if self.live { 0.64 * fade } else { 0.13 },
                if self.live { HEAT } else { EMBER },
            ));
            for j in 0..6 {
                let p = h.origin + n * (3. + 9. * j as f32 + 8. * (self.progress * 2.).fract());
                let point = self.at(
                    p + normal(n) * (0.84 + 0.024 * (p - h.origin).length()),
                    0.45,
                );
                if self.live {
                    let k = j as f32;
                    let u = (h.age as f32 * 0.063 + k * 0.38).fract();
                    let lift = (0.75 + 1.1 * u * (1. - u)) * fade;
                    self.column(p, 47., [1.37 * lift, 3.1 * lift, 0.], -0.73, k, u);
                    if j == 1 || j == 4 {
                        self.column(p, 46., [2.25, lift * 10., 0.], -1., k, 1. - lift * 0.78);
                    }
                }
                if j % 2 == 0 {
                    let run = 14. * (h.age as f32 * 0.033).fract();
                    let star = h.origin + n * (3. + j as f32 * 9. + run);
                    self.spark(
                        self.at(star, 0.66),
                        if self.live { 0.95 * fade } else { 0.48 },
                        35.,
                        fade,
                    );
                }
                for side in [-1., 1.] {
                    self.lines.push(Item::line(
                        point,
                        self.at(p + n * side, 0.3),
                        0.15 * fade,
                        GOLD,
                    ));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basin_titans_land_in_a_burst_without_painting_false_danger_zones() {
        let mut s = State::default();
        for kind in [12, 13] {
            s.horde.bots[0] = Bot {
                kind,
                y: -26.,
                hp: 100,
                max_hp: 100,
                ..Bot::default()
            };
            let mut out = vec![Vec::new(); 32];
            for tick in 0..=80 {
                s.round_age = tick;
                out[30].clear();
                draw_attacks(&s, &mut out);
                assert!(out[31].is_empty());
                assert!(out[30].len() <= 36);
                if tick == 20 {
                    assert!(out[30].len() >= 22, "missing impact for {kind}");
                }
                if tick == 80 {
                    assert!(out[30].is_empty());
                }
            }
        }
    }

    #[test]
    fn titan_arrivals_give_way_to_the_fight_and_never_mask_the_gate() {
        let mut s = State::default();
        let mut batches = vec![Vec::new(); 32];
        let mut measure = |s: &State| {
            batches[30].clear();
            batches[31].clear();
            draw_attacks(s, &mut batches);
            batches[30].len() + batches[31].len()
        };
        for (wave, kind) in [(5, 12), (20, 13), (30, 14)] {
            s.wave = wave;
            s.horde.bots[0] = Bot {
                y: -30.,
                kind,
                hp: 100,
                max_hp: 100,
                ..Bot::default()
            };
            s.round_age = 16;
            assert!((2..=36).contains(&measure(&s)), "wave {wave}");
            s.body.y = -36.;
            assert_eq!(measure(&s), 0);
            s.body.y = 0.;
            s.gate = 299;
            assert_eq!(measure(&s), 0);
            s.gate = 0;
            s.round_age = 80;
            assert_eq!(measure(&s), 0);
            s.round_age = 24;
            s.horde.bots[0].hp = 0;
            assert_eq!(measure(&s), 0);
        }
    }
}
