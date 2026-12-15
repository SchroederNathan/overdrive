#![forbid(unsafe_code)]
use axum::serve::ListenerExt;
use overslop_server::{app, Config};
use std::{env, net::SocketAddr, path::PathBuf};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), String> {
    let addr: SocketAddr = env::var("OVERSLOP_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:8787".into())
        .parse()
        .map_err(|_| "invalid address; fix: set OVERSLOP_ADDR to a loopback IP and port")?;
    if !addr.ip().is_loopback() {
        return Err("unencrypted listener; fix: bind loopback and terminate public HTTPS at a reverse proxy".into());
    }
    let listener = TcpListener::bind(addr).await.map_err(|e| {
        format!("could not listen ({e}); fix: set OVERSLOP_ADDR to a free loopback port")
    })?;
    let bound = listener
        .local_addr()
        .map_err(|_| "no address; fix: set OVERSLOP_ADDR to a loopback IP and port")?;
    let origin = env::var("OVERSLOP_ORIGIN").unwrap_or_else(|_| format!("http://{bound}"));
    let capacity = env::var("OVERSLOP_ROOMS")
        .unwrap_or_else(|_| "128".into())
        .parse()
        .map_err(|_| "invalid room count; fix: use an integer from 1 to 4096")?;
    let config = Config::new(origin.clone(), capacity)?;
    let dist = env::var_os("OVERSLOP_DIST")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../web/dist"));
    let routes = app(config, Some(dist))?;
    // Build shared terrain and collision tables before the first room starts.
    game::coop::Squad::new(1, 0, exact_game_net::Seats::Four).step(Default::default());
    println!("OVERSLOP at {origin} (listening on {bound}, up to {capacity} rooms)");
    axum::serve(
        // Send each small update without waiting for a previous TCP acknowledgment.
        listener.tap_io(|tcp| {
            if let Err(e) = tcp.set_nodelay(true) {
                eprintln!("cannot enable TCP_NODELAY ({e}); fix: check the host TCP configuration");
            }
        }),
        routes.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async {
        let _ = tokio::signal::ctrl_c().await;
    })
    .await
    .map_err(|e| format!("server stopped ({e}); fix: restart on a free port"))
}
