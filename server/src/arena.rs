//! Competitive rooms. Only the host starts a lobby. Once the
//! countdown starts, every connection has identical rights and its own
//! input stream. Replacing a stream never resets another player's clock.
mod history;
use crate::{
    lobby::{Entry, Event, Lease, Reply},
    refusal,
    room::{Control, GRACE, INPUT_TIMEOUT, INVITE, TICK},
    text,
};
use axum::extract::ws::Message;
use exact_game_net::Commands;
use game::{
    crosswind::{session, Match, Mode, MAX},
    online,
};
use history::{History, Observer};
use serde_json::json;
use tokio::{
    sync::mpsc,
    time::{interval, Duration, Instant, MissedTickBehavior},
};

const RESULTS: Duration = Duration::from_secs(90);

struct Peer {
    id: u64,
    out: Reply,
    ready: bool,
    last_input: Instant,
    observer: Observer,
}

struct Contest {
    lease: Lease,
    mode: Mode,
    count: usize,
    peers: [Option<Peer>; MAX],
    // Public lobbies hold disconnected seats briefly. Once locked, only
    // the original roster can rejoin, through the end of a rematch.
    reserved: [Option<Instant>; MAX],
    epochs: [u32; MAX],
    streams: [Commands; MAX],
    game: Option<Match>,
    history: History,
    expires: Option<Instant>,
    empty_until: Option<Instant>,
    dirty: bool,
}

