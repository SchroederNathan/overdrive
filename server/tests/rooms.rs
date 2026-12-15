//! Run the real HTTP upgrade, invitation, ready and recovery protocol on loopback.
use futures_util::{SinkExt, StreamExt};
use game::{coop::Duo, online};
use overslop_server::{app, Config};
use serde_json::{json, Value};
use std::{net::SocketAddr, time::Duration};
use tokio::{
    net::{TcpListener, TcpStream},
    time::timeout,
};
use tokio_tungstenite::{
    connect_async,
    tungstenite::{client::IntoClientRequest, Message},
    MaybeTlsStream, WebSocketStream,
};

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;
async fn start(cap: usize) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let config = Config::new(format!("http://{addr}"), cap).unwrap();
    let router = app(config, None).unwrap();
    tokio::spawn(async move {
        axum::serve(
            listener,
            router.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .unwrap()
    });
    addr
}

async fn open(addr: SocketAddr, hello: Value) -> Socket {
    let mut req = format!("ws://{addr}/coop").into_client_request().unwrap();
    req.headers_mut()
        .insert("Origin", format!("http://{addr}").parse().unwrap());
    req.headers_mut().insert(
        "Sec-WebSocket-Protocol",
        overslop_server::protocol().parse().unwrap(),
    );
    let (mut socket, _) = connect_async(req).await.unwrap();
    send(&mut socket, hello).await;
    socket
}
async fn send(s: &mut Socket, msg: Value) {
    s.send(Message::text(msg.to_string())).await.unwrap();
}
async fn next(s: &mut Socket) -> Message {
    timeout(Duration::from_secs(3), s.next())
        .await
        .expect("socket deadline")
        .expect("socket closed")
        .unwrap()
}
async fn event(s: &mut Socket, kind: &str) -> Value {
    for _ in 0..64 {
        if let Message::Text(text) = next(s).await {
            let data: Value = serde_json::from_str(text.as_str()).unwrap();
            if data["type"] == kind {
                return data;
            }
            assert_ne!(
                data["type"], "error",
                "expected {kind}, got {}",
                data["reason"]
            );
        }
    }
    panic!("missing room status")
}
async fn binary(s: &mut Socket) -> Vec<u8> {
    for _ in 0..16 {
        if let Message::Binary(bytes) = next(s).await {
            return bytes.to_vec();
        }
    }
    panic!("missing binary update")
}
async fn pair(addr: SocketAddr) -> (Socket, Socket, Value, Value) {
    let mut host = open(addr, json!({"type":"create"})).await;
    let first = event(&mut host, "seat").await;
    let mut friend = open(addr, json!({"type":"join","invite":first["invite"]})).await;
    let second = event(&mut friend, "seat").await;
    (host, friend, first, second)
}

#[tokio::test]
async fn invite_admits_one_friend_and_both_start_from_identical_state() {
    let addr = start(3).await;
    let (mut a, mut b, host, guest) = pair(addr).await;
    assert_eq!(
        (host["slot"].as_u64(), guest["slot"].as_u64()),
        (Some(0), Some(1))
    );
    assert_ne!(host["ticket"], guest["ticket"]);
    assert_ne!(host["ticket"], host["invite"]);
    assert!(guest.get("invite").is_none());
    let mut extra = open(addr, json!({"type":"join","invite":host["invite"]})).await;
    assert_eq!(event(&mut extra, "error").await["reason"], "unavailable");
    send(&mut a, json!({"type":"ready"})).await;
    send(&mut b, json!({"type":"ready"})).await;
    let (left, right) = (binary(&mut a).await, binary(&mut b).await);
    assert_eq!((left[0], left[5], right[5]), (online::SNAPSHOT, 0, 1));
    assert_eq!(&left[6..], &right[6..]);
    let _: Duo = exact_game_core::data::decode(&left[18..]).unwrap();
    assert_eq!(binary(&mut a).await, binary(&mut b).await);
    send(&mut a, json!({"type":"leave"})).await;
    event(&mut b, "ended").await;
}

