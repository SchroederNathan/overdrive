use super::*;
use crate::{
    lobby::{Hello, Hub},
    Config,
};
use serde_json::Value;
use std::sync::Arc;
use tokio::time::advance;

fn hub() -> Arc<Hub> {
    Hub::new(Config::new("http://localhost:8787".into(), 1).unwrap())
}
struct Device {
    room: mpsc::Sender<Event>,
    id: u64,
    messages: mpsc::Receiver<Message>,
    seat: Value,
}
impl Device {
    async fn enter(hub: &Arc<Hub>, hello: Hello, capacity: usize) -> Self {
        let (tx, messages) = mpsc::channel(capacity);
        let (room, id) = hub.enter(hello, tx).unwrap();
        let mut d = Self {
            room,
            id,
            messages,
            seat: Value::Null,
        };
        d.seat = d.event("seat").await;
        d
    }
    async fn event(&mut self, kind: &str) -> Value {
        while let Some(m) = self.messages.recv().await {
            if let Message::Text(msg) = m {
                let obj: Value = serde_json::from_str(&msg).unwrap();
                if obj["type"] == kind {
                    return obj;
                }
                assert_ne!(obj["type"], "ended");
            }
        }
        panic!("room closed before {kind}");
    }
    async fn send(&self, m: Message) {
        self.room
            .send(Event::Packet {
                id: self.id,
                packet: m,
            })
            .await
            .unwrap();
    }
    async fn ready(&self) {
        self.send(text(json!({"type":"ready"}))).await;
    }
    async fn join(&self, hub: &Arc<Hub>, capacity: usize) -> Self {
        Self::enter(
            hub,
            Hello::Join {
                invite: self.seat["invite"].as_str().unwrap().to_owned(),
            },
            capacity,
        )
        .await
    }
    async fn snapshot(&mut self) -> u32 {
        while let Some(m) = self.messages.recv().await {
            if let Message::Binary(b) = m {
                if b[0] == online::SNAPSHOT {
                    return online::unpack(&b).unwrap().0;
                }
            }
        }
        panic!("missing snapshot")
    }
}

#[tokio::test(start_paused = true)]
async fn a_waiting_browser_can_tell_a_quiet_lobby_from_a_dead_connection() {
    let hub = hub();
    let mut a = Device::enter(&hub, Hello::Create, 32).await;
    a.event("room").await;
    for _ in 0..2 {
        tokio::time::timeout(Duration::from_secs(6), a.event("heartbeat"))
            .await
            .expect("a paused browser cannot see WebSocket pings");
    }
}

#[tokio::test(start_paused = true)]
async fn an_unused_room_and_its_routes_expire_even_after_host_reconnect() {
    let hub = hub();
    let a = Device::enter(&hub, Hello::Create, 100).await;
    let ticket = a.seat["ticket"].as_str().unwrap().to_string();
    advance(Duration::from_secs(10)).await;
    a.room.send(Event::Gone { id: a.id }).await.unwrap();
    let mut again = Device::enter(
        &hub,
        Hello::Resume {
            ticket: ticket.clone(),
        },
        100,
    )
    .await;
    advance(GRACE + Duration::from_secs(1)).await;
    tokio::task::yield_now().await;
    assert!(!again.messages.is_closed());
    advance(INVITE - GRACE - Duration::from_secs(11)).await;
    assert_eq!(again.event("ended").await["reason"], "expired");
    let (tx, _) = mpsc::channel(1);
    assert!(matches!(
        hub.enter(Hello::Resume { ticket }, tx),
        Err("unavailable")
    ));
    Device::enter(&hub, Hello::Create, 8).await;
}

#[tokio::test(start_paused = true)]
async fn ready_timeout_and_disconnect_grace_release_capacity() {
    for disconnect in [false, true] {
        let hub = hub();
        let mut a = Device::enter(&hub, Hello::Create, 128).await;
        let b = a.join(&hub, 128).await;
        if disconnect {
            b.room.send(Event::Gone { id: b.id }).await.unwrap();
        }
        tokio::task::yield_now().await;
        advance(if disconnect { GRACE } else { PAUSED }).await;
        assert_eq!(a.event("ended").await["reason"], "expired");
        Device::enter(&hub, Hello::Create, 8).await;
    }
}

#[tokio::test(start_paused = true)]
async fn a_backlogged_writer_also_freezes_the_survivor_during_start() {
    let hub = hub();
    let mut a = Device::enter(&hub, Hello::Create, 32).await;
    let b = a.join(&hub, 2).await;
    a.ready().await;
    b.ready().await;
    for _ in 0..5 {
        let state = a.event("room").await;
        if state["connected"] == json!([true, false]) && state["ready"][0] == true {
            assert_eq!(state["playing"], false);
            assert_eq!(state["tick"], 0);
            return;
        }
    }
    panic!("missing slow-client pause")
}

#[tokio::test(start_paused = true)]
async fn a_silent_game_cannot_keep_the_other_seat_playing_with_only_ping_replies() {
    let hub = hub();
    let mut a = Device::enter(&hub, Hello::Create, 64).await;
    let b = a.join(&hub, 64).await;
    a.ready().await;
    b.ready().await;
    a.snapshot().await;
    advance(INPUT_TIMEOUT + TICK).await;
    tokio::task::yield_now().await;
    // Both were silent, so the first timed-out player is detached.
    assert!(a.messages.is_closed());
    let mut b = b;
    b.snapshot().await;
    let state = b.event("room").await;
    assert_eq!(state["playing"], false);
    assert_eq!(state["connected"], json!([false, true]));
}

#[tokio::test(start_paused = true)]
async fn losing_the_host_in_the_last_second_does_not_extend_an_unused_invitation() {
    let hub = hub();
    let mut a = Device::enter(&hub, Hello::Create, 32).await;
    a.event("room").await;
    advance(INVITE - Duration::from_secs(1)).await;
    a.room.send(Event::Gone { id: a.id }).await.unwrap();
    tokio::time::timeout(Duration::from_secs(2), a.room.closed())
        .await
        .expect("the five-minute invitation still occupies the only room");
    Device::enter(&hub, Hello::Create, 8).await;
}

#[tokio::test(start_paused = true)]
async fn a_second_disconnect_does_not_restart_the_first_players_grace_period() {
    let hub = hub();
    let a = Device::enter(&hub, Hello::Create, 32).await;
    let b = a.join(&hub, 32).await;
    b.room.send(Event::Gone { id: b.id }).await.unwrap();
    tokio::task::yield_now().await;
    advance(GRACE - Duration::from_secs(1)).await;
    a.room.send(Event::Gone { id: a.id }).await.unwrap();
    tokio::time::timeout(Duration::from_secs(2), a.room.closed())
        .await
        .expect("the room waited more than one reconnect window");
}
