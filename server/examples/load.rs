//! Loopback measurement for benchmark.py. Two real WebSockets per room.
//! Every pair reconstructs a copy of the authority and checks its digest.
#![forbid(unsafe_code)]
extern crate game as rogue_shooter_exact;
#[path = "../../tests/pilot/party.rs"]
mod party;

use exact_game_core::data;
use exact_game_net::{Frame, Sample};
use futures_util::{SinkExt, StreamExt};
use game::{
    coop::{button, Duo},
    online,
};
use serde_json::{json, Value};
use std::{
    collections::VecDeque,
    sync::Arc,
    time::{Duration, Instant, SystemTime},
};
use tokio::{
    net::TcpStream,
    sync::{Barrier, Semaphore},
    task::JoinSet,
    time::timeout,
};
use tokio_tungstenite::{
    connect_async_with_config,
    tungstenite::{client::IntoClientRequest, Message},
    MaybeTlsStream, WebSocketStream,
};

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;
const FIX: &str = "fix: start the release host with server/benchmark.py";
type Result<T> = std::result::Result<T, String>;

async fn send(socket: &mut Socket, m: Message) -> Result<()> {
    socket
        .send(m)
        .await
        .map_err(|_| format!("closed socket; {FIX}"))
}
async fn receive(socket: &mut Socket) -> Result<Message> {
    loop {
        match timeout(Duration::from_secs(6), socket.next()).await {
            Ok(Some(Ok(m @ (Message::Text(_) | Message::Binary(_))))) => return Ok(m),
            Ok(Some(Ok(Message::Ping(_) | Message::Pong(_)))) => continue,
            _ => return Err(format!("lost room; {FIX}")),
        }
    }
}
async fn enter(port: u16, hello: Value) -> Result<(Socket, Value)> {
    let mut req = format!("ws://127.0.0.1:{port}/coop")
        .into_client_request()
        .unwrap();
    req.headers_mut().insert(
        "Origin",
        format!("http://127.0.0.1:{port}").parse().unwrap(),
    );
    req.headers_mut().insert(
        "Sec-WebSocket-Protocol",
        overslop_server::protocol().parse().unwrap(),
    );
    let (mut s, _) = connect_async_with_config(req, None, true)
        .await
        .map_err(|_| format!("local admission failed; {FIX}"))?;
    send(&mut s, Message::text(hello.to_string())).await?;
    if let Message::Text(raw) = receive(&mut s).await? {
        let seat: Value = serde_json::from_str(&raw).unwrap();
        if seat["type"] == "seat" {
            return Ok((s, seat));
        }
    }
    Err(format!("no seat; {FIX}"))
}
async fn binary(socket: &mut Socket, kind: u8) -> Result<(Vec<u8>, Instant)> {
    loop {
        match receive(socket).await? {
            Message::Binary(b) if b.first() == Some(&kind) => {
                return Ok((b.to_vec(), Instant::now()))
            }
            Message::Text(_) if kind == online::SNAPSHOT => (),
            _ => return Err(format!("unexpected room event; {FIX}")),
        }
    }
}

