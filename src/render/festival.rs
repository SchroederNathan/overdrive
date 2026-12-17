//! Crosswind uses a separate world draw. It shares the camera, pose buffer,
//! first-person rig, font, post pass and MSAA setup with the basin.
use super::*;
use crate::crosswind::{self as game, map};
use exact_game_core::math::Vec3;
const MESH: &[u8] = include_bytes!("../../assets/crosswind.bin");
const DISTANT: &[u8] = include_bytes!("../../assets/crosswind-far.bin");
const LIGHT: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/crosswind-shade"));

pub(super) struct Part {
    batch: Batch,
    fade: Option<(Batch, f32)>,
    distant: Option<(Batch, f32)>,
    sites: Vec<Item>,
    radius: f32,
}

pub(super) fn register(r: &mut Registrar<'_>) -> Vec<Part> {
    r.mip_texture(
        19,
        [128, 128],
        materials::reduce(128, include_bytes!("../../assets/crosswind.rgba")),
    );
    r.texture(20, [1536, 1536], LIGHT.to_vec());
    let (palette, indices) = include_bytes!("../../assets/crosswind-prints.idx").split_at(1024);
    let mut rgba = Vec::with_capacity(512 * 512 * 4);
    for &i in indices {
        let start = usize::from(i) * 4;
        rgba.extend_from_slice(&palette[start..start + 4]);
    }
    r.mip_texture(21, [512, 512], materials::reduce(512, &rgba));
    let layout = [VertexFormat::Uint32; 3];
    let pipeline =
        r.pipeline(Pipeline::new(Role::Color, "festival", &layout).fragment("porcelain"));
    let detail = r.pipeline(Pipeline::new(Role::Color, "festival", &layout).fragment("ornament"));
    let word = |b: &[u8]| u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
    let short = |b: &[u8]| i16::from_le_bytes(b[..2].try_into().unwrap()) as f32;
    let mut bytes = &MESH[8..];
    let mut parts = Vec::new();
    for _ in 0..word(&MESH[4..]) {
        let (n, m, k) = (word(bytes), word(&bytes[4..]), word(&bytes[8..]));
        let (verts, tail) = bytes[12..].split_at(n * 12);
        let (indices, tail) = tail.split_at(m * 4);
        let (copies, rest) = tail.split_at(k * 10);
        bytes = rest;
        let mut radius = 0_f32;
        for v in verts.chunks_exact(12) {
            let size = Vec3::new(short(v), short(&v[2..]), short(&v[4..])).length() / 128.;
            radius = radius.max(
                size + match v[6] {
                    12 => 44.,
                    16 => 24.,
                    _ => 0.65,
                },
            );
        }
        let sites = copies
            .chunks_exact(10)
            .map(|row| {
                let at = [short(row), short(&row[2..]), short(&row[4..])].map(|v| v / 128.);
                Item::place(
                    0,
                    at,
                    [short(&row[8..]) / 1024.; 3],
                    short(&row[6..]) / 8192.,
                    0.,
                )
            })
            .collect();
        let faces = indices.chunks_exact(4).map(|q| word(q) as u32).collect();
        let id = r.geometry(&layout, verts.to_vec(), Some(faces));
        // One fade radius per mesh, encoded alongside every vertex finish.
        // Solids stay on a separate pipeline with early depth rejection.
        let fade = (verts[7] != 0).then(|| (Batch::new(detail, id), f32::from(verts[7]) / 16.));
        parts.push(Part {
            batch: Batch::new(pipeline, id),
            fade,
            distant: None,
            sites,
            radius,
        });
    }
    // Every variant shares the base placements. Its first four little-endian
    // words identify the original part, switch distance, vertices and indices.
    let mut bytes = DISTANT;
    while !bytes.is_empty() {
        let (header, rest) = bytes.split_first_chunk::<8>().unwrap();
        let [slot, reach, n, m] = std::array::from_fn(|i| {
            usize::from(u16::from_le_bytes([header[i * 2], header[i * 2 + 1]]))
        });
        let (vertices, rest) = rest.split_at(12 * n);
        let (indices, tail) = rest.split_at(2 * m);
        let faces = indices
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&v| u32::from(u16::from_le_bytes(v)))
            .collect();
        let id = r.geometry(&layout, vertices.to_vec(), Some(faces));
        // The far model is always beyond the close-camera fade.
        parts[slot].distant = Some((Batch::new(pipeline, id), reach as f32));
        bytes = tail;
    }
    parts
}

// Colours follow the local side, even when the room assigns the Surf seats.
pub(crate) fn pigment(m: &game::Match, viewer: usize, slot: usize) -> u32 {
    if m.opponent(viewer, slot) {
        0xff4056
    } else {
        0x43f4ef
    }
}

fn v(p: Vec3) -> [f32; 3] {
    [p.x, p.y, p.z]
}

