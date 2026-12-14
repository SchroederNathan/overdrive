//! Mesh surfaces can carry the rope without turning the gaps between
//! bridge planks, the hollow under an arch or the air around a tree solid.
use super::{column, row, Block, CELLS};
use crate::{landscape, meadow, render::Item};
use exact_game_core::{
    math::{cos, sin, sin_cos, Vec3},
    Data,
};
use std::sync::OnceLock;

mod assist;
pub(super) use assist::assist;

// Neighboring triangles in the archive usually describe the same plank,
// strut or lamp. Bound those runs once for both rays and aim assistance.
const GROUP: usize = 16;

#[derive(Default)]
struct Mesh {
    bounds: Vec3,
    // Origin and two edge vectors. Share one copy across every placement.
    triangles: Vec<[Vec3; 3]>,
    groups: Vec<Block>,
}

// The rig is one draw, but the static frame and swinging tackle have
// independent bounds and contact transforms. The extra mesh is CPU only.
const TACKLE: usize = landscape::DISTANT_WALL;
const SUSPENSION: Vec3 = Vec3::new(14., 0., 21.72);

impl Mesh {
    fn include(&mut self, a: Vec3, b: Vec3, c: Vec3) {
        for p in [a, b, c] {
            self.bounds.x = self.bounds.x.max(p.x.abs());
            self.bounds.y = self.bounds.y.max(p.y.abs());
            self.bounds.z = self.bounds.z.max(p.z.abs());
        }
        self.triangles.push([a, b - a, c - a]);
    }

    fn finish(mut self) -> Self {
        self.groups = self
            .triangles
            .chunks(GROUP)
            .map(|faces| {
                let mut lo = Vec3::splat(f32::INFINITY);
                let mut hi = -lo;
                for &[a, u, v] in faces {
                    for p in [a, a + u, a + v] {
                        lo = Vec3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
                        hi = Vec3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
                    }
                }
                let mid = (lo + hi) * 0.5;
                let half = (hi - lo) * 0.5;
                // Include the tolerance on shared edges used by trace().
                Block {
                    x: mid.x,
                    y: mid.y,
                    hx: half.x,
                    hy: half.y,
                    base: lo.z,
                    top: hi.z,
                    kind: 0,
                }
                .padded(0.001)
            })
            .collect();
        self
    }

    fn groups(&self) -> impl Iterator<Item = (&Block, &[[Vec3; 3]])> {
        self.groups.iter().zip(self.triangles.chunks(GROUP))
    }

    // Keep the exported five-sided cross sections. The two leads hang
    // at different depths, with an open gap between them. As in projectKit,
    // bend at the actual rings, then interpolate within each triangle.
    fn drape(&self, [rise, sag]: [f32; 2]) -> Self {
        let mut bent = Mesh::default();
        bent.triangles.reserve(self.triangles.len());
        let point = |p: Vec3| {
            let hang = if p.y > 0. { 1.17 * sag } else { sag };
            let x = p.x - 0.5;
            Vec3::new(x, p.y, p.z + (x * rise - 4. * p.x * (1. - p.x) * hang))
        };
        for &[a, u, v] in &self.triangles {
            bent.include(point(a), point(a + u), point(a + v));
        }
        bent.finish()
    }
}

fn meshes() -> Vec<Mesh> {
    let mut tackle = Mesh::default();
    let mut models = Vec::new();
    for (id, source) in landscape::archive::field().enumerate() {
        let mut mesh = Mesh::default();
        // The solid terrain and cliff boxes have their own line test.
        // Omit moving parts. Shutters and vents (85, 86) sit on the actual
        // wall, so grazing their trim during a swing must not cut the rope.
        if matches!(id, 21..=22 | 27..=29 | 35..=37 | 39 | 45 | 52..=54 | 56..=58 | 61..=63 | 67..=79 | 81..=84 | 87 | 90..=93 | 98 | 101..=121 | 128..=131 | 138..=144 | 152..=156 | 160 | 161)
        {
            let positions = source.points();
            let faces = source.faces();
            mesh.triangles.reserve(faces.len() / 10);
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
                    // Rigid paint groups on the cistern and roof lines.
                    && !matches!(id, 87 | 160 | 161)
                    && !(90..=93).contains(&id)
                    && !(id == 131 && face[9] == 1))
                    || ((90..=93).contains(&id) && face[9] >= 2)
                    || (id == 37 && face[9] == 3)
                    || (id == 68 && a.y < -0.47 && a.z > 4.8)
                {
                    continue;
                }
                if id == 27 && face[9] == 3 {
                    tackle.include(a - SUSPENSION, b - SUSPENSION, c - SUSPENSION);
                } else {
                    mesh.include(a, b, c);
                }
            }
        }
        models.push(mesh.finish());
    }
    debug_assert_eq!(models.len(), TACKLE);
    models.push(tackle.finish());
    models
}

