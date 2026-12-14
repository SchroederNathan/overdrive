//! Mesh surfaces can carry the rope without turning the gaps between
//! bridge planks, the hollow under an arch or the air around a tree solid.
use super::{column, row, Block, CELLS};
use crate::{landscape, meadow, render::Item};
use exact_game_core::{
    math::{cos, sin, sin_cos, Vec3},
    Data,
};
use std::sync::OnceLock;

#[derive(Default)]
struct Mesh {
    bounds: Vec3,
    // Origin and two edge vectors. Share one copy across every placement.
    triangles: Vec<[Vec3; 3]>,
}

fn meshes() -> Vec<Mesh> {
    let mut models = Vec::new();
    for (positions, faces) in landscape::field_parts() {
        let id = models.len();
        let m = faces.len() / 10;
        let mut mesh = Mesh::default();
        // The solid terrain and cliff boxes have their own line test.
        // Omit moving parts. Shutters and vents (85, 86) sit on the actual
        // wall, so grazing their trim during a swing must not cut the rope.
        if matches!(id, 21..=22 | 27..=29 | 35..=37 | 39 | 45 | 52..=54 | 56..=58 | 61..=63 | 67..=79 | 81..=84 | 87 | 90..=93 | 98 | 101..=121 | 128..=131 | 138..=144 | 152..=156)
        {
            mesh.triangles.reserve(m);
            for face in faces.chunks_exact(10) {
                let [a, b, c] = [0, 2, 4].map(|i| {
                    let offset = u16::from_le_bytes([face[i], face[i + 1]]) as usize * 16;
                    let read = |j| {
                        f32::from_le_bytes(
                            positions[offset + j..offset + j + 4].try_into().unwrap(),
                        )
                    };
                    Vec3::new(read(0), read(4), read(8))
                });
                if (id >= 71
                    && face[9] != 0
                    // The cistern channels mark painted parts, all rigid.
                    && id != 87
                    && !(90..=93).contains(&id)
                    && !(id == 131 && face[9] == 1))
                    || ((90..=93).contains(&id) && face[9] >= 2)
                    || (id == 37 && face[9] == 3)
                    || (id == 68 && a.y < -0.47 && a.z > 4.8)
                {
                    continue;
                }
                for p in [a, b, c] {
                    mesh.bounds.x = mesh.bounds.x.max(p.x.abs());
                    mesh.bounds.y = mesh.bounds.y.max(p.y.abs());
                    mesh.bounds.z = mesh.bounds.z.max(p.z.abs());
                }
                mesh.triangles.push([a, b - a, c - a]);
            }
        }
        models.push(mesh);
    }
    models
}

struct Placement {
    bounds: Block,
    origin: Vec3,
    axes: [Vec3; 3],
}

// Ship, cast and reticle all sample this clock. The long axis through
// the two keel rings is stationary. Rotate the ray into the rest pose,
// then keep that exact point for subsequent ticks, including restores.
pub(crate) fn roll(x: f32, y: f32, tick: u32) -> f32 {
    let time = tick as f32 / 60.;
    0.047 * sin(time * 0.701 + y) + 0.012 * cos(time * 0.41 + x)
}

#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub(crate) struct Keel {
    pivot: Vec3,
    transverse: Vec3,
}

impl Keel {
    fn turn(self, offset: Vec3, angle: f32) -> Vec3 {
        let (s, c) = sin_cos(angle);
        let y = offset.dot(self.transverse);
        let z = offset.z;
        offset + self.transverse * ((c - 1.) * y - s * z) + Vec3::Z * (s * y + (c - 1.) * z)
    }

    fn phase(self, tick: u32) -> f32 {
        roll(self.pivot.x, self.pivot.y, tick)
    }

