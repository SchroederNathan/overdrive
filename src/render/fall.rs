//! The knockout runs on the saved impact age. The game clock, combat and
//! final statistics stay at the fatal tick, even after restoring a replay.
use crate::{arena::ease, sim::FALL_IMPACT, world, State};

/// Decelerate from quarter speed to a complete stop over 120 frames.
pub(super) fn elapsed(s: &State) -> f32 {
    if s.health != 0 {
        return 0.;
    }
    let t = s.hurt.min(120) as f32;
    t * (0.25 - t / 960.)
}

// The other runner is still playing. Follow from knee height without
// extrapolating enemy motion or fading the whole scene to black.
pub(super) fn watch(s: &mut State, friend: &crate::Runner) {
    let p = friend.body;
    let dx = p.x - s.body.x;
    let dy = p.y - s.body.y;
    let dist = (dx * dx + dy * dy).sqrt();
    let turn = dx.atan2(dy) - s.yaw;
    let t = ease(s.hurt as f32, 3., 34.) * f32::from(s.prefs.motion) / 100.;
    s.body.z -= t * 0.92;
    if dist > 0.3 {
        s.yaw += turn.sin().atan2(turn.cos()) * t;
        let pitch = (p.z + 1.12 - s.body.eye()).atan2(dist);
        s.pitch += (pitch - s.pitch) * t;
    }
}

pub(super) fn apply(s: &mut State) {
    let age = s.hurt as f32;
    let ticks = elapsed(s) as u32;
    for fx in &mut s.effects {
        fx.age = fx.age.saturating_add(ticks);
    }
    s.flash = s.flash.saturating_add(ticks);
    s.horde.after_hit(ticks);

    // Keep XY fixed, so a fall at a railing never drifts through the wall.
    // Check the deck before the terrain and keep the lens above the water.
    let s = &mut s.runner;
    let p = &mut s.body;
    let mut support = world::floor(p.x, p.y);
    for z in [
        world::span_support(p.x, p.y, p.z + 0.04),
        world::water(p.x, p.y),
    ]
    .into_iter()
    .flatten()
    {
        support = support.max(z);
    }
    let motion = f32::from(s.prefs.motion) / 100.;
    let impact = FALL_IMPACT as f32;
    let drop = ((age - 5.) / (impact - 5.)).clamp(0., 1.);
    let recoil = ease(age, 0., 7.) * (1. - ease(age, 7., 34.));
    let roll = ease(age, 4., impact + 4.);
    let bounce = |start: f32, span: f32| {
        let u = ((age - impact - start) / span).clamp(0., 1.);
        4. * u * (1. - u)
    };
    let thud = bounce(0., 11.) + 0.23 * bounce(11., 6.);
    let descent = (p.eye() - support - 0.24).max(0.);
    p.z += motion * (0.063 * recoil - descent * drop * drop + 0.104 * thud);
    p.roll += motion * ((0.985 - p.roll) * roll + 0.074 * recoil - 0.061 * thud);
    p.fov += motion * (0.12 * recoil - 0.096 * roll + 0.063 * thud);
    s.pitch += motion
        * ((0.065 - s.pitch) * roll + 0.132 * recoil
            - 0.091 * drop * (1. - drop) * 4.
            - 0.058 * thud);
    s.yaw += motion * (0.17 * roll - 0.056 * recoil + 0.032 * thud);
    if age >= 36. {
        p.tether = None;
        p.reach = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falling_keeps_the_impact_on_the_nearest_support_and_honours_reduced_motion() {
        let bridge = world::spans()
            .iter()
            .find_map(|span| {
                let [x, y, _] = span.center;
                let z = span.top_at(x, y)?;
                (z > world::floor(x, y) + 4.).then_some([x, y, z])
            })
            .unwrap();
        let [x, y, _] = bridge;
        for [x, y, z] in [
            bridge,
            [x, y, world::floor(x, y)],
            [0., 0., world::floor(0., 0.)],
        ] {
            let support = world::water(x, y).unwrap_or(z).max(z);
            for altitude in [0., 18.] {
                let mut lost = State::default();
                lost.place_at(x, y, support + altitude);
                lost.health = 0;
                let frame = |age, motion| {
                    let mut shot = lost;
                    shot.hurt = age;
                    shot.prefs.motion = motion;
                    apply(&mut shot);
                    assert_eq!(shot.time, lost.time);
                    shot
                };
                let start = lost.body.eye();
                assert_eq!(frame(0, 100).body.eye(), start);
                assert!(frame(30, 100).body.eye() < start - 0.14);
                let crash = frame(FALL_IMPACT, 100).body.eye();
                assert!((support + 0.15..support + 0.5).contains(&crash));
                assert!(frame(FALL_IMPACT + 5, 100).body.eye() > crash + 0.04);
                for age in 0..=156 {
                    let shot = frame(age, 100);
                    assert!(shot.body.eye() >= crash - 0.001);
                    let still = frame(age, 0);
                    assert_eq!(
                        (still.eye(), still.yaw, still.pitch, still.body.roll),
                        (lost.eye(), lost.yaw, lost.pitch, 0.)
                    );
                }
                assert_eq!(frame(100, 100).body, frame(156, 100).body);
            }
        }
    }
}
