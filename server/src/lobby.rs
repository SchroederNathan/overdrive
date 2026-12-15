//! Lookup happens only on admission. After that, each connection holds a
//! bounded sender to its own room and the registry stays off the tick path.
use crate::{room, Config};
use axum::extract::ws::Message;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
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
    Join { invite: String },
    Resume { ticket: String },
}

pub(crate) type Reply = mpsc::Sender<Message>;
type Sender = mpsc::Sender<Event>;
#[derive(Copy, Clone, PartialEq)]
pub(crate) enum Entry {
    Create,
    Invite,
    Resume(usize),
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
    directory: Mutex<HashMap<String, (Sender, Entry)>>,
    attempts: Mutex<HashMap<IpAddr, (Instant, u32)>>,
}

pub(crate) struct Lease {
    hub: Arc<Hub>,
    _permit: OwnedSemaphorePermit,
    pub invite: String,
    pub tickets: [String; 2],
}

impl Lease {
    pub fn consume_invite(&self) {
        self.hub.directory.lock().unwrap().remove(&self.invite);
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        let mut index = self.hub.directory.lock().unwrap();
        index.remove(&self.invite);
        for key in &self.tickets {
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
            connections: Arc::new(Semaphore::new(3 * config.rooms + 32)),
            directory: Mutex::new(HashMap::new()),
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

    fn lookup(&self, token: &str, invite: bool) -> Result<(Sender, Entry), &'static str> {
        let index = self.directory.lock().unwrap();
        index
            .get(token)
            .filter(|(_, e)| (*e == Entry::Invite) == invite)
            .cloned()
            .ok_or("unavailable")
    }

    fn create(self: &Arc<Self>) -> Result<(Sender, Entry), &'static str> {
        let permit = self.slots.clone().try_acquire_owned().map_err(|_| "busy")?;
        let (tx, rx) = mpsc::channel(128);
        let mut seed = [0; 8];
        getrandom::fill(&mut seed).map_err(|_| "busy")?;
        let lease = Lease {
            hub: self.clone(),
            _permit: permit,
            invite: token()?,
            tickets: [token()?, token()?],
        };
        {
            let mut index = self.directory.lock().unwrap();
            index.insert(lease.invite.clone(), (tx.clone(), Entry::Invite));
            for (i, key) in lease.tickets.iter().enumerate() {
                index.insert(key.clone(), (tx.clone(), Entry::Resume(i)));
            }
        }
        tokio::spawn(room::run(rx, lease, seed));
        Ok((tx, Entry::Create))
    }

    pub fn enter(
        self: &Arc<Self>,
        hello: Hello,
        out: Reply,
    ) -> Result<(Sender, u64), &'static str> {
        let (tx, entry) = match hello {
            Hello::Create => self.create()?,
            Hello::Join { invite } => self.lookup(&invite, true)?,
            Hello::Resume { ticket } => self.lookup(&ticket, false)?,
        };
        let id = self.sequence.fetch_add(1, Ordering::Relaxed);
        tx.try_send(Event::Attach { id, entry, out })
            .map_err(|_| "busy")?;
        Ok((tx, id))
    }
}
