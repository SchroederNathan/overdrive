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
}
struct Run {
    lease: Lease,
    players: [Option<Peer>; 2],
    joined: bool,
    deadline: Option<Instant>,
    clock: Room,
    tick: u32,
    epoch: u32,
    last_sync: Option<Instant>,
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

    fn send(&mut self, i: usize, msg: Message) {
        if self.players[i]
            .as_ref()
            .is_some_and(|p| p.out.try_send(msg).is_err())
        {
            self.players[i] = None;
            self.deadline = Some(Instant::now() + GRACE);
        }
    }
    fn broadcast(&mut self, msg: Message) {
        self.send(0, msg.clone());
        self.send(1, msg);
    }
    fn status(&mut self) {
        self.broadcast(text(
            json!({"type":"room","connected":self.connected(),"ready":self.ready(),
            "tick":self.tick,"playing":self.live()}),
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
        });
        let mut reply = json!({"type":"seat","slot":i,"ticket":self.lease.tickets[i]});
        if !self.joined {
            reply["invite"] = json!(self.lease.invite);
        }
        self.send(i, text(reply));
        if self.connected() == [true; 2] {
            self.deadline = Some(Instant::now() + PAUSED);
        }
        self.status();
    }

    fn detach(&mut self, id: u64) {
        if let Some(i) = self.slot(id) {
            self.players[i] = None;
            self.deadline = Some(Instant::now() + GRACE);
            self.status();
        }
    }

    fn checkpoint(&mut self) -> bool {
        let Some(epoch) = self.epoch.checked_add(1) else {
            return false;
        };
        self.epoch = epoch;
        self.clock = Room::new(self.tick);
        self.deadline = None;
        self.last_sync = Some(Instant::now());
        self.status();
        for i in 0..2 {
            let bytes = online::snapshot(self.epoch, i as u8, self.tick, &self.state);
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
                        if self
                            .clock
                            .receive(Player(i as u8), payload, ACTIONS)
                            .is_err()
                        {
                            self.detach(id);
                        }
                    }
                    online::SYNC if epoch == self.epoch && payload.is_empty() => {
                        // Bound checkpoint traffic even when a client is stuck.
                        if self
                            .last_sync
                            .is_some_and(|t| t.elapsed() < Duration::from_millis(500))
                        {
                            self.detach(id);
                        } else {
                            return self.checkpoint();
                        }
                    }
                    _ => self.detach(id),
                }
            }
            _ => {}
        }
        true
    }

    fn step(&mut self) -> bool {
        let Ok(frame) = self.clock.step() else {
            return false;
        };
        self.tick = frame.tick;
        self.state.step(frame.players.map(|p| p.controls));
        self.broadcast(Message::Binary(
            online::frame(self.epoch, &frame, &self.state).into(),
        ));
        if !self.live() {
            self.status();
        }
        true
    }
}

pub(crate) async fn run(mut events: mpsc::Receiver<Event>, lease: Lease, seed: [u8; 8]) {
    let seed = u64::from_le_bytes(seed);
    let mut room = Run {
        lease,
        players: [None, None],
        joined: false,
        deadline: Some(Instant::now() + INVITE),
        clock: Room::default(),
        tick: 0,
        epoch: 0,
        last_sync: None,
        state: Duo::new(seed as u32, (seed >> 32) as u32),
    };
    let mut clock = interval(TICK);
    clock.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let mut ping = interval(Duration::from_secs(5));
    ping.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let reason = loop {
        let live = room.live();
        let expires = room.deadline.unwrap_or_else(Instant::now);
        tokio::select! {
            _=clock.tick(), if live=>if !room.step(){break "finished";},
            _=tokio::time::sleep_until(expires), if !live=>break "expired",
            _=ping.tick()=>room.broadcast(Message::Ping(Default::default())),
            event=events.recv()=>match event {
                Some(Event::Attach{id,entry,out})=>room.attach(entry,id,out),
                Some(Event::Gone{id})=>room.detach(id),
                Some(Event::Packet{id,packet})=>if !room.packet(id,packet){break "left";},
                None=>break "closed",
            }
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
