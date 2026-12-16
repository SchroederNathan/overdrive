//! The client and dedicated server speak the same binary protocol. A checkpoint
//! travels only on join or recovery. All ordinary updates contain inputs.
#[cfg(not(target_arch = "wasm32"))]
pub mod replay;
use crate::{coop::Squad, State};
use exact_game_core::{
    data::{self, Seq},
    Data, Input, Player, Publication, World,
};
use exact_game_net::{Controls, Frame, Prediction, WINDOW};

pub const SNAPSHOT: u8 = 1;
pub const FRAME: u8 = 2;
pub const INPUT: u8 = 3;
pub const SYNC: u8 = 4;
pub const DIGEST_PERIOD: u32 = 120;
pub const CHECKPOINT_LIMIT: usize = 32768;
pub const RECEIVE: Publication<Seq<u8, CHECKPOINT_LIMIT>> = Publication::named("duo");
pub const SEND: Publication<Seq<u8, 31>> = Publication::named("command");

/// Every connection starts in an epoch. The epoch changes for all peers on
/// resume so a command in transit cannot be mistaken for a new one.
pub fn unpack(packet: &[u8]) -> Option<(u32, &[u8])> {
    let epoch = u32::from_le_bytes(packet.get(1..5)?.try_into().ok()?);
    Some((epoch, &packet[5..]))
}

pub(crate) fn packet(kind: u8, epoch: u32, bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(5 + bytes.len());
    out.push(kind);
    out.extend_from_slice(&epoch.to_le_bytes());
    out.extend_from_slice(bytes);
    out
}

pub fn snapshot(epoch: u32, slot: u8, tick: u32, run: &Squad) -> Vec<u8> {
    let mut out = packet(SNAPSHOT, epoch, &[slot]);
    out.extend_from_slice(&tick.to_le_bytes());
    let bytes = data::encode(run);
    out.extend_from_slice(&data::fnv1a(&bytes).to_le_bytes());
    out.extend_from_slice(&bytes);
    out
}

pub fn frame(epoch: u32, frame: &Frame, run: &Squad) -> Vec<u8> {
    let mut out = packet(FRAME, epoch, &data::encode(frame));
    if frame.tick.is_multiple_of(DIGEST_PERIOD) {
        out.extend_from_slice(&digest(run).to_le_bytes());
    }
    out
}

/// A determinism check only. The server never takes game state from clients.
pub fn digest(run: &Squad) -> u64 {
    data::fnv1a(&data::encode(run))
}

#[derive(Clone, Copy, Debug, PartialEq, Data)]
struct Client {
    epoch: u32,
    slot: u8,
    prediction: Prediction,
    confirmed: Squad,
    live: Squad,
    stalled: bool,
    deferred: Controls,
}

impl Client {
    fn join(epoch: u32, payload: &[u8]) -> Option<Self> {
        if payload.len() > CHECKPOINT_LIMIT - 5 {
            return None;
        }
        let &slot = payload.first()?;
        let tick = u32::from_le_bytes(payload.get(1..5)?.try_into().ok()?);
        let checksum = u64::from_le_bytes(payload.get(5..13)?.try_into().ok()?);
        let bytes = &payload[13..];
        if checksum != data::fnv1a(bytes) {
            return None;
        }
        let confirmed = data::decode::<Squad>(bytes).ok()?;
        let prediction =
            Prediction::new(confirmed.seats(), Player(slot), tick, crate::coop::ACTIONS).ok()?;
        Some(Self {
            epoch,
            slot,
            prediction,
            confirmed,
            live: confirmed,
            stalled: false,
            deferred: Controls::default(),
        })
    }

    fn advance(&mut self, batch: &[Frame], expected: Option<u64>) -> Result<(), ()> {
        let check = expected.map(|hash| (hash, self.live));
        self.prediction
            .reconcile(
                &mut self.confirmed,
                &mut self.live,
                batch,
                Squad::step,
                |d| *d,
            )
            .map_err(|_| ())?;
        if let Some((hash, previous)) = check {
            if digest(&self.confirmed) != hash {
                // Keep the cameras on the last known presentation until
                // the host replaces this stream with a verified checkpoint.
                self.live = previous;
                return Err(());
            }
        }
        Ok(())
    }

    fn predict(&mut self, mut input: Controls) -> Option<Vec<u8>> {
        input.pressed |= self.deferred.pressed;
        for (v, previous) in input.look.iter_mut().zip(self.deferred.look) {
            *v = v.saturating_add(previous);
        }
        if self.prediction.pending().len() == WINDOW {
            self.deferred = input;
            return None;
        }
        self.deferred = Controls::default();
        let sample = self.prediction.push(input).ok()?;
        self.live.step(self.prediction.latest()?);
        Some(packet(INPUT, self.epoch, &data::encode(&sample)))
    }
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Data)]
pub struct Online {
    client: Option<Client>,
}

