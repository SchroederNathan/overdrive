//! The teammate's rigid Blender joints are solved from the same saved runner
//! on both hosts. No mesh, transform or animation clocks travel over the wire.
use super::{cast, contact, Item};
use crate::{arena::ease, landscape, Buddy, Runner, State};
use exact_game_core::math::{Pose, Quat, Vec2, Vec3};

pub(super) const JOINTS: usize = 20;
const PIVOTS: &[u8; JOINTS * 12] = include_bytes!("../../assets/courier-rig.bin");

fn bind(i: usize) -> Vec3 {
    let read = |k: usize| f32::from_le_bytes(PIVOTS[k..k + 4].try_into().unwrap());
    let k = i * 12;
    Vec3::new(read(k), read(k + 4), read(k + 8))
}

// Aim at the requested socket while preserving the lengths of both segments.
// Even a bad floor sample or a vertical tether cannot stretch a joint apart.
fn limb(rows: &mut [Pose; JOINTS], j: usize, parent: usize, target: Vec3, pole: Vec3, end: Quat) {
    let (a, b, c) = (bind(j), bind(j + 1), bind(j + 2));
    let base = rows[parent].transform(a);
    let u = (b - a).length();
    let v = (c - b).length();
    let delta = target - base;
    let dir = if delta.length() < 0.0001 {
        -Vec3::Z
    } else {
        delta.normalize_or_zero()
    };
    let distance = super::limit(delta.length(), (u - v).abs() + 0.001, u + v - 0.0001);
    let along = (u * u - v * v + distance * distance) / (2. * distance);
    let mut bend = pole - dir * dir.dot(pole);
    if bend.length() < 0.001 {
        bend = if dir.z.abs() < 0.9 {
            dir.cross(Vec3::Z)
        } else {
            dir.cross(Vec3::X)
        };
    }
    let elbow =
        base + dir * along + bend.normalize_or_zero() * (u * u - along * along).max(0.).sqrt();
    let tip = base + dir * distance;
    rows[j] = cast::link(a, base, b - a, elbow - base);
    rows[j + 1] = cast::link(b, elbow, c - b, tip - elbow);
    rows[j + 2] = cast::place(c, tip, end);
}

fn world(r: &Runner, local: Vec3) -> [f32; 3] {
    let d = Vec2::new(local.x, local.y).rotate(-r.yaw);
    [r.body.x + d.x, r.body.y + d.y, r.body.z + local.z]
}

type Surface = fn(f32, f32, f32, f32) -> (f32, [f32; 2]);
#[cfg(test)]
fn solve(r: &Runner, time: f32) -> [Pose; JOINTS] {
    pose(r, time, contact::surface)
}

