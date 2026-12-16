//! A single forward pass over the named Blender joints of each actor.
//! Each joint maps rest positions into the live pose. The GPU consumes
//! exactly the same rows for the painted surface and the ink hull.
use super::{contact, fall, Item};
use crate::{enemies::Bot, State};
use exact_game_core::math::{Pose, Quat, Vec2, Vec3};

const LINKS: usize = 32;
const JOINT: usize = 120;
const HEADER: usize = 16;
const RIG: usize = HEADER + LINKS * JOINT;
const ROWS: usize = 3 * 16;
pub(super) const BUDGET: u64 = ((crate::enemies::CAPACITY * LINKS
    + super::courier::JOINTS * (exact_game_net::MAX_PLAYERS - 1))
    * ROWS) as u64;
const LIBRARY: &[u8; 15 * RIG] = include_bytes!("../../assets/joints.bin");

fn joints(kind: u8) -> impl Iterator<Item = Joint> {
    let base = kind as usize * RIG;
    LIBRARY[base + HEADER..base + RIG]
        .chunks_exact(JOINT)
        .take(LIBRARY[base] as usize)
        .map(Joint::read)
}

#[derive(Copy, Clone)]
struct Joint {
    kind: u8,
    parent: usize,
    pitch: f32,
    at: Vec3,
    idle: Vec3,
    step: Vec3,
    draw: Vec3,
    release: Vec3,
    spin: Vec3,
    second: Vec3,
    follow: Vec3,
    entry: Vec3,
    hz: f32,
    phase: f32,
}
impl Joint {
    fn read(data: &[u8]) -> Self {
        let f = |i: usize| f32::from_le_bytes(data[i..i + 4].try_into().unwrap());
        let p = |i| Vec3::new(f(i), f(i + 4), f(i + 8));
        Self {
            kind: data[0],
            parent: usize::from(data[1]),
            pitch: f32::from(i16::from_le_bytes([data[2], data[3]])) * 0.001,
            at: p(4),
            idle: p(16),
            step: p(28),
            draw: p(40),
            release: p(52),
            spin: p(64),
            hz: f(76),
            phase: f(80),
            second: p(84),
            follow: p(96),
            entry: p(108),
        }
    }
}

pub(super) fn rotate(a: Vec3) -> Quat {
    Quat::from_axis_angle(Vec3::Z, a.z)
        * Quat::from_axis_angle(Vec3::Y, a.y)
        * Quat::from_axis_angle(Vec3::X, a.x)
}
pub(super) fn hinge(at: Vec3, q: Quat) -> Pose {
    Pose {
        translation: at - q.rotate(at),
        rotation: q,
        ..Pose::IDENTITY
    }
}
pub(super) fn grade_rotation(s: Vec2) -> Quat {
    let right = Vec3::new(1., 0., s.x).normalize_or_zero();
    let up = Vec3::new(-s.x, -s.y, 1.).normalize_or_zero();
    Quat::from_columns(right, up.cross(right), up)
}

// Map one rigid piece from its bind pivot to the live joint. The shortest
// arc preserves the authored twist of the armour and each hinge cap.
pub(super) fn link(at: Vec3, target: Vec3, from: Vec3, to: Vec3) -> Pose {
    let a = from.normalize_or_zero();
    let b = to.normalize_or_zero();
    let axis = a.cross(b);
    let q = Quat {
        x: axis.x,
        y: axis.y,
        z: axis.z,
        w: 1. + a.dot(b),
    }
    .normalize();
    place(at, target, q)
}
pub(super) fn place(at: Vec3, target: Vec3, q: Quat) -> Pose {
    Pose {
        rotation: q,
        translation: target - q.rotate(at),
        ..Pose::IDENTITY
    }
}

struct Walk<'a> {
    b: &'a Bot,
    footprints: [Vec3; 2],
    stride: f32,
    pace: f32,
    slope: Quat,
    supported: bool,
    deck: Option<&'static crate::world::Span>,
}

