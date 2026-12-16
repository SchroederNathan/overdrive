//! Lookup happens only on admission. After that, each connection holds a
//! bounded sender to its own room and the registry stays off the tick path.
use crate::{
    arena,
    browser::{Browser, Label},
    room, Config,
};
use axum::extract::ws::Message;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use exact_game_net::{MAX_PLAYERS, WINDOW};
use game::crosswind::{Mode, MAX};
use serde::Deserialize;
use std::{
    collections::HashMap,
    net::IpAddr,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Mutex,
    },
};
use tokio::{
    sync::{mpsc, OwnedSemaphorePermit, Semaphore},
    time::Instant,
};

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub(crate) enum Hello {
    Create,
    Teams,
    Free,
    Host { mode: String, name: String },
    Enter { id: String },
    Join { invite: String },
    Resume { ticket: String },
}

pub(crate) type Reply = mpsc::Sender<Message>;
type Sender = mpsc::Sender<Event>;
enum Key {
    Invite(usize),
    Ticket,
}

pub(crate) enum Entry {
    Create,
    Public,
    Invite(usize),
    Resume(String),
}

pub(crate) enum Event {
    Attach { id: u64, entry: Entry, out: Reply },
    Packet { id: u64, packet: Message },
    Gone { id: u64 },
}

pub(crate) struct Hub {
    pub origin: String,
    slots: Arc<Semaphore>,
    connections: Arc<Semaphore>,
    sequence: AtomicU64,
    directory: Mutex<HashMap<String, (Sender, Key)>>,
    pub browser: Mutex<Browser>,
    attempts: Mutex<HashMap<IpAddr, (Instant, u32)>>,
}

pub(crate) struct Lease {
    hub: Arc<Hub>,
    _permit: OwnedSemaphorePermit,
    invites: Vec<String>,
    pub tickets: Vec<String>,
    pub listing: Option<Label>,
    sender: Sender,
}

impl Lease {
    // A reconnect can already be queued when a guest leaves. Compare the
    // original ticket again in the actor, after any reuse or seat moves.
    pub fn seat(&self, ticket: &str, count: usize) -> Option<usize> {
        self.tickets[..count]
            .iter()
            .position(|key| !key.is_empty() && key == ticket)
    }

    pub fn release(&mut self, i: usize) {
        let key = std::mem::take(&mut self.tickets[i]);
        self.hub.directory.lock().unwrap().remove(&key);
    }

    pub fn fill(&mut self, i: usize) -> Result<(), &'static str> {
        if self.tickets[i].is_empty() {
            let key = token()?;
            self.hub
                .directory
                .lock()
                .unwrap()
                .insert(key.clone(), (self.sender.clone(), Key::Ticket));
            self.tickets[i] = key;
        }
        Ok(())
    }

    pub fn publish(&self, mode: &'static str, players: usize, open: usize) {
        if let Some(label) = &self.listing {
            self.hub
                .browser
                .lock()
                .unwrap()
                .publish(label, &self.sender, mode, players, open);
        }
    }

    pub fn invite(&self, slot: usize) -> Option<&str> {
        self.invites.get(slot.checked_sub(1)?).map(String::as_str)
    }

    // Only one invitation is routable. An already queued attachment still
    // has to match its original slot when the room receives it.
    pub fn retire_invite(&self, slot: usize, advance: bool) {
        let Some(invite) = self.invite(slot) else {
            return;
        };
        let mut index = self.hub.directory.lock().unwrap();
        if let Some((tx, _)) = index.remove(invite) {
            if let Some(next) = self.invite(slot + 1).filter(|_| advance) {
                index.insert(next.to_owned(), (tx, Key::Invite(slot + 1)));
            }
        }
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        if let Some(label) = &self.listing {
            self.hub.browser.lock().unwrap().remove(label);
        }
        let mut index = self.hub.directory.lock().unwrap();
        for key in self.invites.iter().chain(&self.tickets) {
            index.remove(key);
        }
    }
}

fn token() -> Result<String, &'static str> {
    let mut bytes = [0; 24];
    getrandom::fill(&mut bytes).map_err(|_| "busy")?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

impl Hub {
    pub fn new(config: Config) -> Arc<Self> {
        Arc::new(Self {
            origin: config.origin,
            slots: Arc::new(Semaphore::new(config.rooms)),
            connections: Arc::new(Semaphore::new((MAX + 1) * config.rooms + 32)),
            directory: Mutex::new(HashMap::new()),
            browser: Mutex::default(),
            attempts: Mutex::new(HashMap::new()),
            sequence: AtomicU64::new(1),
        })
    }