fn pose(r: &Runner, time: f32, surface: Surface) -> [Pose; JOINTS] {
    let p = r.body;
    let fallen = if r.health == 0 {
        ease(r.hurt as f32, 0., 29.)
    } else {
        0.
    };
    let low = ease(1.65 + p.z - p.eye(), 0.12, 0.69) * (1. - fallen);
    let flight = f32::from(!p.grounded) * (1. - fallen);
    let pace = r.walk * (1. - low) * (1. - fallen);
    let velocity = Vec2::new(p.vx, p.vy).rotate(r.yaw).normalize_or_zero();
    let (beat, cycle) = r.stride.sin_cos();
    let bob = (0.026 * cycle * cycle - 0.034) * pace + 0.005 * (time * 2.7).sin();
    let drop = 0.024 - bob + 0.48 * low + 0.58 * fallen;
    let shift = Vec3::new(0.025 * pace * cycle, -0.083 * low - 0.066 * fallen, -drop);
    let hip = cast::rotate(Vec3::new(0., 0.046 * pace * cycle, 0.094 * beat * pace));
    let mut rows = [Pose::IDENTITY; JOINTS];
    rows[0] = cast::place(bind(0), bind(0) + shift, hip);
    let pitch = r.pitch.clamp(-1.25, 1.25) * (1. - fallen);
    let lean = -0.23 * pace * velocity.y + 0.22 * low - 0.93 * fallen - 0.11 * flight;
    let turn = 0.12 * pace * beat;
    let tilt = 0.16 * velocity.x * pace + 0.43 * p.roll;
    let chest = cast::rotate(Vec3::new(lean + pitch * 0.35, tilt, -turn));
    rows[1] = cast::place(bind(1), rows[0].transform(bind(1)), chest);
    let head = cast::rotate(Vec3::new(pitch - 0.99 * fallen, tilt * 0.33, 0.));
    rows[2] = cast::place(bind(2), rows[1].transform(bind(2)), head);
    for (i, side) in [-1., 1.].into_iter().enumerate() {
        let step = side * beat * pace;
        let lift = (side * cycle).max(0.).powi(2) * pace;
        let j = 9 + 3 * i;
        let mut sole = Vec3::new(
            side * 0.145 + velocity.x * step * 0.19,
            side * 0.034 + step * velocity.y * 0.32,
            lift * 0.251,
        );
        let mut foot = Quat::from_axis_angle(Vec3::X, -0.54 * lift);
        if flight > 0. {
            sole = Vec3::new(side * 0.185, side * 0.315 - 0.06, 0.20 + side * 0.079);
            foot = Quat::from_axis_angle(Vec3::X, -0.63 + 0.26 * side);
        } else {
            sole.x += side * (low * 0.085 + fallen * 0.045);
            sole.y += low * (0.46 + side * 0.16) + fallen * (side * 0.334 - 0.088);
            let [x, y, _] = world(r, sole);
            let (z, [u, v]) = surface(x, y, p.z + 0.22, 1.);
            if (p.z - z).abs() < 0.24 {
                sole.z += z - p.z;
                foot = cast::grade_rotation(Vec2::new(u, v).rotate(r.yaw)) * foot;
            }
            if side < 0. {
                foot = foot * Quat::from_axis_angle(Vec3::X, -1.15 * fallen);
                sole.z += 0.15 * fallen;
            }
        }
        let ankle = sole + foot.rotate(Vec3::Z * bind(j + 2).z);
        limb(&mut rows, j, 0, ankle, Vec3::new(0.19 * side, 1., 0.), foot);

        let j = 3 + 3 * i;
        let base = rows[1].transform(bind(j));
        let mut hand = base + Vec3::new(0.094 * side, 0.108 - 0.33 * step, -0.51 + pace * 0.132);
        let mut wrist = 0.36 + 0.62 * pace;
        let cast = i == 0 && (1..30).contains(&r.cast.age);
        let reach = if i == 0 { p.tether } else { None };
        if fallen > 0. {
            let rest = Vec3::new(side * 0.31, 0.54 + side * 0.058, 0.153);
            hand += (rest - hand) * fallen;
            wrist = 0.44;
        } else if let Some([x, y, z]) = reach {
            let local = Vec2::new(x - p.x, y - p.y).rotate(r.yaw);
            let d = (Vec3::new(local.x, local.y, z - p.z) - base).normalize_or_zero();
            hand = base + d * 0.548;
            wrist = 1.57 + d.z.clamp(-1., 1.).asin();
        } else if cast || (i == 1 && (r.flash < 19 || r.punch > 0)) {
            let wind = if cast {
                ease(r.cast.age as f32, 0., 13.) * (1. - ease(r.cast.age as f32, 17., 30.))
            } else if r.punch > 0 {
                ease(r.punch as f32, 0., 9.) * (1. - ease(r.punch as f32, 9., 24.))
            } else {
                1. - ease(r.flash as f32, 5., 19.)
            };
            let (sn, cs) = pitch.sin_cos();
            let aim = Vec3::new(-0.062 * side, 0.52 * cs, 0.52 * sn + 0.026);
            hand += (base + aim - hand) * wind;
            wrist += (1.57 + pitch - wrist) * wind;
        } else if r.choosing || r.map || r.reload > 0 {
            hand = base + Vec3::new(-0.16 * side, 0.28 + 0.05 * side, -0.17 + 0.081 * side);
            wrist = 1.21;
        }
        let q = Quat::from_axis_angle(Vec3::X, wrist);
        limb(&mut rows, j, 1, hand, Vec3::new(side * 0.55, -0.52, -1.), q);
        let j = 15 + i * 2;
        let wind = (p.speed() / 12.).min(1.);
        let wave = (8.2 * time + side).sin();
        let end = Vec3::new(-0.71 * wind + wave * 0.15, 0., 0.17 * side + 0.12 * wave);
        rows[j] = rows[1].compose(cast::hinge(bind(j), cast::rotate(end)));
        let trail = Vec3::new(
            -0.23 * wind + 0.27 * (6.2 * time - side).sin(),
            0.,
            wave * 0.21,
        );
        rows[j + 1] = rows[j].compose(cast::hinge(bind(j + 1), cast::rotate(trail)));
    }
    let reel = if p.tether.is_some() { time * 6. } else { 0. };
    rows[19] = rows[1].compose(cast::hinge(bind(19), Quat::from_axis_angle(Vec3::Y, reel)));
    rows
}

