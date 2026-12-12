//! One static mesh upload, one palette of camera-space joints per frame.
use crate::{Scene, State};
use exact_game_render_core::*;
use exact_gpu_device::{Stages, VertexFormat};

const LAYOUT: [VertexFormat; 3] = [VertexFormat::Float32x4; 3];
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

#[derive(Default)]
struct Ink {
    state: State,
    batches: Vec<Batch>,
}

pub fn register(renderer: &mut Renderer) {
    renderer.msaa(SampleCount::Four);
    renderer.add(Ink::default());
}

impl Producer for Ink {
    fn register(&mut self, r: &mut Registrar<'_>) {
        r.name("yellowjacket");
        r.look::<Scene>();
        r.deadline();
        r.frame_buffer(1, (HEADER + PALETTE) as u64, Stages::VertexFragment);
        r.shader(concat!(
            include_str!("ink.wgsl"),
            include_str!("effects.wgsl")
        ));
        let field = mesh(r, include_bytes!("../assets/yard.bin"));
        let arms = mesh(r, include_bytes!("../assets/arms.bin"));
        let disk = mesh(r, include_bytes!("../assets/target.bin"));
        let screen = r.geometry(
            &[VertexFormat::Float32x2],
            [-1.0_f32, -1., 3., -1., -1., 3.]
                .into_iter()
                .flat_map(f32::to_le_bytes)
                .collect(),
            None,
        );
        let chip = [-1_f32, 0., 0., 1., 1., 0., -1., 0., 1., 0., 0., -1.];
        let chips = r.geometry(
            &[VertexFormat::Float32x2],
            chip.repeat(18)
                .into_iter()
                .flat_map(f32::to_le_bytes)
                .collect(),
            None,
        );
        let sparks = r.pipeline(
            Pipeline::new(Role::Color, "sparks", &[VertexFormat::Float32x2]).fragment("fleck"),
        );
        let sky = r.pipeline(
            Pipeline::new(Role::Color, "fullscreen", &[VertexFormat::Float32x2]).fragment("sky"),
        );
        let solid = r.pipeline(Pipeline::new(Role::Color, "project", &LAYOUT).fragment("paint"));
        let ink = r.pipeline(Pipeline::new(Role::Color, "expand", &LAYOUT).fragment("outline"));
        let hud = r.pipeline(
            Pipeline::new(Role::Color, "foreground", &[VertexFormat::Float32x2])
                .fragment("hud")
                .blend(Blend::Alpha)
                .depth_write(false),
        );
        self.batches = vec![
            Batch::new(sky, screen).keys(0..1),
            Batch::new(solid, field).keys(0..1),
            Batch::new(ink, disk).keys(1..4),
            Batch::new(solid, disk).keys(1..4),
            Batch::new(sparks, chips).keys(1..4),
            Batch::new(ink, arms).keys(0..1),
            Batch::new(solid, arms).keys(0..1),
            Batch::new(hud, screen).keys(0..1),
        ];
    }

    fn until(&self, _: exact_game_core::ViewId) -> Option<exact_game_core::Tick> {
        // Breathing and hovering continue even if an idle frame settles between two ticks.
        Some(exact_game_core::Tick(u64::MAX))
    }

    fn sync(&mut self, changes: &Changes<'_>, out: &mut Records<'_>) {
        for (owner, scene) in changes.of::<Scene>() {
            if let Some(scene) = scene {
                self.state = scene.0;
                for i in 0..4 {
                    out.set(
                        owner,
                        i,
                        Draw::new(i.into()).words([i.saturating_sub(1), 0]),
                    );
                }
            } else {
                for i in 0..4 {
                    out.remove(owner, i);
                }
            }
        }
    }

    fn frame(&mut self, _: &FrameAt, out: &mut FrameData<'_>) {
        let s = self.state;
        let mut params = [[0_f32; 4]; 8];
        params[0] = [s.body.x, s.body.y, s.yaw, s.pitch];
        params[1] = [
            s.time as f32 / 60.,
            s.flash as f32,
            s.shots as f32,
            s.ammo as f32,
        ];
        params[2] = [s.sway_x, s.sway_y, s.stride, s.walk];
        params[3] = [
            s.reload as f32,
            s.inspect as f32,
            s.hits as f32,
            s.hit_age as f32,
        ];
        for (i, [x, y, z]) in s.effects.iter().map(|e| e.pos).take(3).enumerate() {
            params[4 + i] = [x, y, z, s.effects[i].age as f32];
        }
        params[7][0] = s.gloves as f32;
        params[7][1] = s.recovery as f32;
        let mut header = [0_u8; HEADER];
        for (word, value) in header
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(params.into_iter().flatten())
        {
            word.copy_from_slice(&value.to_le_bytes());
        }
        // Frame zero is the rest pose. Clip positions are one-based except for flash age.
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
    }
    fn draw(&self, _: Role, pass: &mut Pass<'_>) {
        for batch in &self.batches {
            pass.draw(batch.clone());
        }
    }
    fn report(&self, _: &ViewMath, _: &mut Reported<'_>) {}
}
