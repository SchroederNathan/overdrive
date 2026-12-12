//! One immutable mesh per archetype, batched with visible transforms each frame.
use crate::{Scene, State};
use exact_game_render_core::*;
use exact_gpu_device::{Stages, VertexFormat};

pub(crate) const LAYOUT: [VertexFormat; 3] = [VertexFormat::Float32x4; 3];
const PALETTE: usize = 38 * 48;
const HEADER: usize = 8 * 16;
const POSES: &[u8; 413 * PALETTE] = include_bytes!("../assets/poses.bin");

fn mesh(r: &mut Registrar<'_>, bytes: &[u8]) -> GeometryId {
    let (n, rest) = bytes.split_first_chunk::<4>().unwrap();
    let (vertices, indices) = rest.split_at(u32::from_le_bytes(*n) as usize);
    let (indices, extra) = indices.as_chunks::<4>();
    assert!(extra.is_empty());
    r.geometry(
        &LAYOUT,
        vertices.to_vec(),
        Some(indices.iter().copied().map(u32::from_le_bytes).collect()),
    )
}

use crate::{landscape, world};
const SLOTS: usize = 6144;
fn hud_slots(s: &State) -> usize {
    if s.map {
        850
    } else {
        512
    }
}
const FONT: &[u8] = include_bytes!("../assets/letters.bin");

#[derive(Clone, Copy, Default)]
pub(crate) struct Item([f32; 12]);
impl Item {
    pub(crate) fn slope(mut self, u: f32, v: f32) -> Self {
        self.0[9] = u;
        self.0[10] = v;
        self
    }
    pub(crate) fn place(
        id: usize,
        [x, y, z]: [f32; 3],
        [w, d, h]: [f32; 3],
        a: f32,
        style: f32,
    ) -> Self {
        Self([x, y, z, a, w, d, h, id as f32, style, 0., 0., 0.])
    }
    pub(crate) fn ui(
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        c: u32,
        opacity: f32,
        shape: u32,
        angle: f32,
    ) -> Self {
        Self([
            x,
            y,
            w,
            h,
            c as f32,
            opacity,
            shape as f32,
            angle,
            0.,
            0.,
            0.,
            0.,
        ])
    }
    fn line(from: [f32; 3], to: [f32; 3], w: f32, c: u32) -> Self {
        Self([
            from[0], from[1], from[2], 0., to[0], to[1], to[2], 31., w, c as f32, 0., 0.,
        ])
    }
}
fn letters(label: &str) -> impl Iterator<Item = usize> + '_ {
    label
        .bytes()
        .map(|b| (b.to_ascii_uppercase().clamp(32, 126) - 32) as usize)
}
pub(crate) fn width(size: f32, label: &str) -> f32 {
    letters(label)
        .map(|j| (FONT[j] as f32 + 1.) * size / 35.)
        .sum()
}
pub(crate) fn text(items: &mut Vec<Item>, mut x: f32, y: f32, size: f32, c: u32, label: &str) {
    let k = size / 35.;
    for j in letters(label) {
        if j > 0 {
            items.push(Item::ui(
                x - k * 4.,
                y - k * 7.,
                48. * k,
                56. * k,
                c,
                1.,
                32 + j as u32,
                0.,
            ));
        }
        x += (FONT[j] as f32 + 1.) * k;
    }
}
fn focal(s: &State) -> f32 {
    1. / (0.583 + s.body.fov * 0.5).tan()
}
pub(crate) fn project(s: &State, aspect: f32, [x, y, z]: [f32; 3]) -> Option<[f32; 2]> {
    let (a, b) = s.yaw.sin_cos();
    let (c, d) = s.pitch.sin_cos();
    let (e, f) = s.body.roll.sin_cos();
    let (x, y, z) = (x - s.body.x, y - s.body.y, z - s.body.eye());
    let side = x * b - y * a;
    let front = x * a + y * b;
    let up = z * d - front * c;
    let depth = front * d + z * c;
    if depth < 0.1 {
        return None;
    }
    let k = 450. * focal(s) / depth;
    let x = 450. * aspect + (side * f - up * e) * k;
    let y = 450. - (side * e + up * f) * k;
    (x >= 0. && x <= 900. * aspect && y >= 0. && y <= 900.).then_some([x, y])
}