impl Contest {
    fn new(lease: Lease, mode: Mode) -> Self {
        Self {
            lease,
            mode,
            count: 0,
            peers: Default::default(),
            reserved: [None; MAX],
            epochs: [0; MAX],
            streams: Default::default(),
            game: None,
            history: History::default(),
            expires: Some(Instant::now() + INVITE),
            empty_until: None,
            dirty: false,
        }
    }
    fn playing(&self) -> bool {
        self.game.is_some_and(|m| m.winner.is_none())
    }
    fn deadline(&self) -> Option<Instant> {
        // Returning cancels only the empty-room timer. The invitation and
        // rematch have fixed deadlines across any number of reconnects.
        self.expires
            .into_iter()
            .chain(self.empty_until)
            .chain(self.reserved[0])
            .min()
    }
    fn release(&mut self, i: usize) {
        self.lease.release(i);
        self.reserved[i] = None;
        self.dirty = true;
    }
    fn free_expired(&mut self) {
        let now = Instant::now();
        for i in 1..self.count {
            if self.reserved[i].is_some_and(|until| until <= now) {
                self.release(i);
            }
        }
    }
    fn name(&self) -> &'static str {
        match self.mode {
            Mode::Teams => "teams",
            Mode::FreeForAll => "free",
        }
    }
    fn slot(&self, id: u64) -> Option<usize> {
        self.peers
            .iter()
            .position(|p| p.as_ref().is_some_and(|p| p.id == id))
    }
    fn drop_peer(&mut self, i: usize) {
        self.peers[i] = None;
        self.streams[i] = Commands::default();
        self.history.forget(i);
        if let Some(m) = &mut self.game {
            m.away |= 1 << i;
        } else if self.lease.listing.is_some() {
            self.reserved[i] = Some(Instant::now() + GRACE);
        }
        if self.peers.iter().all(Option::is_none) {
            self.empty_until = Some(Instant::now() + GRACE);
        }
        self.dirty = true;
    }
    fn send(&mut self, i: usize, msg: Message) {
        if self.peers[i]
            .as_ref()
            .is_some_and(|p| p.out.try_send(msg).is_err())
        {
            self.drop_peer(i);
        }
    }
    fn broadcast(&mut self, msg: Message) {
        for i in 0..self.count {
            self.send(i, msg.clone());
        }
    }
    fn status(&mut self) {
        self.dirty = false;
        let connected = self.peers.each_ref().map(Option::is_some);
        let ready = self
            .peers
            .each_ref()
            .map(|p| p.as_ref().is_some_and(|p| p.ready));
        let mut state = json!({"type":"room","mode":self.name(),"connected":&connected[..self.count],
          "ready":&ready[..self.count],"playing":self.playing(),"locked":self.game.is_some(),
          "complete":self.game.is_some_and(|m|m.winner.is_some()),"tick":self.game.as_ref().map_or(0,|m|m.tick)});
        if let Some(label) = &self.lease.listing {
            state["listing"] = json!(label);
            let vacant = std::array::from_fn::<_, MAX, _>(|i| {
                i < self.count && self.lease.tickets[i].is_empty()
            });
            state["vacant"] = json!(&vacant[..self.count]);
            let open = if self.game.is_none() && connected[0] {
                MAX - self.count + vacant.iter().filter(|&&v| v).count()
            } else {
                0
            };
            self.lease.publish(
                self.name(),
                connected.iter().filter(|&&on| on).count(),
                open,
            );
        }
        for i in (0..self.count).rev() {
            state["slot"] = json!(i);
            if i == 0 && self.game.is_none() {
                if let Some(invite) = self.lease.invite(self.count) {
                    state["invite"] = json!(invite);
                }
            }
            self.send(i, text(state.clone()));
        }
    }
    fn checkpoint(&mut self, i: usize) {
        if let Some(m) = &self.game {
            let bytes = session::join(self.epochs[i], i, m);
            self.send(i, Message::Binary(bytes.into()));
        }
    }
    fn attach(&mut self, entry: Entry, id: u64, out: Reply) {
        let seat = match entry {
            Entry::Create if self.count == 0 => Some(0),
            Entry::Public
                if self.lease.listing.is_some()
                    && self.game.is_none()
                    && self.peers[0].is_some() =>
            {
                (1..MAX).find(|&i| i == self.count || self.lease.tickets[i].is_empty())
            }
            Entry::Invite(i)
                if self.lease.listing.is_none()
                    && self.game.is_none()
                    && i == self.count
                    && i < MAX =>
            {
                Some(i)
            }
            Entry::Resume(key) => self.lease.seat(&key, self.count),
            _ => None,
        };
        let Some(i) = seat else {
            let _ = out.try_send(refusal("unavailable"));
            return;
        };
        if self.peers[i].is_some() {
            let _ = out.try_send(refusal("occupied"));
            return;
        }
        if let Err(reason) = self.lease.fill(i) {
            let _ = out.try_send(refusal(reason));
            return;
        }
        self.reserved[i] = None;
        if i == self.count {
            if i > 0 {
                self.lease.retire_invite(i, true);
            }
            self.count += 1;
        }
        let playing = self.playing();
        self.peers[i] = Some(Peer {
            id,
            out,
            ready: playing,
            last_input: Instant::now(),
            observer: Observer::new(self.game.as_ref().map_or(0, |m| m.tick)),
        });
        self.empty_until = None;
        if let Some(m) = &mut self.game {
            m.away &= !(1 << i);
            self.epochs[i] += 1;
        }
        let mut info =
            json!({"type":"seat","slot":i,"mode":self.name(),"ticket":self.lease.tickets[i]});
        if i == 0 && self.game.is_none() {
            if let Some(link) = self.lease.invite(self.count) {
                info["invite"] = json!(link);
            }
        }
        self.send(i, text(info));
        self.status();
        self.checkpoint(i);
    }

    fn start(&mut self, game: Match) {
        if self.game.is_none() {
            self.lease.retire_invite(self.count, false);
            let mut next = 0;
            for j in 0..self.count {
                if self.peers[j].is_some() {
                    self.peers.swap(next, j);
                    self.lease.tickets.swap(next, j);
                    next += 1;
                }
            }
            self.count = next;
            self.reserved.fill(None);
        }
        self.game = Some(game);
        self.expires = None;
        self.streams = Default::default();
        self.history = History::default();
        let fresh = 1 + self.epochs.iter().max().unwrap();
        self.epochs.fill(fresh);
        for p in self.peers.iter_mut().flatten() {
            p.last_input = Instant::now();
            p.observer = Observer::new(0);
        }
        self.status();
        for j in 0..self.count {
            self.checkpoint(j);
        }
    }
    fn ready(&mut self, i: usize) {
        if self.playing() {
            return;
        }
        if self.game.is_none() && i == 0 {
            let count = self.peers.iter().flatten().count();
            if let Some(m) = Match::new(self.mode, count)
                .filter(|_| self.peers[1..].iter().flatten().all(|p| p.ready))
            {
                self.peers[i].as_mut().unwrap().ready = true;
                return self.start(m);
            }
        } else {
            let p = self.peers[i].as_mut().unwrap();
            if p.ready {
                return;
            }
            p.ready = true;
            if self.game.is_some()
                && self.peers[..self.count]
                    .iter()
                    .all(|p| p.as_ref().is_some_and(|p| p.ready))
            {
                self.start(Match::new(self.mode, self.count).expect("locked roster"));
                return;
            }
        }
        self.status();
    }
    fn packet(&mut self, id: u64, msg: Message) -> bool {
        let Some(i) = self.slot(id) else { return true };
        match msg {
            Message::Text(t) => match serde_json::from_str::<Control>(&t) {
                Ok(Control::Ready) => self.ready(i),
                Ok(Control::Pause) => {
                    if !self.playing() && self.peers[i].as_ref().unwrap().ready {
                        self.peers[i].as_mut().unwrap().ready = false;
                        self.status();
                    }
                }
                Ok(Control::Leave) if self.game.is_none() && i == 0 => return false,
                Ok(Control::Leave) if self.game.is_none() && self.lease.listing.is_some() => {
                    self.drop_peer(i);
                    self.release(i);
                }
                Ok(Control::Leave) | Err(_) => self.drop_peer(i),
            },
            Message::Binary(bytes) if self.playing() => {
                let Some((epoch, raw)) = online::unpack(&bytes) else {
                    self.drop_peer(i);
                    return true;
                };
                if epoch < self.epochs[i] {
                    return true;
                }
                if bytes[0] != online::INPUT
                    || epoch != self.epochs[i]
                    || raw.len() != 26
                    || self.streams[i]
                        .receive(&raw[..18], session::actions())
                        .is_err()
                {
                    self.drop_peer(i);
                } else {
                    let sequence = u32::from_le_bytes(raw[..4].try_into().unwrap());
                    let receipt = u64::from_le_bytes(raw[18..].try_into().unwrap());
                    let peer = self.peers[i].as_mut().unwrap();
                    peer.last_input = Instant::now();
                    peer.observer.receive(
                        &self.history,
                        self.game.as_ref().unwrap().tick,
                        sequence,
                        receipt,
                    );
                }
            }
            _ => {}
        }
        true
    }
    fn step(&mut self) {
        for i in 0..self.count {
            if self.peers[i]
                .as_ref()
                .is_some_and(|p| p.last_input.elapsed() >= INPUT_TIMEOUT)
            {
                self.drop_peer(i);
            }
        }
        if self.deadline().is_some() {
            return;
        }
        let samples = self.streams.each_mut().map(Commands::step);
        let m = self.game.as_mut().expect("clock only runs during a match");
        let views = std::array::from_fn(|i| {
            self.peers[i]
                .as_mut()
                .and_then(|peer| peer.observer.take(&self.history, samples[i].sequence))
        });
        m.step_seen(samples.map(|s| s.controls), views);
        let complete = m.winner.is_some();
        if m.tick % 2 != 0 && !complete {
            return;
        }
        // Encode once. Only the four epoch bytes differ on a recovered link.
        let receipt = self.history.record(m);
        let bytes = session::update(self.epochs[0], samples.map(|s| s.sequence), m, receipt);
        let shared = Message::Binary(bytes.into());
        for i in 0..self.count {
            let mut msg = shared.clone();
            if self.epochs[i] != self.epochs[0] {
                let mut bytes = msg.into_data().to_vec();
                bytes[1..5].copy_from_slice(&self.epochs[i].to_le_bytes());
                msg = Message::Binary(bytes.into());
            }
            self.send(i, msg);
        }
        if complete {
            for p in self.peers.iter_mut().flatten() {
                p.ready = false;
            }
            self.expires = Some(Instant::now() + RESULTS);
            self.status();
        }
    }
}

