//! Each private run has one owner task. The fixed clock, input queues,
//! admission and checkpoints live here, independent of rendering or sockets.
use crate::{
    lobby::{Entry, Event, Lease, Reply},
    refusal, text,
};
use axum::extract::ws::Message;
use exact_game_core::Player;
use exact_game_net::Room;
use game::{
    coop::{Duo, ACTIONS},
    online,
};
use serde::Deserialize;
use serde_json::json;
use tokio::{
    sync::mpsc,
    time::{interval, Duration, Instant, MissedTickBehavior},
};

const TICK: Duration = Duration::from_nanos(1_000_000_000 / 60);
const INVITE: Duration = Duration::from_secs(300);
const GRACE: Duration = Duration::from_secs(45);
const PAUSED: Duration = Duration::from_secs(180);
const INPUT_TIMEOUT: Duration = Duration::from_secs(3);
const SYNC_INTERVAL: Duration = Duration::from_millis(500);

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
enum Control {
    Ready,
    Pause,
    Leave,
}

struct Peer {
    id: u64,
    out: Reply,
    ready: bool,
    last_input: Instant,
}
struct Run {
    lease: Lease,
    players: [Option<Peer>; 2],
    joined: bool,
    deadline: Option<Instant>,
    clock: Room,
    epoch: u32,
    invitation_expires: Instant,
    last_sync: Option<Instant>,
    sync_pending: bool,
    dropped: bool,
    state: Duo,
}

impl Run {
    fn connected(&self) -> [bool; 2] {
        self.players.each_ref().map(Option::is_some)
    }
    fn ready(&self) -> [bool; 2] {
        self.players
            .each_ref()
            .map(|p| p.as_ref().is_some_and(|p| p.ready))
    }
    fn live(&self) -> bool {
        self.deadline.is_none()
    }
    fn slot(&self, id: u64) -> Option<usize> {
        self.players
            .iter()
            .position(|p| p.as_ref().is_some_and(|p| p.id == id))
    }

    fn disconnect(&mut self, i: usize) {
        self.players[i] = None;
        // Disconnects may shorten a waiting period, never extend the room's
        // existing invitation, pause or reconnect deadline.
        let until = Instant::now() + GRACE;
        self.deadline = Some(self.deadline.unwrap_or(until).min(until));
    }

    fn send(&mut self, i: usize, msg: Message) {
        if self.players[i]
            .as_ref()
            .is_some_and(|p| p.out.try_send(msg).is_err())
        {
            self.disconnect(i);
            self.dropped = true;
        }
    }
    fn broadcast(&mut self, msg: Message) {
        self.send(0, msg.clone());
        self.send(1, msg);
    }
    fn status(&mut self) {
        self.broadcast(text(
            json!({"type":"room","connected":self.connected(),"ready":self.ready(),
            "tick":self.clock.tick(),"playing":self.live()}),
        ));
    }

    fn attach(&mut self, entry: Entry, id: u64, out: Reply) {
        let i = match entry {
            Entry::Create => 0,
            Entry::Invite if !self.joined => 1,
            Entry::Resume(i) if i == 0 || self.joined => i,
            _ => {
                let _ = out.try_send(refusal("unavailable"));
                return;
            }
        };
        if self.players[i].is_some() {
            let _ = out.try_send(refusal("occupied"));
            return;
        }
        if i == 1 && !self.joined {
            self.lease.consume_invite();
            self.joined = true;
        }
        self.players[i] = Some(Peer {
            id,
            out,
            ready: false,
            last_input: Instant::now(),
        });
        let mut reply = json!({"type":"seat","slot":i,"ticket":self.lease.tickets[i]});
        if !self.joined {
            reply["invite"] = json!(self.lease.invite);
        }
        if !self.joined {
            // A host who reopens an unused invitation retains its original expiry.
            self.deadline = Some(self.invitation_expires);
        } else if self.connected() == [true; 2] {
            self.deadline = Some(Instant::now() + PAUSED);
        }
        self.send(i, text(reply));
        self.status();
    }

    fn detach(&mut self, id: u64) {
        if let Some(i) = self.slot(id) {
            self.disconnect(i);
            self.status();
        }
    }

    fn checkpoint(&mut self) -> bool {
        let Some(epoch) = self.epoch.checked_add(1) else {
            return false;
        };
        self.epoch = epoch;
        self.clock = Room::new(self.clock.tick(), ACTIONS);
        self.deadline = None;
        self.sync_pending = false;
        for peer in self.players.iter_mut().flatten() {
            peer.last_input = Instant::now();
        }
        self.status();
        for i in 0..2 {
            let bytes = online::snapshot(self.epoch, i as u8, self.clock.tick(), &self.state);
            self.send(i, Message::Binary(bytes.into()));
        }
        true
    }