fn pickups(m: &game::Match, lines: &mut Vec<Item>) {
    for (j, [x, y, z]) in map::HEARTS.into_iter().enumerate() {
        let on = m.hearts[j] == 0;
        let time = m.tick as f32 / 60.;
        let color = if on { 0x69ffb2 } else { 0x42616e };
        for k in 0..16 {
            let circle = |k: usize| {
                let a = k as f32 * std::f32::consts::TAU / 16.;
                [x + 0.8 * a.cos(), y + 0.8 * a.sin(), z + 0.094]
            };
            lines.push(Item::line(circle(k), circle(k + 1), 0.045, color));
        }
        if on {
            let top = z + 1.27 + 0.14 * (time * 2.9 + x).sin();
            let (a, b) = (time * 1.7).sin_cos();
            lines.push(Item::line(
                [x, y, top - 0.43],
                [x, y, top + 0.43],
                0.23,
                color,
            ));
            lines.push(Item::line(
                [x - a * 0.43, y - b * 0.43, top],
                [x + a * 0.43, y + b * 0.43, top],
                0.23,
                color,
            ));
        }
    }
}

// Cull once for all phases. At the midpoint each endpoint is at most
// half the translation plus the arc swept by yaw and pitch away. Testing
// just the two endpoint views can miss scenery between them.
fn moving_view(
    s: &State,
    aspect: f32,
    prior: Option<game::Pawn>,
) -> (f32, impl Fn(Item, f32) -> bool) {
    let [x, y, z] = s.eye();
    let eye = Vec3::new(x, y, z);
    let (step, yaw, pitch) = prior.map_or((Vec3::ZERO, 0., 0.), |p| {
        (
            p.eye() - eye,
            cadence::turn(s.yaw, p.yaw) * 0.5,
            (p.pitch - s.pitch) * 0.5,
        )
    });
    let center = eye + step * 0.5;
    let sweep = step.length();
    let arc = yaw.abs() + pitch.abs();
    let test = frustum(
        s,
        aspect,
        [center.x, center.y, center.z],
        s.yaw + yaw,
        s.pitch + pitch,
    );
    (sweep, move |item: Item, r| {
        let mut radius = r + sweep * 0.5;
        if arc > 0. {
            let d = Vec3::new(item.0[0], item.0[1], item.0[2]) - center;
            radius += arc * d.length();
        }
        test(item, radius)
    })
}

#[test]
fn a_turn_keeps_the_middle_of_the_sweep_on_a_narrow_display() {
    let m = game::Match::new(game::Mode::Teams, 2).unwrap();
    let mut s = State {
        runner: m.players[0].runner(),
        ..State::default()
    };
    let mut old = m.players[0].pawn;
    s.yaw = 0.70;
    old.yaw = -0.70;
    s.pitch = 0.;
    old.pitch = 0.;
    let [x, y, z] = s.eye();
    let ahead = Item::place(0, [x, y + 15., z], [1.; 3], 0., 0.);
    let behind = Item::place(0, [x, y - 15., z], [1.; 3], 0., 0.);
    assert!(!view_test(&s, 0.5)(ahead, 0.1));
    let (_, test) = moving_view(&s, 0.5, Some(old));
    assert!(test(ahead, 0.1));
    assert!(!test(behind, 0.1));
}

