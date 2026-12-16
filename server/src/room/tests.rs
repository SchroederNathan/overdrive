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
    for create in [Hello::Create, Hello::Teams, Hello::Free] {
        check_lobby_expiry(create).await;
    }
}

async fn check_lobby_expiry(create: Hello) {
    let hub = hub();
    let a = Device::enter(&hub, create, 100).await;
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
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(1), again.event("ended"))
            .await
            .expect("reconnecting must not extend the original deadline")["reason"],
        "expired"
    );
    let (tx, _) = mpsc::channel(1);
    assert!(matches!(
        hub.enter(Hello::Resume { ticket }, tx),
        Err("unavailable")
    ));
    Device::enter(&hub, Hello::Create, 8).await;
}

#[tokio::test(start_paused = true)]
async fn an_abandoned_arena_lobby_releases_its_slot_after_one_grace_period() {
    let hub = hub();
    let mut a = Device::enter(&hub, Hello::Teams, 32).await;
    a.event("room").await;
    a.room.send(Event::Gone { id: a.id }).await.unwrap();
    tokio::task::yield_now().await;
    advance(GRACE - Duration::from_secs(1)).await;
    assert!(!a.room.is_closed());
    tokio::time::timeout(Duration::from_secs(2), a.room.closed())
        .await
        .unwrap();
    Device::enter(&hub, Hello::Free, 8).await;
}

#[tokio::test(start_paused = true)]
async fn public_seats_reopen_after_grace_but_an_absent_host_ends_the_lobby() {
    let hub = hub();
    let mut host = Device::enter(
        &hub,
        Hello::Host {
            mode: "free".into(),
            name: "Bay".into(),
        },
        128,
    )
    .await;
    let id = host.event("room").await["listing"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let mut guest = Device::enter(&hub, Hello::Enter { id: id.clone() }, 128).await;
    let old = guest.seat["ticket"].as_str().unwrap().to_string();
    host.event("room").await;
    guest.room.send(Event::Gone { id: guest.id }).await.unwrap();
    assert_eq!(host.event("room").await["vacant"][1], false);
    advance(GRACE - Duration::from_secs(1)).await;
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), host.event("room"))
            .await
            .unwrap()["vacant"][1],
        true
    );
    assert!(matches!(
        hub.enter(Hello::Resume { ticket: old }, mpsc::channel(1).0),
        Err("unavailable")
    ));
    guest = Device::enter(&hub, Hello::Enter { id }, 128).await;
    assert_eq!(guest.seat["slot"], 1);
    host.room.send(Event::Gone { id: host.id }).await.unwrap();
    while guest.event("room").await["connected"][0] == true {}
    advance(GRACE).await;
    assert_eq!(guest.event("ended").await["reason"], "expired");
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

impl Device {
    async fn binary(&mut self) -> Vec<u8> {
        while let Some(m) = self.messages.recv().await {
            if let Message::Binary(bytes) = m {
                return bytes.to_vec();
            }
        }
        panic!("missing arena frame")
    }
}

#[tokio::test(start_paused = true)]
async fn two_full_arena_matches_agree_with_all_eight_seats_through_rematch() {
    use exact_game_core::data;
    use exact_game_net::Sample;
    use game::crosswind::{session, Match, Mode, Pilot, Sight, LIMIT, MAX};
    for mode in [Mode::Teams, Mode::FreeForAll] {
        let hub = hub();
        let host = Device::enter(
            &hub,
            if mode == Mode::Teams {
                Hello::Teams
            } else {
                Hello::Free
            },
            32,
        )
        .await;
        let mut players = vec![host];
        for _ in 1..MAX {
            let status = players[0].event("room").await;
            let invite = status["invite"].as_str().unwrap().to_owned();
            players.push(Device::enter(&hub, Hello::Join { invite }, 32).await);
        }
        for p in players.iter().cycle().skip(1).take(MAX) {
            p.ready().await;
        }
        let mut m = Match::new(mode, MAX).unwrap();
        let mut pilots = [Pilot::default(); MAX];
        for (i, p) in players.iter_mut().enumerate() {
            assert_eq!(p.binary().await, session::join(1, i, &m));
        }
        let mut bytes = 0;
        let mut receipt = 0;
        while m.winner.is_none() {
            let seen = (receipt != 0).then(|| Sight::capture(&m));
            assert!(m.tick < LIMIT);
            for _ in 0..2 {
                let controls = std::array::from_fn(|i| pilots[i].input(&m, i));
                for (p, c) in players.iter().zip(controls) {
                    let b = session::command(
                        1,
                        Sample {
                            sequence: m.tick + 1,
                            controls: c,
                        },
                        receipt,
                    );
                    p.send(Message::Binary(b.into())).await;
                }
                m.step_seen(controls, [seen.as_ref(); MAX]);
                if m.winner.is_some() {
                    break;
                }
            }
            let frame = players[0].binary().await;
            let next = data::decode::<session::Broadcast>(&frame[5..])
                .unwrap()
                .receipt;
            assert_ne!(next, 0);
            assert_ne!(next, receipt);
            receipt = next;
            let expected = session::update(1, [m.tick; MAX], &m, receipt);
            assert!(frame == expected, "host diverged at tick {}", m.tick);
            bytes += expected.len();
            for (i, p) in players.iter_mut().enumerate().skip(1) {
                let frame = p.binary().await;
                assert!(
                    frame == expected,
                    "{mode:?} slot {i} diverged at tick {}",
                    m.tick
                );
            }
        }
        println!(
            "{mode:?} finished at tick {}, {} bytes per client, scores {:?}",
            m.tick,
            bytes,
            m.players.map(|p| p.kills)
        );
        for p in &mut players {
            let state = p.event("room").await;
            assert_eq!(state["complete"], true);
            assert_eq!(state["playing"], false);
            p.ready().await;
        }
        for (i, p) in players.iter_mut().enumerate() {
            assert_eq!(
                p.binary().await,
                session::join(2, i, &Match::new(mode, MAX).unwrap())
            );
        }
    }
}
