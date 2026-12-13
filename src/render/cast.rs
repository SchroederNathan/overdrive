//! A single forward pass over the named Blender joints of each actor.
//! Each joint maps rest positions into the live pose. The GPU consumes
//! exactly the same rows for the painted surface and the ink hull.
use super::{contact, fall, Item};
use crate::{enemies::Bot, State};
use exact_game_core::math::{Pose, Quat, Vec2, Vec3};

const LINKS: usize = 32;
const JOINT: usize = 84;
const RIG: usize = 4 + LINKS * JOINT;
const ROWS: usize = 3 * 16;
pub(super) const BUDGET: u64 = (32 * LINKS * ROWS) as u64;
const LIBRARY: &[u8; 15 * RIG] = include_bytes!("../../assets/joints.bin");

fn joints(kind: u8) -> impl Iterator<Item = Joint> {
    let base = kind as usize * RIG;
    LIBRARY[base + 4..base + RIG]
        .chunks_exact(JOINT)
        .take(LIBRARY[base] as usize)
        .map(Joint::read)
}

#[derive(Copy, Clone)]
struct Joint {
    kind: u8,
    parent: usize,
    at: Vec3,
    idle: Vec3,
    step: Vec3,
    draw: Vec3,
    release: Vec3,
    spin: Vec3,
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
            at: p(4),
            idle: p(16),
            step: p(28),
            draw: p(40),
            release: p(52),
            spin: p(64),
            hz: f(76),
            phase: f(80),
        }
    }
}

fn rotate(a: Vec3) -> Quat {
    Quat::from_axis_angle(Vec3::Z, a.z)
        * Quat::from_axis_angle(Vec3::Y, a.y)
        * Quat::from_axis_angle(Vec3::X, a.x)
}
fn hinge(at: Vec3, q: Quat) -> Pose {
    Pose {
        translation: at - q.rotate(at),
        rotation: q,
        ..Pose::IDENTITY
    }
}
fn grade_rotation(s: Vec2) -> Quat {
    let right = Vec3::new(1., 0., s.x).normalize_or_zero();
    let up = Vec3::new(-s.x, -s.y, 1.).normalize_or_zero();
    Quat::from_columns(right, up.cross(right), up)
}

fn solve(b: &Bot, item: Item, tm: f32, _arrival: f32) -> [Pose; LINKS] {
    let mut rows = [Pose::IDENTITY; LINKS];
    let packed = item.0[8] as u32;
    let stride = ((packed >> 8) & 255) as f32 * (std::f32::consts::TAU / 256.);
    let speed = ((packed >> 16) & 31) as f32 / 31.;
    let draw = crate::arena::ease(item.0[9], 0.04, 0.96);
    let release = b.strike as f32 / 9.;
    let impact = b.flash as f32 / 6.;
    let grade = Vec2::new(item.0[5], item.0[6]).rotate(b.yaw);
    let mut root = Pose::IDENTITY;
    if !b.flies() {
        root.rotation = grade_rotation(grade);
    }
    for (i, j) in joints(b.kind).enumerate() {
        let oscillation = (j.hz * tm + j.phase).sin() * (1. - 0.8 * draw);
        let mut a = j.idle * oscillation
            + j.step * ((stride + j.phase).sin() * speed)
            + j.draw * draw
            + j.release * release
            + j.spin * tm;
        if i == 0 {
            a.x += 0.146 * impact;
            if b.flies() {
                root.translation.z +=
                    0.035 * (tm * 3.7 + f32::from(b.kind)).sin() + 0.077 * draw - 0.041 * release;
            }
        }
        if j.kind == 4 {
            a.x = -stride;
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

pub(super) fn record(s: &State, slot: usize, b: &Bot, id: usize, buf: &mut Vec<u8>) -> Item {
    let mut item = contact::creature(b, id);
    let n = LIBRARY[usize::from(b.kind) * RIG] as usize;
    if n == 0 {
        return item;
    }
    let tm = (s.time as f32 + fall::elapsed(s)) / 60. + slot as f32 * 0.529;
    let rows = solve(b, item, tm, s.round_age as f32);
    item.0[5] = (buf.len() / 16) as f32;
    for pose in &rows[..n] {
        let t = pose.translation;
        let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(|v| pose.rotation.rotate(v));
        for word in [x.x, y.x, z.x, t.x, x.y, y.y, z.y, t.y, x.z, y.z, z.z, t.z] {
            buf.extend_from_slice(&word.to_le_bytes());
        }
    }
    item
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::landscape;
    #[test]
    fn every_moving_part_has_a_driver_and_hinges_stay_connected() {
        for kind in [0, 1, 4, 7] {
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
}