struct Art {
    sky: Batch,
    ground: Batch,
    props: Vec<Batch>,
    rims: Vec<Batch>,
    arms: [Batch; 2],
    particles: Batch,
    overlay: Batch,
    screen: Batch,
    shade: Batch,
}
#[derive(Default)]
struct Ink {
    state: State,
    art: Option<Art>,
    scenery: Vec<landscape::Decor>,
    slots: bool,
    batches: Vec<Batch>,
    sorted: Vec<Vec<Item>>,
    items: Vec<Item>,
    bytes: Vec<u8>,
}

pub fn register(renderer: &mut Renderer) {
    // On this engine revision the multisample resolve links the post
    // processor's WGSL lexer even without a post pass. Keep the web build
    // single-sampled to pass the delivery check and save mobile bandwidth.
    #[cfg(not(target_arch = "wasm32"))]
    renderer.msaa(SampleCount::Four);
    renderer.add(Ink::default());
}
fn append(batches: &mut Vec<Batch>, batch: &Batch, lo: usize, hi: usize) {
    if hi > lo {
        batches.push(batch.clone().keys(lo as u64..hi as u64));
    }
}

impl Producer for Ink {
    fn register(&mut self, r: &mut Registrar<'_>) {
        r.name("overdrive");
        r.look::<Scene>();
        r.deadline();
        r.frame_buffer(1, (HEADER + PALETTE) as u64, Stages::VertexFragment);
        r.frame_buffer(2, (SLOTS * 48) as u64, Stages::Vertex);
        r.texture(
            3,
            [768, 336],
            FONT[96..]
                .iter()
                .flat_map(|v| [255, 255, 255, *v])
                .collect(),
        );
        r.sampler(5, Filter::Linear);
        r.texture(4, [1536, 1536], landscape::shade());
        r.texture(
            6,
            [512, 512],
            include_bytes!("../assets/surfaces.rgba").to_vec(),
        );
        r.shader(concat!(
            include_str!("ink.wgsl"),
            include_str!("effects.wgsl")
        ));
        let field = landscape::terrain(r);
        let arms = mesh(r, include_bytes!("../assets/arms.bin"));
        let kit = landscape::kit(r);
        self.scenery = landscape::scenery();
        self.sorted = (0..kit.len()).map(|_| Vec::new()).collect();
        const UV: [VertexFormat; 1] = [VertexFormat::Float32x2];
        let geom = |r: &mut Registrar<'_>, v: &[f32]| {
            r.geometry(
                &UV,
                v.iter().copied().flat_map(f32::to_le_bytes).collect(),
                None,
            )
        };
        let screen = geom(r, &[-1., -1., 3., -1., -1., 3.]);
        let quad = geom(r, &[0., 0., 1., 0., 1., 1., 0., 0., 1., 1., 0., 1.]);
        let shard = geom(
            r,
            &[-1., 0., 0., 1., 1., 0., -1., 0., 1., 0., 0., -1.].repeat(28),
        );
        let solid = r.pipeline(Pipeline::new(Role::Color, "project", &LAYOUT).fragment("paint"));
        let ink = r.pipeline(Pipeline::new(Role::Color, "expand", &LAYOUT).fragment("outline"));
        let shade = r.pipeline(
            Pipeline::new(Role::Color, "project", &LAYOUT)
                .fragment("shadow")
                .blend(Blend::Alpha)
                .depth_write(false),
        );
        let sky = r.pipeline(Pipeline::new(Role::Color, "fullscreen", &UV).fragment("sky"));
        let sparks = r.pipeline(Pipeline::new(Role::Color, "sparks", &UV).fragment("fleck"));
        let hud = r.pipeline(
            Pipeline::new(Role::Color, "foreground", &UV)
                .fragment("hud")
                .blend(Blend::Alpha)
                .depth_write(false),
        );
        let overlay = r.pipeline(
            Pipeline::new(Role::Color, "sprite", &UV)
                .fragment("label")
                .blend(Blend::Alpha)
                .depth_write(false),
        );
        self.art = Some(Art {
            sky: Batch::new(sky, screen).keys(0..1),
            ground: Batch::new(solid, field).keys(0..1),
            props: kit.iter().map(|&g| Batch::new(solid, g)).collect(),
            rims: kit.iter().map(|&g| Batch::new(ink, g)).collect(),
            shade: Batch::new(shade, kit[30]),
            arms: [
                Batch::new(ink, arms).keys(0..1),
                Batch::new(solid, arms).keys(0..1),
            ],
            particles: Batch::new(sparks, shard),
            overlay: Batch::new(overlay, quad),
            screen: Batch::new(hud, screen).keys(0..1),
        });
    }
    fn until(&self, _: exact_game_core::ViewId) -> Option<exact_game_core::Tick> {
        Some(exact_game_core::Tick(u64::MAX))
    }
    fn sync(&mut self, changes: &Changes<'_>, out: &mut Records<'_>) {
        for (owner, scene) in changes.of::<Scene>() {
            if let Some(scene) = scene {
                self.state = scene.0;
                self.plan();
                if !self.slots {
                    for i in 0..SLOTS as u32 {
                        out.set(owner, i, Draw::new(i.into()).words([i, 0]));
                    }
                    self.slots = true;
                }
            } else {
                for i in 0..SLOTS as u32 {
                    out.remove(owner, i);
                }
                self.slots = false;
            }
        }
    }
    fn frame(&mut self, at: &FrameAt, out: &mut FrameData<'_>) {
        let s = self.state;
        let p = s.body;
        let aspect = at.pixels[0] as f32 / at.pixels[1].max(1) as f32;
        let params = [
            [p.x, p.y, s.yaw, s.pitch],
            [
                s.time as f32 / 60.,
                s.flash as f32,
                s.shots as f32,
                s.ammo as f32,
            ],
            [s.sway_x, s.sway_y, s.stride, s.walk],
            [
                s.reload as f32,
                s.inspect as f32,
                s.hits as f32,
                s.hit_age as f32,
            ],
            [p.eye(), p.roll, focal(&s), s.weapon as f32],
            [
                s.hurt as f32,
                p.speed(),
                s.health as f32,
                world::sector(p.x, p.y) as f32,
            ],
            [
                (s.paused || s.map || s.won || s.choosing || s.health == 0) as u8 as f32,
                p.tether.is_some() as u8 as f32,
                s.grapple() as u8 as f32,
                p.wet as u8 as f32,
            ],
            [s.gloves as f32, s.recovery as f32, 0., 0.],
        ];
        let mut header = [0u8; HEADER];
        for (word, value) in header
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(params.into_iter().flatten())
        {
            word.copy_from_slice(&value.to_le_bytes());
        }
        let pose = if s.flash < 7 {
            1 + s.flash
        } else if s.reload > 0 {
            8 + s.reload
        } else if s.inspect > 0 {
            112 + s.inspect
        } else if s.gloves > 0 {
            256 + s.gloves
        } else {
            0
        } as usize;
        out.write(1, 0, &header);
        out.write(1, HEADER as u64, &POSES[pose * PALETTE..][..PALETTE]);
        let items = &mut self.items;
        let start = items.len();
        crate::hud::compose(&s, aspect, items);
        assert!(items.len() - start <= hud_slots(&s));
        items.resize(start + hud_slots(&s), Item::default());
        self.bytes.clear();
        for item in &*items {
            for v in item.0 {
                self.bytes.extend_from_slice(&v.to_le_bytes());
            }
        }
        out.write(2, 0, &self.bytes);
        items.truncate(start);
    }
    fn draw(&self, _: Role, pass: &mut Pass<'_>) {
        for b in &self.batches {
            pass.draw(b.clone());
        }
    }
    fn report(&self, _: &ViewMath, _: &mut Reported<'_>) {}
}

