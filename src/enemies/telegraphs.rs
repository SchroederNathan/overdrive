//! Dashed orange previews turn into solid, white-hot edges at release. Each
//! mark uses the simulation footprint; no screen-space approximation needed.
use super::*;

const EMBER: u32 = 0xff4e27;
const GOLD: u32 = 0xffb524;
const HEAT: u32 = 0xfff4b7;
const VIOLET: u32 = 0xd36bff;

struct Paint<'a> {
    lines: &'a mut Vec<Item>,
    plates: &'a mut Vec<Item>,
    hazard: Hazard,
    eye: Vec2,
    progress: f32,
    tick: u32,
    live: bool,
    pulse: f32,
}

pub(crate) fn draw_attacks(s: &State, sorted: &mut [Vec<Item>]) {
    strikes::draw(s, sorted);
    let Some(h) = s.horde.active_hazard() else {
        return;
    };
    let (left, right) = sorted.split_at_mut(31);
    let mut paint = Paint {
        lines: &mut right[0],
        plates: &mut left[30],
        hazard: h,
        eye: Vec2::new(s.body.x, s.body.y),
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

    fn faults(&mut self) {
        let h = self.hazard;
        let accent = if h.pattern == Pattern::Cross {
            VIOLET
        } else {
            EMBER
        };
        for (center, axis, half, w) in h.lanes() {
            let across = normal(axis) * w;
            for edge in [-1., 1.] {
                let point = |i: f32| center + across * edge + axis * half * (i / 4. - 1.);
                for i in 0..8 {
                    let a = self.at(point(i as f32), 0.21);
                    let b = self.at(point(i as f32 + 1.), 0.21);
                    if (a[2] - b[2]).abs() < 2.6 {
                        self.lines
                            .push(Item::line(a, b, 0.12 + 0.11 * self.pulse, accent));
                    }
                }
            }
            for j in 0..6 {
                let d = (j as f32 + self.progress * 3.).fract();
                let p = center + axis * half * ((j as f32 + d) / 3. - 1.);
                if j == 2 || j == 4 {
                    if self.live {
                        let age = self.tick as f32 / 9.;
                        self.spark(self.at(p, 0.75 + age), 1.25 + 2. * age, 41., age);
                    } else {
                        self.spark(self.at(p + axis, 0.31), 0.48, 35., self.progress);
                    }
                }
                for side in [-1., 1.] {
                    let edge = p + across * side;
                    let a = self.at(edge, 0.17);
                    if self.live {
                        let t = self.tick as f32;
                        let lift = 1.2 + (0.35 + 0.52 * sin(j as f32 + side).abs()) * t;
                        let mut b = self.at(edge + axis * (0.6 + 0.08 * t), 0.);
                        b[2] = a[2] + lift;
                        let color = if j % 3 == 0 { HEAT } else { accent };
                        self.lines.push(Item::line(a, b, 0.22 - 0.022 * t, color));
                    } else {
                        let b = self.at(p + axis, 0.26);
                        if (a[2] - b[2]).abs() < 2.6 {
                            self.lines.push(Item::line(a, b, 0.08, GOLD));
                        }
                    }
                }
            }
        }
    }

    fn starfall(&mut self) {
        for (p, r) in self.hazard.meteors() {
            let t = self.tick as f32;
            self.arc(p, r, 16, 0.17, 0.13 + 0.08 * self.pulse, EMBER);
            // Keep the view readable even for someone caught at ground zero.
            let outside = (self.eye - p).length_squared() > 1.5 * 1.5;
            if self.live {
                if outside {
                    self.spark(self.at(p, 1.1 + 0.12 * t), 1.5 + 0.38 * t, 41., t / 9.);
                    self.lines.push(Item::line(
                        self.at(p, 0.),
                        self.at(p, 11.),
                        0.75 - 0.08 * t,
                        HEAT,
                    ));
                }
                for j in 0..6 {
                    let n = direction(TAU * j as f32 / 6.);
                    self.lines.push(Item::line(
                        self.at(p + n * 0.6, 0.1),
                        self.at(p + n * r, 1. + (0.35 + 0.37 * sin(j as f32).abs()) * t),
                        0.27 - 0.029 * t,
                        if j % 2 == 0 { EMBER } else { GOLD },
                    ));
                }
            } else {
                let drop = 29. * (1. - self.progress * self.progress);
                if outside {
                    self.lines
                        .push(Item::line(self.at(p, 0.), self.at(p, drop), 0.06, GOLD));
                }
                if outside || drop > 3. {
                    self.spark(self.at(p, drop), 1.94, 40., self.progress);
                    self.spark(self.at(p, drop + 3.), 0.82, 40., self.progress);
                    self.lines.push(Item::line(
                        self.at(p, drop),
                        self.at(p, drop + 3.),
                        0.72,
                        HEAT,
                    ));
                }
                for j in 0..4 {
                    let n = direction(TAU * j as f32 / 4.);
                    self.lines.push(Item::line(
                        self.at(p + n * r, 0.2),
                        self.at(p + n * r * self.progress, 0.2),
                        0.14,
                        EMBER,
                    ));
                }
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
        self.arc(h.origin, 3.1, 24, 0.35, 0.25, VIOLET);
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
            for j in 0..8 {
                let p = h.origin + n * (3. + 9. * j as f32 + 8. * (self.progress * 2.).fract());
                let point = self.at(p + normal(n) * 2., 0.45);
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
