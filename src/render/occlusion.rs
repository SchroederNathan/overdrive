//! Project a vertical slice strictly inside a solid building or cliff.
//! A sphere outside any one of the four edge planes still gets drawn.
//! This is independent of pitch and roll and uses only the current view.
use super::{focal, Item, State};
use crate::world::{nearby, wards, Block};

#[derive(Default)]
pub(super) struct Screens {
    walls: Vec<Screen>,
}

impl Screens {
    pub(super) fn update(
        &mut self,
        s: &State,
        aspect: f32,
        court: bool,
        visible: &impl Fn(Item, f32) -> bool,
    ) {
        self.walls.clear();
        if court {
            return;
        }
        let eye = s.eye();
        // Leave even the corners of the .065 m near plane in clear air.
        let guard = 0.72 + 0.065 * (1. + (aspect * aspect + 1.) / focal(s).powi(2)).sqrt();
        for b in nearby(eye[0], eye[1], 56.) {
            let z = (b.top + b.base) * 0.5;
            let r = (b.hx * b.hx + b.hy * b.hy + (b.top - z).powi(2)).sqrt();
            if !visible(Item::place(0, [b.x, b.y, z], [1.; 3], 0., 0.), r) {
                continue;
            }
            if let Some(wall) = Screen::from_wall(eye, b, guard) {
                self.walls.push(wall);
            }
        }
    }

    pub(super) fn hidden(&self, x: f32, y: f32, z: f32, r: f32) -> bool {
        self.walls.iter().any(|w| w.covers(x, y, z, r))
    }
}

struct Screen {
    left: [f32; 2],
    right: [f32; 2],
    normal: [f32; 2],
    depth: f32,
    bottom: f32,
    top: f32,
    low_scale: f32,
    high_scale: f32,
}

impl Screen {
    fn from_wall(eye: [f32; 3], b: &Block, guard: f32) -> Option<Self> {
        let x = b.x - eye[0];
        let y = b.y - eye[1];
        let d = x * x + y * y;
        if d > 72. * 72. || ((x.abs() - b.hx) < guard && (y.abs() - b.hy) < guard) {
            return None;
        }
        // These solids are inside the opaque range on every detail setting.
        // Factory upper floors have holes between the stacks. Use only
        // the closed, lower storeys of houses and towers in the wards.
        let (scale, lo, hi) = match b.kind {
            0 | 4 => (0.62, b.base + 0.32, b.top - 0.32),
            1 | 2 | 5 => (0.92, b.base + 0.08, b.top - 0.08),
            3 => (0.83, b.base + 0.1, b.top - 0.1),
            _ => {
                let (shape, _, sill) = wards::plan(b);
                if shape > 1 {
                    return None;
                }
                (0.86, sill - 4.9, b.top - 1.1)
            }
        };
        if hi - lo < 1. || (hi - lo).powi(2) < 0.012 * d {
            return None;
        }
        let (w, h) = (b.hx * scale, b.hy * scale);
        let (near_x, near_y) = (x - w.copysign(x), y - h.copysign(y));
        // Join the two most widely separated corners as seen by the eye.
        // From a diagonal this chord crosses the middle of the building.
        let (u, v, m, n) = if x.abs() <= w {
            (x - w, near_y, x + w, near_y)
        } else if y.abs() <= h {
            (near_x, y - h, near_x, y + h)
        } else {
            (near_x, 2. * y - near_y, 2. * x - near_x, near_y)
        };
        let cross = u * n - v * m;
        let axis = |x: f32, y: f32| {
            let f = cross.signum() / (x * x + y * y).sqrt();
            [x * f, y * f]
        };
        let normal = axis(n - v, u - m);
        let depth = normal[0] * u + normal[1] * v;
        // Measure height in the plane's depth units. The two scale
        // factors expand the test radius along the sloping edges.
        let bottom = (lo - eye[2]) / depth;
        let top = (hi - eye[2]) / depth;
        Some(Self {
            left: axis(-v, u),
            right: axis(n, -m),
            normal,
            depth,
            bottom,
            top,
            low_scale: (1. + bottom * bottom).sqrt(),
            high_scale: (1. + top * top).sqrt(),
        })
    }

    fn covers(&self, x: f32, y: f32, z: f32, r: f32) -> bool {
        let dot = |n: [f32; 2]| x * n[0] + y * n[1];
        let depth = dot(self.normal);
        depth > self.depth + r
            && dot(self.left) > r
            && dot(self.right) > r
            && z - depth * self.bottom > r * self.low_scale
            && depth * self.top - z > r * self.high_scale
    }
}

#[test]
fn entering_the_court_clears_occlusion_even_without_camera_motion() {
    let mut screens = Screens::default();
    let s = State::run(5, 0);
    let visible = |_: Item, _| true;
    screens.update(&s, 16. / 9., false, &visible);
    assert!(!screens.walls.is_empty());
    screens.update(&s, 16. / 9., true, &visible);
    assert!(screens.walls.is_empty());
    screens.update(&s, 9. / 16., false, &visible);
    assert!(!screens.walls.is_empty());
    screens.update(&s, 9. / 16., false, &|_, _| false);
    assert!(screens.walls.is_empty());
}

#[test]
fn a_wall_can_only_hide_a_sphere_wholly_behind_it() {
    let wall = Block {
        x: 0.,
        y: 0.,
        hx: 4.,
        hy: 5.,
        base: 0.,
        top: 10.,
        kind: 1,
    };
    for [x, y] in [
        [0., -10.],
        [0., 10.],
        [8., 0.],
        [-8., 0.],
        [-10., -12.],
        [10., 12.],
        [-10., 12.],
        [10., -12.],
    ] {
        let s = Screen::from_wall([x, y, 5.], &wall, 0.5).expect("wall did not cast a shadow");
        assert!(s.covers(-x * 4., -y * 4., 0., 3.));
        assert!(!s.covers(-x * 0.3, -y * 0.3, 0., 1.));
        assert!(!s.covers(-x * 4., -y * 4., 55., 2.));
        assert!(!s.covers(-x * 4., -y * 4., -55., 2.));
        assert!(!s.covers(y * 4., -x * 4., 0., 1.));
        assert!(!s.covers(-x * 2., -y * 2., 0., 29.));
    }
    for cam in [[0., 0., 5.], [0., 0., 12.], [4.01, 0., 5.], [0., -5.3, 6.]] {
        assert!(Screen::from_wall(cam, &wall, 0.5).is_none());
    }
}
