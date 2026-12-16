//! Smooth only the displacement introduced when late commands change the
//! predicted tick. This history lives in the renderer, outside saves and replay.
use crate::{world, State};
use exact_game_core::math::Vec3;

#[derive(Default)]
pub(super) struct Camera(Option<Last>);

struct Last {
    epoch: u32,
    tick: u64,
    time: u32,
    position: Vec3,
    offset: Vec3,
}

impl Camera {
    pub(super) fn update(&mut self, s: &State, tick: u64, epoch: Option<u32>) {
        let previous = self.0.take();
        let Some(epoch) = epoch else { return };
        if s.gate != 0 || s.health == 0 || s.map || s.choosing || s.paused {
            return;
        }
        let p = s.body;
        let position = Vec3::new(p.x, p.y, p.z);
        let next = self.0.insert(Last {
            epoch,
            tick,
            time: s.time,
            position,
            offset: Vec3::default(),
        });
        let Some(last) = previous.filter(|l| l.epoch == epoch) else {
            return;
        };
        let Some(dt) = tick.checked_sub(last.tick).filter(|&d| d <= 6) else {
            return;
        };
        // Never carry even a small residual across a teleport or respawn.
        let displacement = position - last.position;
        if displacement.length() > 2.5 {
            return;
        }
        // Repeating the current presentation (including a resize while the
        // command window is full) must not extrapolate another stride.
        if position == last.position && s.time == last.time {
            next.offset = last.offset;
            return;
        }
        let mut offset = last.offset;
        if dt > 0 && s.time.wrapping_sub(last.time) != dt as u32 {
            // A missing command advances the predicted world twice. A merged
            // acknowledgment can then move it back. Keep one local stride
            // per elapsed tick and ease only the difference toward the truth.
            let velocity = Vec3::new(p.vx, p.vy, p.vz);
            let error = velocity * (dt as f32 / 60.) - displacement;
            if error.length() > 0.025 * dt as f32 {
                offset += error;
            }
        }
        let distance = offset.length();
        if !(0.001..=2.5).contains(&distance) {
            return;
        }
        // Pay down sub-step errors quickly. Cap larger shifts below walking
        // speed so a forward run never turns into a backward camera step.
        let mut remaining = distance;
        for _ in 0..dt {
            remaining -= (remaining * 0.25).min(0.04);
        }
        if remaining < 0.001 {
            return;
        }
        offset *= remaining / distance;
        let eye = s.eye();
        let shown = [eye[0] + offset.x, eye[1] + offset.y, eye[2] + offset.z];
        if !world::clear(eye, shown) || !world::clear_at(eye, shown, s.time) {
            return;
        }
        next.offset = offset;
    }

    // Shift only the copy used for projection, culling and GPU uploads.
    pub(super) fn shift(&self, s: &mut State) {
        let Some(Last { offset, .. }) = &self.0 else {
            return;
        };
        s.body.x += offset.x;
        s.body.y += offset.y;
        s.body.z += offset.z;
    }

