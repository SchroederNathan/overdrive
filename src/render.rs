//! One immutable mesh per archetype, batched with visible transforms each frame.
mod air;
mod cadence;
mod cast;
mod contact;
mod coop_camera;
mod courier;
mod coverage;
mod fall;
mod festival;
pub(crate) use festival::pigment;
mod materials;
mod occlusion;
mod reactions;
mod rig;
mod signs;
mod visibility;
use crate::{Scene, State};
use exact_game_render_core::*;
use exact_gpu_device::{Stages, VertexFormat};

// Runtime clamp bounds would link Rust's float printer into the web game.
pub(crate) fn limit(x: f32, min: f32, max: f32) -> f32 {
    assert!(min <= max, "invalid bounds");
    if x < min {
        min
    } else if x > max {
        max
    } else {
        x
    }
}

pub(crate) const LAYOUT: [VertexFormat; 3] = [VertexFormat::Float32x4; 3];
pub(crate) const KIT_LAYOUT: [VertexFormat; 4] = [
    VertexFormat::Float32x3,
    VertexFormat::Uint32,
    VertexFormat::Uint32,
    VertexFormat::Uint32,
];

/// Paint is two-sided. The expanded outline only needs the original backs.
/// The outline pass culls back faces, so reverse the shared indices once
/// after computing normals. Preserve the first corner for flat attributes.
pub(crate) fn ink_geometry(
    r: &mut Registrar<'_>,
    layout: &[VertexFormat],
    vertices: Vec<u8>,
    mut indices: Vec<u32>,
) -> GeometryId {
    for face in indices.as_chunks_mut::<3>().0 {
        face.swap(1, 2);
    }
    r.geometry(layout, vertices, Some(indices))
}
const PALETTE: usize = 38 * 48;
const HEADER: usize = 13 * 16;
const POSES: &[u8; 413 * PALETTE] = include_bytes!("../assets/poses.bin");

use crate::{landscape, world};
const SLOTS: usize = 12288;
pub(crate) fn hud_slots(s: &State) -> usize {
    // Reserve the extra journal labels only when the chart is open.
    if s.map {
        1664
    } else if s.choosing {
        1320
    } else if cfg!(feature = "handheld") {
        840
    } else {
        640
    }
}
const FONT: &[u8] = include_bytes!("../assets/letters.bin");