    fn packet(&mut self, id: u64, packet: Message) -> bool {
        let Some(i) = self.slot(id) else {
            return true;
        };
        match packet {
            Message::Text(msg) => match serde_json::from_str::<Control>(msg.as_str()) {
                Ok(Control::Ready) => {
                    let p = self.players[i].as_mut().unwrap();
                    if p.ready {
                        return true;
                    }
                    p.ready = true;
                    if self.ready() == [true; 2] {
                        return self.checkpoint();
                    }
                    self.status();
                }
                Ok(Control::Pause) => {
                    let p = self.players[i].as_mut().unwrap();
                    if !p.ready {
                        return true;
                    }
                    p.ready = false;
                    if self.live() {
                        self.deadline = Some(Instant::now() + PAUSED);
                    }
                    self.status();
                }
                Ok(Control::Leave) => return false,
                Err(_) => self.detach(id),
            },
            Message::Binary(bytes) if self.live() => {
                let Some((epoch, payload)) = online::unpack(&bytes) else {
                    self.detach(id);
                    return true;
                };
                if epoch < self.epoch {
                    return true;
                }
                match bytes[0] {
                    online::INPUT if epoch == self.epoch && payload.len() == 18 => {
                        if self.clock.receive(Player(i as u8), payload).is_err() {
                            self.detach(id);
                        } else if let Some(p) = &mut self.players[i] {
                            p.last_input = Instant::now();
                        }
                    }
                    online::SYNC if epoch == self.epoch && payload.is_empty() => {
                        // The initial checkpoint is free. Multiple recovery requests
                        // in one interval share the next checkpoint, without dropping
                        // either peer or losing the only request from a stalled client.
                        self.sync_pending = true;
                        return self.recover();
                    }
                    _ => self.detach(id),
                }
            }
            _ => {}
        }
        true
    }

    fn recover(&mut self) -> bool {
        if !self.sync_pending
            || self
                .last_sync
                .is_some_and(|at| at.elapsed() < SYNC_INTERVAL)
        {
            return true;
        }
        self.last_sync = Some(Instant::now());
        self.checkpoint()
    }

    fn step(&mut self) -> bool {
        // Even idle clients send a sample every tick. A healthy TCP connection
        // alone does not mean that a suspended mobile game is still playing.
        if let Some(id) = self
            .players
            .iter()
            .flatten()
            .find(|p| p.last_input.elapsed() >= INPUT_TIMEOUT)
            .map(|p| p.id)
        {
            self.detach(id);
            return true;
        }
        if !self.recover() {
            return false;
        }
        if !self.live() {
            return true;
        }
        let Ok(frame) = self.clock.step() else {
            return false;
        };
        self.state.step(frame.players.map(|p| p.controls));
        self.broadcast(Message::Binary(
            online::frame(self.epoch, &frame, &self.state).into(),
        ));
        true
    }
}

pub(crate) async fn run(mut events: mpsc::Receiver<Event>, lease: Lease, seed: [u8; 8]) {
    let seed = u64::from_le_bytes(seed);
    let invitation_expires = Instant::now() + INVITE;
    let mut room = Run {
        lease,
        players: [None, None],
        joined: false,
        deadline: Some(invitation_expires),
        invitation_expires,
        sync_pending: false,
        dropped: false,
        clock: Room::new(0, ACTIONS),
        epoch: 0,
        last_sync: None,
        state: Duo::new(seed as u32, (seed >> 32) as u32),
    };
    let mut clock = interval(TICK);
    clock.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let mut ping = interval(Duration::from_secs(5));
    ping.set_missed_tick_behavior(MissedTickBehavior::Skip);
    ping.reset();
    let reason = loop {
        let live = room.live();
        let expires = room.deadline.unwrap_or_else(Instant::now);
        tokio::select! {
            _=clock.tick(), if live=>if !room.step(){break "finished";},
            _=tokio::time::sleep_until(expires), if !live=>break "expired",
            _=ping.tick()=>{
                room.broadcast(Message::Ping(Default::default()));
                // JavaScript cannot see protocol pings. During play, frames
                // already prove that the downstream connection is alive.
                if !live {
                    room.broadcast(text(json!({"type":"heartbeat"})));
                }
            }
            event=events.recv()=>match event {
                Some(Event::Attach{id,entry,out})=>{
                    // A connection and its timeout can wake the room together.
                    if !live && Instant::now() >= expires {
                        let _ = out.try_send(refusal("unavailable"));
                        break "expired";
                    }
                    room.attach(entry,id,out);
                },
                Some(Event::Gone{id})=>room.detach(id),
                Some(Event::Packet{id,packet})=>if !room.packet(id,packet){break "left";},
                None=>break "closed",
            }
        }
        // A full writer can also fail while sending a ping or a checkpoint.
        // Immediately freeze the survivor in all of those cases.
        if std::mem::take(&mut room.dropped) {
            room.status();
        }
        if !live && room.live() {
            clock.reset();
        }
    };
    // Release the directory entries and the capacity before telling clients
    // that a new room may be created.
    let players = room.players;
    drop(room.lease);
    for p in players.into_iter().flatten() {
        let _ = p
            .out
            .try_send(text(json!({"type":"ended","reason":reason})));
    }
}

#[cfg(test)]
mod tests;
