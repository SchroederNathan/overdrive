//! Project a vertical slice strictly inside a solid building or cliff.
//! A sphere outside any one of the four edge planes still gets drawn.
//! This is independent of pitch and roll and uses only the current view.
use super::{focal, Item, State};
use crate::world::{nearby, wards, Block};

#[derive(Default)]
pub(super) struct Screens {
    walls: Vec<Screen>,
    harbor_sectors: [Vec<Screen>; 8],
    indexed: bool,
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
        self.indexed = false;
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

    pub(super) fn harbor(&mut self, s: &State, aspect: f32, sweep: f32) {
        self.walls.clear();
        let eye = s.eye();
        let guard = 0.15 + 0.065 * (1. + (1. + aspect * aspect) / focal(s).powi(2)).sqrt();
        // Inset by the entire camera displacement. At any point on a ray
        // the change due to moving the eye is no larger than this sweep.
        for block in crate::crosswind::map::facades() {
            let c = (block.lo + block.hi) * 0.5;
            let d = block.hi - c;
            let w = d.x - 0.04 - sweep;
            let h = d.y - 0.04 - sweep;
            let lo = block.lo.z + 0.04 + sweep;
            let hi = block.hi.z - 0.19 - sweep;
            if w <= 0. || h <= 0. || hi <= lo {
                continue;
            }
            let (x, y) = (c.x - eye[0], c.y - eye[1]);
            if x.abs() < w + guard + sweep && y.abs() < h + guard + sweep {
                continue;
            }
            if (hi - lo).powi(2) < 0.023 * (x * x + y * y) {
                continue;
            }
            self.walls
                .push(Screen::slice([x, y], [w, h], [lo - eye[2], hi - eye[2]]));
        }
        // A wall can only contain the centre of the sphere if each of
        // its two side planes accepts some direction in that octant.
        // The axes and diagonals span the octant with nonnegative weights.
        self.indexed = true;
        for (i, sector) in self.harbor_sectors.iter_mut().enumerate() {
            sector.clear();
            let x = if i & 4 == 0 { 1. } else { -1. };
            let y = if i & 2 == 0 { 1. } else { -1. };
            let accepts = |[a, b]: [f32; 2]| {
                let axis = if i & 1 == 0 { a * x } else { b * y };
                axis > 0. || a * x + b * y > 0.
            };
            sector.extend(
                self.walls
                    .iter()
                    .copied()
                    .filter(|w| accepts(w.left) && accepts(w.right)),
            );
        }
    }

    fn candidates(&self, x: f32, y: f32) -> &[Screen] {
        if !self.indexed {
            return &self.walls;
        }
        let i = usize::from(x < 0.) * 4 + usize::from(y < 0.) * 2 + usize::from(x.abs() < y.abs());
        &self.harbor_sectors[i]
    }

    pub(super) fn hidden(&self, x: f32, y: f32, z: f32, r: f32) -> bool {
        self.candidates(x, y).iter().any(|w| w.covers(x, y, z, r))
    }
}

#[derive(Clone, Copy)]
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
        Some(Self::slice(
            [x, y],
            [b.hx * scale, b.hy * scale],
            [lo - eye[2], hi - eye[2]],
        ))
    }

    fn slice([x, y]: [f32; 2], [w, h]: [f32; 2], [lo, hi]: [f32; 2]) -> Self {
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
        let bottom = lo / depth;
        let top = hi / depth;
        Self {
            left: axis(-v, u),
            right: axis(n, -m),
            normal,
            depth,
            bottom,
            top,
            low_scale: (1. + bottom * bottom).sqrt(),
            high_scale: (1. + top * top).sqrt(),
        }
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
    screens.harbor(&s, 16. / 9., 0.);
    assert!(screens.indexed);
    screens.update(&s, 16. / 9., false, &visible);
    assert!(!screens.indexed);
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

#[test]
fn the_spawn_screen_hides_only_the_far_side() {
    // Looking into the middle lane from the southern spawn at the shield.
    let mut screens = Screens::default();
    let mut s = State::default();
    s.body.x = 0.;
    s.body.y = -34.;
    s.body.z = 1.65 - s.body.height;
    s.yaw = 0.;
    screens.harbor(&s, 16. / 9., 0.);
    assert!(screens.hidden(0., 15., 0., 0.5), "missing opaque screen");
    assert!(!screens.hidden(0., 1.5, 0., 0.5));
    assert!(!screens.hidden(0., 15., 16., 0.5));
    assert!(!screens.hidden(14., 0., 0., 0.2));
    assert!(!screens.hidden(0., 15., 0., 25.));
    // Independently check sight to real grapple points from every spawn.
    use crate::crosswind::{map, Match, Mode, MAX};
    for mode in [Mode::Teams, Mode::FreeForAll] {
        let m = Match::new(mode, MAX).unwrap();
        for player in m.roster() {
            s.runner = player.runner();
            let eye = player.pawn.eye();
            screens.harbor(&s, 16. / 9., 0.);
            for &anchor in map::anchors() {
                let d = anchor - eye;
                if map::clear(eye, anchor) {
                    assert!(
                        !screens.hidden(d.x, d.y, d.z, 0.),
                        "hid anchor {anchor:?} from {eye:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn direction_filter_matches_all_walls_including_axes_and_diagonals() {
    use crate::crosswind::{Match, Mode, MAX};
    let mut s = State::default();
    let mut screens = Screens::default();
    let mut checked = 0;
    let mut exhaustive = 0;
    for mode in [Mode::Teams, Mode::FreeForAll] {
        let m = Match::new(mode, MAX).unwrap();
        for player in m.roster() {
            s.runner = player.runner();
            for sweep in [0., 0.23] {
                screens.harbor(&s, 16. / 9., sweep);
                for x in -14..=14 {
                    for y in -14..=14 {
                        let (x, y) = (x as f32 * 3., y as f32 * 3.);
                        checked += screens.candidates(x, y).len();
                        exhaustive += screens.walls.len();
                        for (z, r) in [(0., 0.), (-1., 0.2), (4., 1.9), (12., 0.1)] {
                            let full = screens.walls.iter().any(|w| w.covers(x, y, z, r));
                            assert_eq!(screens.hidden(x, y, z, r), full, "{x} {y} {z} {r}");
                        }
                    }
                }
            }
        }
    }
    assert!(
        checked > 0 && checked * 3 < exhaustive,
        "{checked}/{exhaustive}"
    );
}