#[derive(Clone, Copy, Default)]
#[cfg_attr(test, derive(PartialEq))]
pub(crate) struct Item([f32; 12]);
impl Item {
    fn packed(&self) -> [[u8; 4]; 12] {
        self.0.map(f32::to_le_bytes)
    }
    pub(crate) fn placement(self) -> (usize, [f32; 3], [f32; 3], f32) {
        let [x, y, z, yaw, w, d, h, id, ..] = self.0;
        (id as usize, [x, y, z], [w, d, h], yaw)
    }
    pub(crate) fn coverage(mut self, alpha: f32) -> Self {
        self.0[11] = alpha.clamp(0., 1.) - 1.;
        self
    }
    #[cfg(test)]
    pub(crate) fn style(self) -> f32 {
        self.0[8]
    }
    pub(crate) fn grade(self) -> [f32; 2] {
        [self.0[9], self.0[10]]
    }
    pub(crate) fn slope(mut self, u: f32, v: f32) -> Self {
        self.0[9] = u;
        self.0[10] = v;
        self
    }
    // Walls stand plumb. Their two spare parameters carry the half-width
    // and height above the footing, with the signs selecting one of four faces.
    pub(crate) fn mural(mut self, [nx, ny]: [f32; 2], radius: f32, height: f32) -> Self {
        self.0[9] = radius * (nx + ny);
        self.0[10] = if nx != 0. { -height } else { height };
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
    pub(crate) fn line(from: [f32; 3], to: [f32; 3], w: f32, c: u32) -> Self {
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
// Keep the reticle, world-space labels and frustum on the same lens. The
// short zoom on a knockout never changes the player's aim or simulation.
fn momentum(s: &State) -> [f32; 4] {
    use crate::{arena::ease, drive::DURATION};
    let remaining = s.drive.active as f32;
    let onset = ease(DURATION as f32 - remaining, 0., 5.);
    let charge = ease(remaining, 0., 22.) * onset;
    let surge = ease(remaining, DURATION as f32 - 23., DURATION as f32) * onset;
    let impact = s
        .effects
        .iter()
        .filter(|e| e.kind == 2 && e.age < 18)
        .map(|e| {
            let (power, life) = if e.amount >= 600 {
                (1., 18.)
            } else {
                (0.43, 10.)
            };
            power * (1. - ease(e.age as f32, 0., life))
        })
        .fold(0., f32::max);
    [charge, surge, impact, ease(s.drive.pulse as f32, 9., 30.)]
}
fn focal(s: &State) -> f32 {
    let vertical = f32::from(s.prefs.fov).to_radians();
    1. / ((vertical + s.body.fov) * 0.5).tan()
}
// Use the same pitched and rolled camera as project(). When looking down,
// a visible object below the player can be behind the horizontal heading.
fn view_test(s: &State, aspect: f32) -> impl Fn(Item, f32) -> bool {
    frustum(s, aspect, s.eye(), s.yaw, s.pitch)
}

fn frustum(
    s: &State,
    aspect: f32,
    eye: [f32; 3],
    yaw: f32,
    pitch: f32,
) -> impl Fn(Item, f32) -> bool {
    let (sn, cs) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    let (sr, cr) = s.body.roll.sin_cos();
    let slope = 1. / focal(s);
    let view_width = aspect * slope;
    let plane = (1. + slope * slope).sqrt();
    let side_plane = (1. + view_width * view_width).sqrt();
    move |i, r| {
        let x = i.0[0] - eye[0];
        let y = i.0[1] - eye[1];
        let z = i.0[2] - eye[2];
        let front = x * sn + y * cs;
        let depth = front * cp + z * sp;
        let rise = z * cp - front * sp;
        let across = x * cs - y * sn;
        let up = across * sr + rise * cr;
        let side = across * cr - rise * sr;
        depth >= -r
            && up.abs() <= depth * slope + r * plane
            && side.abs() <= depth * view_width + r * side_plane
    }
}

#[test]
fn scenery_culling_follows_a_resize_without_a_tick() {
    use exact_game_core::{Settings, Sim, Size, View, ViewId};
    use exact_gpu_device::{Capabilities, Command, Handle, PresentTarget};

    let mut sim =
        Sim::new::<crate::TheGame>(crate::Args::default(), crate::SEED, crate::IDENTITY).unwrap();
    let size = |width| Size {
        width,
        height: 720.,
    };
    let mut view = View::new(ViewId(1), size(1280.), 1.);
    let mut renderer = Renderer::single(Capabilities::default(), 1, 1);
    register(&mut renderer);
    renderer.advance(&mut sim, &mut [&mut view], 1, &Settings::default());
    let hash = sim.hash();
    let workload = |renderer: &mut Renderer, view: &mut View, width| {
        view.resize(size(width), 1.);
        sim.view(view, &Settings::default());
        renderer.sync(&sim, &[view]);
        let target = PresentTarget::SharedTexture(Handle::new(1, 1));
        let frame = renderer.frame(&sim, view, 1., target);
        frame
            .commands
            .iter()
            .map(|c| match c {
                Command::Draw(v, i) | Command::DrawIndexed(v, _, i) => {
                    (v.end - v.start) * (i.end - i.start)
                }
                _ => 0,
            })
            .sum::<u32>()
    };
    let portrait = workload(&mut renderer, &mut view, 360.);
    let desktop = workload(&mut renderer, &mut view, 1280.);
    let panorama = workload(&mut renderer, &mut view, 3200.);
    assert!(
        portrait > 0 && portrait < desktop && desktop < panorama,
        "submitted vertex counts {portrait}, {desktop}, {panorama}"
    );
    assert_eq!(workload(&mut renderer, &mut view, 360.), portrait);
    renderer.forget(view.id());
    let mut replacement = View::new(view.id(), size(1280.), 1.);
    assert_eq!(workload(&mut renderer, &mut replacement, 1280.), desktop);
    assert_eq!(sim.hash(), hash);
}

#[test]
fn wide_airborne_view_keeps_the_lower_edge_while_pitching_down() {
    let mut s = State::run(5, 0);
    s.body.x = -28.;
    s.body.y = 33.;
    s.body.z += 38.71 - s.body.eye();
    s.prefs.fov = 96;
    s.body.fov = 0.2;
    let at = [-7.39, 26.106, 0.61];
    let tree = Item::place(45, at, [1.; 3], 0., 0.);
    for pitch in [-0.8499, -0.85, -0.8501] {
        s.pitch = pitch;
        assert!(project(&s, 16. / 9., at).is_some());
        assert!(
            view_test(&s, 16. / 9.)(tree, 5.6),
            "lost visible tree at {pitch}"
        );
    }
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
    harbor: Vec<festival::Part>,
    sky: Batch,
    ground: landscape::Terrain,
    survey: PipelineId,
    props: Vec<[Batch; 2]>,
    tree_ranges: [[u32; 3]; 4],
    rims: Vec<Batch>,
    arms: [Batch; 2],
    arsenal: Vec<[Batch; 2]>,
    particles: Batch,
    air: Batch,
    overlay: Batch,
    screen: Batch,
    shade: Batch,
}

impl Art {
    fn hands(&self, batches: &mut Vec<Batch>, slot: u32, ink: u8) {
        // Each mesh has an expanded silhouette followed by its solid fill.
        let first = usize::from(ink == 0);
        batches.extend_from_slice(&self.arms[first..]);
        batches.extend_from_slice(&self.arsenal[slot as usize][first..]);
    }
}

#[derive(Default)]
struct Ink {
    #[cfg(feature = "handheld")]
    phone: Option<crate::handheld::DisplayPad>,
    state: State,
    picture: crate::Picture,
    camera: coop_camera::Camera,
    motion: cadence::Motion,
    arena: Option<crate::ArenaView>,
    team: Option<crate::Team>,
    opening: bool,
    art: Option<Art>,
    scenery: &'static [landscape::Decor],
    screens: occlusion::Screens,
    sources: Vec<air::Source>,
    slots: bool,
    batches: Vec<Batch>,
    world_end: usize,
    masks: Vec<Batch>,
    sorted: Vec<Vec<Item>>,
    items: Vec<Item>,
    bytes: Vec<[[u8; 4]; 12]>,
    reachable: bool,
    cast: cast::Frame,
}

#[cfg(feature = "handheld")]
pub(crate) fn phone(renderer: &mut Renderer, display: crate::handheld::DisplayPad) {
    register_ink(
        renderer,
        Ink {
            phone: Some(display),
            ..Default::default()
        },
    );
}

pub fn register(renderer: &mut Renderer) {
    register_ink(renderer, Ink::default());
}

fn register_ink(renderer: &mut Renderer, ink: Ink) {
    renderer.msaa(SampleCount::Four);
    renderer.add(ink);
}
fn append(batches: &mut Vec<Batch>, batch: &Batch, lo: usize, hi: usize) {
    if hi > lo {
        batches.push(batch.clone().keys(lo as u64..hi as u64));
    }
}

impl Producer for Ink {
    fn register(&mut self, r: &mut Registrar<'_>) {
        r.name("overslop");
        r.named_look::<Scene>("basin");
        #[cfg(target_arch = "wasm32")]
        r.passes(&["color", "post.hud"]);
        r.deadline();
        r.frame_buffer(1, (HEADER + PALETTE) as u64, Stages::VertexFragment);
        r.frame_buffer(2, (SLOTS * 48) as u64, Stages::Vertex);
        r.frame_buffer(15, cast::BUDGET, Stages::Vertex);
        r.texture(3, [768, 336], signs::atlas());
        r.sampler(5, Filter::Linear);
        let lamp_side = landscape::lamps::SIDE as u32;
        r.texture(
            13,
            [lamp_side * landscape::lamps::PER as u32, lamp_side],
            landscape::lamps::texture(),
        );
        r.texture(4, [1536, 1536], landscape::shade());
        r.texture(
            12,
            [landscape::light::SIDE as u32; 2],
            landscape::light::texture(),
        );
        materials::register(r);
        r.texture(
            7,
            [1152, 384],
            include_bytes!("../assets/store.rgba").to_vec(),
        );
        r.texture(
            8,
            [1536, 384],
            include_bytes!("../assets/arsenal.rgba").to_vec(),
        );
        r.texture(
            16,
            [256, 128],
            include_bytes!("../assets/reef.rgba").to_vec(),
        );
        r.texture(
            17,
            [256, 256],
            include_bytes!("../assets/prints.rgba").to_vec(),
        );
        r.sampler_address(
            10,
            Filter::Linear,
            exact_gpu_device::AddressMode::Repeat,
            Filter::Nearest,
        );
        r.sampler_anisotropic(
            18,
            Filter::Linear,
            exact_gpu_device::AddressMode::Repeat,
            Filter::Linear,
            4,
        );
        let shader = concat!(
            include_str!("basin.wgsl"),
            include_str!("meridian.wgsl"),
            include_str!("reef.wgsl"),
            include_str!("light.wgsl"),
            include_str!("water.wgsl"),
            include_str!("abilities.wgsl"),
            include_str!("titan.wgsl"),
            include_str!("creatures.wgsl"),
            include_str!("grapple.wgsl"),
            include_str!("court.wgsl"),
            include_str!("ink.wgsl"),
            include_str!("plants.wgsl"),
            include_str!("air.wgsl"),
            include_str!("chart.wgsl"),
            include_str!("effects.wgsl"),
            include_str!("crosswind.wgsl")
        );
        #[cfg(feature = "handheld")]
        {
            r.texture(
                11,
                [1024, 352],
                include_bytes!("../assets/handheld.rgba").to_vec(),
            );
            r.shader([shader, include_str!("handheld.wgsl")].concat());
        }
        #[cfg(not(feature = "handheld"))]
        r.shader(
            [
                shader,
                "@fragment fn label(o:Overlay)->@location(0) vec4f{return printLabel(o);}",
            ]
            .concat(),
        );
        let field = landscape::terrain(r);
        let [starter, arms] = rig::meshes(r);
        let arsenal = landscape::arsenal(r);
        let (kit, tree_ranges) = landscape::kit(r);
        self.scenery = landscape::scenery();
        self.sources = air::survey();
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
        let solid =
            r.pipeline(Pipeline::new(Role::Color, "project", &LAYOUT).fragment("paintSurvey"));
        let ink = r.pipeline(
            Pipeline::new(Role::Color, "expand", &LAYOUT)
                .fragment("stroke")
                .cull_back(),
        );
        let field_color =
            r.pipeline(Pipeline::new(Role::Color, "projectKit", &KIT_LAYOUT).fragment("paint"));
        let field_mask =
            r.pipeline(Pipeline::new(Role::Color, "projectKit", &KIT_LAYOUT).fragment("cutout"));
        let plants = r.pipeline(Pipeline::new(Role::Color, "grow", &KIT_LAYOUT).fragment("garden"));
        let fronds = r.pipeline(Pipeline::new(Role::Color, "grow", &KIT_LAYOUT).fragment("fronds"));
        let field_ink = r.pipeline(
            Pipeline::new(Role::Color, "expandKit", &KIT_LAYOUT)
                .fragment("outline")
                .cull_back(),
        );
        let shade = r.pipeline(
            Pipeline::new(Role::Color, "projectKit", &KIT_LAYOUT)
                .fragment("shadow")
                .blend(Blend::Alpha)
                .depth_write(false),
        );
        let sky = r.pipeline(Pipeline::new(Role::Color, "fullscreen", &UV).fragment("sky"));
        let sparks = r.pipeline(Pipeline::new(Role::Color, "sparks", &UV).fragment("fleck"));
        let air = r.pipeline(
            Pipeline::new(Role::Color, "plume", &UV)
                .fragment("vapor")
                .blend(Blend::Alpha)
                .depth_write(false),
        );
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
        let held = |g, ink, solid| {
            [
                Batch::new(ink, g).keys(0..1),
                Batch::new(solid, g).keys(0..1),
            ]
        };
        self.art = Some(Art {
            harbor: festival::register(r),
            sky: Batch::new(sky, screen).keys(0..1),
            ground: field,
            survey: solid,
            tree_ranges,
            props: kit
                .iter()
                .enumerate()
                .map(|(id, g)| {
                    if matches!(id,23 | 38 | 42..=47 | 90..=97)
                        || (landscape::DISTANT_TREE..landscape::DISTANT_TREE + 4).contains(&id)
                    {
                        [g.batch(plants), g.batch(fronds)]
                    } else {
                        [g.batch(field_color), g.batch(field_mask)]
                    }
                })
                .collect(),
            rims: kit.iter().map(|g| g.batch(field_ink)).collect(),
            shade: kit[30].batch(shade),
            arms: arms.batches(ink, solid),
            arsenal: std::iter::once(starter.batches(ink, solid))
                .chain(arsenal.into_iter().map(|g| held(g, field_ink, field_color)))
                .collect(),
            particles: Batch::new(sparks, shard),
            air: Batch::new(air, quad),
            overlay: Batch::new(overlay, quad),
            screen: Batch::new(hud, screen).keys(0..1),
        });
    }
    fn until(&self, _: exact_game_core::ViewId) -> Option<exact_game_core::Tick> {
        Some(exact_game_core::Tick(u64::MAX))
    }
    fn sync(&mut self, changes: &Changes<'_>, out: &mut Records<'_>) {
        if changes.starts_over() {
            self.camera = Default::default();
            self.motion = Default::default();
            self.arena = None;
        }
        for (owner, scene) in changes.of::<Scene>() {
            if let Some(scene) = scene {
                self.picture = scene.picture;
                let previous = self.arena.filter(|_| self.picture.smoothing != 0);
                self.motion.sync(previous, scene.arena);
                self.arena = scene.arena;
                self.state = scene.run;
                self.camera
                    .update(&self.state, changes.tick().0, scene.coop_epoch);
                self.team = scene.team;
                self.opening = scene.opening;
                if self.opening {
                    // Keep clear sky under the masthead. Leave the two
                    // couriers apart in landscape and centre the nearer
                    // one between the logo and Play on narrow screens.
                    let body = &mut self.state.runner.body;
                    body.x = -85.;
                    body.y = 213.;
                    body.z = 98. - (body.eye() - body.z);
                    body.roll = -0.024;
                    let [width, height] = scene.pixels;
                    let wide = ((width as f32 / height.max(1) as f32 - 0.85) / 0.85).clamp(0., 1.);
                    body.fov =
                        1.21 - 0.158 * wide - f32::from(self.state.runner.prefs.fov).to_radians();
                    self.state.yaw = -1.238 + 0.543 * wide;
                    self.state.pitch = -0.079;
                }
                crate::court::camera(&mut self.state);
                let [charge, surge, impact, _] = momentum(&self.state);
                self.state.body.fov += 0.035 * charge + 0.055 * surge - 0.047 * impact;
                if !self.opening {
                    let motion = f32::from(self.state.prefs.motion) / 100.;
                    if self.state.health > 0 {
                        self.state.body.fov += self.state.horde.concussion();
                    }
                    self.state.body.roll *= motion;
                    self.state.walk *= motion;
                    self.state.sway_x *= motion;
                    self.state.sway_y *= motion;
                    let cinema = crate::arena::ease(self.state.gate as f32, 0., 22.)
                        * (1. - crate::arena::ease(self.state.gate as f32, 303., 345.));
                    // Keep the gate framing independent of the chosen play lens.
                    self.state.body.fov = self.state.body.fov * (motion + cinema * (1. - motion))
                        + (1.166 - f32::from(self.state.runner.prefs.fov).to_radians()) * cinema;
                }
                if self.state.health == 0 && self.arena.is_none() {
                    if let Some(buddy) = self.team.as_ref().and_then(crate::Team::watch) {
                        fall::watch(&mut self.state, &buddy.runner);
                    } else {
                        fall::apply(&mut self.state);
                    }
                }
                self.plan(scene.pixels);
                self.overlay(scene.pixels);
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
                self.camera = Default::default();
                self.motion = Default::default();
                self.arena = None;
                self.slots = false;
            }
        }
    }
    fn frame(&mut self, at: &FrameAt, out: &mut FrameData<'_>) {
        let mut s = self.state;
        self.camera.shift(&mut s);
        let aspect = at.pixels[0] as f32 / at.pixels[1].max(1) as f32;
        self.motion.clock.sample(at.tick.0, at.phase);
        self.sample_practice(&mut s, aspect, at.phase);
        let p = s.body;
        let reachable = self.reachable;
        let [imprint, sweep] = s.horde.imprint();
        let params = [
            [p.x, p.y, s.yaw, s.pitch],
            [
                (s.time as f32 + fall::elapsed(&s)) / 60.,
                s.flash as f32,
                s.shots as f32,
                // Low six bits carry the counter, the next two the rank badge.
                (s.ammo + 64 * s.tier[s.weapon as usize]) as f32,
            ],
            [s.sway_x, s.sway_y, s.stride, s.walk],
            [
                s.reload as f32,
                s.inspect as f32,
                // Basin enemies phase in together. The Court has its own reveal.
                if s.in_court() || s.gate != 0 {
                    24.
                } else {
                    s.round_age.min(24) as f32
                },
                s.hit_age as f32,
            ],
            [p.eye(), p.roll, focal(&s), s.weapon as f32],
            [
                s.hurt as f32,
                p.speed(),
                // Zero triggers the solo blackout. Keep the arena visible during rescue.
                if s.health == 0
                    && (self.arena.is_some()
                        || self.team.as_ref().and_then(crate::Team::watch).is_some())
                {
                    -1.
                } else {
                    s.health as f32
                },
                self.team.as_ref().map_or(0., |t| (t.local + 1) as f32),
            ],
            [
                (s.paused || s.map || s.gate != 0 || s.choosing || s.health == 0) as u8 as f32,
                p.tether.is_some() as u8 as f32,
                reachable as u8 as f32,
                p.wet as u8 as f32,
            ],
            [
                s.gloves as f32,
                s.recovery as f32,
                s.gate as f32,
                (s.in_court() || s.gate >= 22) as u8 as f32,
            ],
            crate::powers::uniform(&s),
            momentum(&s),
            imprint,
            sweep,
            [
                self.picture.lighting.into(),
                self.picture.sky.into(),
                self.picture.ink_distance(),
                self.picture.textures.into(),
            ],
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
        out.write(1, HEADER as u64, &crate::grapple::palette(&s, POSES, pose));
        #[cfg(feature = "handheld")]
        if let Some(display) = &self.phone {
            // The pad can change between ticks, even on a paused screen.
            let pad = *display.lock().expect("display pad");
            let start = self.items.len();
            crate::hud::touch::compose(&s, aspect, reachable, self.opening, pad, &mut self.items);
            if let Some(view) = self.arena {
                crate::hud::arena(&s, aspect, view, &mut self.items);
            }
            let end = start + hud_slots(&s);
            assert!(self.items.len() <= end);
            self.bytes.truncate(start);
            self.bytes
                .extend(self.items[start..].iter().map(Item::packed));
            self.bytes.resize(end, [[0; 4]; 12]);
            self.items.truncate(start);
        }
        out.write(2, 0, self.bytes.as_flattened().as_flattened());
        if !self.cast.matrices.is_empty() {
            out.write(15, 0, &self.cast.matrices);
        }
    }
    fn draw(&self, _: Role, pass: &mut Pass<'_>) {
        let batches = if cfg!(target_arch = "wasm32") {
            match pass.name() {
                "color" => &self.batches[..self.world_end],
                "post.hud" => &self.batches[self.world_end..],
                _ => return,
            }
        } else {
            &self.batches[..]
        };
        for b in batches {
            pass.draw(b.clone());
        }
    }
    fn report(&self, _: &ViewMath, _: &mut Reported<'_>) {}
}

impl Ink {
    // Exact plans the draws before requesting uploads. Build the HUD here
    // so a small scoreboard never uploads a map-sized tail of blank quads.
    fn overlay(&mut self, pixels: [u32; 2]) {
        let mut s = self.state;
        self.camera.shift(&mut s);
        let p = s.body;
        let aspect = pixels[0] as f32 / pixels[1].max(1) as f32;
        let playing =
            !self.opening && s.health > 0 && !s.paused && !s.map && !s.choosing && s.gate == 0;
        // Prepare the index on the title view. The first live reticle
        // should only need a local query, even after visiting Build.
        if self.opening {
            world::prepare_grips();
        }
        let grip = if !playing {
            None
        } else if let Some(view) = self.arena {
            let p = view.game.players[view.slot].pawn;
            crate::crosswind::map::hook(p.eye(), p.aim()).map(|q| world::Grip {
                point: [q.x, q.y, q.z],
                assisted: true,
                riding: None,
            })
        } else {
            // A grapple starts at the simulated eye, even during a correction.
            self.state.grip()
        };
        let reachable = p.tether.is_some() || grip.is_some();
        self.reachable = reachable;
        let art = self.art.as_ref().unwrap();
        self.world_end = self.batches.len();
        if !self.opening {
            self.batches.push(art.screen.clone());
        }
        let items = &mut self.items;
        let start = items.len();
        #[cfg(feature = "handheld")]
        let phone = self.phone.is_some();
        #[cfg(not(feature = "handheld"))]
        let phone = false;
        let moving = !phone && self.motion.previous.is_some();
        if let Some(hit) = grip.filter(|g| g.assisted) {
            if moving {
                // Reserve the hint under the scoreboard even when its first
                // position lands exactly at the crosshair.
                self.motion.assist = Some((start, hit.point));
                items.push(Item::default());
            } else {
                crate::hud::assist(&s, aspect, hit.point, items);
            }
        }
        let end = if phone {
            items.len() + hud_slots(&s)
        } else {
            if let Some(view) = self.arena {
                if moving {
                    crate::hud::arena_panels(aspect, &view, items);
                    self.motion.hud = Some(items.len());
                } else {
                    crate::hud::arena(&s, aspect, view, items);
                }
            } else if !self.opening {
                crate::hud::with_team(&s, aspect, reachable, self.team.as_ref(), items);
            }
            // Three allies with five letters and two shapes each, plus
            // four rivals. Free-for-all needs at most seven markers.
            items.len() + if moving { 3 * (5 + 2) + 4 } else { 0 }
        };
        assert!(
            end <= SLOTS,
            "{end} instances; fix: raise SLOTS or reduce density"
        );
        append(&mut self.batches, &art.overlay, start, end);
        self.bytes.clear();
        self.bytes.extend(items.iter().map(Item::packed));
        if self.motion.hud.is_some() {
            self.bytes.resize(end, [[0; 4]; 12]);
        }
    }

    fn plan(&mut self, [width, height]: [u32; 2]) {
        let mut s = self.state;
        self.camera.shift(&mut s);
        let p = s.body;
        let aspect = width as f32 / height.max(1) as f32;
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
        if let Some(view) = self.arena {
            return self.festival(view, aspect);
        }
        let visible = view_test(&s, aspect);
        let court = s.in_court() || s.gate >= 22;
        self.screens.update(&s, aspect, court, &visible);
        let eye = p.eye();
        // Keep large silhouettes and their draw distances. At reduced
        // resolution the fine leaves cover less than a pixel sooner.
        let foliage = (f32::from(self.picture.scale) * 0.01).max(0.55);
        let ink = self.picture.ink_distance();
        for d in self.scenery {
            let i = d.item;
            // The sealed walls occlude the entire lower basin from the court.
            if court && d.distance < 1000. {
                continue;
            }
            let x = i.0[0] - p.x;
            let y = i.0[1] - p.y;
            let dist = x * x + y * y;
            let r = d.radius;
            // Keep the distant skyline at every setting and promote smaller
            // set dressing into the middle distance on Far and Ultra.
            let reach = if d.distance >= 1000. {
                d.distance
            } else {
                d.distance * [1., 1.48, 1.92][s.prefs.detail as usize]
            };
            if dist > reach * reach {
                continue;
            }
            if !visible(i, r) {
                continue;
            }
            if matches!(d.id, 118..=121) && !visibility::crossing(i, &visible) {
                continue;
            }
            // Keep local contact shadows and beams with moving endpoints.
            if dist > 66. * 66.
                && !matches!(d.id, 24 | 30 | 31 | 35 | 42..=47 | 55 | 80 | 88 | 90..=95 | 118..=121)
                && self.screens.hidden(x, y, i.0[2] - eye, r)
            {
                continue;
            }
            let id = match d.id {
                48..=50 if dist > 205. * 205. => 18,
                56 if dist > 265. * 265. => 26,
                45 if dist > 128. * 128. => 22,
                id => id,
            };
            let mut item = i;
            if matches!(id, 27 | 74) {
                item.0[9] = world::sway(i, s.time);
            }
            if !self.opening
                && reach < 1000.
                && dist > landscape::FADE_START.powi(2) * reach * reach
            {
                item = item.coverage(crate::arena::ease(
                    1. - dist.sqrt() / reach,
                    0.,
                    1. - landscape::FADE_START,
                ));
            }
            item.0[7] = id as f32;
            // The simplified batch still carries the original material ID.
            let bucket = if let Some(stone) = landscape::stone_span(id) {
                // Measure from the closest possible end. The structural mesh
                // takes over only after the last vine has faded completely.
                let distance = (dist.sqrt() - i.0[4]) / foliage;
                if distance >= 193. {
                    stone
                } else {
                    item.0[8] = -crate::arena::ease(distance, 140., 193.);
                    id
                }
            } else if matches!(id, 19 | 20) && dist > 148. * 148. {
                landscape::DISTANT_WALL + (id - 19)
            } else if id == 27 && dist > 123. * 123. {
                landscape::DISTANT_CRANE
            } else if id == 59 && dist > 66. * 66. {
                landscape::DISTANT_MAST
            } else if (landscape::WARD..landscape::WARD + landscape::FRONTAGES).contains(&id)
                && dist > 110. * 110.
            {
                landscape::DISTANT_WARD + (id - landscape::WARD)
            } else {
                id
            };
            sorted[bucket].push(item);
        }
        crate::court::fill(&s, sorted);
        for id in (61..=65).chain([128, 129]) {
            sorted[id].retain(|t| visible(*t, landscape::radius(id, t.placement().2)));
        }
        if !court {
            crate::meadow::fill(&p, s.prefs.detail, foliage, sorted);
            let time = (s.time as f32 + fall::elapsed(&s)) / 60.;
            landscape::swifts::fill(&s, time, &mut sorted[landscape::SWIFT], &visible);
        }
        for id in [24, 42, 43, 44, 45, 46, 47, 90, 91, 92, 93, 94, 95] {
            sorted[id].retain(|t| {
                let r = visibility::plant_radius(*t);
                let (x, y) = (t.0[0] - p.x, t.0[1] - p.y);
                let local_shadow = x * x + y * y <= 66. * 66. && !matches!(id, 42..=44 | 46);
                visible(*t, r) && (local_shadow || !self.screens.hidden(x, y, t.0[2] - eye, r))
            });
        }
        self.cast.gather(&s, sorted, &visible);
        for buddy in self.team.iter().flat_map(crate::Team::others) {
            courier::gather(&s, buddy, &mut self.cast, sorted, &visible);
        }
        crate::grapple::cable(&s, &mut sorted[31]);
        crate::enemies::draw_attacks(&s, sorted);
        crate::powers::draw(&s, sorted);
        reactions::draw(&s, &mut sorted[30]);
        // Fill depth first. Then the expensive cutouts (including the
        // reversed ink hulls) can skip pixels behind opaque surfaces.
        let masks = &mut self.masks;
        art.ground.draw(art.survey, &visible, batches);
        for (id, bucket) in sorted.iter().enumerate() {
            if (32..35).contains(&id) {
                continue;
            }
            let start = items.len();
            let mut rim_end = start;
            // Submit both passes over the same transform buffer. Near objects
            // occupy the prefix so distant scenery pays for paint only. Keep
            // the full enemy and Court strokes through the cinematics.
            if (90..=93).contains(&id) {
                // Keep the original roots for contact shadows even when the
                // canopy is off camera or an entire building stands in front.
                let crown = |t: &&Item| {
                    let (centre, radius) = visibility::canopy(**t);
                    visible(centre, radius)
                        && !self.screens.hidden(
                            centre.0[0] - p.x,
                            centre.0[1] - p.y,
                            centre.0[2] - eye,
                            radius,
                        )
                };
                let dist2 = |t: &Item| (t.0[0] - p.x).powi(2) + (t.0[1] - p.y).powi(2);
                let near = |t: &&Item| dist2(t) < (82. * foliage).powi(2);
                items.extend(bucket.iter().filter(near).filter(crown).map(|&t| {
                    let mut tree = t;
                    tree.0[9] = -crate::arena::ease(dist2(&t).sqrt() / foliage, 56., 82.);
                    tree
                }));
                let split = items.len();
                coverage::trees(
                    batches,
                    masks,
                    &art.props[id],
                    art.tree_ranges[id - 90],
                    items,
                    start,
                    s.eye(),
                );
                items.extend(bucket.iter().filter(|t| !near(t)).filter(crown));
                coverage::draw(
                    batches,
                    masks,
                    &art.props,
                    landscape::DISTANT_TREE + id - 90,
                    items,
                    split,
                    split,
                );
                continue;
            } else if matches!(id, 14..=22 | 24 | 26..=29 | 35..=37 | 39..=41 | 48..=54 | 56..=59 | 67..=87 | 98 | 102..=121 | 130..=134 | 136..=144 | 152..=155 | 159 | 160 | 162)
            {
                let near = |t: &&Item| {
                    let dx = t.0[0] - p.x;
                    let dy = t.0[1] - p.y;
                    dx * dx + dy * dy < ink * ink
                };
                items.extend(bucket.iter().filter(near));
                rim_end = items.len();
                append(masks, &art.rims[id], start, rim_end);
                items.extend(bucket.iter().filter(|t| !near(t)));
            } else {
                items.extend_from_slice(bucket);
                if matches!(id, 0..=13 | 60..=65 | 128..=129) || id >= landscape::COURIER {
                    append(masks, &art.rims[id], start, items.len());
                }
            }
            coverage::draw(batches, masks, &art.props, id, items, start, rim_end);
        }
        batches.append(masks);
        batches.push(art.sky.clone());
        let start = items.len();
        items.extend_from_slice(&self.cast.shadows);
        for id in [
            14, 22, 24, 45, 47, 51, 71, 72, 73, 75, 76, 77, 78, 79, 81, 82, 83, 84, 87, 90, 91, 92,
            93, 98, 59, 130, 131,
        ] {
            for t in &sorted[id] {
                let [x, y] = [t.0[0], t.0[1]];
                if s.prefs.shadows == 0 || s.distance([x, y]) > 65. {
                    continue;
                }
                if matches!(id, 59 | 130 | 131) {
                    // One print per assembly. The fragment coordinates carry
                    // all feet, including the separate stays on a weather mast.
                    let (w, d, shape) = match id {
                        59 => (2.56, 1.96, 10.),
                        131 => (4.56, 2.64, 11.),
                        _ => (3.38, 3.38, 4.),
                    };
                    let mut z = t.0[2];
                    let mut slope = [0.; 2];
                    if id == 59 && z < world::ground(x, y) {
                        z = world::ground(x, y);
                        slope = [
                            world::ground(x + 0.5, y) - world::ground(x - 0.5, y),
                            world::ground(x, y + 0.5) - world::ground(x, y - 0.5),
                        ];
                    }
                    items.push(
                        Item::place(
                            30,
                            [x, y, z + 0.025],
                            [w * t.0[4], d * t.0[5], 1.],
                            t.0[3],
                            shape,
                        )
                        .slope(slope[0], slope[1]),
                    );
                    continue;
                }
                let k = match id {
                    22 | 45 | 90..=93 => 4.,
                    71 | 77 | 82 => 9.,
                    72 | 75 | 76 | 79 | 81 | 87 | 98 => 5.1,
                    73 | 78 | 83 | 84 => 3.45,
                    47 | 51 => 2.4,
                    24 => 1.6,
                    14 => 2.,
                    _ => 1.1,
                } * t.0[4];
                if (71..=87).contains(&id) || id == 98 {
                    // A plinth can sit above a deck, a roof or a reservoir.
                    // Pin the shadow to the actual foot, never the valley below.
                    let base = t.0[2];
                    let z = world::water(x, y)
                        .filter(|h| (*h - base).abs() < 0.16)
                        .unwrap_or(base);
                    items.push(Item::place(
                        30,
                        [x, y, z + 0.039],
                        [k, k * 0.76, 1.],
                        t.0[3],
                        4.,
                    ));
                    continue;
                }
                if matches!(id, 45 | 90..=93) {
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
                let (floor, [sx, sy]) = if matches!(id, 24 | 51) {
                    (world::ground(x, y), t.grade())
                } else {
                    (world::floor(x, y), [0.; 2])
                };
                items
                    .push(Item::place(30, [x, y, floor + 0.035], [k, k, 1.], 0., 4.).slope(sx, sy));
            }
        }
        append(batches, &art.shade, start, items.len());
        let start = items.len();
        items.extend_from_slice(&self.cast.plumes);
        if !court {
            air::fill(&self.sources, [p.x, p.y, p.eye()], visible, items);
        }
        append(batches, &art.air, start, items.len());
        let start = items.len();
        let other = self
            .team
            .iter()
            .flat_map(crate::Team::others)
            .flat_map(|b| &b.runner.effects);
        for e in s.effects.iter().chain(other) {
            if e.age < 34 {
                items.push(Item([
                    e.pos[0],
                    e.pos[1],
                    e.pos[2],
                    e.age as f32,
                    e.kind as f32,
                    e.amount as f32,
                    e.element as f32,
                    0.,
                    0.,
                    0.,
                    0.,
                    0.,
                ]));
            }
        }
        append(batches, &art.particles, start, items.len());
        if !self.opening && (s.health > 0 || s.hurt < 36) {
            art.hands(batches, s.weapon, self.picture.ink);
        }
    }
}

#[cfg(test)]
fn arena_countdown_workload(detail: u8) -> (u32, u32) {
    entrance_cost(detail, [100u8, 0])
}

#[cfg(test)]
fn entrance_cost(detail: u8, picture: impl exact_game_core::Data) -> (u32, u32) {
    match_cost(detail, picture, vec![0u8])
}

#[cfg(test)]
fn match_cost(detail: u8, picture: impl exact_game_core::Data, lobby: Vec<u8>) -> (u32, u32) {
    use exact_game_core::{Settings, Sim, Size, View, ViewId};
    use exact_gpu_device::{Capabilities, Command, Handle, PresentTarget};
    let mut sim =
        Sim::new::<crate::TheGame>(crate::Args::default(), crate::SEED, crate::IDENTITY).unwrap();
    sim.send("arena", lobby).unwrap();
    sim.send("picture", picture).unwrap();
    let prefs = crate::preferences::Preferences {
        detail,
        ..Default::default()
    };
    sim.send("preferences", prefs).unwrap();
    let mut view = View::new(
        ViewId(1),
        Size {
            width: 1280.,
            height: 720.,
        },
        1.,
    );
    let mut renderer = Renderer::single(Capabilities::default(), 1, 1);
    register(&mut renderer);
    renderer.advance(&mut sim, &mut [&mut view], 1, &Settings::default());
    let frame = renderer.frame(
        &sim,
        &view,
        1.,
        PresentTarget::SharedTexture(Handle::new(1, 1)),
    );
    let quads: u32 = frame
        .commands
        .iter()
        .filter_map(|command| match command {
            Command::Draw(v, i) if v.end - v.start == 6 => Some(i.end - i.start),
            _ => None,
        })
        .sum();
    let tris = frame
        .commands
        .iter()
        .filter_map(|c| match c {
            Command::DrawIndexed(v, _, i) => Some((v.end - v.start) / 3 * (i.end - i.start)),
            _ => None,
        })
        .sum();
    (quads, tris)
}

#[test]
fn arena_submits_only_populated_hud_quads() {
    let (quads, _) = arena_countdown_workload(1);
    // Check both bounds so removing the overlay altogether cannot pass.
    assert!(
        (40..380).contains(&quads),
        "submitted {quads} countdown quads"
    );
}

#[test]
fn harbor_detail_changes_geometry_and_keeps_the_arena() {
    let [low, mid, full] = [0, 1, 2].map(|q| arena_countdown_workload(q).1);
    println!("arena triangles at low, medium, full {low} {mid} {full}");
    assert!(
        low > 100_000 && low < mid && mid < full && mid < 320_000 && full < 380_000,
        "low {low}, medium {mid}, full {full}"
    );
}

#[test]
fn player_only_ink_keeps_the_hud_and_saves_a_rig_pass() {
    let (labels, full) = arena_countdown_workload(1);
    let (lean_labels, lean) = entrance_cost(1, [100u8, 0, 2, 2, 0, 1, 1]);
    assert_eq!(labels, lean_labels);
    assert!(
        lean > 150_000 && lean + 45_000 < full,
        "lean {lean}, full {full}"
    );
    // A truncated option packet must not partially turn off outlines.
    assert_eq!(entrance_cost(1, [100u8, 0, 2, 2, 0, 1]), (labels, full));
}

#[test]
fn a_screened_player_costs_no_body_pass_but_keeps_a_visible_cable() {
    use crate::crosswind::{session, Match, Mode};
    use exact_game_core::math::Vec3;
    let cost = |y, tether| {
        let mut m = Match::new(Mode::Teams, 2).unwrap();
        m.players[0].pawn.pos = Vec3::new(0., -34., 0.);
        m.players[0].pawn.yaw = 0.;
        m.players[1].pawn.pos = Vec3::new(0., y, 0.);
        m.players[1].pawn.hook = tether;
        match_cost(1, crate::Picture::default(), session::join(1, 0, &m)).1
    };
    let behind = cost(-14., None);
    let open = cost(-32., None);
    let line = cost(-14., Some(Vec3::new(0., -30., 9.)));
    assert!(
        open > behind + 10_000 && line > behind && line < open,
        "open {open}, hidden {behind}, tether {line}"
    );
}
