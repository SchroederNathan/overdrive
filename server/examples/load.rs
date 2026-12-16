//! Loopback measurement for benchmark.py. One real WebSocket per player.
//! Verify co-op replay digests or every arena snapshot across eight peers.
#![forbid(unsafe_code)]
#[path = "load/arena.rs"]
mod arena;
extern crate game as rogue_shooter_exact;
#[path = "../../tests/pilot/party.rs"]
mod party;

use exact_game_core::data;
use exact_game_net::{Frame, Sample, Seats};
use futures_util::{future::try_join_all, SinkExt, StreamExt};
use game::{
    coop::{button, Squad},
    crosswind::{session::JOIN, Mode, MAX},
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
    tungstenite::{client::IntoClientRequest, Error as SocketError, Message},
    MaybeTlsStream, WebSocketStream,
};

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;
const FIX: &str = "fix: start the release host with server/benchmark.py";
const REDUCE: &str = "fix: retry with fewer rooms and check host and driver load separately";
type Result<T> = std::result::Result<T, String>;

// Preserve useful diagnostics while keeping message bodies out of reports.
fn transport(action: &str, error: SocketError) -> String {
    let cause = match error {
        SocketError::Io(e) => format!("{:?}", e.kind()),
        SocketError::Protocol(_) => "protocol".to_string(),
        SocketError::Capacity(_) => "capacity".to_string(),
        _ => "connection ended".to_string(),
    };
    format!("socket {action} failed ({cause}); {REDUCE}")
}

