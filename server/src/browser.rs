//! Only lobbies accepting public guests have a row. The browser reads a
//! shared snapshot. Neither refreshes nor searches enter a room's inbox.
use crate::lobby::{Event, Hub};
use axum::{body::Bytes, extract::State, http::header, response::IntoResponse};
use serde::Serialize;
use std::{collections::BTreeMap, sync::Arc};
use tokio::sync::mpsc::Sender;

#[derive(Clone, Serialize)]
pub(crate) struct Label {
    id: String,
    name: String,
}

impl Label {
    pub fn new(name: String) -> Result<Self, &'static str> {
        if name.is_empty()
            || name.len() > 28
            || name.trim() != name
            || !name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b" -_'".contains(&c))
            || !name.bytes().any(|c| c.is_ascii_alphanumeric())
        {
            return Err("name");
        }
        Ok(Self {
            id: format!("{:016X}", getrandom::u64().map_err(|_| "busy")?),
            name,
        })
    }
}

#[derive(Serialize)]
struct Row {
    #[serde(flatten)]
    label: Label,
    mode: &'static str,
    players: usize,
    open: usize,
}

#[derive(Default)]
pub(crate) struct Browser {
    rooms: BTreeMap<String, (Row, Sender<Event>)>,
    snapshot: Option<Bytes>,
}

impl Browser {
    pub fn find(&self, id: &str) -> Option<Sender<Event>> {
        self.rooms.get(id).map(|(_, tx)| tx.clone())
    }

    pub fn remove(&mut self, label: &Label) {
        if self.rooms.remove(&label.id).is_some() {
            self.snapshot = None;
        }
    }

    pub fn publish(
        &mut self,
        label: &Label,
        tx: &Sender<Event>,
        mode: &'static str,
        players: usize,
        open: usize,
    ) {
        if open == 0 {
            return self.remove(label);
        }
        if let Some((row, _)) = self.rooms.get_mut(&label.id) {
            if (row.players, row.open) == (players, open) {
                return;
            }
            row.players = players;
            row.open = open;
        } else {
            let row = Row {
                label: label.clone(),
                mode,
                players,
                open,
            };
            self.rooms.insert(label.id.clone(), (row, tx.clone()));
        }
        self.snapshot = None;
    }

    fn bytes(&mut self) -> Bytes {
        self.snapshot
            .get_or_insert_with(|| {
                let rows: Vec<_> = self.rooms.values().map(|(row, _)| row).collect();
                serde_json::to_vec(&rows)
                    .expect("plain lobby fields")
                    .into()
            })
            .clone()
    }
}

pub(crate) async fn list(State(hub): State<Arc<Hub>>) -> impl IntoResponse {
    let body = hub.browser.lock().unwrap().bytes();
    (
        [
            (header::CONTENT_TYPE, "application/json"),
            (header::CACHE_CONTROL, "no-store"),
            (
                header::HeaderName::from_static("cross-origin-resource-policy"),
                "same-origin",
            ),
        ],
        body,
    )
}
