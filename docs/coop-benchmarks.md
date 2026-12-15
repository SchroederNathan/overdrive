# OVERSLOP online co-op measurements

A five-minute test of **128 four-player rooms** on one Mac ran at a median **60.000 Hz**. The host used **0.77 CPU cores** on average and peaked at **29.14 MiB**. The 95th percentile for input acknowledgment was **34.44 ms**. All 9,216,000 frame deliveries and 19,200 shared state checks matched.

At 512 rooms, two short runs measured **85.40 and 132.90 ms** p95. The longer run measured **83.25 ms**. Start with the default 128-room cap and measure again on the intended host and network. A high tick rate alone can hide an input backlog.

All tests ran on loopback on December 15, 2026. The Mac had a 15-core Apple M5 Pro, 24 GiB of RAM and macOS 27.2.1. The toolchain used Rust 1.100.1, Chrome for Testing 159.0.8154.6, Node 26.13.0 and Bun 1.4.5. The game build at `d7a706c73c` uses [Exact 0c76390c64](https://github.com/expo/exact/pull/4774) and protocol `overslop-v2.d7d1011ead050029`. Production capacity, real phones, public internet routes, packet loss and geographically separated friends remain unmeasured.

## Host load

The [driver](../server/examples/load.rs) opens one WebSocket per player from a separate process. Each room gets an independent copy of the game simulation. The pilots play waves, shop and vote to retry. The driver requires identical bytes on every connection in the room, sequential host ticks and a matching digest every 120 ticks. A single digest checks the whole room.

Each [trial](../server/benchmark.py) starts a fresh release host and discards 120 warmup ticks. The driver sends one control per player after each previous frame and times the wait until a host frame acknowledges that sequence. Frame gap is the interval between two successive receipts on one connection. Both timing distributions pool individual player samples. Median Hz gives each room equal weight. CPU and peak resident memory cover the server process over its lifetime, including startup. The pilot process shares the machine and competes for time. Browser rendering and TLS are measured separately.

### Four-player rooms

| Players per room | Rooms | Ticks per room | Median Hz | Frame gap p99 ms | Ack p95 ms | Ack p99 ms | CPU cores | Peak MiB |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 4 | 1 | 1,200 | 60.002 | 19.24 | 18.21 | 19.20 | 0.02 | 13.70 |
| 4 | 32 | 1,200 | 60.000 | 18.18 | 17.85 | 18.14 | 0.20 | 18.17 |
| 4 | 128 | 1,200 | 60.001 | 18.22 | 17.88 | 18.18 | 0.75 | 29.11 |
| 4 | 256 | 1,200 | 60.002 | 18.51 | 34.22 | 34.98 | 1.56 | 42.92 |
| 4 | 384 | 1,200 | 59.996 | 18.79 | 34.70 | 35.52 | 2.49 | 57.45 |
| 4 | 512 | 1,200 | 59.461 | 26.63 | 85.40 | 110.48 | 3.36 | 71.09 |

### Repeat on fresh rooms

| Players per room | Rooms | Ticks per room | Median Hz | Frame gap p99 ms | Ack p95 ms | Ack p99 ms | CPU cores | Peak MiB |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 4 | 1 | 1,200 | 59.998 | 19.17 | 18.17 | 19.14 | 0.01 | 13.70 |
| 4 | 32 | 1,200 | 60.000 | 18.12 | 17.83 | 18.09 | 0.20 | 17.81 |
| 4 | 128 | 1,200 | 60.000 | 18.22 | 17.89 | 18.17 | 0.72 | 29.52 |
| 4 | 256 | 1,200 | 60.000 | 18.44 | 18.02 | 18.38 | 1.53 | 42.88 |
| 4 | 384 | 1,200 | 59.994 | 19.58 | 35.40 | 50.09 | 2.06 | 57.53 |
| 4 | 512 | 1,200 | 59.992 | 18.95 | 132.90 | 136.12 | 3.56 | 71.02 |

### Smaller groups and longer runs

| Players per room | Rooms | Ticks per room | Median Hz | Frame gap p99 ms | Ack p95 ms | Ack p99 ms | CPU cores | Peak MiB |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2 | 1 | 1,200 | 60.001 | 19.19 | 18.19 | 19.16 | 0.01 | 13.56 |
| 2 | 128 | 1,200 | 60.000 | 18.33 | 34.08 | 34.81 | 0.41 | 21.89 |
| 3 | 1 | 1,200 | 60.002 | 19.20 | 34.59 | 35.38 | 0.01 | 14.30 |
| 3 | 128 | 1,200 | 59.999 | 18.16 | 17.86 | 18.13 | 0.59 | 25.12 |
| 4 | 128 | 18,000 | 60.000 | 18.30 | 34.44 | 49.93 | 0.77 | 29.14 |
| 4 | 512 | 3,600 | 59.834 | 25.73 | 83.25 | 102.91 | 2.74 | 71.75 |

Across these 18 trials the driver checked **29,967,600 deliveries** and **63,400 digests**. It recorded 29,946,980 acknowledgment times. The timer excludes commands still awaiting acknowledgment at the end of each run. The 1,200-tick samples target 20 seconds, the 3,600-tick run targets one minute and 18,000 ticks target five minutes. Short runs vary with machine load, room seeds and which side of a tick an input reaches the host.

In six additional 512-room trials of 900 ticks, we compared the default Tokio worker count with 4, 6, 8 and 10 workers. The four fixed counts produced 67.26–232.85 ms p95 across those trials. We kept Tokio’s default. These exploratory trials are separate from the totals above.

### Traffic at 60 Hz

| Couriers | Initial checkpoint | Input per player per second | Downstream per player per second |
| ---: | ---: | ---: | ---: |
| 2 | 6,103 B | 1,380 B | 2,944 B |
| 3 | 7,380 B | 1,380 B | 4,024 B |
| 4 | 8,657 B | 1,380 B | 5,104 B |

These are [application payloads](../server/README.md#simulation-and-transport). They include one eight-byte digest every 120 ticks. The rates exclude checkpoints, lobby events, WebSocket framing, TCP, IP and TLS. Checkpoint size varies as the world fills.

## Four browsers under load

Four separate Chromium processes played in one room, each with a 1280 × 720 viewport. Every additional room had four automated WebSocket clients. [The browser check](../web/check-duo.mjs) required every background room to be active throughout the ten-second rendering interval. Pilot statistics cover their entire 2,040 measured ticks, including the time outside the rendering sample. Each list follows join order, **Sol / Tide / Gale / Ember**.

| Rooms in total | WebGPU frames/s | Browser p95 ack ms | Pilot median Hz | Pilot p95 ack ms |
| ---: | --- | --- | ---: | ---: |
| 1 | 60.00 / 60.15 / 60.00 / 60.00 | 44.00 / 37.47 / 40.75 / 50.90 | — | — |
| 128 | 60.01 / 60.00 / 60.00 / 59.99 | 37.57 / 34.09 / 50.15 / 38.51 | 59.526 | 82.28 |
| 256 | 60.00 / 60.00 / 60.00 / 60.00 | 49.59 / 58.36 / 56.70 / 58.15 | 58.320 | 133.10 |
| 384 | 60.00 / 60.01 / 60.00 / 60.00 | 37.14 / 43.69 / 35.57 / 36.88 | 59.061 | 108.11 |
| 512 | 60.01 / 60.02 / 59.90 / 60.01 | 36.24 / 31.08 / 35.87 / 47.16 | 59.169 | 86.08 |

[The sampler](../web/duo-lab.mjs) counts WebGPU canvas texture acquisitions in each game worker. This measures frames produced before display. Browser acknowledgment timing uses Playwright’s WebSocket send and receive events and includes observer scheduling. A single browser group cannot represent the slowest room on the host. The browser and pilot clients also send on different schedules.

## Delay and recovery

The delay tests add a deterministic 0–30 ms of jitter on top of the requested delay in **each direction**. Both queues preserve order. In these two rows, acknowledgment timing runs from application send through both queues to application receipt before the first pause. Each rendering sample lasts ten seconds.

| Added delay each way | WebGPU frames/s | Application p95 ack ms |
| --- | --- | --- |
| 80–110 ms | 58.13 / 59.21 / 59.04 / 58.92 | 233.8 / 232.0 / 231.8 / 231.9 |
| 180–210 ms | 60.01 / 60.01 / 60.01 / 60.01 | 431.2 / 439.0 / 441.6 / 442.9 |

The client predicts its own controls immediately. Its limit of 32 pending samples corresponds to about 533 ms at 60 Hz. At that limit, it holds the view and saves pending button presses. Separate [native tests](../tests/network.rs) include asymmetric delays and long stalls at each roster size. Every seat reached the same confirmed world.

The [HTTPS check](../server/check-https.mjs) used nginx and a temporary local certificate. It first passed three rotating invitations through secure WebSockets and verified 120 identical broadcasts. The four-browser checks then ran through the extracted Mac launcher. Each group matched all four checkpoints from startup through pause, automatic reconnect after a dropped socket and a tab reload. No client requested a resync or reported a gap on its connection. The touch guest used a mobile Chromium viewport in portrait and landscape.

| Extracted Mac build | WebGPU frames/s | Browser p95 ack ms |
| --- | --- | --- |
| HTTP with touch guest | 60.01 / 60.01 / 60.00 / 59.90 | 48.94 / 20.90 / 38.39 / 38.63 |
| HTTPS | 59.80 / 60.01 / 60.01 / 60.01 | 37.45 / 37.56 / 50.53 / 51.66 |
| HTTPS with touch guest | 60.02 / 60.01 / 60.01 / 60.01 | 50.73 / 35.82 / 41.89 / 36.26 |

Two- and three-player sessions and another four-player touch session also completed the same recovery sequence on the stable compiler build. Each player kept the same courier. The game assigns couriers in join order and offers no character picker.

### Simultaneous disconnects

A separate test closed every browser’s game socket during play. It required a measured interval between the last close and the first new connection. Each player returned automatically to the same courier. The test also paused the room and reloaded one tab independently. Four checkpoints matched for each group. The observer compared all bytes of each checkpoint except the assigned seat and compared every frame received by all players within each epoch.

| Browsers | Connection | All sockets closed, ms | Shared frames checked |
| ---: | --- | ---: | ---: |
| 2 | HTTP | 301.5 | 328 |
| 3 | HTTP | 357.0 | 343 |
| 4 | HTTP | 302.7 | 334 |
| 4 | HTTPS through nginx | 313.0 | 931 |
| 4 | HTTP with touch guest | 301.7 | 318 |
| 4 | HTTP with 80–110 ms added each way | 396.3 | 360 |

These are brief local interruptions. The tests measure how long every socket was closed. They do not include the time to render the first frame after reconnecting.

## Replay agreement

The [pilots](../tests/pilot/clients.rs) played through the Hollow Court. Each client received six host frames together. The [Wasm check](../web/check-court.mjs) compared every predicted state with native Rust, including the last confirmation. Across all nine seats it verified **97,137 state hashes per build** on development, stable release and nightly release pages. Omitting the initial checkpoint caused all nine negative controls to diverge.

| Players | Tick at round 31 | Input events | State hashes per build | Final world digest |
| ---: | ---: | ---: | ---: | --- |
| 2 | 11,606 | 72,770 | 23,214 | `b8e5f9090e0eab9b` |
| 3 | 11,088 | 104,206 | 33,267 | `e33367ae7ae0540f` |
| 4 | 10,163 | 127,082 | 40,656 | `144c886c13196bca` |

The macOS ARM64, Linux ARM64 and Linux x86-64 runs produced byte-identical replay files and event streams with per-tick hashes. Linux ran in a Debian ARM64 guest with QEMU user mode for x86-64. Each architecture passed 18 server tests, 19 shared-game tests and nine network tests. The Linux archive tests verified all 24 checksums per archive, launched the extracted server, compared the HTML and Wasm bytes and checked another 4,800 deliveries and ten digests in two concurrent rooms on each architecture.

The game passed 428 tests during `./game ship --webgpu hardware`. Both hardware WebGPU release checks produced the same rendering digest. The stable delivery occupied 5,897,190 Brotli bytes. The packaged nightly delivery occupied 5,851,421 Brotli bytes.

## Exact bridge cost

[The codec benchmark](../web/bench-wire.mjs) verifies identical bytes on the PR base `e5527fa520` and the pinned engine before timing. The worker encodes a complete input message. The page sizes, encodes and decodes the byte array. The table shows median microseconds per operation across 31 warm batches with alternating revision order. The short payload batches use 600 operations. The two large payloads use eight each. This isolates the codec from scheduling, network and rendering costs.

| Payload bytes | Worker base µs | Worker PR µs | Page base µs | Page PR µs |
| ---: | ---: | ---: | ---: | ---: |
| 23 | 4.70 | 0.86 | 6.02 | 0.67 |
| 49 | 7.69 | 0.89 | 11.82 | 0.93 |
| 67 | 11.25 | 0.90 | 16.65 | 1.18 |
| 85 | 14.35 | 0.96 | 21.81 | 1.68 |
| 8,192 | 1,402.81 | 10.95 | 2,338.58 | 72.42 |
| 8,657 | 1,543.77 | 11.04 | 2,496.04 | 72.92 |

## Reproduce

Follow [the local build instructions](../server/README.md#verify-a-local-build) first. Run each command on an otherwise idle host with a file descriptor limit high enough for all sockets. The bridge benchmark needs the PR base in the linked engine’s Git history.

```sh
python3 server/benchmark.py 1 32 128 256 384 512 --players 4 --ticks 1200
python3 server/benchmark.py 1 128 --players 2 --ticks 1200
python3 server/benchmark.py 1 128 --players 3 --ticks 1200
python3 server/benchmark.py 128 --players 4 --ticks 18000
python3 server/benchmark.py 512 --players 4 --ticks 3600
OVERSLOP_LOAD=128 OVERSLOP_SAMPLE=10000 CAPTURE=target/squad/busy128 node web/check-duo.mjs
OVERSLOP_DELAY=180 OVERSLOP_SAMPLE=10000 CAPTURE=target/squad/delay180 node web/check-duo.mjs
OVERSLOP_DROP=all CAPTURE=target/squad/full-drop node web/check-duo.mjs
OVERSLOP_DROP=1 OVERSLOP_SAMPLE=10000 CAPTURE=target/squad/tls node server/check-https.mjs --browsers
bun web/bench-wire.mjs
```

Repeat the first command for the second series. For the browser load sweep use 1, 128, 256, 384 and 512 for `OVERSLOP_LOAD` and a fresh capture folder for each sample. [Record the films](../video/duo/README.md) in separate runs to exclude video encoding from timing.
