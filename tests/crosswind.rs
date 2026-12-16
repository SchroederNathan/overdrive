//! Crosswind's playable solids and anchor lines are the same everywhere.
use exact_game_core::math::Vec3;
use rogue_shooter_exact::crosswind::map::{self, clear};

#[test]
fn routes_and_cover() {
    let eye = |x, y| Vec3::new(x, y, 1.6);
    for sign in [-1., 1.] {
        for (x, y) in [(0., 3.), (-18., 7.), (18., 7.)] {
            assert!(
                clear(eye(x, sign * y), eye(x, -sign * y)),
                "closed lane {x}"
            );
        }
        for y in [13., 24.] {
            assert!(
                clear(eye(-19., sign * y), eye(19., sign * y)),
                "closed connector {y}"
            );
        }
        assert!(
            !clear(eye(0., sign * 36.), eye(0., -sign * 36.)),
            "seeded spawn lane"
        );
    }
    assert!(clear(Vec3::new(-6., 0., 6.), Vec3::new(6., 0., 6.)));
    assert!(!clear(eye(0., 0.), Vec3::new(0., 0., 6.)));
    assert!(!clear(eye(8., -6.), eye(8., 6.)), "tower must occlude");
}

#[test]
fn usable_visible_grips_on_both_approaches() {
    for side in [-1., 1.] {
        for x in [-18., 0., 18.] {
            let eye = Vec3::new(x, side * 25., 1.6);
            let mut found = 0;
            for &pin in map::anchors() {
                let ray = pin - eye;
                if ray.length() < 31.
                    && ray.dot(Vec3::Y) * side < 0.
                    && map::hook(eye, ray.normalize_or_zero()) == Some(pin)
                {
                    found += 1;
                }
            }
            assert!(found >= 2, "only {found} grapple choices at {eye:?}");
            assert_eq!(map::hook(Vec3::new(-1., 0., 15.), Vec3::Z), None);
        }
    }
    let eye = Vec3::new(8., -5., 1.6);
    let hidden = Vec3::new(8., 4., 6.);
    assert!(!clear(eye, hidden));
    assert_ne!(
        map::hook(eye, (hidden - eye).normalize_or_zero()),
        Some(hidden)
    );
}

use exact_game_net::Controls;
use rogue_shooter_exact::{coop::button, crosswind::Pawn};

fn advance_at(x: f32, y: f32) -> Pawn {
    Pawn {
        pos: Vec3::new(x, y, 0.),
        grounded: true,
        ..Default::default()
    }
}

#[test]
fn crossing_is_both_a_tunnel_and_a_rooftop() {
    for (x, height) in [(0., 0.), (5., 4.7), (-5., 4.7)] {
        let mut p = advance_at(x, -14.);
        let mut full = false;
        for _ in 0..145 {
            p.travel(Controls {
                movement: [0, 127],
                ..Controls::default()
            });
            if p.pos.y.abs() < 1. {
                assert!((p.pos.z - height).abs() < 0.05, "{x} {:?}", p.pos);
                full = true;
            }
        }
        assert!(full && p.pos.y > 5.);
    }
}

#[test]
fn hook_carries_momentum_and_releases_in_air() {
    let mut p = advance_at(0., -23.);
    p.pitch = 0.55;
    let hook = button("grapple");
    for i in 0..22 {
        p.travel(Controls {
            held: hook,
            pressed: if i == 0 { hook } else { 0 },
            ..Controls::default()
        });
        assert!(p.hook.is_some());
    }
    let speed = p.vel.length();
    assert!(speed > 15. && p.pos.z > 1.5);
    p.travel(Controls::default());
    assert_eq!(p.hook, None);
    assert!(p.vel.length() > speed * 0.91);
    for _ in 0..200 {
        p.travel(Controls::default());
    }
    assert!(p.grounded);
}

#[test]
fn pads_launch_once_and_walls_stop_a_dash() {
    let mut p = advance_at(-18., -22.);
    p.travel(Controls::default());
    assert!(p.vel.z > 13.);
    for _ in 0..12 {
        p.travel(Controls::default());
    }
    assert!(p.vel.z < 13. && p.pos.z > 2.);
    let mut p = advance_at(8., -4.);
    p.vel = Vec3::Y * 38.;
    for _ in 0..10 {
        p.travel(Controls {
            movement: [0, 127],
            ..Controls::default()
        });
    }
    assert!(p.pos.y <= -2.65 && p.vel.y < 0.001);
    let mut p = advance_at(0., -17.);
    p.travel(Controls {
        movement: [0, 127],
        ..Controls::default()
    });
    assert!(p.vel.y > 16.);
}
