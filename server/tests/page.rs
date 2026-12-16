//! The public HTTP surface consists of the game and its explicitly published assets.
use overslop_server::{app, protocol, Config};
use std::{fs, net::SocketAddr, path::PathBuf, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    time::timeout,
};

struct Page(PathBuf);

impl Page {
    fn fixture() -> Self {
        let id = getrandom::u64().unwrap();
        let page = Self(std::env::temp_dir().join(format!("overslop-page-{id:x}")));
        fs::create_dir(&page.0).unwrap();
        fs::create_dir(page.0.join("web")).unwrap();
        for asset in [
            "worker.mjs",
            "fixture.wasm",
            "web/party.mjs",
            "web/directory.mjs",
            "names.json",
            "refusals.json",
            "ledger.json",
            "notes.txt",
            "web/unpublished.mjs",
        ] {
            fs::write(page.0.join(asset), asset).unwrap();
        }
        fs::write(
            page.0.join("index.html"),
            format!("<script>'{}'</script>", protocol()),
        )
        .unwrap();
        page
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

async fn get(addr: SocketAddr, path: &str) -> String {
    let mut stream = TcpStream::connect(addr).await.unwrap();
    stream
        .write_all(
            format!("GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n").as_bytes(),
        )
        .await
        .unwrap();
    let mut result = String::new();
    timeout(Duration::from_secs(3), stream.read_to_string(&mut result))
        .await
        .unwrap()
        .unwrap();
    result
}

#[tokio::test]
async fn publish_the_game_with_its_policy_and_keep_build_reports_private() {
    let page = Page::fixture();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let config = Config::new(format!("http://{addr}"), 1).unwrap();
    let router = app(config, Some(page.0.clone())).unwrap();
    let task = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let root = get(addr, "/").await;
    assert!(root.starts_with("HTTP/1.1 200 ") && root.contains(&protocol()));
    assert!(root.contains("content-security-policy:") && root.contains("'sha256-"));
    assert!(root.contains("referrer-policy: no-referrer"));
    assert!(root.contains("x-content-type-options: nosniff"));
    for path in [
        "/index.html",
        "/web/party.mjs",
        "/web/directory.mjs",
        "/lobbies",
        "/worker.mjs",
        "/fixture.wasm",
        "/names.json",
        "/refusals.json",
        "/healthz",
    ] {
        assert!(get(addr, path).await.starts_with("HTTP/1.1 200 "), "{path}");
    }
    for path in ["/ledger.json", "/notes.txt", "/web/unpublished.mjs"] {
        assert!(get(addr, path).await.starts_with("HTTP/1.1 404 "), "{path}");
    }
    task.abort();
}

#[test]
fn a_stale_page_cannot_advertise_incompatible_rooms() {
    let page = Page::fixture();
    let config = Config::new("https://play.example.org".into(), 1).unwrap();
    fs::write(
        page.0.join("index.html"),
        "<script>'overslop-v2.stale'</script>",
    )
    .unwrap();
    assert!(app(config, Some(page.0.clone())).is_err_and(|e| e.contains("fix:")));
}
