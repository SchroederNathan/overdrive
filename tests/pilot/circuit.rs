//! One uninterrupted lap from the Bath Exchange to the spillway arch.
//! Only keyboard and mouse events drive the player. The camera never warps.
use super::{world, Pilot};

// Ease between view angles, rounding the absolute cursor position so a
// long pan never accumulates a fraction of a pixel at every step.
fn cursor(tick: u32, track: &[(u32, i32)]) -> i32 {
    let mut angle = track.last().unwrap().1 as f64;
    for pair in track.windows(2) {
        let [(start, a), (end, b)] = [pair[0], pair[1]];
        if tick <= end {
            let t = (tick - start) as f64 / (end - start) as f64;
            angle = a as f64 + (b - a) as f64 * t * t * (3. - 2. * t);
            break;
        }
    }
    (angle.to_radians() / 0.0025).round() as i32
}

#[test]
fn climb_slide_two_assisted_swings_and_a_wall_kick_reach_the_spillway() {
    let yaw = [
        (0, 0),
        (12, -3),
        (34, -6),
        (66, 90),
        (108, 90),
        (139, 30),
        (155, 30),
        (211, 12),
        (219, 6),
        (246, -50),
        (261, -50),
        (288, -89),
        (316, -74),
        (370, -93),
        (400, -180),
        (449, -181),
        (506, -190),
    ];
    let pitch = [
        (0, 3),
        (29, 8),
        (69, 23),
        (90, 24),
        (117, 10),
        (140, 21),
        (150, 21),
        (193, 4),
        (217, 1),
        (245, 30),
        (257, 29),
        (281, 3),
        (326, -13),
        (387, -11),
        (416, 35),
        (457, 25),
        (508, -18),
    ];
    let mut p = Pilot::start();
    let (mut x, mut y) = (0, 0);
    for t in 0..510 {
        let u = cursor(t + 1, &yaw);
        let v = -cursor(t + 1, &pitch);
        if (u, v) != (x, y) {
            p.event(&format!("motion {} {}", u - x, v - y));
            (x, y) = (u, v);
        }
        let mut keys = vec!["KeyW"];
        for (key, held) in [
            ("ShiftLeft", t < 121),
            ("Space", matches!(t, 55..106 | 226..241 | 265..280)),
            ("KeyC", (106..141).contains(&t)),
            ("KeyE", matches!(t, 145..212 | 246..292)),
            ("KeyQ", (316..319).contains(&t)),
            ("KeyV", t >= 344),
        ] {
            if held {
                keys.push(key);
            }
        }
        if t == 145 || t == 246 {
            let s = p.state();
            let [x, y, z] = s.eye();
            assert!(world::anchor(x, y, z, s.direction()).is_none());
            assert!(s.grapple(), "no edge in reach at tick {t}");
        }
        p.frame(&keys);
        let body = p.state().body;
        match p.tick {
            90 => assert_eq!(body.mode(), "WALL CLIMB"),
            110 => assert_eq!(body.mode(), "MANTLE"),
            120 => assert_eq!(body.mode(), "SLIDE"),
            146 | 210 | 247 | 260 => assert!(body.tether.is_some()),
            220 | 290 => assert_eq!(body.mode(), "WALL RUN"),
            227 => assert!(body.vx < -7. && body.vz > 8., "lost the wall kick"),
            266 => assert!(body.tether.is_none() && body.vz > 7.),
            320 => assert!(body.dodging() && body.speed() > 20.),
            420 => assert_eq!(body.mode(), "UPDRAFT"),
            480 => assert!(body.z > 23. && body.y < 35., "missed the arch"),
            _ => {}
        }
    }
    p.check_replay();
    p.record_replay("circuit");
}
