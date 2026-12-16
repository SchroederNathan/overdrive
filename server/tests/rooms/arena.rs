use super::*;
use exact_game_core::data;
use exact_game_net::{Controls, Sample};
use game::crosswind::{
    session::{self, Broadcast},
    Match, Mode,
};

async fn lobby(mode: &str, n: usize) -> (SocketAddr, Vec<Socket>, Vec<Value>) {
    let addr = start(1).await;
    let mut host = open(addr, json!({"type":mode})).await;
    let seat = event(&mut host, "seat").await;
    assert_eq!(seat["mode"], mode);
    let mut peers = vec![host];
    let mut seats = vec![seat];
    let mut link = seats[0]["invite"].clone();
    for i in 1..n {
        let hello = json!({"type":"join","invite":link});
        let mut guest = open(addr, hello.clone()).await;
        let seat = event(&mut guest, "seat").await;
        assert_eq!(seat["slot"], i);
        assert_eq!(seat["mode"], mode);
        assert!(seat["invite"].is_null());
        let mut duplicate = open(addr, hello).await;
        assert_eq!(
            event(&mut duplicate, "error").await["reason"],
            "unavailable"
        );
        let info = roster(&mut peers[0], i + 1).await;
        link = info["invite"].clone();
        assert_eq!(link.is_string(), i + 1 < 8);
        seats.push(seat);
        peers.push(guest);
    }
    for i in 1..n {
        send(&mut peers[i], json!({"type":"ready"})).await;
        assert_eq!(event(&mut peers[0], "room").await["ready"][i], true);
    }
    (addr, peers, seats)
}
async fn input(s: &mut Socket, epoch: u32, seq: u32) {
    let mut bytes = vec![online::INPUT];
    bytes.extend(epoch.to_le_bytes());
    bytes.extend(data::encode(&Sample {
        sequence: seq,
        controls: Controls {
            look: [50, 0],
            ..Controls::default()
        },
    }));
    bytes.extend(0_u64.to_le_bytes());
    s.send(Message::binary(bytes)).await.unwrap();
}
fn read(bytes: &[u8]) -> Broadcast {
    assert_eq!(bytes[0], session::UPDATE);
    data::decode(&bytes[5..]).unwrap()
}
async fn update(s: &mut Socket, ack: u32, i: usize) -> Broadcast {
    for _ in 0..30 {
        let state = read(&binary(s).await);
        if state.acks[i] == ack {
            return state;
        }
    }
    panic!("host did not acknowledge slot {i}")
}

#[tokio::test]
async fn eight_live_clients_share_one_authority_and_one_result_stream() {
    for mode in ["teams", "free"] {
        let (_, mut peers, _) = lobby(mode, 8).await;
        send(&mut peers[0], json!({"type":"ready"})).await;
        let mut first = None;
        for (i, peer) in peers.iter_mut().enumerate() {
            let bytes = binary(peer).await;
            assert_eq!((bytes[0], bytes[5]), (session::JOIN, i as u8));
            let m = data::decode::<Match>(&bytes[6..]).unwrap();
            assert_eq!(
                m,
                Match::new(
                    if mode == "teams" {
                        Mode::Teams
                    } else {
                        Mode::FreeForAll
                    },
                    8
                )
                .unwrap()
            );
            assert_eq!(online::unpack(&bytes).unwrap().0, 1);
            input(peer, 1, 1).await;
            let snapshot = binary(peer).await;
            assert_eq!(read(&snapshot).m.tick, 2);
            assert_eq!(&snapshot, first.get_or_insert(snapshot.clone()));
        }
        for peer in &mut peers {
            let state = update(peer, 1, 7).await;
            assert_eq!(state.acks, [1; 8]);
            assert_eq!(state.m.away, 0);
        }
    }
}

#[tokio::test]
async fn only_free_for_all_starts_with_three_and_only_the_host_can_lock() {
    for mode in ["teams", "free"] {
        let (_, mut peers, _) = lobby(mode, 3).await;
        send(&mut peers[0], json!({"type":"ready"})).await;
        let room = event(&mut peers[0], "room").await;
        assert_eq!(room["playing"], mode == "free");
        if mode == "teams" {
            assert_eq!(room["ready"], json!([false, true, true]));
            assert!(room["invite"].is_string());
        } else {
            assert_eq!(read(&binary_after_join(&mut peers[0]).await).m.count, 3);
        }
    }
}
async fn binary_after_join(s: &mut Socket) -> Vec<u8> {
    assert_eq!(binary(s).await[0], session::JOIN);
    binary(s).await
}

#[tokio::test]
async fn arena_rejoin_refreshes_only_the_missing_seat_and_never_pauses_the_clock() {
    let (addr, mut peers, seats) = lobby("teams", 4).await;
    send(&mut peers[0], json!({"type":"ready"})).await;
    for peer in &mut peers {
        binary_after_join(peer).await;
        input(peer, 1, 1).await;
    }
    update(&mut peers[0], 1, 3).await;
    send(&mut peers[3], json!({"type":"pause"})).await;
    let a = read(&binary(&mut peers[0]).await);
    peers.pop().unwrap().close(None).await.unwrap();
    let info = event(&mut peers[0], "room").await;
    assert_eq!(info["playing"], true);
    assert_eq!(info["connected"][3], false);
    input(&mut peers[0], 1, 2).await;
    let b = update(&mut peers[0], 2, 0).await;
    assert!(b.m.tick > a.m.tick && !b.m.present(3));
    let mut back = open(addr, json!({"type":"resume","ticket":seats[3]["ticket"]})).await;
    assert_eq!(event(&mut back, "seat").await["slot"], 3);
    let join = binary(&mut back).await;
    assert_eq!(join[0], session::JOIN);
    let epoch = online::unpack(&join).unwrap().0;
    assert!(epoch > 1);
    input(&mut back, epoch, 1).await;
    input(&mut peers[0], 1, 3).await;
    let c = update(&mut peers[0], 3, 0).await;
    assert!(c.m.tick > b.m.tick && c.m.present(3));
    assert_eq!(update(&mut back, 1, 3).await.m.count, 4);
    send(&mut back, json!({"type":"leave"})).await;
    input(&mut peers[0], 1, 4).await;
    assert!(update(&mut peers[0], 4, 0).await.m.tick > c.m.tick);
}

#[tokio::test]
async fn wrong_arena_command_shape_only_disconnects_the_sender() {
    let (_, mut peers, _) = lobby("free", 3).await;
    send(&mut peers[0], json!({"type":"ready"})).await;
    for peer in &mut peers {
        binary_after_join(peer).await;
    }
    peers[2]
        .send(Message::binary(vec![online::INPUT, 1, 0, 0, 0, 0]))
        .await
        .unwrap();
    let info = event(&mut peers[0], "room").await;
    assert_eq!(info["connected"], json!([true, true, false]));
    for (i, peer) in peers.iter_mut().take(2).enumerate() {
        input(peer, 1, 1).await;
        assert!(!update(peer, 1, i).await.m.present(2));
    }
}
