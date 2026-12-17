# Crosswind multiplayer measurements

[Play the arena](https://overslop-play.nathanschroeder.dev/?arena) · [Host or find a match](../server/README.md#crosswind) · [Reproduce the films](../video/crosswind/README.md)

## Arena balance

The [Crosswind scenarios](../tests/crosswind.rs) measure a single opponent against a full 100 HP in team deathmatch and free-for-all. Each interval starts on the first hit. There are no misses, pickups, shields or other sources of damage in these runs. The clock runs at 60 Hz.

| Gear | Previous hits | Current hits | Previous elapsed | Current elapsed |
| --- | ---: | ---: | ---: | ---: |
| Yellowjacket | 7 | 12 | 42 ticks (700 ms) | 77 ticks (1,283 ms) |
| Arc Comet | 4 | 6 | 57 ticks (950 ms) | 95 ticks (1,583 ms) |

Practice bots need uninterrupted sight of the same rival for 30 ticks on Relaxed, 21 ticks on Standard and nine ticks on Veteran. Cover, switching targets and respawning reset this timer. On Standard and Relaxed, the bot takes a few ticks to follow a sudden change in direction. Difficulty stays local to Practice. Every mode uses the same damage rules.

### Controlled practice encounters

Each column uses 360 starts per movement pattern. These local trials cover the 120 starting phases of the bot's burst cycle at three distances. A single bot attacks a player who never fires back. A higher number of opponents, different positioning and movement will change these results.

| Player movement | Metric | Previous release | Veteran | Standard | Relaxed |
| --- | --- | ---: | ---: | ---: | ---: |
| Stationary | Mean HP lost in one second | 61.9 | 38.7 | 22.2 | 11.3 |
| Stationary | Tagged within two seconds | 179/360 | 21/360 | 0/360 | 0/360 |
| Strafing | Mean HP lost in one second | 53.0 | 32.2 | 14.6 | 6.8 |
| Strafing | Tagged within two seconds | 140/360 | 4/360 | 0/360 | 0/360 |

To reproduce, use a two-seat team match with slot zero at (0, −12) facing north. Put slot one 6, 10 or 14 m north on the same center line. Start at each tick from 240 through 359 with both players grounded, full health and no shield. Sample the slot-zero pilot once per tick for 120 ticks. Give slot one either neutral controls or full lateral input alternating right and left every 30 ticks. Measure lost health after 60 ticks and count tags after 120. The previous release used `303ed40`. Veteran retains that pilot's settings with the new damage values.

### Full matches with seven bots

The first seat used the same Standard pilot in all six matches. The other seven seats used the selected difficulty, including three teammates in team games. Each cell shows that first player's tags and deaths in one deterministic game. These scores are a check on how the settings affect play. A human player's results will vary.

| Practice mode | Relaxed | Standard | Veteran |
| --- | ---: | ---: | ---: |
| 4v4 | 19 / 8 | 12 / 7 | 5 / 9 |
| Free-for-all | 20 / 12 | 16 / 15 | 11 / 16 |

Run `cargo test --locked --test crosswind -- --nocapture` for duel timing, the pilot's first shot, reacquisition after cover, save recovery and full practice matches. Run `cargo test --locked --lib hud::arena_tests` for team markers, cover and crowded labels.

## Practice rendering

Start with **Balanced**, **Auto** and **Motion smoothing**. The **Show FPS** option reports the worker's submission rate and current 3D scale. If the rate drops during a fight, try **Performance**. The HUD and player labels stay at the output resolution. See [Graphics settings](../README.md#graphics) for the individual controls.

### Work per picture

These measurements compare the shipped `303ed40` page with the optimized WebGPU build at `9d70495` on an Apple M5 Pro with 24 GiB of memory. Each trial runs the Wasm game, browser worker encoder and shaders on a real GPU through Dawn at 2560 × 1440. **Frame time** starts just before one 60 Hz tick and ends when that picture's GPU queue finishes. It excludes readback, browser compositing and display timing. Lower is better.

| Practice mode | Preset | Previous median | New median | Previous p95 | New p95 |
| --- | --- | ---: | ---: | ---: | ---: |
| Teams | Balanced | 2.478 ms | 2.065 ms | 3.409 ms | 2.668 ms |
| Free-for-all | Balanced | 2.383 ms | 2.046 ms | 3.269 ms | 2.605 ms |
| Teams | Performance | 2.809 ms | 2.274 ms | 4.107 ms | 3.553 ms |
| Free-for-all | Performance | 2.585 ms | 2.012 ms | 4.069 ms | 3.751 ms |

Each row has its own paired baseline. For five trials per preset, the releases alternate which draws first on every picture. Each trial warms up for 24 pictures and measures 360 pictures with seven bots. The table takes the median of the five medians and the median of the five 95th percentiles. The 3D pass stays at 100% on Balanced and 85% on Performance. The baseline stays at 100%. Changes to the bots and match rules affect where the players move. A second, fixed camera sweep over 144 frames during the countdown took 2.529 ms previously and 2.095 ms on Balanced, a 17.2% reduction.

On Balanced, median GPU time across the render passes went from 1.245 ms to 0.918 ms in each match. The renderer skips fully hidden scenery and bodies, simplifies distant decorations, shares first-person outline vertices and uploads only the HUD geometry in use. Median submitted triangles fell from 317,140 to 237,477 in teams and 353,746 to 250,647 in free-for-all. Buffer writes dropped from about 56 KB to 28 KB per frame.

There are tradeoffs. The CPU time for `advance` grew by about 0.04 ms on Balanced. Performance cut triangles by 45–51%, but its free-for-all GPU render-pass p95 increased from 1.901 ms to 2.228 ms. That metric excludes CPU time, queue waits and gaps between passes. Complete frame p95 improved for both presets in both modes. Machine load and GPU clocks vary between runs.

### Browser frame pacing

The Playwright runs use WebKit and Chromium on the M5 Pro test Mac. They cover the two browser engines used by Safari and Dia. The physical MacBook display, battery behavior and the two branded browsers need separate testing. At a 1512 × 982 viewport with 2× pixel density the game limited the canvas to 2382 × 1547. We rotated three configurations through three passes in each browser. Each run included ten seconds of turning, moving and jumping. These are medians across runs, with adaptive resolution enabled.

| Browser | Mode | Previous FPS | Balanced FPS | Performance FPS | Previous / Balanced / Performance p95 interval |
| --- | --- | ---: | ---: | ---: | ---: |
| WebKit | Teams | 58.19 | 58.67 | 58.39 | 20 / 19 / 20 ms |
| WebKit | Free-for-all | 58.38 | 57.66 | 57.13 | 19 / 19 / 20 ms |
| Chromium | Teams | 59.87 | 59.89 | 59.92 | 18.3 / 18.0 / 18.1 ms |
| Chromium | Free-for-all | 59.85 | 59.90 | 59.85 | 18.2 / 18.3 / 18.4 ms |

The browser check counts intervals between canvas texture acquisitions in the game worker. It also samples time to a GPU queue completion callback every thirteenth frame. Neither metric includes physical scanout. Across the three free-for-all runs WebKit recorded 7 intervals over 25 ms in 1,764 intervals previously, 16 in 1,749 on Balanced and 22 in 1,738 on Performance. Clusters of slow frames varied between runs. Lower GPU costs did not translate to a clear FPS increase in this test.

We traced four more 40-second WebKit free-for-all runs in the order Balanced, previous, previous, Balanced. The worker finished 99% of turns within 1–2 ms in each run. Of 4,704 intervals on Balanced, seven took over 25 ms. In the longest interval, 82 of 84 ms elapsed between requesting the next animation callback and receiving it. The previous version had one interval over 25 ms out of 4,742. These observations locate the delay outside the worker's own turn. They cannot isolate the cause of a late browser callback on a shared Mac.

### High refresh motion

At a simulated 120 Hz during sustained movement, the previous release drew 120 pictures with 60 unique images in one second. Balanced with motion smoothing drew 120 unique images. Both releases advanced 60 simulation ticks. With smoothing enabled the same test produced 60, 90 and 144 unique images at the corresponding refresh rates in each mode. With smoothing disabled, the 120 Hz test returned to 60 unique images.

Smoothing blends the two most recent Practice poses on fast displays. This can put the view up to one simulation tick (16.7 ms) behind the latest pose. A steady 60 Hz display uses the latest tick directly. Respawns, rematches, large position changes and online play bypass the blend.

### High refresh frame times

We repeated the paired test on the release Wasm using Balanced at 2560 × 1440. The 120 Hz runs feed the live clock one timestamp per picture, warm up for one second, then draw 720 pictures over 360 simulation ticks. The 60 Hz comparison uses the original one-tick measurement. Five trials alternate which rate runs first. This test holds scale at 100% to isolate rendering from the page's adaptive resolution choices.

The tables report the median of the five trial medians and the median of their p95s. The last column counts every picture across all five trials that took longer than 16.67 ms at 60 Hz or 8.33 ms at 120 Hz. Waiting for each picture prevents the normal overlap between CPU and GPU work, so these counts cannot predict visible dropped frames.

**Lower load.** The 15-core Mac's one-minute load average ranged from 12.37 to 17.27 at the start of each run. At 120 Hz median time fell by 15.3% in teams and 18.9% in free-for-all. Teams still had 18 frames above the interval, up from nine. The 60 Hz free-for-all p95 was effectively unchanged.

| Clock and mode | Previous median | Balanced median | Previous p95 | Balanced p95 | Above interval, previous → Balanced |
| --- | ---: | ---: | ---: | ---: | ---: |
| 60 Hz teams | 3.039 ms | 2.622 ms | 3.936 ms | 3.298 ms | 0 → 1 of 1,800 |
| 60 Hz free-for-all | 3.142 ms | 2.582 ms | 3.833 ms | 3.839 ms | 1 → 2 of 1,800 |
| 120 Hz teams | 2.824 ms | 2.392 ms | 3.543 ms | 3.220 ms | 9 → 18 of 3,600 |
| 120 Hz free-for-all | 2.748 ms | 2.228 ms | 3.562 ms | 2.807 ms | 12 → 3 of 3,600 |

**High load.** In an earlier session the same Mac's one-minute load average exceeded 100 at times. The median improved in every case, but the 120 Hz free-for-all p95 rose to 8.718 ms. Other workloads on this machine ran independently, so neither session controls for CPU or GPU contention.

| Clock and mode | Previous median | Balanced median | Previous p95 | Balanced p95 | Above interval, previous → Balanced |
| --- | ---: | ---: | ---: | ---: | ---: |
| 60 Hz teams | 4.493 ms | 3.795 ms | 7.547 ms | 5.947 ms | 27 → 15 of 1,800 |
| 60 Hz free-for-all | 3.800 ms | 3.223 ms | 6.631 ms | 6.178 ms | 4 → 0 of 1,800 |
| 120 Hz teams | 5.734 ms | 4.769 ms | 17.711 ms | 16.277 ms | 844 → 658 of 3,600 |
| 120 Hz free-for-all | 4.141 ms | 3.374 ms | 7.564 ms | 8.718 ms | 300 → 285 of 3,600 |

### One minute of Practice at a simulated 120 Hz

To cover later fights, movement through different lanes and respawns, we ran three more pairs per mode at 2560 × 1440. The demo pilot controlled the first player against seven bots. Each version used its own bot behavior and damage rules. After warmup each run drew 7,200 frames over 3,600 game ticks. Both versions held the 3D scene at 100%. We alternated the order of the two modes between trials and the order of the two builds on every picture.

The table shows the previous release followed by Balanced. Times are the median of three runs for each statistic. The final column counts all frames above the 8.33 ms interval out of 21,600 per build and mode.

| Practice mode | Median, ms | p95, ms | p99, ms | Above interval |
| --- | ---: | ---: | ---: | ---: |
| Teams | 2.938 → 2.380 | 3.845 → 3.281 | 6.701 → 5.403 | 123 → 71 |
| Free-for-all | 2.718 → 2.238 | 3.630 → 3.192 | 4.580 → 4.094 | 132 → 108 |

Median frame time fell 19.0% in teams and 17.7% in free-for-all. Median GPU render time fell 24.1% and 23.1% respectively. Buffer uploads decreased by 48–49%. Each of the six pairs improved at both the median and p95. There were still spikes. In the slowest free-for-all run the new p99 was 9.128 ms, down from 9.533 ms in that pair. These timings include the wait for GPU completion and exclude browser compositing.

### Reproducing the measurements

Use an unpacked `303ed40` page for the baseline. Run on the same machine without other graphics workloads. The [paired benchmark](../web/benchmark.mjs) accepts `WIDTH`, `HEIGHT` and a fixed `SCALE` override. `PRACTICE_SECONDS` selects 1–60 seconds in a match and defaults to six. Omit `TIMESTAMPS` on adapters without GPU timestamp queries.

```sh
./game ship --webgpu hardware
for trial in 1 2 3 4 5; do
  set -- Balanced Performance
  if [ $((trial % 2)) -eq 0 ]; then set -- Performance Balanced; fi
  for preset in "$@"; do
    TIMESTAMPS=1 BASELINE=/path/to/previous/page PRESET="$preset" \
      node web/benchmark.mjs web/dist quay teams free basin
  done
done
for trial in 1 2 3 4 5; do
  set -- 60 120
  if [ $((trial % 2)) -eq 0 ]; then set -- 120 60; fi
  for rate in "$@"; do
    TIMESTAMPS=1 BASELINE=/path/to/previous/page PRESET=Balanced HZ=$rate \
      node web/benchmark.mjs web/dist teams free
  done
done
for trial in 1 2 3; do
  set -- teams free
  if [ "$trial" = 2 ]; then set -- free teams; fi
  for mode in "$@"; do
    TIMESTAMPS=1 BASELINE=/path/to/previous/page PRESET=Balanced HZ=120 \
      PRACTICE_SECONDS=60 node web/benchmark.mjs web/dist "$mode"
  done
done
```

For the [browser check](../web/benchmark-practice.mjs), use the [Mac prerequisites](../server/README.md#verify-a-local-build) and a server binary matching the page. Set `OVERSLOP_SERVER` and `OVERSLOP_DIST` to the extracted host and page directory for an older release. Each movement loop takes two seconds. The [motion check](../web/check-cadence.mjs) feeds display timestamps to the game worker and hashes each complete 960 × 540 frame.

```sh
for browser in webkit chromium; do
  node web/benchmark-practice.mjs "$browser" teams free
  PRESET=Performance node web/benchmark-practice.mjs "$browser" teams free
done
LOOPS=20 node web/benchmark-practice.mjs webkit free
HZ=120 node web/check-cadence.mjs /path/to/previous/page --baseline
for rate in 60 90 120 144; do
  HZ=$rate node web/check-cadence.mjs web/dist
done
node web/check-cadence.mjs web/dist --free
node web/check-cadence.mjs web/dist --no-smoothing
```

## Practice release checks

These checks use protocol `overslop-v2.feba4669283b2c5c` on the local Mac. Build the page and server together for this release. The host and browser share the new Crosswind damage rules. Difficulty and motion smoothing are local Practice settings.

### Browser and room recovery

The [settings check](../web/check-settings.mjs) exercised all four presets, keyboard navigation, custom graphics, Cancel, Apply, persistence across reload, the FPS readout and changing difficulty during a match. It also checked for overflowing controls across seven viewport sizes in each of WebKit and Chromium. The [entry check](../web/check-entry.mjs) verified a moving scene after launch, including fixed-resolution solo play, delayed sound, a stopped game clock and renderer recovery. Both browsers hosted and joined matches with the other engine.

The following checks used the release page, eight separate Chromium processes for full rooms and a local server behind nginx with HTTPS and WSS. Public hosting, server search, entry, movement, opening the menu during live play and reconnecting one seat all passed. A shared snapshot is a state update received by every browser, compared byte for byte after excluding the connection epoch.

| Local match | Browsers | Shared snapshots | Median worker FPS | Median ack | Highest player p95 ack |
| --- | ---: | ---: | ---: | ---: | ---: |
| Teams | 8 | 630 | 60.00 | 52.18 ms | 68.92 ms |
| Free-for-all | 8 | 617 | 59.21 | 44.68 ms | 66.67 ms |
| Free-for-all with added delay | 3 | 465 | 60.00 | 226.20 ms | 248.80 ms |

The eight-player runs sampled 15 seconds of worker output at 800 × 450 per browser. The delayed run sampled 10 seconds with two 1280 × 720 players and a 393 × 852 touch guest. Each direction added 80–110 ms. Acknowledgment measures time from input submission to confirmation. The median column takes the median of the players' medians and the last column takes the largest individual p95. Public network conditions vary.

Four co-op browsers agreed on 944 shared frames across Build, pause, disconnect and reload with zero forced resyncs.

In two further [recorded matches](../video/crosswind/README.md#two-online-cameras), two keyboard-driven Chromium players and six socket pilots played to the final scores on the local server. Surf won 40–35 at tick 18,853. Mint won free-for-all with 20 points at tick 12,693. In each match one guest reconnected, both browsers reached the same finish tick, all six pilots agreed on the results and eight votes started another match. The browsers agreed on 9,523 team updates and 6,444 free-for-all updates through the next countdown.

### Build and replay

- `./game ship --webgpu hardware` passed 473 tests. Uninterrupted, restored and restarted histories matched on Apple silicon, Wasm and optimized Wasm. An Intel Mac proof was unavailable. Both compilers passed hardware WebGPU startup. Stable used 7,064,470 Brotli bytes and nightly used 7,016,669.
- Native and web Practice agreed at 11 checkpoints per mode over 16,384 team ticks and 12,852 free-for-all ticks, including rematches. The final hashes were `8b3b47e6d4043f4c` and `f2ae8b135b1d623e`. The 15 solo recordings matched at their endpoints across 74,082 ticks. Nine co-op client histories matched at every tick across 97,137 state hashes.
- All 45 JavaScript tests and 32 server tests passed. Linux ARM64 and x86-64 each passed 32 server and 21 arena tests and served both modes to eight clients. The ARM64 tests ran in a Debian virtual machine and the x86-64 tests used QEMU there. The mobile bridge passed 29 tests on the Mac with offscreen inspections at three sizes.

## Earlier server browser and arena entry release

Release `6347bbb` added public hosting and search on December 16, 2026. The live service keeps a **16-room limit** across all modes. A normal reload of the previous page showed the new controls. All 21 delivered assets matched the package at both check locations.

On the live service, public rooms appeared under their name, short code and mode. They disappeared at match start. Private matches and co-op stayed out of the results. Simultaneous ready clicks left every guest waiting for the host. An eight-player team match recovered a dropped guest in **531 ms**. Eight-player free-for-all also passed. The two- to four-player co-op checks verified 6,300 deliveries and one guest reconnect in 487 ms. These are individual recovery times.

The live Chromium check compared the scene before and after a 535 ms camera turn. It counted changes in a central area of the picture to avoid mistaking a moving HUD for a working game. In Practice, 83.6% of samples changed. Both multiplayer tabs shared one Mac and one pointer. The team host and free-for-all guest used the mouse. The other tab used simulated touch in each match.

| Public lobby | Host | Guest | Guest after reload |
| --- | ---: | ---: | ---: |
| Team deathmatch | 84.5% | 72.0% | 71.8% |
| Free-for-all | 83.4% | 74.6% | 77.9% |

### Live input timing

Separate checks ran eight automated players in a single room over the public WebSocket connection. Timing starts when the client sends an input and ends when a state update acknowledges it. Each row pools acknowledged inputs across the eight connections. Neither run filled the input window.

| Match | Ticks | Matching player deliveries | Acknowledged inputs | Median | 95th percentile |
| --- | ---: | ---: | ---: | ---: | ---: |
| 4v4 | 720 | 2,866 | 5,687 | 67.6 ms | 87.3 ms |
| Free-for-all | 480 | 1,920 | 3,800 | 68.2 ms | 86.0 ms |

These short samples cover one network route. They do not measure the time from moving the mouse to seeing the result on screen. A separate public co-op guest using offscreen WebGPU sent 480 commands and verified 478 frame pairs with zero prediction waits and zero forced resyncs.

### Local browser results

The packaged release ran behind nginx over loopback HTTPS and WSS on a shared Apple M5 Pro Mac. Each seat had its own Chromium process. All common snapshots agreed byte for byte after excluding the connection epoch. In each run the last guest rejoined without requiring a new checkpoint for the others.

| Public match | Browsers | Shared snapshots | Median worker FPS | Median ack, ms | Highest player p95 ack, ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 4v4 | 8 | 812 | 59.90 | 50.89 | 74.51 |
| Free-for-all | 8 | 767 | 59.95 | 47.50 | 77.64 |
| Free-for-all with delay | 3 | 494 | 60.00 | 233.60 | 258.90 |

The eight-seat clients used 800 × 450 viewports with a 20-second frame sample. The third run used two 1280 × 720 clients and a 393 × 852 touch guest, with an 11-second sample and 80–110 ms of ordered delay each way. Worker FPS counts canvas texture acquisitions. Ack covers the full active test, including recovery. The table reports the median of the per-player medians and the highest per-player 95th percentile. These use a different aggregation from the live timings above.

[Entry checks](../web/check-entry.mjs) passed eight scenarios each in Playwright WebKit and Chromium. These cover high pixel density, denied and unanswered mouse capture, delayed audio, a missed clock request, a persistent stall, a renderer failure and a missing module. [Mixed-engine matches](../web/check-browser.mjs) covered both hosting directions, public search, private invitations and guest reload. A second pass kept the sound module pending and made mouse capture unavailable on both clients until after the first camera turn. [Image checks](../web/arena-image.mjs) test the composited scene and the response to a turn. The tests did not run the Safari and Dia applications on separate Macs.

### Match completion and recovery

Two Chromium players and six WebSocket pilots filled each private match on loopback. A guest disconnected and returned. The six pilots agreed on the final scores, both browsers reached the same finish tick, and a jump key did not cast an accidental vote. After eight explicit votes, both browsers passed the new countdown and resumed play.

| Match | Result | Finish tick | Updates shared by both browsers through the rematch |
| --- | --- | ---: | ---: |
| 4v4 | Sun 40–33 Surf | 10,844 | 5,518 |
| Free-for-all | Gale won with 20 points | 10,444 | 5,319 |

### Local load and build checks

The local socket driver also filled 16 rooms with 128 players in each mode. After a 180-tick warmup it measured 1,200 ticks per room, with median simulation rates of 59.999 Hz in teams and 60.000 Hz in free-for-all. The driver verified 153,600 deliveries across the two runs. This check excludes rendering and TLS.

Both hardware WebGPU builds passed. Stable used 7,044,639 Brotli bytes and nightly used 6,998,134. All 452 game tests, 32 server tests and 40 JavaScript tests passed. Native and optimized web practice matched for 8,120 frames per mode.

## Earlier releases

In separate one-minute tests of the original release on a single Mac, **128 eight-player rooms** ran at a median **60.000 Hz** in both modes. All **3,686,400 player deliveries** agreed with the other clients in their room. The host acknowledged 95% of measured inputs within **66.86 ms** in team deathmatch and **34.55 ms** in free-for-all.

The live service caps concurrent rooms at **16**. A public eight-player check measured **133.5 ms p95** in 4v4 and **133.1 ms p95** in free-for-all. The initial 4v4 check measured **375.3 ms p95**. A player can feel late corrections even when the host maintains its tick rate.

### Public service before lobby search

The December 16, 2026 rollout used Linux x86-64 server `8224c4f3be96ea33e06f453765b78c852cd6d8ad`. An update to browser build `f7effd64b7a5cbc54b525b10d3e374efcae2fdde` changed how the co-op camera displays corrections. All 20 packaged assets matched the direct asset checks from Toronto and Virginia.

The hosting checks used the shipped party client over WSS. Each short run used one room with eight automated connections. Acknowledgment measures the time from sending an input to receiving a state that acknowledges it.

| Check | Mode | Matching player deliveries | Reconnect | Median ack | p95 ack |
| --- | --- | ---: | ---: | ---: | ---: |
| Initial | 4v4 | 2,861 | 715 ms | 66 ms | 375.3 ms |
| Initial | Free-for-all | 1,920 | No drop | — | — |
| After browser update | 4v4 | 2,865 | 518 ms | 81.4 ms | 133.5 ms |
| After browser update | Free-for-all | 1,920 | No drop | 79.3 ms | 133.1 ms |

The later checks measured 5,683 acknowledged inputs over 720 ticks in 4v4 and 3,799 over 480 ticks in free-for-all. Neither reached the command window limit. The camera update leaves the server and network protocol unchanged. These observations cannot attribute a latency difference to the update or establish regional latency, simultaneous room capacity or display performance.

#### Co-op guest movement

Two public sessions sent a guest forward in offscreen WebGPU. One introduced four 100 ms delays. Replaying the same commands and broadcasts through the previous client produced 26 backward camera steps across 960 updates, with a maximum of 0.84 m. The updated client showed zero. All hashes, commands and look angles matched between versions. The filter can temporarily separate the camera from the simulated position. These checks did not use the reported Safari and Dia pairing.

A separate public four-player recovery test returned Gale to the same seat in 588 ms. All 1,440 player deliveries agreed. Only Gale opened a second connection.

## Original local host load

The load trials and roster tests used the original `8224c4f` release on loopback. The local machine had a 15-core Apple M5 Pro, 24 GiB of RAM and macOS 27.2.1. The tools were Rust 1.100.1, Chrome for Testing 159.0.8154.6, Node 26.13.0 and Bun 1.4.5. The game used [Exact `0c76390c64`](https://github.com/expo/exact/pull/4774) and protocol `overslop-v2.d7d1011ead05002a`. Measurements were taken on December 16, 2026.

The [load driver](../server/examples/load/arena.rs) runs separately from the release server on the same machine. Each player has a WebSocket and a pilot that moves, grapples and competes using the last observed state. Each room must receive consecutive 30 Hz updates from a 60 Hz simulation. The driver compares the complete binary update on all eight connections and verifies the roster, tick and acknowledgments. One matching delivery counts one player's copy of a state update.

Each [trial](../server/benchmark.py) starts a new host, fills every seat and discards 180 countdown ticks. Short trials measure the next 1,200 ticks per room. At a target of 60 Hz that is 20 seconds of play. The 16-room tests ran in the second batch, along with a second measurement at 128 rooms.

- **Room Hz** is the rate of simulation ticks measured at the receiver. Each room has equal weight. A room missing its last packet can hold up its measurement.
- **Ack** is the time from submitting a control through the socket until a received state acknowledges its sequence. It includes scheduling and simulation time. An acknowledgment can cover several samples. Only controls acknowledged by the end of the measurement enter this distribution.
- **Gap** is the time between successive state updates on one player's socket. Regular updates are 33.33 ms apart. Ack and gap pool individual samples across players.
- **Cores** is process CPU time divided by elapsed time, including startup. **Peak MiB** is the server's peak resident memory. The load driver competes for the same CPUs. These tests exclude TLS and browser rendering.

### Twenty seconds per room

| Mode | Rooms | Players | Median Hz | Slowest Hz | Ack p95 ms | Ack p99 ms | Gap p99 ms | Host cores | Peak MiB | Driver cores | Peak pending |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 4v4 | 1 | 8 | 60.001 | 60.001 | 34.32 | 35.15 | 35.36 | 0.02 | 14.06 | 0.01 | 2 |
| 4v4 | 16 | 128 | 60.000 | 59.998 | 34.27 | 34.82 | 35.03 | 0.19 | 17.52 | 0.13 | 2 |
| 4v4 | 32 | 256 | 60.000 | 59.998 | 34.28 | 34.79 | 34.99 | 0.32 | 19.03 | 0.24 | 2 |
| 4v4 | 128 | 1,024 | 59.999 | 59.993 | 34.55 | 48.80 | 35.63 | 1.20 | 31.22 | 1.05 | 3 |
| 4v4 repeat | 128 | 1,024 | 59.999 | 59.993 | 34.34 | 35.06 | 35.60 | 1.07 | 31.31 | 0.93 | 2 |
| 4v4 | 256 | 2,048 | 59.998 | 59.982 | 49.41 | 66.51 | 35.32 | 2.76 | 46.55 | 2.45 | 5 |
| Free-for-all | 1 | 8 | 59.998 | 59.998 | 34.28 | 34.87 | 35.35 | 0.02 | 13.89 | 0.01 | 2 |
| Free-for-all | 16 | 128 | 60.000 | 59.998 | 34.77 | 49.26 | 35.82 | 0.16 | 16.59 | 0.12 | 3 |
| Free-for-all | 32 | 256 | 60.000 | 59.992 | 34.47 | 48.71 | 34.98 | 0.33 | 18.83 | 0.25 | 3 |
| Free-for-all | 128 | 1,024 | 60.000 | 59.996 | 34.25 | 34.89 | 35.16 | 1.17 | 30.98 | 1.01 | 2 |
| Free-for-all repeat | 128 | 1,024 | 59.552 | 59.402 | 67.57 | 83.15 | 52.19 | 0.88 | 31.06 | 0.78 | 9 |
| Free-for-all | 256 | 2,048 | 59.950 | 59.935 | 50.08 | 52.51 | 36.81 | 2.08 | 46.95 | 1.86 | 4 |

The repeated 128-room free-for-all run had a 67.57 ms p95, compared with 34.25 ms initially. The slowest room averaged 59.402 Hz on the repeat. Timing varies with scheduling on the shared machine. Use a sustained run on the intended host before raising its room limit.

### Longer runs at 128 rooms

| Mode | Rooms | Target seconds | Median Hz | Slowest Hz | Ack p95 ms | Ack p99 ms | Gap p99 ms | Host cores | Peak MiB | Driver cores | Peak pending |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 4v4 | 128 | 60 | 60.000 | 59.982 | 66.86 | 67.82 | 35.94 | 0.97 | 31.34 | 0.86 | 5 |
| Free-for-all | 128 | 60 | 60.000 | 59.999 | 34.55 | 48.91 | 35.24 | 1.03 | 31.03 | 0.87 | 3 |
| 4v4 | 128 | 80 | 59.925 | 59.900 | 67.16 | 67.90 | 35.34 | 0.97 | 31.11 | 0.85 | 8 |

The 60-second runs measured 3,600 ticks per room. The 80-second run measured 4,800.

The 80-second free-for-all trial stopped when room 44 reached the winning score before 4,800 measured ticks. The 60-second comparison uses fresh rooms for both modes. A separate 384-room 4v4 stress test lost a connection while waiting for tick 84 in room 81, during warmup. Neither incomplete run contributes to the tables.

All 15 completed trials together verified **11,529,600 deliveries**. A single player used about **1.86 kB/s up** and **21.2 kB/s down** in application data. The initial eight-player state was 661 bytes. At 16 full rooms the outgoing application payload alone would be about 22 Mbit/s. Allow additional bandwidth for transport headers, encryption, startup downloads and reconnects.

### Bounded queues

The pilot waits once it has 32 unacknowledged inputs. It preserves the next sequence number while waiting. In earlier stress tests, a 128-event inbox could fill before a room handled eight full input windows. The release [budgets one input window plus a disconnect per seat](../server/src/lobby.rs). Each arena has space for 264 events and each co-op room for 132. The release keeps the normal timeout and closes slow connections.

No pilot in a completed trial reached the window limit. The largest observed backlog was nine inputs. The 384-room result is a reason to keep headroom. It does not isolate the host from the load generator.

## Original WebGPU clients

The [browser check](../web/check-arena.mjs) runs each seat in its own Chromium process. It uses the lobby, joins with different one-use links, checks the route map, plays the game, opens the scoreboard and returns from the menu. The last browser then loses its socket. Only that player should receive a new checkpoint. The test compares state bytes for all shared round and tick pairs, excluding each connection's epoch.

| Match | Players | TLS | Common snapshots | Worker fps, min–max | Highest player p95 ack, ms |
| --- | ---: | :---: | ---: | ---: | ---: |
| Team deathmatch | 2 | No | 275 | 60.00–60.00 | 34.89 |
| Team deathmatch | 4 | No | 277 | 60.00–60.02 | 60.54 |
| Team deathmatch | 6 | No | 272 | 60.00–60.01 | 55.91 |
| Team deathmatch | 8 | No | 508 | 60.00–60.01 | 67.00 |
| Free-for-all | 2 | No | 275 | 60.02–60.02 | 35.42 |
| Free-for-all | 3 | No | 280 | 59.77–60.01 | 66.59 |
| Free-for-all | 4 | No | 278 | 60.00–60.01 | 38.56 |
| Free-for-all | 5 | No | 269 | 59.99–60.02 | 57.01 |
| Free-for-all | 6 | No | 274 | 60.00–60.01 | 67.35 |
| Free-for-all | 7 | No | 275 | 59.76–60.01 | 71.72 |
| Free-for-all | 8 | No | 508 | 60.00–60.01 | 66.54 |
| Team deathmatch | 8 | Yes | 465 | 60.00–60.01 | 69.23 |
| Team deathmatch with delay | 8 | Yes | 446 | 59.99–60.01 | 399.70 |
| Free-for-all with delay and touch | 3 | Yes | 451 | 59.90–60.01 | 228.50 |

A **common snapshot** is a distinct update that every browser saw. A reconnecting player can miss updates while away. The **worker fps** column counts [canvas texture acquisitions](../web/duo-lab.mjs) during movement. Display scanout, GPU completion and input-to-photon latency were outside the measurement. The acknowledgment column uses the highest per-player p95, unlike the pooled driver results above.

- Each desktop viewport was 1280 × 720 for two to four seats and 800 × 450 for five to eight. The motion sample lasted 12 seconds with eight browsers, 4.2 seconds on the smaller rosters and 10 seconds in the TLS tests. The two-seat runs also visited practice with seven bots.
- The TLS tests used the extracted macOS package, a loopback nginx proxy and a temporary test certificate. The free-for-all case added 70–100 ms of ordered delay in each direction and emulated one 393 × 852 touch guest. Both delayed runs included the added time in acknowledgment measurements.
- The delayed 4v4 run added 150–180 ms each way to every browser. Seven players continued without a new checkpoint while the eighth reconnected. All eight agreed on 446 common updates. Median acknowledgment times across players ranged from 364.8 to 377.2 ms. This tests recovery under sustained delay. It does not reproduce the public network or measure how the controls feel. Physical phones, packet loss and geographically separated players need separate tests.
- The same package also passed a four-browser basin co-op test through HTTPS, including individual Build use, a room pause and a page reload.

### Complete matches

Two keyboard-driven WebGPU browsers played with six automated WebSocket clients in each match. The tests checked the result against the pilots, required all eight votes and observed play after the next countdown.

- **4v4.** Sun won 40–38 at tick 9,791. Both browsers shared 4,993 snapshots across the match and new countdown.
- **Free-for-all.** Iris won with 20 points at tick 7,531. Both browsers shared 3,863 snapshots across the match and new countdown.

The [two-camera film](../video/crosswind/README.md#two-online-cameras) uses separate captures with the same game and browser code from before the final server inbox adjustment. Surf won 40–38 and Dune scored 20. The [map reel](../video/crosswind/README.md#map-and-gameplay-reel) opens with a Blender shot and uses native practice for the remaining 30 seconds.

### Packaged browser update

The extracted Apple silicon package paired browser `f7effd6` with server `8224c4f` over local HTTPS. Four co-op browsers passed individual Build use, pause and guest reload. In fresh eight-browser checks, the players agreed on 330 shared updates in 4v4 and 337 in free-for-all. In each match, only the disconnected browser needed a second checkpoint. Each movement sample lasted six seconds. One initial attempt timed out during Chromium launch before any browser joined a match.

## Original build checks

- `./game ship --webgpu hardware` passed 452 tests with the co-op camera correction, including six camera tests. The original release passed 446. Uninterrupted, restored and restarted histories matched on Apple silicon, Wasm and optimized Wasm. The x86-64 macOS proof was unavailable. Both compiler builds passed hardware WebGPU startup. The updated stable delivery totaled 7,038,278 Brotli bytes. The nightly release used 6,991,773 bytes. All 20 rebuilt browser files matched the deployed release package by SHA-256.
- Native and both web builds agreed over 8,120 ticks and 11 replay checkpoints per practice mode, including a rematch. Team play ended at `1cfbf29350f7a181` and free-for-all at `cf7fe4fb143e3685`. The JavaScript suite passed 32 tests.
- The host passed 26 tests and the load driver passed its window test. Each Linux architecture passed the 26 host tests and 15 arena tests. The original Linux packages ran both modes with eight clients. ARM64 ran in a Debian virtual machine. The x86-64 binaries ran there through QEMU user emulation. The public rollout ran the x86-64 package on the actual server.

These tests cover behavior and load. They do not establish a security certification. A private link gives its holder access. Use a [dedicated HTTPS origin and protected WebSocket route](../server/README.md#host-over-https). Room state lives in memory, so drain a host before replacing it.

## Reproduce locally

Start with the [Exact checkout and build tools](../README.md#run-locally). Run from the game root with the public origin variable unset. The server and load example must use the same Cargo target directory. The [local checks](../server/README.md#verify-a-local-build) describe browser and TLS dependencies.

```sh
./game ship --webgpu hardware
cargo test --locked --manifest-path server/Cargo.toml
cargo test --locked --manifest-path server/Cargo.toml --example load
cargo build --locked --release --manifest-path server/Cargo.toml --bin overslop-server --example load
node --test web/*.test.mjs
node web/replay.mjs --arena
node web/replay.mjs --gpu-smoke
node web/check-play.mjs
```

Use the [Mac browser prerequisites](../server/README.md#verify-a-local-build) for the server browser and entry checks. Each HTTPS run uses a local test certificate and a fresh server.

```sh
for browser in webkit chromium; do
  node web/check-settings.mjs "$browser"
  node web/check-entry.mjs "$browser"
  node web/check-list.mjs "$browser"
done
node web/check-browser.mjs
for mode in teams free; do
  OVERSLOP_PUBLIC=1 OVERSLOP_DIRECT=1 OVERSLOP_PLAYERS=8 OVERSLOP_SAMPLE=20000 \
    CAPTURE=target/crosswind/public-"$mode" node server/check-https.mjs --arena "$mode"
done
OVERSLOP_PUBLIC=1 OVERSLOP_DIRECT=1 OVERSLOP_PLAYERS=3 OVERSLOP_TOUCH=1 \
  OVERSLOP_DELAY=80 OVERSLOP_SAMPLE=11000 CAPTURE=target/crosswind/public-delay \
  node server/check-https.mjs --arena free
```

Run the load trials one at a time on an idle machine. The benchmark always starts its own loopback host. A free-for-all can end early if a pilot reaches 20 points. Use fewer ticks for a shorter observation window and report it separately.

```sh
for mode in teams free; do
  python3 server/benchmark.py --arena "$mode" --warmup 180 --ticks 1200 1 32 128 256
  python3 server/benchmark.py --arena "$mode" --warmup 180 --ticks 1200 16 128
  python3 server/benchmark.py --arena "$mode" --warmup 180 --ticks 3600 128
done
python3 server/benchmark.py --arena teams --warmup 180 --ticks 4800 128
```

Run the browsers separately. Every run writes its own `browser.json` and screenshots under `target/crosswind`.

```sh
for mode in teams free; do
  for seats in 2 3 4 5 6 7 8; do
    if [ "$mode" = teams ] && [ $((seats % 2)) = 1 ]; then continue; fi
    sample=4200; practice=0; direct=0
    if [ "$seats" = 2 ]; then practice=1; fi
    if [ "$seats" = 8 ]; then sample=12000; direct=1; fi
    OVERSLOP_PLAYERS=$seats OVERSLOP_SAMPLE=$sample OVERSLOP_DIRECT=$direct \
        OVERSLOP_PRACTICE=$practice node web/check-arena.mjs "$mode"
  done
  OVERSLOP_PLAYERS=8 OVERSLOP_FULL=1 OVERSLOP_SAMPLE=5300 \
      CAPTURE=target/crosswind/full-"$mode" node web/check-arena.mjs "$mode"
done
OVERSLOP_PLAYERS=8 OVERSLOP_SAMPLE=10000 CAPTURE=target/crosswind/tls-teams \
    node server/check-https.mjs --arena teams
OVERSLOP_PLAYERS=8 OVERSLOP_DIRECT=1 OVERSLOP_DELAY=150 OVERSLOP_SAMPLE=10000 \
    CAPTURE=target/crosswind/tls-delay node server/check-https.mjs --arena teams
OVERSLOP_PLAYERS=3 OVERSLOP_TOUCH=1 OVERSLOP_DELAY=70 OVERSLOP_SAMPLE=10000 \
    CAPTURE=target/crosswind/tls-touch node server/check-https.mjs --arena free
```