pub(super) fn gather(
    s: &State,
    buddy: &Buddy,
    frame: &mut cast::Frame,
    sorted: &mut [Vec<Item>],
    visible: &impl Fn(Item, f32) -> bool,
) {
    gather_on(s, buddy, frame, sorted, visible, contact::surface)
}
pub(super) fn gather_on(
    s: &State,
    buddy: &Buddy,
    frame: &mut cast::Frame,
    sorted: &mut [Vec<Item>],
    visible: &impl Fn(Item, f32) -> bool,
    surface: Surface,
) {
    let r = &buddy.runner;
    let p = r.body;
    let remote = State { runner: *r, ..*s };
    crate::powers::draw(&remote, sorted);
    super::reactions::draw(&remote, &mut sorted[30]);
    let tag = landscape::COURIER_TAG + buddy.slot;
    let center = [p.x, p.y, p.z + 0.9];
    let mut item = Item::place(tag, center, [1., 0., 0.], r.yaw, 0.);
    let paint = visible(item, 1.32);
    if !paint && p.tether.is_none() && r.flash >= 3 {
        return;
    }
    let rows = pose(r, s.time as f32 / 60., surface);
    if let Some(to) = p.tether {
        let from = world(r, rows[5].transform(bind(5)));
        sorted[31].push(Item::line(from, to, 0.03, 0x52effa));
    }
    if r.flash < 3 && r.health > 0 {
        let from = world(r, rows[8].transform(bind(8)));
        let dir = r.direction();
        let to = std::array::from_fn(|k| from[k] + dir[k] * 0.41);
        sorted[31].push(Item::line(from, to, 0.079, 0xffeaa4));
    }
    if !paint {
        return;
    }
    let distance = s.distance([p.x, p.y]);
    let dz = s.body.eye() - center[2];
    let alpha = ease((distance * distance + dz * dz).sqrt(), 0.72, 1.33);
    if alpha > 0. {
        item.0[2] = p.z;
        item.0[8] = 1. - ease(r.hurt as f32, 0., 9.);
        item.0[9] = f32::from(r.health == 0);
        item = item.coverage(alpha);
        frame.palette(&mut item, &rows);
        sorted[landscape::COURIER + buddy.slot].push(item);
    }
    if s.prefs.shadows != 0 && distance < 62. {
        let (z, [u, v]) = surface(p.x, p.y, p.z, 1.);
        let fade = (1. - ease(p.z - z, 0., 3.)) * (1. - ease(distance, 47., 62.));
        if fade > 0. {
            let mut pool =
                Item::place(30, [p.x, p.y, z + 0.034], [1.13, 1.41, 1.], r.yaw, 4.).slope(u, v);
            pool.0[11] = 0.7 * fade;
            frame.shadows.push(pool);
            for j in [11, 14] {
                let [x, y, height] = world(r, rows[j].transform(Vec3::new(bind(j).x, 0., 0.)));
                let (top, [u, v]) = surface(x, y, height + 0.05, 1.);
                if (height - top).abs() < 0.12 {
                    let mut foot =
                        Item::place(30, [x, y, top + 0.027], [0.38, 0.54, 1.], r.yaw, 4.)
                            .slope(u, v);
                    foot.0[11] = fade * (1. - ease(height - top, 0.01, 0.12)).max(0.001);
                    frame.shadows.push(foot);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coop::Squad;

    #[test]
    fn airborne_tethered_and_fallen_limbs_stay_connected() {
        let mut buddy = *Squad::new(7, 0, exact_game_net::Seats::Two).runner(1);
        for phase in 0..80 {
            buddy.stride = phase as f32 * 0.15;
            buddy.walk = 1.;
            buddy.body.vy = 9.;
            buddy.body.vx = (phase as f32 * 0.4).sin() * 5.;
            buddy.yaw = phase as f32 * 0.3;
            buddy.body.grounded = !(21..60).contains(&phase);
            buddy.body.tether = ((30..45).contains(&phase)).then_some([12., -3., 21.]);
            buddy.health = if phase >= 60 { 0 } else { 100 };
            buddy.hurt = phase;
            let rows = solve(&buddy, phase as f32 / 60.);
            for [parent, index] in [
                [0, 1],
                [1, 2],
                [1, 3],
                [1, 6],
                [0, 9],
                [0, 12],
                [1, 15],
                [1, 17],
                [1, 19],
                [3, 4],
                [4, 5],
                [6, 7],
                [7, 8],
                [9, 10],
                [10, 11],
                [12, 13],
                [13, 14],
                [15, 16],
                [17, 18],
            ] {
                let p = bind(index);
                let gap = (rows[parent].transform(p) - rows[index].transform(p)).length();
                assert!(
                    gap < 0.0002,
                    "joint {index} at {phase} opened by {gap} metres"
                );
            }
            let helmet = rows[2].transform(Vec3::new(0., 0., 1.65));
            if phase >= 60 {
                assert!(helmet.z < 1.06, "downed teammate looks upright");
            } else if phase < 21 {
                assert!(helmet.z > 1.4, "lost standing height");
            }
        }
    }

    #[test]
    fn the_helmet_tracks_the_real_slide_and_recovers_on_exit() {
        use crate::motion::Control;
        let mut buddy = Runner::default();
        let run = Control {
            forward: 1.,
            sprint: true,
            ..Control::default()
        };
        let height = |r: &Runner| solve(r, 0.)[2].transform(Vec3::new(0., 0., 1.65)).z;
        let stand = height(&buddy);
        for _ in 0..24 {
            buddy.body.step(run);
        }
        buddy.body.step(Control { slide: true, ..run });
        for _ in 0..8 {
            buddy.body.step(run);
        }
        assert_eq!(buddy.body.mode(), "SLIDE");
        assert!(height(&buddy) < stand - 0.35);
        for _ in 0..70 {
            buddy.body.step(run);
        }
        assert!(height(&buddy) > stand - 0.15);
    }

    #[test]
    fn each_remote_courier_has_a_distinct_pose_and_moving_rope_socket() {
        let mut squad = Squad::new(19, 0, exact_game_net::Seats::Four);
        for i in 0..4 {
            squad.runner_mut(i).body.tether = Some([i as f32, 4., 26.]);
        }
        for local in 0..4 {
            let team = crate::Team::from_squad(&squad, local);
            let mut frame = cast::Frame::default();
            let mut sorted = vec![vec![]; landscape::COURIER + 4];
            let view = squad.view(local);
            for friend in team.others() {
                gather(&view, friend, &mut frame, &mut sorted, &|_, _| true);
            }
            assert_eq!(team.others().count(), 3);
            assert!(sorted[landscape::COURIER + local].is_empty());
            assert_eq!(frame.matrices.len(), 3 * JOINTS * 48);
            assert!(frame.matrices.len() as u64 <= cast::BUDGET);
            assert_eq!(sorted[31].len(), 3);
            for (i, peer) in team.others().enumerate() {
                let actors = &sorted[landscape::COURIER + peer.slot];
                assert_eq!(actors.len(), 1);
                assert_eq!(actors[0].0[5], (i * 3 * JOINTS) as f32);
                let cable = sorted[31][i].placement();
                assert_eq!(cable.2, peer.runner.body.tether.unwrap());
                assert!(cable.1[2] > peer.runner.body.z + 1.3);
            }
        }
    }
}
