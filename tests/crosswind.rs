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