    #[cfg(test)]
    fn apply(&mut self, s: &mut State, tick: u64, epoch: Option<u32>) {
        self.update(s, tick, epoch);
        self.shift(s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coop::{Squad, ACTIONS};
    use exact_game_core::{data, Player};
    use exact_game_net::{Controls, Prediction, Room, Seats};

    fn above_basin() -> State {
        let mut state = State::run(5, 2);
        state.time = 24;
        state.body.z += 90.;
        state
    }

    #[test]
    fn waiting_for_input_does_not_move_the_camera() {
        let mut camera = Camera::default();
        let mut state = above_basin();
        state.body.vy = 8.;
        let eye = state.eye();
        for tick in 1..=10 {
            camera.apply(&mut state, tick, Some(1));
            assert_eq!(state.eye(), eye);
        }
    }

    #[test]
    fn a_small_correction_settles_before_the_end_of_a_short_walk() {
        let mut camera = Camera::default();
        let mut raw = above_basin();
        camera.apply(&mut raw, 0, Some(1));
        raw.time -= 3;
        raw.body.y -= 0.16;
        for tick in 1..=20 {
            let mut shown = raw;
            camera.apply(&mut shown, tick, Some(1));
            if tick == 1 {
                assert!(shown.body.y > raw.body.y + 0.1);
            }
            if tick == 20 {
                assert_eq!(shown.eye(), raw.eye());
            }
            raw.body.y += 0.09;
            raw.time += 1;
        }
    }

    #[test]
    fn correction_converges_without_filtering_look_or_repeating_a_tick() {
        let mut camera = Camera::default();
        let mut raw = above_basin();
        camera.apply(&mut raw, 12, Some(1));
        raw.time -= 5;
        raw.body.y -= 0.5;
        let mut previous = 0.5;
        for tick in 13..62 {
            raw.yaw += 0.025;
            raw.pitch -= 0.01;
            let mut draw = raw;
            camera.apply(&mut draw, tick, Some(1));
            assert_eq!((draw.yaw, draw.pitch), (raw.yaw, raw.pitch));
            let delta = draw.body.y - raw.body.y;
            assert!((0.0..=previous).contains(&delta));
            if tick == 13 {
                assert!((delta - 0.46).abs() < 0.001);
            }
            let mut resize = raw;
            camera.apply(&mut resize, tick, Some(1));
            assert_eq!(draw.eye(), resize.eye());
            previous = delta;
            raw.time += 1;
        }
        assert_eq!(previous, 0.);
    }

    #[test]
    fn never_carry_an_offset_across_a_cut_or_into_solid_ground() {
        for case in 0..11 {
            let mut camera = Camera::default();
            let mut raw = above_basin();
            if case == 10 {
                raw.body.z = world::ground(raw.body.x, raw.body.y) - raw.body.height - 0.3;
            }
            camera.apply(&mut raw, 27, Some(1));
            raw.time -= 6;
            raw.body.z += 0.7;
            let mut draw = raw;
            camera.apply(&mut draw, 28, Some(1));
            if case == 10 {
                assert_eq!(draw.eye(), raw.eye());
                continue;
            }
            assert_ne!(draw.eye(), raw.eye());
            raw.time += 1;
            let mut epoch = Some(1);
            let mut tick = 29;
            match case {
                0 => epoch = Some(2),
                1 => epoch = None,
                2 => raw.gate = 1,
                3 => raw.health = 0,
                4 => raw.paused = true,
                5 => raw.map = true,
                6 => raw.choosing = true,
                7 => tick = 36,
                8 => tick = 25,
                _ => raw.body.x += 10.,
            }
            draw = raw;
            camera.apply(&mut draw, tick, epoch);
            assert_eq!(
                draw.eye(),
                raw.eye(),
                "retained camera offset for case {case}"
            );
        }
    }

    #[test]
    fn guest_frame_upload_uses_corrected_camera_and_keeps_the_predicted_simulation() {
        use crate::{online, Args, TheGame, IDENTITY, SEED};
        use exact_game_core::{InputEvent, InputKind, Settings, Sim, Size, View, ViewId};
        use exact_game_net::Sample;
        use exact_game_render_core::Renderer;
        use exact_gpu_device::{Capabilities, Command, Handle, PresentTarget};

        let mut sim = Sim::new::<TheGame>(Args::default(), SEED, IDENTITY).unwrap();
        let mut view = View::new(
            ViewId(1),
            Size {
                width: 640.,
                height: 360.,
            },
            1.,
        );
        let mut renderer = Renderer::single(Capabilities::default(), 1, 1);
        crate::render::register(&mut renderer);
        let mut host = Squad::new(97, 2, Seats::Two);
        let mut room = Room::new(Seats::Two, 0, ACTIONS);
        sim.send("duo", online::snapshot(1, 1, 0, &host)).unwrap();
        sim.input(InputEvent {
            at: sim.tick(),
            player: Player(0),
            kind: InputKind::Axis("move".into(), [0., 1.]),
        })
        .unwrap();
        let mut held = Vec::new();
        let mut previous = None;
        let mut corrected = false;
        for sequence in 1..=32 {
            renderer.advance(&mut sim, &mut [&mut view], 1, &Settings::default());
            let hash = sim.hash();
            let target = PresentTarget::SharedTexture(Handle::new(1, 1));
            let frame = renderer.frame(&sim, &view, 1., target);
            let start = frame
                .commands
                .iter()
                .find_map(|c| match c {
                    Command::WriteBuffer {
                        offset: 0, bytes, ..
                    } if bytes.length as usize == super::super::HEADER => {
                        Some(bytes.offset as usize)
                    }
                    _ => None,
                })
                .unwrap();
            let word = |i: usize| {
                f32::from_le_bytes(
                    frame.bytes[start + i * 4..start + i * 4 + 4]
                        .try_into()
                        .unwrap(),
                )
            };
            let raw = *sim.world().resource::<State>();
            assert_eq!((word(2), word(3)), (raw.yaw, raw.pitch));
            assert_eq!(sim.hash(), hash);
            let horizontal = |x, y| x * raw.yaw.sin() + y * raw.yaw.cos();
            let at = horizontal(raw.body.x, raw.body.y);
            let drawn = horizontal(word(0), word(1));
            if let Some((last, shown)) = previous {
                if at < last - 0.1 {
                    corrected = true;
                    assert!(drawn > shown, "guest reversed at tick {sequence}");
                }
            }
            previous = Some((at, drawn));
            let sample = Sample {
                sequence,
                controls: Controls {
                    movement: [0, 127],
                    ..Default::default()
                },
            };
            held.push(data::encode(&sample));
            if !(16..24).contains(&sequence) {
                for packet in held.drain(..) {
                    room.receive(Player(1), &packet).unwrap();
                }
            }
            let frame = room.step().unwrap();
            host.step(frame.controls());
            sim.send("duo", online::frame(1, &frame, &host)).unwrap();
        }
        assert!(corrected, "must exercise a backward reconciliation");
    }

    // Walk straight ahead. Every 48 ticks one input is delayed and the reliable
    // stream delivers the following inputs with it. Confirmed movement can go
    // backward for a frame while the camera should keep going forward.
    fn walk(slot: u8, delay: u32, stride: u32) -> (usize, f32, f32) {
        let seats = Seats::Two;
        let mut host = Squad::new(97, 2, seats);
        let mut confirmed = host;
        let mut predicted = host;
        let mut client = Prediction::new(seats, Player(slot), 0, ACTIONS).unwrap();
        let mut room = Room::new(seats, 0, ACTIONS);
        let mut up = std::collections::VecDeque::new();
        let mut down = std::collections::VecDeque::new();
        let mut camera = Camera::default();
        let mut last = host.view(usize::from(slot));
        let mut reversed = 0;
        let mut raw_back = 0.0f32;
        let mut visible_back = 0.0f32;
        let mut raw = last;
        for t in 0..420 {
            if down.len() >= 2 {
                client
                    .reconcile(
                        &mut confirmed,
                        &mut predicted,
                        &[down.pop_front().unwrap()],
                        Squad::step,
                        |s| *s,
                    )
                    .unwrap();
            }
            let input = Controls {
                movement: [0, 127],
                ..Controls::default()
            };
            let packet = client.push(input).unwrap();
            predicted.step(client.latest().unwrap());
            let due = t + 2 + if t % 48 == 21 { delay } else { 0 };
            up.push_back((due, data::encode(&packet)));
            while let Some((_, bytes)) = up.pop_front_if(|(at, _)| *at <= t) {
                room.receive(Player(slot), &bytes).unwrap();
            }
            let frame = room.step().unwrap();
            host.step(frame.controls());
            down.push_back(frame);
            if t % stride != 0 {
                continue;
            }
            let current = predicted.view(usize::from(slot));
            let mut draw = current;
            camera.apply(&mut draw, u64::from(t), Some(1));
            if delay == 0 {
                assert_eq!(
                    draw.eye(),
                    current.eye(),
                    "steady play must be immediate at {t}"
                )
            }
            assert_eq!((draw.yaw, draw.pitch), (current.yaw, current.pitch));
            let reverse = |a: &State, b: &State| {
                let p = a.body;
                let q = b.body;
                ((p.x - q.x) * p.vx + (p.y - q.y) * p.vy) / p.speed().max(0.1)
            };
            if t > 16 && raw.body.speed() > 1.0 {
                let before = reverse(&raw, &current);
                raw_back = raw_back.max(before);
                if before > 0.015 {
                    reversed += 1;
                }
                visible_back = visible_back.max(reverse(&last, &draw));
            }
            raw = current;
            last = draw;
        }
        (reversed, raw_back, visible_back)
    }

    #[test]
    fn burst_acknowledgments_do_not_pull_either_camera_backward() {
        for slot in [1, 0] {
            for stride in [1, 2] {
                for delay in [0, 4, 6, 12, 20] {
                    let (reversals, raw, shown) = walk(slot, delay, stride);
                    println!("slot={slot} stride={stride} delay={delay} reversals={reversals} raw={raw:.3} shown={shown:.3}");
                    if delay >= 6 {
                        assert!(raw > 0.1, "fixture did not exercise a correction");
                    }
                    assert!(shown<0.015,"backward camera step of {shown:.3}m at slot {slot}, stride {stride}, delay {delay}");
                }
            }
        }
    }
}
