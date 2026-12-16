use super::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

async fn listings(addr: SocketAddr) -> Value {
    let mut stream = TcpStream::connect(addr).await.unwrap();
    let request = format!("GET /lobbies HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut result = String::new();
    timeout(Duration::from_secs(3), stream.read_to_string(&mut result))
        .await
        .unwrap()
        .unwrap();
    let (headers, body) = result.split_once("\r\n\r\n").unwrap();
    assert!(headers.starts_with("HTTP/1.1 200 "));
    assert!(headers.contains("content-type: application/json"));
    assert!(headers.contains("cache-control: no-store"));
    serde_json::from_str(body).unwrap()
}

async fn host(addr: SocketAddr, mode: &str, name: &str) -> (Socket, Value, Value) {
    let mut host = open(addr, json!({"type":"host","mode":mode,"name":name})).await;
    let seat = event(&mut host, "seat").await;
    let room = event(&mut host, "room").await;
    assert_eq!(seat["slot"], 0);
    assert_eq!(seat["mode"], mode);
    assert!(seat.get("invite").is_none() && room.get("invite").is_none());
    assert_eq!(room["listing"]["name"], name);
    assert_ne!(room["listing"]["id"], seat["ticket"]);
    (host, seat, room["listing"].clone())
}

async fn enter(addr: SocketAddr, listing: &Value) -> Socket {
    open(addr, json!({"type":"enter","id":listing["id"]})).await
}

#[tokio::test]
async fn only_explicitly_public_lobbies_appear_until_the_host_starts() {
    let addr = start(4).await;
    let mut private = Vec::new();
    for kind in ["create", "teams", "free"] {
        let mut peer = open(addr, json!({"type":kind})).await;
        let seat = event(&mut peer, "seat").await;
        assert!(seat["invite"].is_string());
        private.push(peer);
    }
    assert_eq!(listings(addr).await, json!([]));
    let (mut host, _, listing) = host(addr, "teams", "Harbor League").await;
    let id = &listing["id"];
    assert_eq!(
        listings(addr).await,
        json!([{"id":id,"name":"Harbor League","mode":"teams","players":1,"open":7}])
    );
    let mut guest = enter(addr, &listing).await;
    let seat = event(&mut guest, "seat").await;
    assert_eq!(seat["slot"], 1);
    assert_eq!(event(&mut guest, "room").await["listing"], listing);
    let state = roster(&mut host, 2).await;
    assert!(state.get("invite").is_none());
    assert_eq!(
        listings(addr).await,
        json!([{"id":id,"name":"Harbor League","mode":"teams","players":2,"open":6}])
    );
    send(&mut host, json!({"type":"ready"})).await;
    assert_eq!(event(&mut host, "room").await["playing"], false);
    send(&mut guest, json!({"type":"ready"})).await;
    assert_eq!(event(&mut host, "room").await["ready"][1], true);
    send(&mut host, json!({"type":"ready"})).await;
    assert_eq!(binary(&mut host).await[0], game::crosswind::session::JOIN);
    assert_eq!(binary(&mut guest).await[0], game::crosswind::session::JOIN);
    assert_eq!(listings(addr).await, json!([]));
    let mut late = enter(addr, &listing).await;
    assert_eq!(event(&mut late, "error").await["reason"], "unavailable");
}

#[tokio::test]
async fn a_disconnected_host_is_unlisted_until_it_returns() {
    let addr = start(1).await;
    let (mut host, seat, listing) = host(addr, "free", "Late Shift").await;
    let mut guest = enter(addr, &listing).await;
    roster(&mut guest, 2).await;
    host.close(None).await.unwrap();
    assert_eq!(event(&mut guest, "room").await["connected"][0], false);
    assert_eq!(listings(addr).await, json!([]));
    assert_eq!(
        event(&mut enter(addr, &listing).await, "error").await["reason"],
        "unavailable"
    );
    let mut host = open(addr, json!({"type":"resume","ticket":seat["ticket"]})).await;
    assert_eq!(event(&mut host, "room").await["listing"], listing);
    assert_eq!(listings(addr).await[0]["id"], listing["id"]);
    send(&mut host, json!({"type":"leave"})).await;
    assert_eq!(event(&mut guest, "ended").await["reason"], "left");
    assert_eq!(listings(addr).await, json!([]));
}

#[tokio::test]
async fn lobby_names_are_short_plain_text_and_public_rooms_use_the_same_capacity() {
    let addr = start(1).await;
    for name in [
        "",
        "   ",
        "<b>",
        "line\nbreak",
        "A lobby name longer than twenty eight letters",
    ] {
        let mut s = open(addr, json!({"type":"host","mode":"free","name":name})).await;
        assert_eq!(event(&mut s, "error").await["reason"], "name");
    }
    let (_host, _, listing) = host(addr, "free", "Mika's room - 2").await;
    let mut s = open(addr, json!({"type":"teams"})).await;
    assert_eq!(event(&mut s, "error").await["reason"], "busy");
    assert_eq!(listing["id"].as_str().unwrap().len(), 16);
    assert_eq!(listings(addr).await.as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn the_last_open_seat_has_one_owner_and_can_be_refilled_after_leaving() {
    let addr = start(1).await;
    let (mut host, _, listing) = host(addr, "free", "Fast laps").await;
    let mut peers = Vec::new();
    for i in 1..7 {
        let mut guest = enter(addr, &listing).await;
        assert_eq!(event(&mut guest, "seat").await["slot"], i);
        peers.push(guest);
    }
    roster(&mut host, 7).await;
    assert_eq!(listings(addr).await[0]["open"], 1);
    let (mut a, mut b) = tokio::join!(enter(addr, &listing), enter(addr, &listing));
    let mut winners = 0;
    for s in [&mut a, &mut b] {
        let msg: Value = serde_json::from_str(next(s).await.to_text().unwrap()).unwrap();
        match msg["type"].as_str() {
            Some("seat") => {
                assert_eq!(msg["slot"], 7);
                winners += 1;
            }
            Some("error") => assert_eq!(msg["reason"], "unavailable"),
            _ => panic!("missing seat decision"),
        }
    }
    assert_eq!(winners, 1);
    roster(&mut host, 8).await;
    assert_eq!(listings(addr).await, json!([]));
    send(&mut peers[1], json!({"type":"leave"})).await;
    let updated = event(&mut host, "room").await;
    assert_eq!(updated["connected"][2], false);
    assert_eq!(updated["vacant"][2], true);
    assert_eq!(listings(addr).await[0]["open"], 1);
    let mut replacement = enter(addr, &listing).await;
    assert_eq!(event(&mut replacement, "seat").await["slot"], 2);
    assert_eq!(
        event(&mut host, "room").await["connected"],
        json!(vec![true; 8])
    );
    assert_eq!(listings(addr).await, json!([]));
}

#[tokio::test]
async fn reconnecting_keeps_a_seat_leaving_releases_it_and_compaction_tracks_the_survivor() {
    let addr = start(1).await;
    let (mut host, _, listing) = host(addr, "teams", "Fast laps").await;
    let mut a = enter(addr, &listing).await;
    let first = event(&mut a, "seat").await;
    let mut b = enter(addr, &listing).await;
    let second = event(&mut b, "seat").await;
    roster(&mut host, 3).await;
    a.close(None).await.unwrap();
    assert_eq!(event(&mut host, "room").await["vacant"][1], false);
    assert_eq!(listings(addr).await[0]["open"], 5);
    let resume = json!({"type":"resume","ticket":first["ticket"]});
    let mut a = open(addr, resume.clone()).await;
    assert_eq!(event(&mut a, "seat").await["slot"], 1);
    event(&mut host, "room").await;
    send(&mut a, json!({"type":"leave"})).await;
    assert_eq!(event(&mut host, "room").await["vacant"][1], true);
    let mut c = enter(addr, &listing).await;
    let third = event(&mut c, "seat").await;
    assert_eq!(third["slot"], 1);
    assert_ne!(third["ticket"], first["ticket"]);
    event(&mut host, "room").await;
    assert_eq!(
        event(&mut open(addr, resume).await, "error").await["reason"],
        "unavailable"
    );
    send(&mut c, json!({"type":"leave"})).await;
    event(&mut host, "room").await;
    send(&mut b, json!({"type":"ready"})).await;
    assert_eq!(event(&mut host, "room").await["ready"][2], true);
    send(&mut host, json!({"type":"ready"})).await;
    assert_eq!(binary(&mut b).await[5], 1);
    b.close(None).await.unwrap();
    while event(&mut host, "room").await["connected"][1] != false {}
    let mut back = open(addr, json!({"type":"resume","ticket":second["ticket"]})).await;
    assert_eq!(event(&mut back, "seat").await["slot"], 1);
    assert_eq!(binary(&mut back).await[5], 1);
}
