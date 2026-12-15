//! Read-only native replay. No invitation, tickets or network metadata are kept.
//! The header and last digest make a bad build, truncation or missing tick visible.
use super::*;
use crate::{coop::ACTIONS, Args, TheGame, IDENTITY};
use exact_game_core::{
    Game, Inbound, InputEvent, InputKind, Present, Read, Registration, Settings, Tick, ViewTick,
};
use exact_game_net::Seats;

const MAGIC: &[u8; 8] = b"OVSDUO02";
const HEADER: usize = 25;
pub struct Tape {
    bytes: Vec<u8>,
    seed: u32,
    pub entry: u32,
    seats: Seats,
}

impl Tape {
    pub fn new(seed: u32, entry: u32, seats: Seats) -> Self {
        let mut bytes = MAGIC.to_vec();
        bytes.extend(IDENTITY.logic.to_le_bytes());
        bytes.extend(seed.to_le_bytes());
        bytes.extend(entry.to_le_bytes());
        bytes.push(seats.count() as u8);
        Self {
            bytes,
            seed,
            entry,
            seats,
        }
    }
    pub fn push(&mut self, frame: &Frame) {
        assert_eq!(frame.players.len(), self.seats.count());
        self.bytes.extend(data::encode(frame));
    }
    pub fn finish(mut self, last: &Squad) -> Vec<u8> {
        self.bytes.extend(digest(last).to_le_bytes());
        self.bytes
    }
    pub fn len(&self) -> usize {
        (self.bytes.len() - HEADER) / self.seats.frame_bytes()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn read(mut bytes: Vec<u8>) -> Result<Self, String> {
        const BAD: &str =
            "invalid co-op recording; fix: supply a complete .duo recorded by this build";
        if bytes.len() < HEADER + 8
            || &bytes[..8] != MAGIC
            || bytes[8..16] != IDENTITY.logic.to_le_bytes()
        {
            return Err(BAD.into());
        }
        let end = bytes.len() - 8;
        let hash = bytes[end..].try_into().map(u64::from_le_bytes).unwrap();
        bytes.truncate(end);
        let word = |i: usize| u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap());
        let (seed, entry) = (word(16), word(20));
        let seats = Seats::new(usize::from(bytes[24])).map_err(|_| BAD)?;
        let mut run = Squad::new(seed, entry, seats);
        let frames = bytes[HEADER..].chunks_exact(seats.frame_bytes());
        if !frames.remainder().is_empty() {
            return Err(BAD.into());
        }
        for (i, raw) in frames.enumerate() {
            let f = data::decode::<Frame>(raw).map_err(|_| BAD)?;
            if f.tick as usize != i + 1
                || f.players.len() != seats.count()
                || f.players.iter().any(|p| {
                    let c = p.controls;
                    (c.held | c.pressed) & !ACTIONS != 0 || c.movement.contains(&i8::MIN)
                })
            {
                return Err(BAD.into());
            }
            run.step(f.controls());
        }
        if digest(&run) != hash {
            return Err(BAD.into());
        }
        Ok(Self {
            bytes,
            seed,
            entry,
            seats,
        })
    }
    pub fn event(&self, index: usize, slot: u8) -> Result<InputEvent, String> {
        if index >= self.len() || usize::from(slot) >= self.seats.count() {
            return Err(
                "recording range; fix: select an existing frame and a seat in this recording"
                    .into(),
            );
        }
        let width = self.seats.frame_bytes();
        let start = HEADER + index * width;
        let mut payload = Vec::with_capacity(5 + width);
        payload.push(slot);
        payload.extend(self.seed.to_le_bytes());
        payload.extend(&self.bytes[start..start + width]);
        Ok(InputEvent {
            at: Tick(index as u64),
            player: Player(0),
            kind: InputKind::Message(Inbound {
                topic: "replay".into(),
                payload,
            }),
        })
    }
}

/// A separate entry point ensures no replay inputs can reach a live game.
pub struct Playback;
impl Game for Playback {
    type Args = Args;
    fn registration() -> Registration {
        TheGame::registration()
    }
    fn setup(w: &mut World, args: &Args) {
        TheGame::setup(w, args)
    }
    fn tick(w: &mut World, input: &Input, args: &Args) {
        let Some(msg) = input
            .messages()
            .iter()
            .find(|m| m.topic == "replay" && m.payload.len() >= 5)
        else {
            return;
        };
        let b = &msg.payload;
        let slot = b[0];
        let seed = u32::from_le_bytes(b[1..5].try_into().unwrap());
        let Ok(f) = data::decode::<Frame>(&b[5..]) else {
            return;
        };
        let Ok(seats) = Seats::new(f.players.len()) else {
            return;
        };
        let Ok(prediction) = Prediction::new(seats, Player(slot), f.tick, ACTIONS) else {
            return;
        };
        let old = *w.resource::<State>();
        let mut run = w
            .resource::<Online>()
            .confirmed()
            .copied()
            .unwrap_or_else(|| Squad::new(seed, args.entry, seats));
        if run.seats() != seats {
            return;
        }
        run.step(f.controls());
        let view = run.view(usize::from(slot));
        let shot = view.shots > old.shots && view.flash == 0;
        *w.resource_mut::<State>() = view;
        w.resource_mut::<Online>().client = Some(Client {
            slot,
            epoch: 1,
            prediction,
            live: run,
            confirmed: run,
            stalled: false,
            deferred: Controls::default(),
        });
        crate::mix(
            w,
            old.time,
            old.reload,
            shot && view.weapon == 0,
            shot && view.hit_age == 0,
        );
    }
    fn present(w: &Read, p: &mut Present, s: &Settings) {
        TheGame::present(w, p, s)
    }
    fn view(w: &Read, v: &mut ViewTick) {
        TheGame::view(w, v)
    }
}

#[test]
fn all_cameras_replay_the_same_frames_and_refuse_a_damaged_recording() {
    for seats in [Seats::Two, Seats::Three, Seats::Four] {
        use exact_game_core::Sim;
        let mut run = Squad::new(31, 3, seats);
        let mut tape = Tape::new(31, 3, seats);
        for tick in 1..=210 {
            let mut frame = Frame {
                tick,
                ..Frame::default()
            };
            for i in 0..seats.count() {
                let mut sample = exact_game_net::Sample {
                    sequence: tick,
                    ..Default::default()
                };
                sample.controls.movement[1] = 124 + i as i8;
                frame.players.push(sample).unwrap();
            }
            run.step(frame.controls());
            tape.push(&frame);
        }
        let mut bytes = tape.finish(&run);
        let tape = Tape::read(bytes.clone()).unwrap();
        assert!(tape.event(0, seats.count() as u8).is_err());
        for slot in 0..seats.count() as u8 {
            let mut sim = Sim::new::<Playback>(
                Args {
                    entry: tape.entry,
                    ..Args::default()
                },
                crate::SEED,
                IDENTITY,
            )
            .unwrap();
            for i in 0..tape.len() {
                sim.input(tape.event(i, slot).unwrap()).unwrap();
                sim.step(1);
            }
            assert_eq!(*sim.world().resource::<State>(), run.view(slot as usize));
            assert_eq!(sim.world().resource::<Online>().confirmed(), Some(&run));
        }
        let mut invalid = bytes.clone();
        invalid[24] = 5;
        assert!(Tape::read(invalid).is_err());
        bytes[HEADER + seats.frame_bytes()] = 23;
        assert!(Tape::read(bytes).is_err());
    }
}