struct Placement {
    mesh: usize,
    bounds: Block,
    origin: Vec3,
    axes: [Vec3; 3],
}

// Draw, cast and reticle all sample the same hinge and wind. Rotate
// the ray into the rest pose, then keep the exact contact on restores.
fn trolley(item: Item) -> [f32; 3] {
    let (_, [x, y, z], [w, _, h], yaw) = item.placement();
    let (s, c) = sin_cos(yaw);
    [
        x + c * (SUSPENSION.x * w),
        y - s * (SUSPENSION.x * w),
        z + SUSPENSION.z * h,
    ]
}

pub(crate) fn sway(item: Item, tick: u32) -> f32 {
    let (id, origin, ..) = item.placement();
    let [x, y, _] = if id == 27 { trolley(item) } else { origin };
    roll(x, y, tick)
}

fn roll(x: f32, y: f32, tick: u32) -> f32 {
    let time = tick as f32 / 60.;
    0.047 * sin(time * 0.701 + y) + 0.012 * cos(time * 0.41 + x)
}

#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub(crate) struct Hinge {
    pivot: Vec3,
    transverse: Vec3,
}

impl Hinge {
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
            hinge: self,
            rest: self.turn(offset, -self.phase(tick)),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub(crate) struct Riding {
    hinge: Hinge,
    rest: Vec3,
}

impl Riding {
    pub(crate) fn at(self, tick: u32) -> [f32; 3] {
        let p = self.hinge.pivot + self.hinge.turn(self.rest, self.hinge.phase(tick));
        [p.x, p.y, p.z]
    }
}

impl Placement {
    fn hinge(&self) -> Hinge {
        let scale = 1. / self.axes[2].z;
        let pivot = if self.bounds.kind == 74 {
            self.origin - Vec3::Z * (8.52 * scale)
        } else {
            self.origin
        };
        Hinge {
            pivot,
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
        for (bounds, faces) in mesh.groups() {
            if !bounds.obstructs([src.x, src.y, src.z], [dir.x, dir.y, dir.z]) {
                continue;
            }
            for &[a, u, v] in faces {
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
        if id == 27 {
            self.add(Item::place(TACKLE, trolley(item), [w, d, h], yaw, 0.));
        }
        let index = if id == 161 {
            let run = self.mesh[id].drape(item.grade());
            self.mesh.push(run);
            self.mesh.len() - 1
        } else {
            id
        };
        let mesh = &self.mesh[index];
        if mesh.triangles.is_empty() || w * d * h == 0. {
            return;
        }
        let (s, c) = sin_cos(yaw);
        let mut r = mesh.bounds * Vec3::new(w.abs(), d.abs(), h.abs());
        if matches!(id, 74 | TACKLE) {
            // Worst case at the crown or hook for |roll| <= .059 radians.
            let span = if id == 74 { r.z + 8.52 * h } else { r.z };
            r.y += 0.059 * span;
            r.z += 0.059 * r.y + 0.002 * span;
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
            mesh: index,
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

fn survey() -> &'static Survey {
    static DATA: OnceLock<Survey> = OnceLock::new();
    DATA.get_or_init(Survey::new)
}

// A hostless simulation can still build this lazily on its first cast.
pub(crate) fn prepare_grips() {
    survey();
}

// Traverse each instance once, including geometry spanning multiple bins.
// A line test uses no margin. The near-miss search expands only the bounds.
fn visit(a: [f32; 3], b: [f32; 3], margin: f32, mut f: impl FnMut(&Placement, &Mesh)) {
    let survey = survey();
    let delta = std::array::from_fn(|i| b[i] - a[i]);
    let x0 = column(a[0].min(b[0]) - margin);
    let y0 = row(a[1].min(b[1]) - margin);
    for j in y0..=row(a[1].max(b[1]) + margin) {
        for i in x0..=column(a[0].max(b[0]) + margin) {
            for &k in &survey.cells[j * CELLS + i] {
                let item = &survey.items[k];
                let r = item.bounds;
                if column(r.x - r.hx).max(x0) == i
                    && row(r.y - r.hy).max(y0) == j
                    && r.padded(margin).obstructs(a, delta)
                {
                    f(item, &survey.mesh[item.mesh]);
                }
            }
        }
    }
}

impl Block {
    fn padded(mut self, radius: f32) -> Self {
        self.hx += radius;
        self.hy += radius;
        self.base -= radius;
        self.top += radius;
        self
    }
}

impl Placement {
    fn moving(&self) -> Option<Hinge> {
        matches!(self.bounds.kind as usize, 74 | TACKLE).then(|| self.hinge())
    }
}

/// First contact as a fraction of a finite segment.
pub(super) fn contact(a: [f32; 3], b: [f32; 3], tick: u32) -> Option<(f32, Option<Hinge>)> {
    let eye = Vec3::new(a[0], a[1], a[2]);
    let ray = Vec3::new(b[0], b[1], b[2]) - eye;
    let mut best = 1.;
    let mut hinge = None;
    visit(a, b, 0., |item, mesh| {
        let moving = item.moving();
        let (start, dir) = if let Some(axis) = moving {
            let reverse = -axis.phase(tick);
            (
                axis.pivot + axis.turn(eye - axis.pivot, reverse),
                axis.turn(ray, reverse),
            )
        } else {
            (eye, ray)
        };
        let hit = item.trace(mesh, start, dir, best);
        if hit < best {
            best = hit;
            hinge = moving;
        }
    });
    (best < 1.).then_some((best, hinge))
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
#[test]
fn both_faces_of_the_ore_blocks_and_their_cables_hold_a_moving_grapple() {
    use exact_game_core::data;
    let mut count = 0;
    for crane in landscape::scenery().iter().filter(|d| d.id == 27) {
        let (_, [x, y, z], [k, ..], yaw) = crane.item.placement();
        let (s, c) = sin_cos(yaw);
        let along = Vec3::new(c, -s, 0.);
        let transverse = Vec3::new(s, c, 0.);
        let pivot = Vec3::new(x, y, z) + (along * 14. + Vec3::Z * 21.72) * k;
        let phase = |tick| roll(pivot.x, pivot.y, tick);
        let array = |v: Vec3| [v.x, v.y, v.z];
        for side in [-1., 1.] {
            for (u, h) in [(0., 13.), (-0.414, 15.8), (0.414, 18.42)] {
                let center = pivot + along * (u * k) - Vec3::Z * ((21.72 - h) * k);
                for tick in [18, 219, 440] {
                    let delta = phase(tick);
                    let point = center
                        + transverse * (delta.sin() * (21.72 - h) * k)
                        + Vec3::Z * ((1. - delta.cos()) * (21.72 - h) * k);
                    let eye = array(point + transverse * (side * 2.861));
                    let dir = array(transverse * (-side));
                    let hit = super::anchor_at(eye, dir, tick);
                    let Some((p, Some(riding))) = hit else {
                        panic!("lost moving block at {x},{y} from {eye:?} on {tick}, got {hit:?}")
                    };
                    let saved: Riding = data::decode(&data::encode(&riding)).unwrap();
                    let rest = Vec3::new(p[0], p[1], p[2]) - pivot;
                    for ahead in [0, 1, 120, 431] {
                        let at = tick + ahead;
                        let (sn, cs) = (phase(at) - delta).sin_cos();
                        let cross = rest.dot(transverse);
                        let expected = pivot
                            + along * rest.dot(along)
                            + transverse * (cross * cs - rest.z * sn)
                            + Vec3::Z * (rest.z * cs + cross * sn);
                        let now = saved.at(at);
                        assert_eq!(now, riding.at(at));
                        assert!((Vec3::new(now[0], now[1], now[2]) - expected).length() < 0.001);
                        assert!(
                            super::clear_at(eye, now, at),
                            "a stale cable released the grip on {tick}+{ahead}"
                        );
                    }
                    count += 1;
                }
            }
        }
    }
    assert_eq!(count, 432);
}

#[test]
fn grapple_resolves_each_lamp_lead_and_the_gap_between_them() {
    let mut sites = 0;
    for d in landscape::scenery().iter().filter(|d| d.id == 161) {
        let (_, [x, y, z], [w, _, _], yaw) = d.item.placement();
        let [rise, sag] = d.item.grade();
        let (s, c) = sin_cos(yaw);
        for j in 1..32 {
            let t = j as f32 / 32.;
            for (offset, hang, radius) in [(-0.402, 1., 0.039), (0.402, 1.17, 0.026), (0., 1., 0.)]
            {
                let u = x + (t - 0.5) * w * c + offset * s;
                let v = y - (t - 0.5) * w * s + offset * c;
                let h = z + (t - 0.5) * rise - 4. * t * (1. - t) * sag * hang;
                // Reach from both sides of the cable. Check the first hit
                // directly, including near the ends of the shortest lines.
                for side in [1., -1.] {
                    let hit = contact([u, v, h + 0.16 * side], [u, v, h - 0.16 * side], 0);
                    if radius == 0. {
                        assert!(hit.is_none(), "false grip at {u} {v} {h}");
                    } else {
                        assert!(
                            hit.is_some_and(|(f, moving)| {
                                let r = (0.5 - f) * 0.32;
                                moving.is_none() && r > radius * 0.757 && r < radius + 0.001
                            }),
                            "missed a line near {u} {v} {h}"
                        );
                    }
                }
            }
        }
        sites += 1;
    }
    assert_eq!(sites, 19);
}
