//! The public listener serves one built game and accepts same-origin rooms.
//! No client can choose a seat, seed, position, reward, clock or checkpoint.
#![forbid(unsafe_code)]
mod arena;
mod browser;
mod lobby;
mod room;

use axum::{
    extract::{
        ws::{Message, WebSocket},
        ConnectInfo, State, WebSocketUpgrade,
    },
    http::{header, HeaderMap, HeaderValue, StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use futures_util::{SinkExt, StreamExt};
use lobby::{Event, Hello, Hub};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
use tokio::{
    sync::mpsc,
    time::{timeout, Instant},
};
use tower_http::{services::ServeFile, set_header::SetResponseHeaderLayer};

pub struct Config {
    origin: String,
    rooms: usize,
}

impl Config {
    pub fn new(origin: String, rooms: usize) -> Result<Self, String> {
        const FIX:&str="invalid public origin; fix: set OVERSLOP_ORIGIN to the exact HTTPS origin, or use HTTP on loopback";
        let uri = origin.parse::<Uri>().map_err(|_| FIX.to_string())?;
        let scheme = uri.scheme_str().ok_or(FIX)?;
        let host = uri.authority().ok_or(FIX)?;
        let local = matches!(host.host(), "127.0.0.1" | "localhost" | "[::1]");
        if (scheme != "https" && !(scheme == "http" && local))
            || host.as_str().contains('@')
            || host.host().is_empty()
            || origin != format!("{scheme}://{host}")
        {
            return Err(FIX.into());
        }
        if !(1..=4096).contains(&rooms) {
            return Err("invalid capacity; fix: set OVERSLOP_ROOMS between 1 and 4096".into());
        }
        Ok(Self { origin, rooms })
    }
}

/// Hash only scripts in the generated, trusted entry page. No dynamic inline
/// JavaScript, cross-origin dependencies or third-party analytics are needed.
fn policy(root: &Path, origin: &str) -> Result<HeaderValue, String> {
    let html=std::fs::read_to_string(root.join("index.html"))
        .map_err(|e|format!("no built game ({e}); fix: run ./game ship and set OVERSLOP_DIST to the output directory"))?;
    if !html.contains(&protocol())
        || ["fixture.wasm", "worker.mjs", "web/party.mjs"]
            .iter()
            .any(|path| !root.join(path).is_file())
    {
        return Err("missing or incompatible co-op page; fix: run ./game ship and build the server from the same checkout".into());
    }
    let mut scripts = String::new();
    for block in html.split("<script").skip(1) {
        let Some((_, tail)) = block.split_once('>') else {
            continue;
        };
        let Some((script, _)) = tail.split_once("</script>") else {
            continue;
        };
        let hash = STANDARD.encode(Sha256::digest(script.as_bytes()));
        scripts.push_str(&format!(" 'sha256-{hash}'"));
    }
    let ws = origin.replacen("http", "ws", 1);
    let rules=format!("default-src 'self'; script-src 'self' 'wasm-unsafe-eval'{scripts}; worker-src 'self' blob:; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self' {ws}; object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'none'");
    HeaderValue::from_str(&rules)
        .map_err(|_| "invalid page policy; fix: rebuild the web game".into())
}

const PUBLIC_FILES: &[&str] = &[
    "index.html",
    "favicon.ico",
    "web/icon.svg",
    "web/apple-touch-icon.png",
    "web/overslop.jpg",
    "web/couriers.webp",
    "web/racers.webp",
    "web/crosswind.webp",
    "web/routes.webp",
    "web/quality.mjs",
    "web/party.mjs",
    "web/directory.mjs",
    "names.json",
    "refusals.json",
    "fixture.wasm",
    "mixer.wasm",
    "worker.mjs",
    "host.mjs",
    "sound-worker.mjs",
    "sound.mjs",
    "worklet.mjs",
    "bridge-read.mjs",
    "wire.mjs",
    "worker-wire.mjs",
    "frames.mjs",
    "protocol.mjs",
    "record.mjs",
    "refusal.mjs",
    "schema.mjs",
    "ring/command-reader.mjs",
    "ring/reply-schema.mjs",
    "ring/ring.mjs",
    "ring/shared/replies.mjs",
];

pub fn app(config: Config, dist: Option<PathBuf>) -> Result<Router, String> {
    let mut routes = Router::new()
        .route("/coop", get(upgrade))
        .route("/lobbies", get(browser::list))
        .route("/healthz", get(|| async { "ok\n" }));
    if let Some(root) = dist {
        let rules = policy(&root, &config.origin)?;
        routes = routes.route_service("/", ServeFile::new(root.join("index.html")));
        // Both the shipped page and local unbundled builds include tooling
        // reports in the same directory. Only serve the game's asset names.
        for path in PUBLIC_FILES {
            routes = routes.route_service(&format!("/{path}"), ServeFile::new(root.join(path)));
        }
        routes = routes.layer(SetResponseHeaderLayer::overriding(
            header::CONTENT_SECURITY_POLICY,
            rules,
        ));
    }
    Ok(routes
        .with_state(Hub::new(config))
        .layer(SetResponseHeaderLayer::overriding(
            header::REFERRER_POLICY,
            HeaderValue::from_static("no-referrer"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-cache"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_FRAME_OPTIONS,
            HeaderValue::from_static("DENY"),
        )))
}

pub fn protocol() -> String {
    format!("overslop-v2.{:016x}", game::IDENTITY.logic)
}

async fn upgrade(
    State(hub): State<Arc<Hub>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    let ws = ws.protocols([protocol()]);
    if headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()) != Some(&hub.origin)
        || ws.selected_protocol().is_none()
    {
        return (
            StatusCode::FORBIDDEN,
            "fix: connect from the configured game page",
        )
            .into_response();
    }
    let Some(permit) = hub.admit(peer.ip()) else {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            "fix: wait before reconnecting",
        )
            .into_response();
    };
    ws.read_buffer_size(2048)
        .write_buffer_size(0)
        .max_write_buffer_size(65536)
        .max_message_size(512)
        .max_frame_size(512)
        .on_upgrade(move |socket| async move {
            let _permit = permit;
            connection(socket, hub).await;
        })
}

pub(crate) fn text(value: serde_json::Value) -> Message {
    Message::Text(value.to_string().into())
}
pub(crate) fn refusal(reason: &str) -> Message {
    text(json!({"type":"error","reason":reason}))
}

async fn connection(mut socket: WebSocket, hub: Arc<Hub>) {
    let Ok(Some(Ok(Message::Text(first)))) = timeout(Duration::from_secs(5), socket.recv()).await
    else {
        return;
    };
    let Ok(hello) = serde_json::from_str::<Hello>(first.as_str()) else {
        return;
    };
    let (out, mut replies) = mpsc::channel(32);
    let (room, id) = match hub.enter(hello, out) {
        Ok(route) => route,
        Err(reason) => {
            let _ = timeout(Duration::from_secs(1), socket.send(refusal(reason))).await;
            return;
        }
    };
    // The reader and bounded writer share a connection lifetime. A blocked
    // browser cannot stall the room clock or accumulate unbounded snapshots.
    let (mut writer, mut reader) = socket.split();
    let write = async {
        while let Some(msg) = replies.recv().await {
            if !matches!(
                timeout(Duration::from_secs(2), writer.send(msg)).await,
                Ok(Ok(()))
            ) {
                break;
            }
        }
        let _ = timeout(Duration::from_secs(1), writer.close()).await;
    };
    let read = async {
        let mut last = Instant::now();
        let mut tokens = 90.;
        let mut signals = 12.;
        while let Ok(Some(Ok(msg))) = timeout(Duration::from_secs(18), reader.next()).await {
            let now = Instant::now();
            tokens = (tokens + now.duration_since(last).as_secs_f32() * 90.).min(90.);
            signals = (signals + now.duration_since(last).as_secs_f32() * 6.).min(12.);
            last = now;
            if matches!(msg, Message::Text(_)) {
                if signals < 1. {
                    break;
                }
                signals -= 1.;
            }
            if tokens < 1. {
                break;
            }
            tokens -= 1.;
            match msg {
                Message::Close(_) => break,
                Message::Pong(_) | Message::Ping(_) => continue,
                packet => {
                    if room.try_send(Event::Packet { id, packet }).is_err() {
                        break;
                    }
                }
            }
        }
    };
    tokio::select! { _=read=>{}, _=write=>{} }
    let _ = room.send(Event::Gone { id }).await;
}