pub(crate) async fn run(mut events: mpsc::Receiver<Event>, lease: Lease, mode: Mode) {
    let mut room = Contest::new(lease, mode);
    let mut clock = interval(TICK);
    clock.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let mut ping = interval(Duration::from_secs(5));
    ping.set_missed_tick_behavior(MissedTickBehavior::Skip);
    ping.reset();
    let reason = loop {
        let live = room.deadline().is_none();
        let deadline = room.deadline().unwrap_or_else(Instant::now);
        let release = if room.game.is_none() {
            room.reserved[1..].iter().flatten().copied().min()
        } else {
            None
        };
        tokio::select! {
            _=clock.tick(), if live=>room.step(),
            _=tokio::time::sleep_until(deadline), if !live=>break "expired",
            _=tokio::time::sleep_until(release.unwrap_or(deadline)), if release.is_some()=>room.free_expired(),
            _=ping.tick()=>{
                room.broadcast(Message::Ping(Default::default()));
                if !live {room.broadcast(text(json!({"type":"heartbeat"})));}
            }
            event=events.recv()=>match event {
                Some(Event::Attach{id,entry,out})=>{
                    if !live && Instant::now()>=deadline {let _=out.try_send(refusal("unavailable"));break "expired"}
                    if release.is_some() { room.free_expired(); }
                    room.attach(entry,id,out)
                },
                Some(Event::Packet{id,packet})=>if !room.packet(id,packet){break "left"},
                Some(Event::Gone{id})=>if let Some(i)=room.slot(id){room.drop_peer(i)},
                None=>break "closed",
            }
        }
        while room.dirty {
            room.status();
        }
        if !live && room.deadline().is_none() {
            clock.reset();
        }
    };
    drop(room.lease);
    for p in room.peers.into_iter().flatten() {
        let _ = p
            .out
            .try_send(text(json!({"type":"ended","reason":reason})));
    }
}