impl Online {
    pub(crate) fn camera_epoch(&self) -> Option<u32> {
        self.client.as_ref().filter(|c| !c.stalled).map(|c| c.epoch)
    }
    pub fn confirmed(&self) -> Option<&Squad> {
        self.client
            .as_ref()
            .filter(|c| !c.stalled)
            .map(|c| &c.confirmed)
    }
    pub fn live(&self) -> Option<(&Squad, usize)> {
        self.client.as_ref().map(|c| (&c.live, c.slot as usize))
    }
    pub fn tick(&self) -> Option<u32> {
        self.client
            .as_ref()
            .filter(|c| !c.stalled)
            .map(|c| c.prediction.tick())
    }

    // One rewind per batch, including when several WebSocket frames arrive
    // before the game gets its next input tick. Only a digest ends a batch early.
    fn receive(&mut self, input: &Input) -> Result<(), ()> {
        let mut frames = [Frame::default(); 64];
        let mut n = 0;
        for msg in input.messages().iter().filter(|m| m.topic == "duo") {
            let bytes = msg.value::<Vec<u8>>().map_err(|_| ())?;
            let (epoch, payload) = unpack(&bytes).ok_or(())?;
            if bytes[0] == SNAPSHOT {
                if let Some(current) = &mut self.client {
                    if current.epoch >= epoch {
                        continue;
                    }
                    // A recovery request must reach the new stream even when
                    // its checkpoint is incomplete. Keep the last good view.
                    current.epoch = epoch;
                    current.stalled = false;
                }
                let next = Client::join(epoch, payload).ok_or(())?;
                if self.client.as_ref().is_some_and(|current| {
                    current.slot != next.slot
                        || current.confirmed.seats() != next.confirmed.seats()
                        || current.prediction.tick() > next.prediction.tick()
                }) {
                    return Err(());
                }
                self.client = Some(next);
                n = 0;
                continue;
            }
            let Some(c) = &mut self.client else { continue };
            if epoch < c.epoch || c.stalled {
                continue;
            }
            if epoch != c.epoch || bytes[0] != FRAME {
                return Err(());
            }
            let size = c.confirmed.seats().frame_bytes();
            let frame = data::decode::<Frame>(payload.get(..size).ok_or(())?).map_err(|_| ())?;
            let expected = if frame.tick.is_multiple_of(DIGEST_PERIOD) {
                Some(u64::from_le_bytes(
                    payload[size..].try_into().map_err(|_| ())?,
                ))
            } else if payload.len() == size {
                None
            } else {
                return Err(());
            };
            frames[n] = frame;
            n += 1;
            if expected.is_some() || n == frames.len() {
                c.advance(&frames[..n], expected)?;
                n = 0;
            }
        }
        if n != 0 {
            self.client.as_mut().unwrap().advance(&frames[..n], None)?;
        }
        Ok(())
    }
}

pub(crate) enum Update {
    Waiting,
    Played { shot: bool, hit: bool },
}

pub(crate) fn play(w: &World, input: &Input) -> Option<Update> {
    if w.try_resource::<Online>()?.client.is_none()
        && !input.messages().iter().any(|m| m.topic == "duo")
    {
        return None;
    }
    let mut session = w.resource_mut::<Online>();
    let prior = session.tick();
    let invalid = session.receive(input).is_err();
    let client = session.client.as_mut()?;
    let mut view = w.resource_mut::<State>();
    view.preferences_input(input);
    let prefs = view.prefs;
    if invalid && !client.stalled {
        client.stalled = true;
        w.emit("command", packet(SYNC, client.epoch, &[]));
    }
    if client.stalled {
        view.events = 0;
        return Some(Update::Waiting);
    }
    let slot = client.slot as usize;
    let c = Squad::capture(input, &view);
    if let Some(bytes) = client.predict(c) {
        w.emit("command", bytes);
    } else if prior == Some(client.prediction.tick()) {
        // No local prediction and no authoritative progress. Keep the last
        // pose while the queue drains, without replaying one-shot cues.
        view.events = 0;
        return Some(Update::Waiting);
    }
    let prior_shots = view.shots;
    *view = client.live.view(slot);
    view.prefs = prefs;
    let shot = view.shots > prior_shots && view.flash == 0;
    Some(Update::Played {
        shot: shot && view.weapon == 0,
        hit: shot && view.hit_age == 0,
    })
}