impl Walk<'_> {
    fn leg(&self, hip: Vec3, [upper, lower, foot]: [Joint; 3]) -> [Pose; 3] {
        let b = self.b;
        let h = b.height();
        let climb = f32::from(b.climbing());
        let phase = self.stride + upper.phase;
        let lift = phase.cos().max(0.);
        let plant = self.footprints[usize::from(lift > 0.)];
        let ankle = foot.at;
        let shift = if b.climbing() {
            Vec3::new(0., 0.12 + phase.sin() * 0.156 * self.pace, 0.)
        } else {
            plant
        };
        let facing = Quat::from_axis_angle(Vec3::Z, shift.z);
        let mut sole = facing.rotate(Vec3::new(ankle.x, ankle.y, 0.));
        sole.x += shift.x;
        sole.y += shift.y;
        // XY stays fixed under a planted shoe as the grade changes.
        sole.z = self.slope.rotate(sole).z;
        let mut q = self.slope;
        if self.supported {
            // Query each toe independently. Bound the search to this storey
            // so a foot beneath a bridge never snaps through its deck.
            let mut d = Vec2::new(sole.x, sole.y).rotate(-b.yaw) * h;
            let mut expected = b.z + sole.z * h;
            if let Some(span) = self.deck {
                // Pull a wide stance inboard on cable decks, keeping the
                // travel along the span. A titan's base stance can be wider
                // than an entire stone bridge.
                let [x, y, _] = span.center;
                let axis = Vec2::new(span.axis[0], span.axis[1]);
                let normal = Vec2::new(-axis.y, axis.x);
                let p = Vec2::new(b.x - x, b.y - y) + d;
                let across = p.dot(normal);
                let limit = (span.half_width() - h * 0.045).max(span.half_width() * 0.56);
                d += normal * (across.max(-limit).min(limit) - across);
                let local = d.rotate(b.yaw) / h;
                (sole.x, sole.y) = (local.x, local.y);
                expected = span.top_at(b.x + d.x, b.y + d.y).unwrap_or(expected);
            }
            let (z, grade) = contact::surface(b.x + d.x, b.y + d.y, expected + 0.146 * h, h * 0.49);
            if (z - expected).abs() < 0.146 * h {
                sole.z = (z - b.z) / h;
                q = grade_rotation(Vec2::new(grade[0], grade[1]).rotate(b.yaw));
            }
        }
        sole.z += lift * lift * (0.124 + 0.077 * climb) * self.pace;
        q = q * facing * Quat::from_axis_angle(Vec3::X, -0.273 * lift * self.pace);
        let target = sole + q.rotate(Vec3::Z * ankle.z);
        let thigh = lower.at - upper.at;
        let shin = ankle - lower.at;
        let a = thigh.length();
        let b = shin.length();
        let dir = (target - hip).normalize_or_zero();
        // At a sheer drop the foot stops at full extension. Keep a slight
        // bend so the knee cannot flip when it returns to the next stance.
        let d = (target - hip)
            .length()
            .max((a - b).abs() + 0.001)
            .min(a + b - 0.0001);
        let along = (a * a - b * b + d * d) / (2. * d);
        let rest = (ankle - upper.at).normalize_or_zero();
        let hint = self.slope.rotate(thigh - rest * thigh.dot(rest));
        let pole = (hint - dir * hint.dot(dir)).normalize_or_zero();
        let knee =
            hip + dir * along + pole * exact_game_core::math::sqrt((a * a - along * along).max(0.));
        let heel = hip + dir * d;
        [
            link(upper.at, hip, thigh, knee - hip),
            link(lower.at, knee, shin, heel - knee),
            place(foot.at, heel, q),
        ]
    }
}

// Arc-length parameterization shared with art/actors/rig.py. Each
// straight run spans πR. Two complete wheel turns return each pad to
// its starting point, including when the saved stride wraps to zero.
fn tread(phase: f32) -> (Vec3, f32) {
    use std::f32::consts::{PI, TAU};
    let u = (phase % TAU) * 2.;
    let half = |q: f32| q.clamp(0., PI);
    let pitch = half(u - PI) + half(u - 3. * PI);
    let (s, c) = pitch.sin_cos();
    let y = 0.17 * (PI * 0.5 - half(u) + half(u - TAU) - s);
    (Vec3::new(0., y, 0.024 + 0.17 * (1. - c)), -pitch)
}