    pub(super) fn catch(self, hit: [f32; 3], tick: u32) -> Riding {
        let offset = Vec3::new(hit[0], hit[1], hit[2]) - self.pivot;
        Riding {
            keel: self,
            rest: self.turn(offset, -self.phase(tick)),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub(crate) struct Riding {
    keel: Keel,
    rest: Vec3,
}

impl Riding {
    pub(crate) fn at(self, tick: u32) -> [f32; 3] {
        let p = self.keel.pivot + self.keel.turn(self.rest, self.keel.phase(tick));
        [p.x, p.y, p.z]
    }
}

impl Placement {
    fn keel(&self) -> Keel {
        let scale = 1. / self.axes[2].z;
        Keel {
            pivot: self.origin - Vec3::Z * (8.52 * scale),
            transverse: self.axes[1] * scale,
        }
    }
    fn local(&self, v: Vec3) -> Vec3 {
        Vec3::new(
            v.dot(self.axes[0]),
            v.dot(self.axes[1]),
            v.dot(self.axes[2]),
        )
    }

    fn trace(&self, mesh: &Mesh, eye: Vec3, ray: Vec3, mut best: f32) -> f32 {
        let src = self.local(eye - self.origin);
        let dir = self.local(ray);
        for &[a, u, v] in &mesh.triangles {
            // Two-sided Möller–Trumbore intersection in mesh space. The
            // fraction of the ray is invariant under nonuniform scaling.
            let p = dir.cross(v);
            let det = u.dot(p);
            if det.abs() < 1e-8 {
                continue;
            }
            let d = src - a;
            // Rays through the shared diagonal of a lid can round a
            // barycentric weight just beyond the edge on both faces.
            const EPS: f32 = 0.000001;
            let s = d.dot(p) / det;
            if !(-EPS..=1. + EPS).contains(&s) {
                continue;
            }
            let q = d.cross(u);
            let t = dir.dot(q) / det;
            if t < -EPS || s + t > 1. + EPS {
                continue;
            }
            let distance = v.dot(q) / det;
            if distance > 0. && distance < best {
                best = distance;
            }
        }
        best
    }
}

struct Survey {
    mesh: Vec<Mesh>,
    items: Vec<Placement>,
    cells: Vec<Vec<usize>>,
}
impl Survey {
    fn new() -> Self {
        let mut survey = Self {
            mesh: meshes(),
            items: Vec::new(),
            cells: vec![Vec::new(); CELLS * CELLS],
        };
        for d in landscape::scenery() {
            // Only the Court lintel needs the basalt mesh. Basin pillars
            // use the same solid boxes as the player's feet.
            if d.id != 21 {
                survey.add(d.item);
            }
        }
        crate::court::walls(0., |_, item| survey.add(item));
        meadow::trees(|item| survey.add(item));
        survey
    }

    fn add(&mut self, item: Item) {
        let (id, [x, y, z], [w, d, h], yaw) = item.placement();
        let mesh = &self.mesh[id];
        if mesh.triangles.is_empty() || w * d * h == 0. {
            return;
        }
        let (s, c) = sin_cos(yaw);
        let mut r = mesh.bounds * Vec3::new(w.abs(), d.abs(), h.abs());
        if id == 74 {
            // Worst case at the envelope crown for |roll| <= .059 radians.
            r.y += 0.059 * (r.z + 8.52 * h);
            r.z += 0.059 * r.y + 0.002 * (r.z + 8.52 * h);
        }
        let hx = r.x * c.abs() + r.y * s.abs();
        let hy = r.x * s.abs() + r.y * c.abs();
        // The shader applies grade in world space after rotation. Enclose both
        // ends, then undo the shear before taking the ray into mesh space.
        let [gx, gy] = if matches!(id, 35 | 52 | 53 | 118..=121 | 152..=156) {
            item.grade()
        } else {
            [0.; 2]
        };
        let hz = r.z + hx * gx.abs() + hy * gy.abs();
        for j in row(y - hy)..=row(y + hy) {
            for i in column(x - hx)..=column(x + hx) {
                self.cells[j * CELLS + i].push(self.items.len());
            }
        }
        self.items.push(Placement {
            bounds: Block {
                x,
                y,
                hx,
                hy,
                base: z - hz,
                top: z + hz,
                kind: id as u8,
            },
            origin: Vec3::new(x, y, z),
            axes: [
                Vec3::new(c, -s, 0.) / w,
                Vec3::new(s, c, 0.) / d,
                Vec3::new(-gx, -gy, 1.) / h,
            ],
        });
    }
}

/// First contact as a fraction of a finite segment. Visit each spanned
/// instance once and allocate nothing on subsequent casts or line checks.
pub(super) fn contact(a: [f32; 3], b: [f32; 3], tick: u32) -> Option<(f32, Option<Keel>)> {
    static DATA: OnceLock<Survey> = OnceLock::new();
    let survey = DATA.get_or_init(Survey::new);
    let delta = std::array::from_fn(|i| b[i] - a[i]);
    let eye = Vec3::new(a[0], a[1], a[2]);
    let ray = Vec3::new(delta[0], delta[1], delta[2]);
    let mut best = 1.;
    let mut keel = None;
    let x0 = column(a[0].min(b[0]));
    let y0 = row(a[1].min(b[1]));
    for j in y0..=row(a[1].max(b[1])) {
        for i in x0..=column(a[0].max(b[0])) {
            for &k in &survey.cells[j * CELLS + i] {
                let item = &survey.items[k];
                let r = item.bounds;
                if column(r.x - r.hx).max(x0) == i
                    && row(r.y - r.hy).max(y0) == j
                    && r.obstructs(a, delta)
                {
                    let moving = (r.kind == 74).then(|| item.keel());
                    let (start, dir) = if let Some(axis) = moving {
                        let reverse = -axis.phase(tick);
                        (
                            axis.pivot + axis.turn(eye - axis.pivot, reverse),
                            axis.turn(ray, reverse),
                        )
                    } else {
                        (eye, ray)
                    };
                    let hit = item.trace(&survey.mesh[r.kind as usize], start, dir, best);
                    if hit < best {
                        best = hit;
                        keel = moving;
                    }
                }
            }
        }
    }
    (best < 1.).then_some((best, keel))
}

#[test]
fn grapple_tracks_the_grade_at_both_ends_of_a_bridge() {
    // A long span rises by eight metres, farther than the local mesh bound.
    let mut survey = Survey {
        mesh: meshes(),
        items: Vec::new(),
        cells: vec![Vec::new(); CELLS * CELLS],
    };
    let yaw = 0.63;
    let (s, c) = sin_cos(yaw);
    survey
        .add(Item::place(35, [0., 0., 10.], [3., 0.85, 1.12], yaw, 0.).slope(c * 0.12, -s * 0.12));
    let deck = &survey.items[0];
    for i in [-10.5, 10.5] {
        let along = i * 3.;
        let at = Vec3::new(along * c, -along * s, 10. + along * 0.12);
        let eye = at + Vec3::Z;
        let dir = Vec3::Z * -2.;
        let hit = deck.trace(&survey.mesh[35], eye, dir, 1.);
        assert!(hit < 1., "grapple missed the sloping bridge at {along}");
        let z = eye.z + hit * dir.z;
        assert!((deck.bounds.base..=deck.bounds.top).contains(&z));
        let expected = at.z + 1.12 * (0.056 + 1.65 * ((i / 12.) * (i / 12.) - 1.));
        assert!((z - expected).abs() < 0.01);
    }
}

#[test]
fn street_signs_hold_the_rope_on_both_faces_and_at_each_cable_end() {
    let mut faces = 0;
    let mut stays = 0;
    for d in landscape::scenery()
        .iter()
        .filter(|p| (152..=156).contains(&p.id))
    {
        let (id, [x, y, z], [w, ..], yaw) = d.item.placement();
        let [gx, gy] = d.item.grade();
        let (s, c) = sin_cos(yaw);
        if id == 156 {
            for u in [-8.5 * w, 8.5 * w] {
                let top = z + u * (gx * c - gy * s) + 1.538;
                let point = [x + c * u, y - s * u, top];
                let hit = super::anchor(point[0], point[1], top + 3., [0., 0., -1.]);
                assert!(
                    hit.is_some_and(|p| (p[2] - top - 0.01).abs() < 0.012),
                    "cable tip {point:?} hit {hit:?}"
                );
            }
            stays += 1;
        } else {
            // Probe near both ends of the inset, away from lamps and pennants.
            for u in [-1.75, 3.05] {
                let eye = [
                    x + c * u - 3. * s,
                    y - s * u - 3. * c,
                    z + u * (gx * c - gy * s),
                ];
                let hit = super::anchor(eye[0], eye[1], eye[2], [s, c, 0.]);
                assert!(
                    hit.is_some_and(
                        |p| ((p[0] - eye[0]) * s + (p[1] - eye[1]) * c - 2.704).abs() < 0.015
                    ),
                    "plate {id} from {eye:?} hit {hit:?}"
                );
            }
            faces += 1;
        }
    }
    assert_eq!((faces, stays), (106, 26));
}

#[test]
fn grapple_hits_both_post_caps_along_a_sloping_road() {
    let mut survey = Survey {
        mesh: meshes(),
        items: Vec::new(),
        cells: vec![Vec::new(); CELLS * CELLS],
    };
    let yaw = 0.32;
    let (s, c) = sin_cos(yaw);
    // The outer fence uprights lean slightly in the baked mesh.
    for (id, caps, height) in [(52, [-8.5, 8.5], 0.5), (53, [-1.9, 2.01], 1.05)] {
        survey.add(Item::place(id, [0., 0., 7.], [1.; 3], yaw, 0.).slope(c * 0.14, -s * 0.14));
        let line = survey.items.last().unwrap();
        for t in caps {
            let eye = Vec3::new(t * c, -t * s, 9. + height + 0.14 * t);
            let hit = line.trace(&survey.mesh[id], eye, Vec3::Z * -4., 1.);
            assert!((hit - 0.5).abs() < 0.005, "missed {id} cap at {t} ({hit})");
        }
    }
}