async fn send(socket: &mut Socket, m: Message) -> Result<()> {
    socket.send(m).await.map_err(|e| transport("write", e))
}
async fn receive(socket: &mut Socket) -> Result<Message> {
    loop {
        match timeout(Duration::from_secs(6), socket.next()).await {
            Ok(Some(Ok(m @ (Message::Text(_) | Message::Binary(_))))) => return Ok(m),
            Ok(Some(Ok(Message::Ping(_) | Message::Pong(_)))) => continue,
            Err(_) => return Err(format!("no room message for six seconds; {REDUCE}")),
            Ok(None) => return Err(format!("room stream ended; {REDUCE}")),
            Ok(Some(Err(e))) => return Err(transport("read", e)),
            Ok(Some(Ok(Message::Close(_)))) => {
                return Err(format!("host closed a connection; {REDUCE}"))
            }
            Ok(Some(Ok(Message::Frame(_)))) => return Err(format!("raw frame; {FIX}")),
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
            Message::Text(_) if matches!(kind, online::SNAPSHOT | JOIN) => (),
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
    window_waits: usize,
    warmup_waits: usize,
    eliminations: u64,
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
#[derive(Clone, Copy)]
enum Roster {
    Coop(Seats),
    Arena(Mode),
}
impl Roster {
    fn count(self) -> usize {
        match self {
            Self::Coop(n) => n.count(),
            Self::Arena(_) => MAX,
        }
    }
    fn hello(self) -> &'static str {
        match self {
            Self::Coop(_) => "create",
            Self::Arena(Mode::Teams) => "teams",
            Self::Arena(Mode::FreeForAll) => "free",
        }
    }
}
struct Settings {
    port: u16,
    rooms: usize,
    roster: Roster,
    warmup: u32,
    ticks: u32,
    gate: Barrier,
    admission: Semaphore,
}
async fn play(config: Arc<Settings>, index: usize) -> Result<Results> {
    let admission = config.admission.acquire().await.unwrap();
    let n = config.roster.count();
    let (host, _) = enter(config.port, json!({"type":config.roster.hello()})).await?;
    let mut sockets = vec![host];
    for i in 1..n {
        let invite = loop {
            let Message::Text(raw) = receive(&mut sockets[0]).await? else {
                return Err(format!("missing invitation; {FIX}"));
            };
            let info: Value =
                serde_json::from_str(&raw).map_err(|_| format!("bad roster; {FIX}"))?;
            if info["type"] == "room" && info["connected"].as_array().is_some_and(|r| r.len() == i)
            {
                break info["invite"].clone();
            }
        };
        let (guest, info) = enter(config.port, json!({"type":"join","invite":invite})).await?;
        if info["slot"] != i {
            return Err(format!("unexpected seat; {FIX}"));
        }
        sockets.push(guest);
    }
    drop(admission);
    config.gate.wait().await;
    // Spread room starts over one display interval, as on a busy host.
    tokio::time::sleep(Duration::from_micros((16666 * index / config.rooms) as u64)).await;
    let seats = match config.roster {
        Roster::Arena(mode) => return arena::measure(&config, sockets, mode).await,
        Roster::Coop(seats) => seats,
    };
    for socket in &mut sockets {
        send(socket, Message::text(r#"{"type":"ready"}"#)).await?;
    }
    let snapshots = try_join_all(sockets.iter_mut().map(|s| binary(s, online::SNAPSHOT))).await?;
    let left = &snapshots[0].0;
    if snapshots
        .iter()
        .enumerate()
        .any(|(i, (s, _))| s.len() <= 18 || s[6..] != left[6..] || usize::from(s[5]) != i)
    {
        return Err(format!("seats disagree; {FIX}"));
    }
    let mut game: Squad =
        data::decode(&left[18..]).map_err(|_| format!("bad checkpoint; {FIX}"))?;
    if game.seats() != seats || left[10..18] != online::digest(&game).to_le_bytes() {
        return Err(format!("checkpoint mismatch; {FIX}"));
    }
    let end = 5 + seats.frame_bytes();
    let mut players: Vec<_> = (0..n).map(|_| party::Pilot::default()).collect();
    let mut pending = vec![VecDeque::<(u32, Instant)>::new(); n];
    let mut result = Results {
        checkpoint: left.len(),
        ..Default::default()
    };
    let mut started = Instant::now();
    let mut previous = vec![started; n];
    for tick in 1..=config.ticks + config.warmup {
        for (slot, s) in sockets.iter_mut().enumerate() {
            let mut controls = players[slot].input(&game, slot);
            if game.wiped() {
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
        let messages = try_join_all(sockets.iter_mut().map(|s| binary(s, online::FRAME))).await?;
        let msg = &messages[0].0;
        if msg.len() < end
            || messages.iter().any(|(copy, _)| msg != copy)
            || msg[1..5] != left[1..5]
        {
            return Err(format!("non-identical broadcasts; {FIX}"));
        }
        let frame: Frame = data::decode(&msg[5..end]).map_err(|_| format!("bad frame; {FIX}"))?;
        if frame.tick != tick
            || frame.players.len() != n
            || msg.len() != end + 8 * usize::from(tick.is_multiple_of(online::DIGEST_PERIOD))
        {
            return Err(format!("gap at {tick}; {FIX}"));
        }
        if tick == config.warmup {
            started = messages.iter().map(|(_, time)| *time).max().unwrap();
            result.ready_ms = wall_ms();
        }
        for (slot, (_, now)) in messages.iter().enumerate() {
            let now = *now;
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
        game.step(frame.controls());
        if tick % online::DIGEST_PERIOD == 0 {
            if msg[end..] != online::digest(&game).to_le_bytes() {
                return Err(format!("divergence at {tick}; {FIX}"));
            }
            if tick > config.warmup {
                result.digests += 1;
            }
        }
        if tick > config.warmup {
            result.payload += n * msg.len();
            result.battle += u64::from(game.world.horde.remaining() > 0 && !game.wiped());
            result.wiped_ticks += u64::from(game.wiped());
        }
    }
    result.finished_ms = wall_ms();
    result
        .hz
        .push(f64::from(config.ticks) / (*previous.iter().max().unwrap() - started).as_secs_f64());
    send(&mut sockets[0], Message::text(r#"{"type":"leave"}"#)).await?;
    Ok(result)
}

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let [option, port, slot] = args.as_slice() {
        if option == "--join-arena" {
            return arena::join(
                port.parse().map_err(|_| FIX)?,
                slot.parse().map_err(|_| FIX)?,
            )
            .await;
        }
    }
    let [port, rooms, warmup, ticks, size] = args.as_slice() else {
        return Err(FIX.into());
    };
    let rooms: usize = rooms.parse().map_err(|_| FIX)?;
    let cfg = Arc::new(Settings {
        port: port.parse().map_err(|_| FIX)?,
        rooms,
        roster: match size.as_str() {
            "teams" => Roster::Arena(Mode::Teams),
            "free" => Roster::Arena(Mode::FreeForAll),
            _ => Roster::Coop(Seats::new(size.parse().map_err(|_| FIX)?).map_err(|_| FIX)?),
        },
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
    match cfg.roster {
        Roster::Coop(seats) => Squad::new(1, 0, seats).step(Default::default()),
        Roster::Arena(_) => {
            if cfg.ticks % 2 != 0 || cfg.warmup % 2 != 0 {
                return Err("partial arena update; fix: use even --ticks and --warmup".into());
            }
            game::crosswind::map::blocks();
            game::crosswind::map::anchors();
        }
    }
    let pilot_setup_ms = (ms(init.elapsed()) * 1000.).round() / 1000.;
    let mut tasks = JoinSet::new();
    for i in 0..rooms {
        let config = cfg.clone();
        tasks.spawn(async move {
            play(config, i)
                .await
                .map_err(|reason| format!("room {}: {reason}", i + 1))
        });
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
        total.eliminations += row.eliminations;
        total.window_waits += row.window_waits;
        total.warmup_waits += row.warmup_waits;
        total.max_lead = total.max_lead.max(row.max_lead);
        total.checkpoint = total.checkpoint.max(row.checkpoint);
    }
    if total.ack.is_empty() {
        return Err(format!("no controls acknowledged; {REDUCE}"));
    }
    let ticks = rooms * cfg.ticks as usize;
    let seconds: f64 = total.hz.iter().map(|hz| f64::from(cfg.ticks) / hz).sum();
    let n = cfg.roster.count();
    let stride = if matches!(cfg.roster, Roster::Arena(_)) {
        2
    } else {
        1
    };
    let per_player = |bytes: usize| (bytes as f64 / (n as f64 * seconds)).round() as u64;
    println!(
        "{}",
        json!({"mode":cfg.roster.hello(),"eliminations":total.eliminations,"pilot_setup_ms":pilot_setup_ms,"rooms":rooms,"players":n*rooms,"players_per_room":n,"warmup":cfg.warmup,"measured_ticks_per_room":cfg.ticks,
        "all_rooms_active_ms":[total.ready_ms,total.finished_ms],
        "combat_ticks":total.battle,"wiped_ticks":total.wiped_ticks,"digests_verified":total.digests,"frames_verified":n*ticks/stride,
        "checkpoint_bytes":total.checkpoint,"downlink_bytes_per_player_s":per_player(total.payload),
        "uplink_bytes_per_player_s":per_player(total.commands),"peak_pending":total.max_lead,
        "window_waits":total.window_waits,"warmup_waits":total.warmup_waits,
        "room_hz":percentiles(total.hz),"ack_ms":percentiles(total.ack),"frame_gap_ms":percentiles(total.gaps)})
    );
    Ok(())
}