fn solve(b: &Bot, item: Item, tm: f32, arrival: f32) -> [Pose; LINKS] {
    let mut rows = [Pose::IDENTITY; LINKS];
    let (stride, speed) = (b.stride, b.pace);
    use crate::arena::ease;
    // Uncoil just before contact, then let the saved recovery clock
    // return the limb to rest. Both sides of the impact join at 1.0.
    let flight = b.flight_ticks();
    let windup = if b.charge > 0 && flight > 0 {
        let time = b.windup_ticks();
        (time.saturating_sub(b.charge) + 1) as f32 / (time + 1 - flight) as f32
    } else {
        item.0[9]
    };
    let uncoil = ease(windup, 0.82, 1.);
    let draw = ease(windup, 0.025, 0.676) * (1. - uncoil);
    let release = if flight == 0 {
        uncoil.max(ease(b.strike as f32, 0., 9.))
    } else if b.charge > flight {
        uncoil
    } else {
        let left = if b.charge > 0 { b.charge + 9 } else { b.strike };
        ease(left as f32, 0., (flight + 9) as f32)
    };
    let entry = if b.kind == 14 {
        1. - ease(arrival, 29., 102.)
    } else {
        1. - ease(arrival, 12., 42.)
    };
    let impact = b.flash as f32 / 6.;
    let grade = Vec2::new(item.0[5], item.0[6]).rotate(b.yaw);
    let mut root = Pose::IDENTITY;
    if !b.flies() {
        root.rotation = grade_rotation(grade);
    }
    let walks = !b.flies() && !matches!(b.kind, 4 | 9);
    let walk = Walk {
        b,
        footprints: if walks {
            b.footprints()
        } else {
            [Vec3::ZERO; 2]
        },
        stride,
        pace: speed,
        slope: root.rotation,
        deck: if walks {
            crate::world::span_below(b.x, b.y, b.z + 0.04)
                .and_then(|(span, z)| ((b.z - z).abs() < 0.04).then_some(span))
        } else {
            None
        },
        supported: walks
            && !b.climbing()
            && (b.z - contact::surface(b.x, b.y, b.z, b.height()).0).abs() < 0.04,
    };
    if walks {
        let land = 1. - crate::arena::ease(arrival, 12., 24.);
        root.translation.z = -0.018
            - 0.016 * (tm * 3.6).sin()
            - 0.072 * draw
            - 0.023 * release
            - speed * (0.043 + 0.024 * stride.sin().abs())
            - 0.079 * land;
        if b.climbing() {
            root.rotation = Quat::from_axis_angle(Vec3::X, 0.861 * speed);
            root.translation += Vec3::new(0., 0.343, -0.071) * speed;
        }
    }
    let mut links = joints(b.kind).enumerate();
    while let Some((i, j)) = links.next() {
        if j.kind == 1 {
            let (_, shin) = links.next().unwrap();
            let (_, toe) = links.next().unwrap();
            let hip = rows[j.parent].transform(j.at);
            rows[i..i + 3].copy_from_slice(&walk.leg(hip, [j, shin, toe]));
            continue;
        }
        if j.kind == 6 {
            let (center, pitch) = tread(j.phase + stride);
            let q = Quat::from_axis_angle(Vec3::X, pitch - tread(j.phase).1);
            rows[i] = rows[j.parent].compose(place(j.at, center, q));
            continue;
        }
        let oscillation = (j.hz * tm + j.phase).sin() * (1. - 0.8 * draw);
        let (ready, finish) = if b.alternate() {
            (j.second, j.follow)
        } else {
            (j.draw, j.release)
        };
        let mut a = j.idle * oscillation
            + j.step * ((stride + j.phase).sin() * speed)
            + ready * draw
            + finish * release
            + j.entry * entry
            + j.spin * tm;
        a.x += j.pitch * speed;
        if i == 0 && b.kind != 9 {
            a.x += 0.146 * impact;
            if b.flies() {
                root.translation.z +=
                    0.035 * (tm * 3.7 + f32::from(b.kind)).sin() + 0.077 * draw - 0.041 * release;
            }
        }
        if j.kind == 4 {
            a.x = -stride;
        } else if j.kind == 5 {
            a.x = -stride * j.hz;
        }
        let parent = if i == 0 || j.kind == 4 {
            root
        } else {
            rows[j.parent]
        };
        rows[i] = parent.compose(hinge(j.at, rotate(a)));
    }
    rows
}

fn world_point(b: &Bot, p: Vec3) -> Vec3 {
    let d = Vec2::new(p.x, p.y).rotate(-b.yaw) * b.height();
    Vec3::new(b.x + d.x, b.y + d.y, b.z + p.z * b.height())
}

// The header stores the link index and its effect socket in bind space.
// Both stacks of a titan are mounted on the same moving firebox.
fn emitter(b: &Bot, rows: &[Pose; LINKS], side: f32) -> Vec3 {
    let base = usize::from(b.kind) * RIG;
    let coordinate = |i| f32::from_le_bytes(LIBRARY[base + i..base + i + 4].try_into().unwrap());
    let point = Vec3::new(side * coordinate(4), coordinate(8), coordinate(12));
    world_point(b, rows[LIBRARY[base + 1] as usize].transform(point))
}

// A soft pool under the chassis plus a small, denser contact at each
// loaded shoe. Each shoe lies on its own tangent plane, even on an arch.
fn shade(b: &Bot, rows: &[Pose; LINKS], fade: f32, out: &mut Vec<Item>) {
    use crate::arena::ease;
    if fade <= 0. || b.climbing() {
        return;
    }
    let h = b.height();
    let (z, [sx, sy]) = contact::surface(b.x, b.y, b.z, h);
    let hover = ((b.z - z) / h).max(0.);
    let alpha = if b.flies() {
        0.84 - ease(hover, 0., 6.) * 0.84
    } else {
        0.78 * (1. - ease(hover, 0., 0.63))
    };
    if alpha <= 0. {
        return;
    }
    let size = h * (1.14 + 0.31 * hover.min(2.));
    let mut body = Item::place(
        30,
        [b.x, b.y, z + 0.032],
        [size, size * 0.88, 1.],
        b.yaw,
        4.,
    )
    .slope(sx, sy);
    body.0[11] = fade * alpha;
    out.push(body);
    if b.flies() || hover > 0.03 {
        return;
    }
    if matches!(b.kind, 4 | 9) {
        // A track has a long contact patch on either side of the cab.
        // The courier runs on one central tyre.
        let tracks = b.kind == 9;
        let patches: &[f32] = if tracks { &[-0.303, 0.303] } else { &[0.] };
        let size = if tracks {
            [0.47 * h, 1.18 * h, 1.]
        } else {
            [0.81 * h, 0.45 * h, 1.]
        };
        for &x in patches {
            let p = world_point(b, Vec3::new(x, 0., 0.));
            let (tz, [u, v]) = contact::surface(p.x, p.y, z + 0.14 * h, h);
            if (tz - z - sx * (p.x - b.x) - sy * (p.y - b.y)).abs() < 0.04 * h {
                let mut patch =
                    Item::place(30, [p.x, p.y, tz + 0.031], size, b.yaw, 4.).slope(u, v);
                patch.0[11] = fade;
                out.push(patch);
            }
        }
        return;
    }
    let width = if matches!(b.kind, 5 | 6 | 10 | 11) {
        0.26
    } else {
        0.33
    };
    for (i, j) in joints(b.kind).enumerate().filter(|(_, j)| j.kind == 3) {
        let p = world_point(b, rows[i].transform(Vec3::new(j.at.x, j.at.y, 0.)));
        let (top, [u, v]) = contact::surface(p.x, p.y, p.z + h * 0.012, h * 0.49);
        let lift = (p.z - top) / h;
        if !(-0.013..0.097).contains(&lift) {
            continue;
        }
        let r = h * width;
        let mut shoe =
            Item::place(30, [p.x, p.y, top + 0.026], [r, r * 1.38, 1.], b.yaw, 4.).slope(u, v);
        shoe.0[11] = (fade * (1. - ease(lift, 0., 0.097))).max(0.0001);
        out.push(shoe);
    }
}