impl Ink {
    pub(super) fn festival(&mut self, view: crate::ArenaView, aspect: f32) {
        let art = self.art.as_ref().unwrap();
        let s = self.state;
        let items = &mut self.items;
        let batches = &mut self.batches;
        let m = &view.game;
        let prior = self
            .motion
            .previous
            .as_ref()
            .map(|v| v.game.players[v.slot].pawn);
        let (sweep, visible) = moving_view(&s, aspect, prior);
        let sorted = &mut self.sorted;
        self.cast.clear();
        let eye = s.eye();
        self.screens.harbor(&s, aspect, sweep);
        let distance = [0.55, 1., f32::INFINITY][s.prefs.detail as usize];
        // The basin buckets are empty in Crosswind. Reuse one to gather
        // a distant batch without a sort, a second scan or a per-frame Vec.
        let far = &mut sorted[0];
        for part in &art.harbor {
            let start = items.len();
            let mut paint = &part.batch;
            for &site in &part.sites {
                let scale = site.0[4];
                if !visible(site, part.radius * scale) {
                    continue;
                }
                let x = site.0[0] - eye[0];
                let y = site.0[1] - eye[1];
                let z = site.0[2] - eye[2];
                let radius = part.radius * scale;
                if self.screens.hidden(x, y, z, radius) {
                    continue;
                }
                let d2 = x * x + y * y + z * z;
                // The ornament shader discards pixels only near the lens.
                // Use the opaque pass for the whole batch unless a visible
                // instance can overlap the fade zone during this sweep.
                if let Some((batch, fade)) = &part.fade {
                    if d2 <= (radius + fade + sweep).powi(2) {
                        paint = batch;
                        items.push(site);
                        continue;
                    }
                }
                if let Some((_, reach)) = &part.distant {
                    if d2 > (distance * reach * scale).powi(2) {
                        far.push(site);
                        continue;
                    }
                }
                items.push(site);
            }
            append(batches, paint, start, items.len());
            if let Some((batch, _)) = &part.distant {
                let start = items.len();
                items.append(far);
                append(batches, batch, start, items.len());
            }
        }
        for (i, p) in m.roster().iter().enumerate() {
            if !m.present(i) {
                continue;
            }
            let line = sorted[31].len();
            let shadow = self.cast.shadows.len();
            if i != view.slot && (p.active() || p.hurt < 36) {
                let buddy = crate::Buddy {
                    slot: i,
                    runner: p.runner(),
                    distance: 0.,
                    helping: false,
                    rescues_local: false,
                };
                let end = sorted[landscape::COURIER + i].len();
                // A tether can leave cover while its owner stays behind a wall.
                // Let gather_on solve those joints independently. Keep elevated
                // players when a contact shadow could land on a lower surface.
                let paint = |item: Item, radius| {
                    let movement = self.motion.previous.as_ref().map_or(0., |old| {
                        (old.game.players[i].pawn.pos - p.pawn.pos).length().min(1.)
                    });
                    if !visible(item, radius + movement) {
                        return false;
                    }
                    if s.prefs.shadows != 0 && p.pawn.pos.z > 0. {
                        return true;
                    }
                    // Enclose the full pose, stroke and ground contact through
                    // the whole display interval. The wall already guards the eye.
                    !self.screens.hidden(
                        item.0[0] - eye[0],
                        item.0[1] - eye[1],
                        item.0[2] - eye[2],
                        1.85 + movement,
                    )
                };
                courier::gather_on(&s, &buddy, &mut self.cast, sorted, &paint, surface);
                if let Some(item) = sorted[landscape::COURIER + i].get_mut(end) {
                    if p.active() {
                        item.0[10] = pigment(m, view.slot, i) as f32;
                    }
                    if p.shield > 0 {
                        item.0[9] = 2.;
                    }
                }
            }
            if p.flash < 5 && p.shots > 0 {
                let dir = p.pawn.aim();
                let eye = p.pawn.eye();
                let start = eye + dir * 0.5 - Vec3::Z * 0.20 + Vec3::new(dir.y, -dir.x, 0.) * 0.17;
                let fade = 1. - p.flash as f32 / 5.;
                sorted[31].push(Item::line(
                    v(start),
                    v(p.target),
                    if p.alt { 0.068 } else { 0.032 } * fade,
                    pigment(m, view.slot, i),
                ));
            }
            self.motion.ranges(
                i,
                [line, sorted[31].len()],
                [shadow, self.cast.shadows.len()],
            );
        }
        let lines = items.len();
        crate::grapple::cable(&s, &mut sorted[31]);
        pickups(m, &mut sorted[31]);
        for id in std::iter::once(31).chain(landscape::COURIER..landscape::COURIER + game::MAX) {
            let start = items.len();
            items.extend_from_slice(&sorted[id]);
            if id != 31 {
                if items.len() > start {
                    self.motion.figure(id - landscape::COURIER, start);
                }
                append(batches, &art.rims[id], start, items.len());
            }
            append(batches, &art.props[id][0], start, items.len());
        }
        batches.push(art.sky.clone());
        let start = items.len();
        self.motion.offsets(lines, start);
        items.extend_from_slice(&self.cast.shadows);
        append(batches, &art.shade, start, items.len());
        if s.health > 0 && m.winner.is_none() {
            art.hands(batches, s.weapon, self.picture.ink);
        }
    }
}

fn surface(x: f32, y: f32, z: f32, _: f32) -> (f32, [f32; 2]) {
    let mut height = 0.;
    let mut slope = 0.;
    for b in map::blocks() {
        let h = b.top(y);
        if h <= z && h > height && b.overlaps(Vec3::new(x, y, z), 0.) {
            height = h;
            slope = if b.ramp { -0.5 * y.signum() } else { 0. };
        }
    }
    (height, [0., slope])
}

#[test]
fn seven_remote_rigs_and_their_tethers_fit_in_one_palette() {
    let m = game::Match::new(game::Mode::Teams, game::MAX).unwrap();
    let s = State {
        runner: m.players[0].runner(),
        ..State::default()
    };
    let mut frame = cast::Frame::default();
    let mut sorted = vec![vec![]; landscape::COURIER + game::MAX];
    for slot in 1..game::MAX {
        let mut runner = m.players[slot].runner();
        runner.body.tether = Some([slot as f32, 0., 10.]);
        let buddy = crate::Buddy {
            slot,
            runner,
            distance: 0.,
            helping: false,
            rescues_local: false,
        };
        courier::gather_on(&s, &buddy, &mut frame, &mut sorted, &|_, _| true, surface);
        let bucket = &sorted[landscape::COURIER + slot];
        assert_eq!(bucket.len(), 1);
        assert_eq!(bucket[0].placement().0, landscape::COURIER_TAG + slot);
        assert_eq!(bucket[0].0[5], ((slot - 1) * courier::JOINTS * 3) as f32);
    }
    assert_eq!(sorted[31].len(), 7);
    assert_eq!(frame.matrices.len(), 7 * 48 * courier::JOINTS);
    assert!(frame.matrices.len() as u64 <= cast::BUDGET);
}
