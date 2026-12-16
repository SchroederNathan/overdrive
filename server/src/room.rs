//! Each private run has one owner task. The fixed clock, input queues,
//! admission and checkpoints live here, independent of rendering or sockets.
use crate::{
    lobby::{Entry, Event, Lease, Reply},
    refusal, text,
};
use axum::extract::ws::Message;
use exact_game_core::Player;
use exact_game_net::{Room, Seats, MAX_PLAYERS};
use game::{
    coop::{Squad, ACTIONS},
    online,
};
use serde::Deserialize;
use serde_json::json;
use tokio::{
    sync::mpsc,
    time::{interval, Duration, Instant, MissedTickBehavior},
};

pub(crate) const TICK: Duration = Duration::from_nanos(1_000_000_000 / 60);
pub(crate) const INVITE: Duration = Duration::from_secs(300);
pub(crate) const GRACE: Duration = Duration::from_secs(45);
const PAUSED: Duration = Duration::from_secs(180);
pub(crate) const INPUT_TIMEOUT: Duration = Duration::from_secs(3);
const SYNC_INTERVAL: Duration = Duration::from_millis(500);

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub(crate) enum Control {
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
struct Game {
    clock: Room,
    state: Squad,
}

struct Run {
    lease: Lease,
    players: [Option<Peer>; MAX_PLAYERS],
    count: usize,
    deadline: Option<Instant>,
    seed: u64,
    game: Option<Box<Game>>,
    epoch: u32,
    invitation_expires: Instant,
    last_sync: Option<Instant>,
    sync_pending: bool,
    dropped: bool,
}

impl Run {
    fn connected(&self) -> [bool; MAX_PLAYERS] {
        self.players.each_ref().map(Option::is_some)
    }
    fn ready(&self) -> [bool; MAX_PLAYERS] {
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
        for i in 0..self.count {
            self.send(i, msg.clone());
        }
    }

    fn status(&mut self) {
        let tick = self.game.as_ref().map_or(0, |g| g.clock.tick());
        let mut info = json!({"type":"room", "connected":&self.connected()[..self.count],
            "ready":&self.ready()[..self.count], "tick":tick,"playing":self.live(), "locked":self.game.is_some()});
        let guests = text(info.clone());
        for i in 1..self.count {
            self.send(i, guests.clone());
        }
        if self.game.is_none() {
            if let Some(link) = self.lease.invite(self.count) {
                info["invite"] = json!(link);
            }
        }
        self.send(0, text(info));
    }

    fn attach(&mut self, entry: Entry, id: u64, out: Reply) {
        let seat = match entry {
            Entry::Create if self.count == 0 => Some(0),
            Entry::Invite(i)
                if self.game.is_none()
                    && i == self.count
                    && i < MAX_PLAYERS
                    && Instant::now() < self.invitation_expires =>
            {
                Some(i)
            }
            Entry::Resume(ticket) => self.lease.seat(&ticket, self.count),
            _ => None,
        };
        let Some(i) = seat else {
            let _ = out.try_send(refusal("unavailable"));
            return;
        };
        if self.players[i].is_some() {
            let _ = out.try_send(refusal("occupied"));
            return;
        }
        if i == self.count {
            if i > 0 {
                self.lease.retire_invite(i, true);
            }
            self.count += 1;
        }
        self.players[i] = Some(Peer {
            id,
            out,
            ready: false,
            last_input: Instant::now(),
        });
        let mut reply = json!({"type":"seat","slot":i,"ticket":self.lease.tickets[i]});
        if i == 0 && self.game.is_none() {
            if let Some(invite) = self.lease.invite(self.count) {
                reply["invite"] = json!(invite);
            }
        }
        if self.count == 1 {
            self.deadline = Some(self.invitation_expires);
        } else if self.connected()[..self.count].iter().all(|v| *v) {
            let until = Instant::now() + PAUSED;
            self.deadline = Some(if self.game.is_some() {
                until
            } else {
                until.min(self.invitation_expires)
            });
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
        let Ok(seats) = Seats::new(self.count) else {
            return false;
        };
        if let Some(game) = &mut self.game {
            game.clock = Room::new(seats, game.clock.tick(), ACTIONS);
        } else {
            self.lease.retire_invite(self.count, false);
            self.game = Some(Box::new(Game {
                state: Squad::new(self.seed as u32, (self.seed >> 32) as u32, seats),
                clock: Room::new(seats, 0, ACTIONS),
            }));
        }
        self.epoch = epoch;
        self.deadline = None;
        self.sync_pending = false;
        for peer in self.players.iter_mut().flatten() {
            peer.last_input = Instant::now();
        }
        self.status();
        for i in 0..self.count {
            let game = self.game.as_ref().expect("the roster is locked");
            let bytes = online::snapshot(self.epoch, i as u8, game.clock.tick(), &game.state);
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
                    if p.ready || self.count < 2 {
                        return true;
                    }
                    p.ready = true;
                    if self.ready()[..self.count].iter().all(|v| *v) {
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
                        let game = self.game.as_mut().expect("a live match");
                        if game.clock.receive(Player(i as u8), payload).is_err() {
                            self.detach(id);
                        } else if let Some(p) = &mut self.players[i] {
                            p.last_input = Instant::now();
                        }
                    }
                    online::SYNC if epoch == self.epoch && payload.is_empty() => {
                        // The initial checkpoint is free. Multiple recovery requests
                        // in one interval share the next checkpoint, without dropping
                        // a peer or losing the only request from a stalled client.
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
        let game = self.game.as_mut().expect("a live match");
        let Ok(frame) = game.clock.step() else {
            return false;
        };
        game.state.step(frame.controls());
        let packet = online::frame(self.epoch, &frame, &game.state);
        self.broadcast(Message::Binary(packet.into()));
        true
    }
}

pub(crate) async fn run(mut events: mpsc::Receiver<Event>, lease: Lease, seed: [u8; 8]) {
    let seed = u64::from_le_bytes(seed);
    let invitation_expires = Instant::now() + INVITE;
    let mut room = Run {
        lease,
        players: Default::default(),
        count: 0,
        deadline: Some(invitation_expires),
        invitation_expires,
        sync_pending: false,
        dropped: false,
        seed,
        game: None,
        epoch: 0,
        last_sync: None,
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
        // Immediately freeze the remaining players in all of those cases.
        while std::mem::take(&mut room.dropped) {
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