#[derive(Default)]
pub(super) struct Frame {
    pub matrices: Vec<u8>,
    pub shadows: Vec<Item>,
    pub plumes: Vec<Item>,
}

impl Frame {
    pub(super) fn palette(&mut self, item: &mut Item, rows: &[Pose]) {
        let buf = &mut self.matrices;
        item.0[5] = (buf.len() / 16) as f32;
        buf.reserve(ROWS * rows.len());
        for pose in rows {
            let t = pose.translation;
            let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(|v| pose.rotation.rotate(v));
            let matrix = [x.x, y.x, z.x, t.x, x.y, y.y, z.y, t.y, x.z, y.z, z.z, t.z];
            buf.extend_from_slice(matrix.map(f32::to_le_bytes).as_flattened());
        }
    }

    pub(super) fn gather(
        &mut self,
        s: &State,
        sorted: &mut [Vec<Item>],
        visible: &impl Fn(Item, f32) -> bool,
    ) {
        let p = s.body;
        self.clear();
        for (slot, b) in s.horde.bots.iter().enumerate() {
            if b.hp == 0 {
                continue;
            }
            let id = if b.kind == 14 { 60 } else { b.kind as usize };
            // Bound the entire gait, its expanded ink and the ground
            // contacts. Bosses also drive a plume well beyond their rig.
            let h = b.height();
            let bound = Item::place(id, b.center(), [h; 3], b.yaw, 0.);
            let paint = b.kind >= 12 || s.gate != 0 || visible(bound, 2.2 * h + 0.18);
            // An airborne machine's shadow can enter below it, up to six
            // body heights down. The attack can cross the entire viewport.
            let shadow = || {
                let mut patch = bound;
                patch.0[2] = b.z - 3. * h;
                b.flies() && s.prefs.shadows != 0 && visible(patch, 3.7 * h)
            };
            if paint || b.charge != 0 || b.strike != 0 || shadow() {
                let (body, socket) = self.record(s, slot, b, id, paint);
                if paint {
                    sorted[id].push(body);
                }
                crate::enemies::draw_strike(s, b, socket, sorted);
            }
            if let Some(line) = contact::cable(b, [p.x, p.y, p.z]) {
                sorted[31].push(line);
            }
            if b.charge > 0 && (9..12).contains(&b.kind) {
                let [x, y, z] = b.aim;
                let r = b.blast_radius() * 2.17;
                let (floor, [sx, sy]) = contact::surface(x, y, z - 1., 2.);
                let mut mark =
                    Item::place(30, [x, y, floor + 0.075], [r, r, 1.], 0., 5.).slope(sx, sy);
                mark.0[11] = b.charge as f32;
                sorted[30].push(mark);
            }
        }
    }