// Exact plans draws before it requests per-view uploads. Only the viewport
// dependent HUD quads are filled later, in the tail reserved by this plan.
impl Ink {
    fn plan(&mut self) {
        let s = self.state;
        let p = s.body;
        let aspect = 3.65;
        let art = self.art.as_ref().unwrap();
        let batches = &mut self.batches;
        batches.clear();
        let items = &mut self.items;
        items.clear();
        items.push(Item::default());
        let sorted = &mut self.sorted;
        for bucket in sorted.iter_mut() {
            bucket.clear();
        }
        let (sn, cs) = s.yaw.sin_cos();
        let view_width = aspect / focal(&s);
        for d in &self.scenery {
            let i = d.item;
            let x = i.0[0] - p.x;
            let y = i.0[1] - p.y;
            let dist = x * x + y * y;
            if d.id == 16 && dist < 1.9 && (p.eye() - i.0[2]).abs() < 1.3 {
                continue;
            }
            let r = d.radius;
            if dist > d.distance * d.distance {
                continue;
            }
            let forward = sn * x + cs * y;
            if s.pitch.abs() < 0.85
                && (forward < -r
                    || (cs * x - sn * y).abs()
                        > forward.max(0.) * view_width * 1.3 + r * 2. + s.pitch.abs() * 85.)
            {
                continue;
            }
            let id = match d.id {
                48..=50 if dist > 142. * 142. => 18,
                56 if dist > 190. * 190. => 26,
                45 if dist > 60. * 60. => 22,
                id => id,
            };
            let mut item = i;
            item.0[7] = id as f32;
            sorted[id].push(item);
        }
        crate::meadow::fill(&p, sorted);
        // The vertical planes are invariant across viewport widths. Include
        // the full crown of each tree and allow for slope and wind deformation.
        let (sp, cp) = s.pitch.sin_cos();
        let (sr, cr) = p.roll.sin_cos();
        let slope = 1. / focal(&s);
        let plane = (1. + slope * slope).sqrt();
        for id in [24, 42, 43, 44, 45, 46, 47] {
            let bound = match id {
                45 => 8.,
                46 => 4.6,
                _ => 2.6,
            };
            sorted[id].retain(|t| {
                let [x, y, z] = [t.0[0] - p.x, t.0[1] - p.y, t.0[2] - p.eye()];
                let r = t.0[4].max(t.0[6]) * bound + 0.16;
                let front = x * sn + y * cs;
                let depth = front * cp + z * sp;
                let up = (x * cs - y * sn) * sr + (z * cp - front * sp) * cr;
                depth >= -r && up.abs() <= depth * slope + r * plane
            });
        }
        for (i, [x, y]) in world::CHESTS.into_iter().enumerate() {
            if s.distance([x, y]) > 135. {
                continue;
            }
            let opened = s.opened & (1 << i) != 0;
            sorted[14].push(Item::place(
                14,
                [x, y, world::floor(x, y)],
                [1., 1., if opened { 0.55 } else { 1. }],
                0.,
                if opened { -1. } else { ((i % 6) / 2) as f32 },
            ));
        }
        for (i, [x, y]) in world::GOALS.into_iter().enumerate() {
            let z = world::ground(x, y);
            sorted[17].push(Item::place(
                17,
                [x, y, z],
                [1.; 3],
                0.,
                (i == s.objective()) as u8 as f32,
            ));
            if i == s.objective() && !s.won && s.distance([x, y]) > 6. {
                sorted[31].push(Item::line(
                    [x, y, z + 0.48],
                    [x, y, z + 47.],
                    0.16,
                    0x74ffff,
                ));
            }
        }
        for b in &s.horde.bots {
            if b.hp == 0 {
                continue;
            }
            let id = b.kind as usize;
            let mut t = Item::place(id, [b.x, b.y, b.z], [b.height(); 3], b.yaw, b.flash as f32);
            t.0[9] = b.charge as f32;
            t.0[10] = b.freeze as f32;
            t.0[11] = b.burn as f32;
            sorted[id].push(t);
            if b.charge > 0 && b.kind >= 9 {
                let [x, y, _] = b.aim;
                let r = b.blast_radius() * 2.17;
                sorted[30].push(Item::place(
                    30,
                    [x, y, world::floor(x, y) + 0.075],
                    [r, r, 1.],
                    0.,
                    5.,
                ));
            }
            if b.strike > 0 {
                sorted[31].push(Item::line(
                    b.center(),
                    b.aim,
                    0.009 * b.strike as f32,
                    0xff532d,
                ));
            }
        }
        if let Some(end) = p.tether {
            let a = s.direction();
            let start = [
                p.x + a[0] * 0.45 - 0.32 * cs,
                p.y + a[1] * 0.45 + 0.32 * sn,
                p.eye() + a[2] * 0.45 - 0.67,
            ];
            sorted[31].push(Item::line(start, end, 0.019, 0x60ffff));
            let mut last = start;
            for n in 1..=16 {
                let t = n as f32 / 16.;
                let angle = 28. * t - s.time as f32 * 0.26;
                let mut pt = std::array::from_fn(|j| start[j] + (end[j] - start[j]) * t);
                pt[0] += angle.sin() * 0.064;
                pt[2] += angle.cos() * 0.064;
                sorted[31].push(Item::line(last, pt, 0.013, 0xf9ffff));
                last = pt;
            }
        }
        if s.field_active() {
            let [x, y, z] = s.field;
            if s.distance([x, y]) > 0.8 {
                sorted[41].push(Item::place(41, s.field, [0.86; 3], 0., s.gadget as f32));
            }
            sorted[30].push(Item::place(
                30,
                [x, y, z + 0.028],
                [34., 34., 1.],
                0.,
                5. + s.gadget as f32,
            ));
        }
        if s.weapon != 0 {
            let id = 31 + s.weapon as usize;
            sorted[id].push(Item::place(id, [0.; 3], [1.; 3], 0., 0.));
        }
        batches.push(art.ground.clone());
        for (id, bucket) in sorted.iter().enumerate() {
            if (32..35).contains(&id) {
                continue;
            }
            let start = items.len();
            items.extend_from_slice(bucket);
            // Solid props use a second, expanded silhouette. Open sheets and
            // small foliage draw their borders directly in the paint pass.
            if matches!(id, 0..=22 | 24 | 26..=29 | 35..=37 | 39..=41 | 48..=54 | 56..=59) {
                append(batches, &art.rims[id], start, items.len());
            }
            append(batches, &art.props[id], start, items.len());
        }
        batches.push(art.sky.clone());
        let start = items.len();
        for id in (0..=14).chain([22, 24, 45, 47, 51]) {
            for t in &sorted[id] {
                let [x, y] = [t.0[0], t.0[1]];
                if s.distance([x, y]) > 65. {
                    continue;
                }
                let k = match id {
                    22 | 45 => 4.,
                    47 | 51 => 2.4,
                    24 => 1.6,
                    14 => 2.,
                    _ => 1.1,
                } * t.0[4];
                if id == 45 {
                    let (u, v) = (x + 0.64 * k, y + 0.47 * k);
                    let slope_x = (world::ground(u + 1., v) - world::ground(u - 1., v)) * 0.5;
                    let slope_y = (world::ground(u, v + 1.) - world::ground(u, v - 1.)) * 0.5;
                    items.push(
                        Item::place(
                            30,
                            [u, v, world::ground(u, v) + 0.043],
                            [1.54 * k, 1.32 * k, 1.],
                            0.,
                            9.,
                        )
                        .slope(slope_x, slope_y),
                    );
                }
                items.push(Item::place(
                    30,
                    [x, y, world::floor(x, y) + 0.035],
                    [k, k, 1.],
                    0.,
                    4.,
                ));
            }
        }
        append(batches, &art.shade, start, items.len());
        let start = items.len();
        for e in &s.effects {
            if e.age < 34 {
                items.push(Item([
                    e.pos[0],
                    e.pos[1],
                    e.pos[2],
                    e.age as f32,
                    e.kind as f32,
                    e.amount as f32,
                    0.,
                    0.,
                    0.,
                    0.,
                    0.,
                    0.,
                ]));
            }
        }
        append(batches, &art.particles, start, items.len());
        batches.extend_from_slice(&art.arms);
        for id in 32..35 {
            let start = items.len();
            items.extend_from_slice(&sorted[id]);
            append(batches, &art.rims[id], start, items.len());
            append(batches, &art.props[id], start, items.len());
        }
        batches.push(art.screen.clone());

        let end = items.len() + hud_slots(&s);
        assert!(
            end <= SLOTS,
            "{end} instances; fix: raise SLOTS or reduce density"
        );
        append(batches, &art.overlay, items.len(), end);
    }
}