    pub fn admit(&self, peer: IpAddr) -> Option<OwnedSemaphorePermit> {
        let permit = self.connections.clone().try_acquire_owned().ok()?;
        let mut attempts = self.attempts.lock().unwrap();
        let now = Instant::now();
        if attempts.len() >= 4096 {
            attempts.retain(|_, (start, _)| now.duration_since(*start).as_secs() < 60);
            if attempts.len() >= 4096 && !attempts.contains_key(&peer) {
                return None;
            }
        }
        let row = attempts.entry(peer).or_insert((now, 0));
        if now.duration_since(row.0).as_secs() >= 60 {
            *row = (now, 0);
        }
        // Loopback also covers the TLS proxy. Restrict individual public IPs
        // at the proxy, without trusting client-supplied forwarding headers.
        if row.1 >= if peer.is_loopback() { 4096 } else { 48 } {
            return None;
        }
        row.1 += 1;
        Some(permit)
    }

    fn lookup(&self, token: String, invite: bool) -> Result<(Sender, Entry), &'static str> {
        let index = self.directory.lock().unwrap();
        match index.get(&token) {
            Some((tx, Key::Invite(slot))) if invite => Ok((tx.clone(), Entry::Invite(*slot))),
            Some((tx, Key::Ticket)) if !invite => Ok((tx.clone(), Entry::Resume(token))),
            _ => Err("unavailable"),
        }
    }

    fn create(
        self: &Arc<Self>,
        mode: Option<Mode>,
        listing: Option<Label>,
    ) -> Result<(Sender, Entry), &'static str> {
        let permit = self.slots.clone().try_acquire_owned().map_err(|_| "busy")?;
        let capacity = if mode.is_some() { MAX } else { MAX_PLAYERS };
        // While the room is between polls, each player can submit a full
        // window of controls and disconnect. Budget one event per command
        // and one more per connection, even for an eight-player match.
        let (tx, rx) = mpsc::channel(capacity * (WINDOW + 1));
        let mut seed = [0; 8];
        getrandom::fill(&mut seed).map_err(|_| "busy")?;
        let lease = Lease {
            hub: self.clone(),
            _permit: permit,
            invites: if listing.is_some() {
                Vec::new()
            } else {
                (1..capacity).map(|_| token()).collect::<Result<_, _>>()?
            },
            tickets: (0..capacity).map(|_| token()).collect::<Result<_, _>>()?,
            listing,
            sender: tx.clone(),
        };
        {
            let mut index = self.directory.lock().unwrap();
            if let Some(invite) = lease.invites.first() {
                index.insert(invite.clone(), (tx.clone(), Key::Invite(1)));
            }
            for key in &lease.tickets {
                index.insert(key.clone(), (tx.clone(), Key::Ticket));
            }
        }
        if let Some(mode) = mode {
            tokio::spawn(arena::run(rx, lease, mode));
        } else {
            tokio::spawn(room::run(rx, lease, seed));
        }
        Ok((tx, Entry::Create))
    }

    pub fn enter(
        self: &Arc<Self>,
        hello: Hello,
        out: Reply,
    ) -> Result<(Sender, u64), &'static str> {
        let (tx, entry) = match hello {
            Hello::Create => self.create(None, None)?,
            Hello::Teams => self.create(Some(Mode::Teams), None)?,
            Hello::Free => self.create(Some(Mode::FreeForAll), None)?,
            Hello::Host { mode, name } => {
                let mode = match mode.as_str() {
                    "teams" => Mode::Teams,
                    "free" => Mode::FreeForAll,
                    _ => return Err("unavailable"),
                };
                self.create(Some(mode), Some(Label::new(name)?))?
            }
            Hello::Enter { id } => (
                self.browser
                    .lock()
                    .unwrap()
                    .find(&id)
                    .ok_or("unavailable")?,
                Entry::Public,
            ),
            Hello::Join { invite } => self.lookup(invite, true)?,
            Hello::Resume { ticket } => self.lookup(ticket, false)?,
        };
        let id = self.sequence.fetch_add(1, Ordering::Relaxed);
        tx.try_send(Event::Attach { id, entry, out })
            .map_err(|_| "busy")?;
        Ok((tx, id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn room_inbox_fits_all_players_before_the_next_poll() {
        for (mode, seats) in [
            (Some(Mode::Teams), MAX),
            (Some(Mode::FreeForAll), MAX),
            (None, MAX_PLAYERS),
        ] {
            let hub = Hub::new(Config::new("http://localhost:8787".into(), 1).unwrap());
            let (room, _) = hub.create(mode, None).unwrap();
            // A single-thread runtime cannot drain the actor until this test yields.
            for id in 0..seats as u64 {
                for _ in 0..WINDOW {
                    assert!(
                        room.try_send(Event::Packet {
                            id,
                            packet: Message::Binary(Default::default()),
                        })
                        .is_ok(),
                        "seat {id} could not queue its window"
                    );
                }
                assert!(room.try_send(Event::Gone { id }).is_ok());
            }
            assert!(matches!(
                room.try_send(Event::Gone { id: 0 }),
                Err(mpsc::error::TrySendError::Full(_))
            ));
        }
    }
}