    pub(super) fn clear(&mut self) {
        self.matrices.clear();
        self.shadows.clear();
        self.plumes.clear();
    }
    fn record(&mut self, s: &State, slot: usize, b: &Bot, id: usize, paint: bool) -> (Item, Vec3) {
        let mut item = contact::creature(b, id);
        let n = LIBRARY[usize::from(b.kind) * RIG] as usize;
        debug_assert!((2..=LINKS).contains(&n));
        let tm = (s.time as f32 + fall::elapsed(s)) / 60. + slot as f32 * 0.529;
        // The Court already rose during the rail shot. Do not replay the
        // entrance when round_age starts after the camera hands back.
        let age = if b.kind == 14 {
            if s.gate == 0 {
                crate::arena::HANDOFF
            } else {
                s.gate.saturating_sub(crate::arena::REVEAL)
            }
        } else {
            s.round_age
        };
        let rows = solve(b, item, tm, age as f32);
        if b.kind >= 12 && s.gate == 0 {
            let (sn, cs) = b.yaw.sin_cos();
            let heat = item.0[9].max(b.strike as f32 / 9.);
            let pace = b.pace;
            let king = b.kind == 14;
            let mut emit = |side| {
                let p = emitter(b, &rows, side);
                let count = if king { 28 } else { 11 };
                for i in 0..count {
                    let mut particle = Item::place(
                        if king { 6 } else { 5 },
                        [p.x, p.y, p.z],
                        [b.height(), crate::arena::ease(age as f32, 13., 36.), heat],
                        i as f32 / count as f32,
                        side,
                    )
                    .slope(sn, cs);
                    particle.0[11] = if king {
                        f32::from(b.hp <= b.max_hp / 2)
                    } else {
                        pace
                    };
                    self.plumes.push(particle);
                }
            };
            emit(1.);
            if !king {
                emit(-1.);
            }
        }
        if s.prefs.shadows != 0 {
            let reach = if b.kind >= 12 { 123. } else { 65. };
            let entrance = if s.gate == 0 {
                1.
            } else {
                let end = if b.kind == 14 { 303. } else { 282. };
                crate::arena::ease(s.gate as f32, end - 25., end)
            };
            let alpha =
                entrance * (1. - crate::arena::ease(s.distance([b.x, b.y]), reach * 0.8, reach));
            shade(b, &rows, alpha, &mut self.shadows);
        }
        if paint {
            self.palette(&mut item, &rows[..n]);
        }
        // A launched arc keeps its departure point while the hand retracts.
        // Charging bots hold their position and yaw from lock until impact.
        let flight = b.flight_ticks();
        let source = if b.charge > 0 && b.charge < flight {
            let mut launch = *b;
            launch.charge = flight;
            launch.flash = 0;
            launch.stride = 0.;
            launch.pace = 0.;
            let dt = (flight - b.charge) as f32;
            let pose = contact::creature(&launch, id);
            let bind = solve(&launch, pose, tm - dt / 60., age as f32 - dt);
            emitter(&launch, &bind, 1.)
        } else {
            emitter(b, &rows, 1.)
        };
        (item, source)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::landscape;
    #[test]
    fn a_hidden_source_keeps_the_incoming_attack_but_needs_no_palette() {
        let mut s = State::run(5, 0);
        s.body.x = 0.;
        s.body.y = 0.;
        s.yaw = 0.;
        s.pitch = 0.;
        s.body.z = crate::world::floor(0., 0.);
        let b = &mut s.horde.bots[0];
        b.kind = 10;
        b.hp = 100;
        b.y = -16.;
        b.z = crate::world::floor(0., b.y);
        b.aim = [0., 2., s.runner.body.z + 1.];
        b.charge = 4;
        let mut cast = Frame::default();
        let mut buckets = vec![vec![]; 61];
        cast.gather(&s, &mut buckets, &super::super::view_test(&s, 16. / 9.));
        assert!(buckets[30].iter().any(|p| p.0[8] == 5.), "lost the warning");
        assert!(!buckets[31].is_empty(), "lost the incoming arc");
        assert!(
            buckets[10].is_empty() && cast.matrices.is_empty(),
            "still submitted an invisible rig"
        );
        s.yaw = std::f32::consts::PI;
        cast.gather(&s, &mut buckets, &super::super::view_test(&s, 16. / 9.));
        assert_eq!(buckets[10].len(), 1);
        assert_eq!(cast.matrices.len(), joints(10).count() * ROWS);
    }

    #[test]
    fn the_titans_exhaust_from_both_stacks_and_the_king_keeps_a_clear_centre() {
        let mut s = State::default();
        s.round_age = 90;
        let mut frame = Frame::default();
        let mut b = Bot::default();
        b.hp = 100;
        b.max_hp = 100;
        b.yaw = 1.3;
        for kind in [12, 13, 14] {
            let id = if kind == 14 { 60 } else { kind as usize };
            b.kind = kind;
            for gate in [260, 0] {
                frame.clear();
                s.gate = gate;
                let (_, socket) = frame.record(&s, 0, &b, id, true);
                if gate != 0 {
                    assert!(frame.plumes.is_empty(), "particle precedes its owner");
                    continue;
                }
                let streams = &frame.plumes;
                assert_eq!(streams[0].placement().1, [socket.x, socket.y, socket.z]);
                if kind == 14 {
                    assert_eq!(streams.len(), 28);
                    assert!(streams.iter().all(|p| p.placement().0 == 6));
                } else {
                    assert_eq!(streams.len(), 22);
                    let [x, y, z] = streams[11].placement().1;
                    let d = (socket - Vec3::new(x, y, z)).length() / b.height();
                    assert!((0.2..0.26).contains(&d), "overlapping stacks on {kind}");
                    assert!(streams.iter().all(|p| p.placement().0 == 5));
                }
            }
        }
    }

    #[test]
    fn flying_effects_leave_the_correct_link_and_keep_their_launch_position() {
        let mut frame = Frame::default();
        let mut s = State::default();
        let mut b = Bot::default();
        (b.x, b.y, b.yaw) = (-16.80288, 8.869231, 0.81);
        b.z = crate::world::ground(b.x, b.y);
        b.hp = 40;
        b.max_hp = 40;
        for kind in 0..12 {
            b.kind = kind;
            let flight = b.flight_ticks();
            assert!(flight < b.windup_ticks());
            let mut origin = Vec3::ZERO;
            for dt in 0..flight {
                s.time = 384 + dt;
                s.round_age = 146 + dt;
                b.charge = flight - dt;
                frame.clear();
                let (_, socket) = frame.record(&s, 5, &b, kind as usize, true);
                if dt == 0 {
                    let base = usize::from(kind) * RIG;
                    let offset = LIBRARY[base + 1] as usize * ROWS;
                    let word =
                        |bytes: &[u8], i| f32::from_le_bytes(bytes[i..i + 4].try_into().unwrap());
                    let local = |k| {
                        let mut dot = word(&frame.matrices, offset + k + 12);
                        for j in [0, 4, 8] {
                            dot +=
                                word(&frame.matrices, offset + k + j) * word(LIBRARY, base + 4 + j);
                        }
                        dot
                    };
                    let expected = world_point(&b, Vec3::new(local(0), local(16), local(32)));
                    assert!(
                        (socket - expected).length() < 0.00001,
                        "loose socket {kind}"
                    );
                    origin = socket;
                }
                assert!(
                    (socket - origin).length() < 0.00002,
                    "homing trail {kind}:{dt}"
                );
            }
        }
    }

    #[test]
    fn shoe_shadows_follow_the_solved_foot_and_lift_off_the_bank() {
        let mut b = Bot::default();
        (b.x, b.y, b.yaw) = (-16.80288, 8.869231, 0.81);
        b.z = crate::world::ground(b.x, b.y);
        let mut out = vec![];
        for kind in [2, 5, 6, 10, 11, 12, 13] {
            b.kind = kind;
            b.pace = 0.;
            let item = contact::creature(&b, kind as usize);
            let poses = solve(&b, item, 1., 120.);
            out.clear();
            shade(&b, &poses, 1., &mut out);
            let shoes: Vec<_> = joints(kind)
                .enumerate()
                .filter(|(_, j)| j.kind == 3)
                .collect();
            assert_eq!(out.len(), 1 + shoes.len(), "missing shoe on {kind}");
            for ((i, j), stamp) in shoes.iter().zip(&out[1..]) {
                let p = world_point(&b, poses[*i].transform(Vec3::new(j.at.x, j.at.y, 0.)));
                assert_eq!([p.x, p.y], [stamp.0[0], stamp.0[1]]);
                assert!((stamp.0[2] - p.z - 0.026).abs() < 0.009 * b.height());
            }
            b.pace = 1.;
            let item = contact::creature(&b, kind as usize);
            let poses = solve(&b, item, 1., 120.);
            out.clear();
            shade(&b, &poses, 1., &mut out);
            assert!(
                (2..=shoes.len()).contains(&out.len()),
                "frozen contacts {kind}"
            );
            out.clear();
            shade(&b, &poses, 0., &mut out);
            assert!(out.is_empty());
        }
    }

    #[test]
    fn every_moving_part_has_a_driver_and_hinges_stay_connected() {
        for kind in 0..=14 {
            let mut b = Bot::default();
            b.kind = kind;
            b.hp = 100;
            b.max_hp = 100;
            let id = if kind == 14 { 60 } else { usize::from(kind) };
            let (_, faces) = landscape::field_parts().nth(id).unwrap();
            let n = joints(kind).count();
            assert!((2..=LINKS).contains(&n), "missing rig {kind}");
            let mut driven = vec![false; n];
            for face in faces.chunks_exact(10) {
                driven[usize::from(face[9])] = true;
            }
            assert!(driven.iter().all(|q| *q));
            let item = contact::creature(&b, id);
            let a = solve(&b, item, 0., 1.);
            let c = solve(&b, item, 0.367, 1.);
            let mut changed = 0;
            for (i, j) in joints(kind).enumerate() {
                assert!(j.parent < i || (i == 0 && j.parent == 255));
                if i != 0 {
                    for m in [&a, &c] {
                        let gap = m[i].transform(j.at) - m[j.parent].transform(j.at);
                        assert!(gap.length() < 0.00008, "loose joint {i} on {kind}: {gap:?}");
                    }
                }
                assert!((a[i].rotation.length() - 1.).abs() < 0.001);
                if (a[i].rotation.dot(c[i].rotation)).abs() < 0.99995 {
                    changed += 1;
                }
            }
            assert!(changed > 0, "frozen actor {kind}");
        }
    }

    #[test]
    fn at_a_run_the_crew_leans_over_the_hips_and_drives_the_elbows() {
        for kind in [2, 3, 8, 12, 13] {
            let mut b = Bot::default();
            b.kind = kind;
            b.pace = 1.;
            let links: Vec<_> = joints(kind).collect();
            let chest = links
                .iter()
                .position(|j| j.parent == 0 && j.at.z > 0.54 && j.at.x == 0.)
                .unwrap();
            // Sample the right wrist relative to the shoulder. Measuring the
            // pitch of the forearm alone would miss the elbow travelling
            // backwards while the runner keeps the forearm bent.
            let elbow = links
                .iter()
                .position(|j| {
                    j.parent < links.len()
                        && links[j.parent].parent == chest
                        && j.at.x > 0.14
                        && j.at.z < 0.66
                })
                .unwrap();
            let wrist = links.iter().find(|j| j.parent == elbow).unwrap();
            let shoulder = links[elbow].parent;
            let mut chest_offset = 0.;
            let mut flex = 0f32;
            let mut reach = Vec2::new(1., -1.);
            for i in 0..32 {
                b.stride = i as f32 * std::f32::consts::TAU / 32.;
                let rows = solve(
                    &b,
                    contact::creature(&b, kind as usize),
                    i as f32 / 60.,
                    99.,
                );
                let point = rows[chest].transform(Vec3::new(0., 0., 0.814));
                chest_offset += point.y;
                let hand = rows[elbow].transform(wrist.at);
                let hinge = rows[elbow].transform(links[elbow].at);
                flex = flex.max(hand.y - hinge.y);
                let extension = hand.y - rows[shoulder].transform(links[shoulder].at).y;
                reach.x = reach.x.min(extension);
                reach.y = reach.y.max(extension);
            }
            assert!(chest_offset / 32. > 0.035, "backward lean on {kind}");
            assert!(
                flex > 0.115 && reach.y - reach.x > 0.136,
                "no arm drive on {kind} {reach:?}, flex {flex}"
            );
        }
    }

    #[test]
    fn loaded_feet_stay_over_the_same_spot_during_a_run() {
        for kind in [2, 3, 5, 6, 8, 10, 11, 12, 13] {
            let mut h = crate::enemies::Horde::default();
            let b = &mut h.bots[0];
            b.kind = kind;
            b.hp = 100;
            b.max_hp = 100;
            b.y = -55.;
            b.z = crate::world::floor(0., b.y);
            let feet: Vec<_> = joints(kind)
                .enumerate()
                .filter(|(_, j)| j.kind == 3)
                .collect();
            let mut last = [None; LINKS];
            let mut contacts = 0;
            for tick in 0..100 {
                h.tick([0., 10., 0.], tick);
                let b = &h.bots[0];
                let item = contact::creature(b, kind as usize);
                let poses = solve(b, item, tick as f32 / 60., 140.);
                let phase = b.stride;
                for &(i, ref j) in &feet {
                    let upper = joints(kind).nth(i - 2).unwrap();
                    let sole = poses[i].transform(Vec3::new(j.at.x, j.at.y, 0.));
                    let p = world_point(b, sole);
                    let loaded = (phase + upper.phase).cos() < -0.2 && !b.climbing();
                    if let (true, Some(old)) = (loaded, last[i]) {
                        let slip: Vec3 = p - old;
                        assert!(
                            slip.length() < 0.003 * b.height(),
                            "kind {kind}, tick {tick}, foot {i} skated by {slip:?}"
                        );
                        contacts += 1;
                    }
                    last[i] = loaded.then_some(p);
                }
            }
            assert!(contacts > 35, "no stance on {kind}");
        }
    }

    #[test]
    fn contact_through_side_steps_turns_and_slow_motion() {
        // Within the flat part of the Court. Isolate foot slip from a
        // different choice of support at the edge of an arch or cliff.
        let mut worst = Vec::new();
        for kind in [2, 3, 5, 6, 8, 10, 11, 12, 13] {
            let links: Vec<_> = joints(kind).collect();
            for (direction, twist, speed) in [
                (1., 0., 0.046),
                (-1., 0., 0.015),
                (0., 0.013, 0.041),
                (0., 0., 0.005),
            ] {
                let mut b = Bot::default();
                (b.x, b.y, b.z, b.kind, b.yaw) = (0., 752., 18., kind, 0.);
                let mut last = [None; LINKS];
                let mut contacts = 0;
                let mut max_slip = 0f32;
                let mut max_gap = 0f32;
                for tick in 0..51 {
                    let prev = b;
                    b.x += b.height() * direction * speed;
                    if direction == 0. {
                        b.y += b.height() * speed;
                    }
                    b.yaw += twist;
                    b.advance_gait(&prev);
                    let poses = solve(
                        &b,
                        contact::creature(&b, kind as usize),
                        tick as f32 / 60.,
                        95.,
                    );
                    for (i, j) in links.iter().enumerate().filter(|(_, j)| j.kind == 3) {
                        let down = (b.stride + links[i - 2].phase).cos() < -0.16;
                        let p = world_point(&b, poses[i].transform(Vec3::new(j.at.x, j.at.y, 0.)));
                        if down {
                            max_gap = max_gap.max((p.z - b.z).abs() / b.height());
                        }
                        if let (true, Some(q)) = (down, last[i]) {
                            let slip: Vec3 = p - q;
                            max_slip = max_slip.max(slip.length() / b.height());
                            contacts += 1;
                        }
                        last[i] = down.then_some(p);
                    }
                }
                assert!(contacts > 14);
                if max_slip > 0.001 || max_gap > 0.001 {
                    worst.push((kind, direction, speed, max_gap, max_slip));
                }
            }
        }
        assert!(worst.is_empty(), "loose contact {worst:?}");
    }

    #[test]
    fn articulated_feet_plant_on_banks_and_arched_decks_through_charge_and_stride() {
        use crate::world;
        let span = world::spans().iter().find(|s| s.arch()).unwrap();
        let [u, v] = span.axis;
        let (x, y) = (
            span.center[0] + u * span.half * 0.53,
            span.center[1] + v * span.half * 0.53,
        );
        let plank = world::spans().iter().find(|s| !s.arch()).unwrap();
        let [cx, cy, _] = plank.center;
        let (bx, by) = (-16.80288, 8.869231);
        for (x, y, z) in [
            (x, y, span.top_at(x, y).unwrap()),
            (cx, cy, plank.top_at(cx, cy).unwrap()),
            (bx, by, world::ground(bx, by)),
        ] {
            for kind in [2, 3, 5, 6, 8, 10, 11, 12, 13] {
                let mut b = Bot::default();
                (b.x, b.y, b.z, b.kind, b.yaw) = (x, y, z, kind, 0.81);
                let links: Vec<_> = joints(kind).collect();
                let feet = links.iter().filter(|j| j.kind == 3).count();
                assert!(feet >= 2, "no planted feet on {kind}");
                for frame in 0..32 {
                    let mut item = contact::creature(&b, kind as usize);
                    if frame < 16 {
                        item.0[9] = frame as f32 / 15.;
                    } else {
                        b.stride = (frame - 16) as f32 * std::f32::consts::TAU / 16.;
                        b.pace = 1.;
                        item = contact::creature(&b, kind as usize);
                    }
                    let m = solve(&b, item, frame as f32 / 17., 80.);
                    let mut planted = 0;
                    for (i, j) in links.iter().enumerate().skip(1) {
                        let gap = m[i].transform(j.at) - m[j.parent].transform(j.at);
                        assert!(
                            gap.length() < 0.0001,
                            "knee detached {kind}/{frame}/{i} {gap:?}"
                        );
                        if j.kind != 3 {
                            continue;
                        }
                        let sole = m[i].transform(Vec3::new(j.at.x, j.at.y, 0.)) * b.height();
                        let d = Vec2::new(sole.x, sole.y).rotate(-b.yaw);
                        let (top, _) =
                            contact::surface(x + d.x, y + d.y, z + b.height() * 0.34, b.height());
                        let error = (z + sole.z - top) / b.height();
                        assert!(error >= -0.008, "buried toe {kind}/{frame}/{i} by {error}");
                        if error < 0.008 {
                            planted += 1;
                        }
                    }
                    assert!(
                        planted >= if frame < 16 { feet } else { feet / 2 },
                        "floating {kind}:{frame}, {planted}/{feet}"
                    );
                }
            }
        }
    }
    #[test]
    fn crawler_treads_wrap_continuously_below_the_tip_bin() {
        let mut b = Bot::default();
        b.kind = 9;
        let links: Vec<_> = joints(b.kind).collect();
        let shoes: Vec<_> = links
            .iter()
            .enumerate()
            .filter(|(_, j)| j.kind == 6)
            .collect();
        assert_eq!(shoes.len(), 20);
        let mut prev = Vec::new();
        for frame in 0..=256 {
            b.stride = (frame & 255) as f32 * (std::f32::consts::TAU / 256.);
            let item = contact::creature(&b, 9);
            let poses = solve(&b, item, 0., 100.);
            let live: Vec<_> = shoes
                .iter()
                .map(|(i, j)| poses[*i].transform(j.at))
                .collect();
            let mut down = 0;
            for k in 0..live.len() {
                let p = live[k];
                if p.z < 0.026 {
                    down += 1;
                }
                let d = (p - live[(k + 1) % live.len()]).length();
                assert!((0.104..0.108).contains(&d), "open track {k} at {frame} {d}");
                if !prev.is_empty() {
                    let last: Vec3 = prev[k];
                    let speed = (p - last).length();
                    assert!((0.0082..0.0085).contains(&speed), "skipped pad {k} {speed}");
                }
            }
            assert!(down >= 5);
            prev = live;
        }
    }
    #[test]
    fn each_titan_signals_two_distinct_attacks_then_returns_to_idle() {
        for kind in 12..=14 {
            let mut h = crate::enemies::Horde::default();
            let b = &mut h.bots[0];
            b.kind = kind;
            b.hp = 100;
            b.max_hp = 100;
            let pos = [0., 7., 0.];
            let mut first = None;
            let mut second = None;
            for time in 0..500 {
                h.tick(pos, time);
                let b = &h.bots[0];
                let id = if kind == 14 { 60 } else { kind as usize };
                let item = contact::creature(b, id);
                if item.0[9] < 0.67 || item.0[9] > 0.78 {
                    continue;
                }
                let poses = solve(b, item, 0., 120.);
                if first.is_none() {
                    first = Some(poses);
                } else if b.alternate() {
                    second = Some(poses);
                    break;
                }
            }
            let a = first.expect("first pattern");
            let c = second.expect("second pattern");
            let mut arms = 0;
            for (i, j) in joints(kind).enumerate() {
                if j.at.z < 0.28 || j.at.x.abs() < 0.144 {
                    continue;
                }
                if (a[i].transform(j.at) - c[i].transform(j.at)).length() > 0.065 {
                    arms += 1;
                }
            }
            assert!(
                arms >= 2,
                "unreadable pair {kind}, only {arms} distinct limb pivots"
            );
            let b = &h.bots[0];
            let mut item = contact::creature(b, if kind == 14 { 60 } else { kind as usize });
            item.0[9] = 0.;
            let land = solve(b, item, 0., 0.);
            let idle = solve(b, item, 0., 90.);
            let entry = land
                .iter()
                .zip(idle)
                .any(|(left, right)| left.rotation.dot(right.rotation).abs() < 0.97);
            assert!(entry, "frozen entrance on {kind}");
        }
    }
}
