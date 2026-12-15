# OVERSLOP co-op measurements

At 512 simultaneous two-player rooms, both five-minute runs measured a median **59.997 Hz** per room. The corresponding 95th-percentile input acknowledgment times were **50.53 and 50.73 ms**. Shorter runs varied more. Keep the default of 128 rooms until you measure the intended host and network.

These tests ran on December 15, 2026 on a 15-core Apple M5 Pro with 24 GiB RAM and macOS 27.2.1. They used Rust 1.100.1, Chrome for Testing 159.0.8154.6, Node 26.13.0 and Bun 1.4.5. The game uses [Exact 64faf14596](https://github.com/expo/exact/pull/4774) and protocol `overslop-v1.d7d1011ead050028`. All sockets used loopback. Public internet latency, packet loss, region routing, real phones and production capacity remain unmeasured.

## Release host

The [driver](../server/examples/load.rs) opens two real WebSockets per room from a separate process. Each pair controls two automated players and simulates one independent copy of its room. It compares the broadcasts byte for byte, checks tick order, and compares its shared state hash to the server every 120 ticks. The pilots make purchases, play through waves and vote to retry after a wipe. These trials exclude browser rendering and TLS.

Each test starts a fresh host and excludes 120 warmup ticks from the timing sample. The duration column gives the measured ticks divided by 60. Room Hz uses the observed elapsed time. Gap measures the interval between received updates. Ack measures the time from sending input to receiving a frame that acknowledges it, including the server tick wait. Samples still pending at the end have no ack measurement. Each p95 or p99 pools individual observations across both seats and all rooms in one trial.

### Initial trials

| Rooms | Seconds | Median Hz | p95 gap ms | p95 ack ms | p99 ack ms | Mean CPU cores | Peak MiB |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 15 | 60.002 | 18.210 | 18.173 | 19.156 | 0.01 | 13.64 |
| 32 | 15 | 60.000 | 17.717 | 17.699 | 18.239 | 0.12 | 15.94 |
| 128 | 15 | 60.000 | 17.801 | 17.773 | 18.236 | 0.37 | 21.16 |
| 256 | 15 | 60.000 | 17.974 | 17.934 | 18.270 | 0.83 | 28.16 |
| 512 | 15 | 59.999 | 18.183 | 50.651 | 51.200 | 1.68 | 41.22 |
| 128 | 200 | 60.000 | 17.815 | 34.555 | 35.133 | 0.44 | 21.86 |
| 512 | 60 | 60.000 | 18.116 | 33.801 | 34.665 | 1.69 | 41.41 |
| 512 | 300 | 59.997 | 18.092 | 50.526 | 51.233 | 1.65 | 40.97 |

### Repeat trials

The repeat uses the packaged server with the room expiry fixes and the portable pilot. Both series use the same game simulation, protocol and WebGPU page. Room seeds, scheduling and other work on the machine vary. These measurements cannot isolate the effect of the code changes.

| Rooms | Seconds | Median Hz | p95 gap ms | p95 ack ms | p99 ack ms | Mean CPU cores | Peak MiB |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 15 | 59.997 | 18.430 | 18.414 | 19.164 | 0.01 | 13.56 |
| 32 | 15 | 59.943 | 18.228 | 33.722 | 36.486 | 0.12 | 16.11 |
| 128 | 15 | 59.864 | 18.699 | 50.352 | 52.019 | 0.36 | 21.59 |
| 256 | 15 | 59.999 | 17.899 | 17.857 | 18.185 | 0.76 | 27.41 |
| 512 | 15 | 58.257 | 22.547 | 93.832 | 132.975 | 1.16 | 41.05 |
| 128 | 200 | 59.965 | 18.197 | 51.110 | 55.308 | 0.35 | 21.16 |
| 512 | 60 | 59.982 | 18.222 | 51.148 | 56.573 | 1.28 | 38.73 |
| 512 | 300 | 59.997 | 18.140 | 50.732 | 51.268 | 1.55 | 41.05 |

The slower 15-second run at 512 rooms measured 58.257 Hz. Its largest gap between deliveries was 199.971 ms, with 11 inputs pending at peak. The same room count over 60 seconds reached 59.982 Hz. The per-room median can mask a stall.

Each five-minute run checked 18,432,000 frame deliveries and 76,800 shared state hashes. Across all 16 trials the driver verified 53,725,200 deliveries and 222,926 hashes without a divergence. The driver compares both frames before checking one digest per room per interval.

The [host measurements](../server/benchmark.py) use peak resident memory and CPU time divided by wall time over the entire server process lifetime. Client and GPU costs are separate. In the initial five-minute run the two players each sent about 1,380 and received 2,704 application bytes per second at 60 Hz. A checkpoint was 6,089 bytes. These rates exclude setup, checkpoints, heartbeats, WebSocket framing, network headers and encryption.

## Two browsers while other rooms play

The mixed tests, added delays and first HTTPS check used the initial server. One room ran two isolated Chromium processes at 1280 × 720 each. All other rooms used the pilot driver on the same computer. The entire ten-second browser sample fits inside the common active interval of the other rooms. The driver figures cover the full 1,680-tick measurement, including the browsers starting up. All clients in the browser pair received continuous tick sequences while connected, with matching checkpoints and zero requests to resynchronize.

| Total rooms | Sol / Tide fps | Sol / Tide p95 ack ms | Other rooms, median Hz | Other rooms, p95 ack ms |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 60.01 / 60.01 | 36.67 / 36.61 | — | — |
| 128 | 60.00 / 60.00 | 35.52 / 35.37 | 59.883 | 51.133 |
| 256 | 60.00 / 60.00 | 19.15 / 19.97 | 59.822 | 51.480 |
| 512 | 60.01 / 60.00 | 36.92 / 34.67 | 59.681 | 81.367 |

The [frame counter](../web/duo-lab.mjs) measures WebGPU canvas texture acquisitions per second in the worker. Display presentation and input-to-screen latency require separate measurements. The browser ack timer uses socket events observed by Playwright. Scheduling and tick alignment vary between runs. The 256-room sample alone gives no evidence that adding rooms improves latency.

At 512 rooms, the 511 pilot rooms had a p99 ack of 100.66 ms and a maximum of 284.97 ms. The browser pair's two measurements cannot represent the worst experience on that host.

## Delay and recovery

The [browser check](../web/check-duo.mjs) runs the optimized page. The delay tests add a deterministic 0–30 ms of jitter on top of each direction's delay and keep queued messages in order. The ack timer here includes both queues from application send to application receipt during the first phase of play. The renderer sample is ten seconds.

| Added delay each way | Sol / Tide fps | Sol / Tide p95 ack ms |
| --- | ---: | ---: |
| 80–110 ms | 60.00 / 60.00 | 237.3 / 231.3 |
| 180–210 ms | 60.00 / 60.00 | 430.9 / 430.1 |

The clients predicted locally during the delay. The 32-input window covers about 533 ms at 60 Hz. If that window fills, the view holds until an acknowledgment arrives. Separate native tests drive asymmetric delays and two stalls beyond the ordinary jitter range. Both clients eventually confirmed tick 1,800.

The [nginx HTTPS test](../server/check-https.mjs) played a separate round through two secure WebSockets with no added delay. Sol and Tide measured 59.6 / 59.7 fps and 36.69 / 36.54 ms p95 ack. The test paused and resumed, disconnected Tide and let the tab reconnect, then reloaded it. Both clients agreed at all four checkpoints. A second run with a touch guest in Chromium also passed. The proxy used an ephemeral local certificate.

## Extracted builds

The Apple silicon archive ran the same two-browser test through its included launcher. The direct run used a touch guest. The HTTPS run used a keyboard and mouse for both seats. Both clients agreed at all four checkpoints in each run, including automatic reconnection and a page reload. Neither client requested a resync.

| Mac launcher | Sol / Tide fps | Sol / Tide p95 ack ms |
| --- | ---: | ---: |
| HTTP on loopback | 60.01 / 60.00 | 17.37 / 33.92 |
| HTTPS through nginx | 60.01 / 60.01 | 37.78 / 37.80 |

The Linux tests extracted the ARM64 and x86-64 archives into fresh directories in a Debian guest. Each checked all 24 file hashes, launched `play` from outside the extracted directory and compared the served page and Wasm bytes with the originals. Two concurrent rooms per architecture verified another 2,400 deliveries and ten state hashes each. These checks are separate from the 16 timed host trials.

## Replay and engine cost

The [paired pilots](../tests/duo.rs) cleared the Hollow Court, entered round 31 on tick 11,606 and accounted for 547 defeats. In the [two-client replay](../tests/pilot/clients.rs), each client received updates in batches of six. The final shared-world digest was `5dd6f39f3777de4b`, matching the video recording. Each WebAssembly build replayed 36,460 events for Sol and 36,310 for Tide. Every one of the 11,607 state hashes per seat agreed with native Rust, including the final confirmation step. Omitting the first checkpoint failed the comparison at tick zero.

The macOS ARM64, Linux ARM64 and Linux x86-64 runs produced byte-identical replay files, event streams and per-tick hashes. Linux ran in a Debian ARM64 guest on the Mac, using QEMU user mode for the x86-64 tests. Each Linux target passed 16 server tests, 13 shared-game tests and six network tests. Each server served the release page and Wasm module and completed a two-socket run with 480 verified frame deliveries. The performance figures above are for macOS.

Both hardware WebGPU release checks produced the same rendering digest. The stable delivery occupied 5,861,528 Brotli bytes and the pinned nightly delivery occupied 5,814,934 bytes.

The [bridge benchmark](../web/bench-wire.mjs) compares the codec in the PR base `e5527fa520` with the game's Exact checkout. The worker writes a complete input message. The page sizes, encodes and decodes a byte sequence. The values below are median microseconds per operation across 31 alternating batches after warmup. Each batch runs 600 operations for the small payloads or eight for the 8 KiB payload. This isolates JavaScript codec cost from scheduling, rendering and socket traffic.

| Payload | Worker before / after µs | Page before / after µs |
| ---: | ---: | ---: |
| 23 bytes | 6.27 / 1.14 | 8.40 / 1.22 |
| 45 bytes | 9.81 / 1.08 | 14.99 / 1.34 |
| 8,192 bytes | 1,750.99 / 13.51 | 2,507.70 / 84.55 |

## Reproduce

Follow the [local verification setup](../server/README.md#verify-a-local-build) and build both release binaries. Run these commands from the game root. The load test needs a Unix host with enough open file descriptors for the two sockets per room in each process. The codec comparison requires the base commit in the linked Exact checkout. Keep the machine free of other heavy work while timing.

```sh
cargo build --locked --release --manifest-path server/Cargo.toml --bin overslop-server --example load
python3 server/benchmark.py 1 32 128 256 512
python3 server/benchmark.py 128 --ticks 12000
python3 server/benchmark.py 512 --ticks 3600
python3 server/benchmark.py 512 --ticks 18000
OVERSLOP_LOAD=512 OVERSLOP_SAMPLE=10000 CAPTURE=target/duo/busy512 node web/check-duo.mjs
OVERSLOP_DELAY=80 OVERSLOP_SAMPLE=10000 CAPTURE=target/duo/delay80 node web/check-duo.mjs
OVERSLOP_DELAY=180 OVERSLOP_SAMPLE=10000 CAPTURE=target/duo/delay180 node web/check-duo.mjs
OVERSLOP_DROP=1 OVERSLOP_SAMPLE=10000 CAPTURE=target/duo/tls node server/check-https.mjs --browsers
OVERSLOP_RECORD=1 cargo test --locked --test network confirm_the_court
node web/check-court.mjs
git -C engine fetch --no-tags --depth=1 origin e5527fa52028004d0982632c7c1e27a6262d5671
bun web/bench-wire.mjs
```

To compare machines, run the following in each checkout. The recordings include no room invitations or player tickets. The pilot uses Exact math to make the same choices across platforms.

```sh
OVERSLOP_RECORD=1 cargo test --locked --release --no-default-features --test duo --test network
shasum -a 256 target/duo/court.duo target/duo/seat-*.inputs
```

| Recording | SHA-256 |
| --- | --- |
| `court.duo` | `be4003eff66fb8cf9e3b55fbad08edc75032f04d0224432d5e07ef739b4e5346` |
| `seat-0.inputs` | `bad110b81bc1fbde5725818b4b34a94954db6c18aac0810cf57686d55624f2da` |
| `seat-1.inputs` | `2800c86979fd327fbe71f5a2e357ac2852885356b3cde1f8597e99119879df5b` |

Repeat the mixed test with `OVERSLOP_LOAD` set to 1, 128 and 256, using a separate capture directory each time. The driver prints JSON lines. Each browser run saves `clients.json` and, when pilots run, `background.json`. Use `sampleAck` for the mixed runs and `delayed` for the delay runs.