#[derive(Default)]
struct Results {
    ready_ms: u128,
    finished_ms: u128,
    ack: Vec<f64>,
    gaps: Vec<f64>,
    hz: Vec<f64>,
    digests: u64,
    battle: u64,
    payload: usize,
    commands: usize,
    checkpoint: usize,
    wiped_ticks: u64,
    max_lead: usize,
}
// Compare a browser sample with the intersection of all room intervals on
// this machine. Use monotonic time for every latency and rate measurement.
fn wall_ms() -> u128 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}
fn ms(t: Duration) -> f64 {
    t.as_secs_f64() * 1000.
}
fn percentiles(mut values: Vec<f64>) -> Value {
    values.sort_by(f64::total_cmp);
    let q =
        |v: f64| (values[((values.len() - 1) as f64 * v).round() as usize] * 1000.).round() / 1000.;
    json!({"min":q(0.),"p01":q(0.01),"p50":q(0.5),"p95":q(0.95),"p99":q(0.99),"max":q(1.),"n":values.len()})
}
struct Settings {
    port: u16,
    rooms: usize,
    warmup: u32,
    ticks: u32,
    gate: Barrier,
    admission: Semaphore,
}
async fn play(config: Arc<Settings>, index: usize) -> Result<Results> {
    let admission = config.admission.acquire().await.unwrap();
    let (mut a, host) = enter(config.port, json!({"type":"create"})).await?;
    let (mut b, _) = enter(config.port, json!({"type":"join","invite":host["invite"]})).await?;
    drop(admission);
    config.gate.wait().await;
    // Spread room starts over one display interval, as on a busy host.
    tokio::time::sleep(Duration::from_micros((16666 * index / config.rooms) as u64)).await;
    for socket in [&mut a, &mut b] {
        send(socket, Message::text(r#"{"type":"ready"}"#)).await?;
    }
    let ((left, _), (right, _)) = tokio::try_join!(
        binary(&mut a, online::SNAPSHOT),
        binary(&mut b, online::SNAPSHOT)
    )?;
    if left[6..] != right[6..] || left[5] != 0 || right[5] != 1 {
        return Err(format!("seats disagree; {FIX}"));
    }
    let mut duo: Duo = data::decode(&left[18..]).map_err(|_| format!("bad checkpoint; {FIX}"))?;
    let mut players = [party::Pilot::default(), party::Pilot::default()];
    let mut pending: [VecDeque<(u32, Instant)>; 2] = Default::default();
    let mut result = Results {
        checkpoint: left.len(),
        ..Default::default()
    };
    let mut started = Instant::now();
    let mut previous = [started; 2];
    for tick in 1..=config.ticks + config.warmup {
        for (slot, s) in [&mut a, &mut b].into_iter().enumerate() {
            let mut controls = players[slot].input(&duo, slot);
            if duo.wiped() {
                controls.pressed |= button("retry");
            }
            let packet = Sample {
                sequence: tick,
                controls,
            };
            let mut bytes = vec![online::INPUT];
            bytes.extend(&left[1..5]);
            bytes.extend(data::encode(&packet));
            pending[slot].push_back((tick, Instant::now()));
            result.max_lead = result.max_lead.max(pending[slot].len());
            if tick > config.warmup {
                result.commands += bytes.len();
            }
            send(s, Message::binary(bytes)).await?;
        }
        let ((msg, at), (copy, bt)) =
            tokio::try_join!(binary(&mut a, online::FRAME), binary(&mut b, online::FRAME))?;
        if msg != copy || msg[1..5] != left[1..5] {
            return Err(format!("non-identical broadcasts; {FIX}"));
        }
        let frame: Frame = data::decode(&msg[5..45]).map_err(|_| format!("bad frame; {FIX}"))?;
        if frame.tick != tick {
            return Err(format!("gap at {tick}; {FIX}"));
        }
        if tick == config.warmup {
            started = at.max(bt);
            result.ready_ms = wall_ms();
        }
        for (slot, now) in [at, bt].into_iter().enumerate() {
            let ack = frame.players[slot].sequence;
            while let Some(&(n, since)) = pending[slot].front().filter(|p| p.0 <= ack) {
                if n > config.warmup {
                    result.ack.push(ms(now - since));
                }
                pending[slot].pop_front();
            }
            if tick > config.warmup {
                result.gaps.push(ms(now - previous[slot]));
            }
            previous[slot] = now;
        }
        duo.step(frame.players.map(|p| p.controls));
        if tick % online::DIGEST_PERIOD == 0 {
            if msg[45..] != online::digest(&duo).to_le_bytes() {
                return Err(format!("divergence at {tick}; {FIX}"));
            }
            if tick > config.warmup {
                result.digests += 1;
            }
        }
        if tick > config.warmup {
            result.payload += 2 * msg.len();
            result.battle += u64::from(duo.world.horde.remaining() > 0 && !duo.wiped());
            result.wiped_ticks += u64::from(duo.wiped());
        }
    }
    result.finished_ms = wall_ms();
    result
        .hz
        .push(f64::from(config.ticks) / (previous[0].max(previous[1]) - started).as_secs_f64());
    send(&mut a, Message::text(r#"{"type":"leave"}"#)).await?;
    Ok(result)
}

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [port, rooms, warmup, ticks] = args.as_slice() else {
        return Err(FIX.into());
    };
    let rooms: usize = rooms.parse().map_err(|_| FIX)?;
    let cfg = Arc::new(Settings {
        port: port.parse().map_err(|_| FIX)?,
        rooms,
        warmup: warmup.parse().map_err(|_| FIX)?,
        ticks: ticks.parse().map_err(|_| FIX)?,
        gate: Barrier::new(rooms),
        admission: Semaphore::new(8),
    });
    if !(1..=512).contains(&rooms)
        || !(1..=600).contains(&cfg.warmup)
        || !(120..=18000).contains(&cfg.ticks)
    {
        return Err(FIX.into());
    }
    // Real clients initialize the terrain before they ready up. Without this
    // step the first client tick blocks every pilot on the shared world data.
    let init = Instant::now();
    Duo::new(1, 0).step(Default::default());
    let pilot_setup_ms = (ms(init.elapsed()) * 1000.).round() / 1000.;
    let mut tasks = JoinSet::new();
    for i in 0..rooms {
        tasks.spawn(play(cfg.clone(), i));
    }
    let mut total = Results {
        finished_ms: u128::MAX,
        ..Results::default()
    };
    while let Some(result) = tasks.join_next().await {
        let row = result.map_err(|_| "pilot failed; fix: check the room and retry")??;
        total.ready_ms = total.ready_ms.max(row.ready_ms);
        total.finished_ms = total.finished_ms.min(row.finished_ms);
        total.hz.extend(row.hz);
        total.ack.extend(row.ack);
        total.gaps.extend(row.gaps);
        total.payload += row.payload;
        total.commands += row.commands;
        total.battle += row.battle;
        total.wiped_ticks += row.wiped_ticks;
        total.digests += row.digests;
        total.max_lead = total.max_lead.max(row.max_lead);
        total.checkpoint = total.checkpoint.max(row.checkpoint);
    }
    let ticks = rooms * cfg.ticks as usize;
    let seconds: f64 = total.hz.iter().map(|hz| f64::from(cfg.ticks) / hz).sum();
    let per_player = |bytes: usize| (bytes as f64 / (2. * seconds)).round() as u64;
    println!(
        "{}",
        json!({"pilot_setup_ms":pilot_setup_ms,"rooms":rooms,"players":2*rooms,"warmup":cfg.warmup,"measured_ticks_per_room":cfg.ticks,
        "all_rooms_active_ms":[total.ready_ms,total.finished_ms],
        "combat_ticks":total.battle,"wiped_ticks":total.wiped_ticks,"digests_verified":total.digests,"frames_verified":2*ticks,
        "checkpoint_bytes":total.checkpoint,"downlink_bytes_per_player_s":per_player(total.payload),
        "uplink_bytes_per_player_s":per_player(total.commands),"peak_pending":total.max_lead,
        "room_hz":percentiles(total.hz),"ack_ms":percentiles(total.ack),"frame_gap_ms":percentiles(total.gaps)})
    );
    Ok(())
}