#[tokio::test]
async fn resume_holds_clock_and_restarts_both_streams_at_one_checkpoint() {
    let addr = start(1).await;
    let (mut a, mut b, _, guest) = pair(addr).await;
    for s in [&mut a, &mut b] {
        send(s, json!({"type":"ready"})).await;
    }
    let first = binary(&mut a).await;
    binary(&mut b).await;
    for _ in 0..3 {
        binary(&mut a).await;
    }
    b.close(None).await.unwrap();
    let state = event(&mut a, "room").await;
    assert_eq!(state["connected"], json!([true, false]));
    let tick = state["tick"].as_u64().unwrap();
    let mut b = open(addr, json!({"type":"resume","ticket":guest["ticket"]})).await;
    let returned = event(&mut b, "seat").await;
    assert_eq!(returned["slot"], 1);
    send(&mut b, json!({"type":"ready"})).await;
    let (left, right) = (binary(&mut a).await, binary(&mut b).await);
    assert_eq!(left[0], online::SNAPSHOT);
    assert_eq!(&left[6..], &right[6..]);
    assert_ne!(&left[1..5], &first[1..5]);
    assert_eq!(
        u32::from_le_bytes(left[6..10].try_into().unwrap()) as u64,
        tick
    );
}

#[tokio::test]
async fn room_limit_releases_on_leave_and_routes_do_not_cross() {
    let addr = start(1).await;
    let (mut a, mut b, _, _) = pair(addr).await;
    let mut other = open(addr, json!({"type":"create"})).await;
    assert_eq!(event(&mut other, "error").await["reason"], "busy");
    send(&mut b, json!({"type":"leave"})).await;
    event(&mut a, "ended").await;
    let mut next = open(addr, json!({"type":"create"})).await;
    assert_eq!(event(&mut next, "seat").await["slot"], 0);
}

#[test]
fn cleartext_binds_to_local_play_and_origin_is_canonical() {
    for origin in [
        "http://example.com",
        "https://example.com/path",
        "https://example.com?query",
        "https://user@example.com",
        "*",
        "",
    ] {
        assert!(Config::new(origin.into(), 2).is_err());
    }
    assert!(Config::new("https://play.example.com".into(), 2).is_ok());
    assert!(Config::new("http://localhost:8787".into(), 0).is_err());
}

#[tokio::test]
async fn recovery_right_after_ready_advances_the_epoch_without_ejecting_either_player() {
    let addr = start(1).await;
    let (mut a, mut b, _, _) = pair(addr).await;
    for s in [&mut a, &mut b] {
        send(s, json!({"type":"ready"})).await;
    }
    let first = binary(&mut a).await;
    let _ = binary(&mut b).await;
    let mut request = vec![online::SYNC];
    request.extend_from_slice(&first[1..5]);
    a.send(Message::binary(request)).await.unwrap();
    for s in [&mut a, &mut b] {
        let mut next = binary(s).await;
        while next[0] == online::FRAME {
            next = binary(s).await;
        }
        assert_eq!(next[0], online::SNAPSHOT);
        assert_ne!(next[1..5], first[1..5]);
    }
}

#[tokio::test]
async fn pausing_either_seat_holds_time_and_resume_requires_a_fresh_checkpoint() {
    let addr = start(1).await;
    let (mut a, mut b, _, _) = pair(addr).await;
    for s in [&mut a, &mut b] {
        send(s, json!({"type":"ready"})).await;
    }
    let first = binary(&mut a).await;
    let _ = binary(&mut b).await;
    let _ = binary(&mut b).await;
    send(&mut b, json!({"type":"pause"})).await;
    let paused = event(&mut a, "room").await;
    assert_eq!(paused["playing"], false);
    assert_eq!(paused["ready"], json!([true, false]));
    tokio::time::sleep(Duration::from_millis(55)).await;
    send(&mut b, json!({"type":"ready"})).await;
    let resumed = binary(&mut a).await;
    assert_eq!(resumed[0], online::SNAPSHOT);
    assert_ne!(resumed[1..5], first[1..5]);
    assert_eq!(
        paused["tick"],
        u32::from_le_bytes(resumed[6..10].try_into().unwrap())
    );
}

#[test]
fn browser_and_server_advertise_the_same_rules() {
    let page = include_str!("../../web/index.html");
    assert!(page.contains(&format!("'{}'", overslop_server::protocol())));
}
