# This game

OVERSLOP is an open-world first-person roguelike built as an external game for [Expo Exact](https://github.com/expo/exact).
See README.md for the endless arena, controls, asset generation and replay capture.
The desktop and web entry points are `src/main.rs` and `web/index.html`. The 60 Hz simulation in
`src/sim.rs` uses `src/motion.rs` for traversal and `src/world.rs` for the basin.

## Gameplay and input

- `src/enemies.rs` creates the waves, scales pursuit and attack recovery, and locks support
  attacks onto a predicted position. `src/enemies/boss.rs` defines the six boss attacks and
  predicts when a position is in danger. `src/enemies/telegraphs.rs` draws their footprints.
  The Hollow Court transitions in `src/arena.rs` take priority every 30 rounds.
- `src/build.rs` owns the three shop tabs, credits spent, mod offers, rerolls, upgrades and
  services. `src/build/triggers.rs` settles kills and round rewards and applies reactive mods.
  `src/build/defense.rs` owns the two defense slots and their recovery clocks. Pit Stop and
  Reserve share stock between the Mods shortcuts and late-game service cards. `src/hud/defense.rs`
  draws the shop cards and the in-play recovery indicators.
  The Build menu pauses gameplay while its own cursor and animation clocks advance.
- `src/powers.rs` saves the cast from the glove charge through impact. The power slot is independent
  of the weapon slot. A swap preserves the running cooldown and the active cast's original
  element, tier and modifiers.
- In play, B opens Build, T casts and X swaps weapons. E grapples by default with Z and H
  as options, and K is the alternate key. The reticle and rope use the surface query in
  `src/world.rs` and `src/world/grips.rs`. The settings payload lives in `src/preferences.rs`.
- In Build, Q and E browse. 1–9 select Mods, 1–8 select Arsenal and 1–3 select Powers.
  F and G buy supplies in Mods, R rerolls cards 1, 5 and 9, and B resumes. The captured mouse uses the drawing and hit rectangles
  in `src/hud/market.rs`. The touch handler `shopKey` in `web/index.html` maps both wide and
  stacked layouts to the same actions using the panel and tab publications in `src/lib.rs`.

## Crosswind arena

`src/crosswind.rs` owns team and free-for-all rules. The controller in
`src/crosswind/travel.rs` shares the collision plan and grapple points in
`src/crosswind/map.rs` with `art/crosswind/bake.py`. The gate, bridge and roof shapes
must agree with the visuals. The route map comes from `art/crosswind/guide.py` and
the Blender plan. See `video/crosswind/README.md` for the bake and recording steps.

The browser and Rust server use the same origin and the same `/coop` socket for
all three modes. In competitive matches `server/src/arena.rs` owns the clock and
score. `src/crosswind/session.rs` replays only local controls above the latest
acknowledgment. A reconnect replaces a single stream. Team sizes run from 1v1
to 4v4. Free-for-all accepts two to eight. Practice fills all seven other seats. Its difficulty lives in the local arena
session. `src/render/cadence.rs` interpolates Practice only. Keep the competitive
and co-op prediction paths separate from Practice presentation.

Only public Crosswind lobbies use the directory in `server/src/browser.rs`.
`web/directory.mjs` refreshes `GET /lobbies` while the browser is visible and filters
locally. Keep private rooms, invitations and reconnect tickets out of the directory.
Admission and the final seat check belong to the room.

Run `cargo test --locked --test crosswind`, the server tests and
`node --test web/*.test.mjs`. With a built page, `node web/replay.mjs --arena`
compares both practice modes with native. See `server/README.md` for
`web/check-arena.mjs` and the HTTPS, delay and rematch checks. On macOS
`web/check-entry.mjs`, `web/check-list.mjs` and `web/check-browser.mjs` exercise
startup, public search and the rendered match across WebKit and Chromium.
Run `node web/check-settings.mjs chromium` and `node web/check-settings.mjs webkit`
for the browser menu, saved settings and in-match changes. `web/check-cadence.mjs`
drives a 120 Hz display clock through Practice and compares WebGPU readbacks.
`web/benchmark.mjs` measures offscreen rendering and accepts `PRESET`, `BASELINE`
and `TIMESTAMPS=1` for paired GPU measurements.

## Online co-op

The WebGPU page connects to the Rust host in `server/`. The host assigns Sol, Tide, Gale and
Ember in join order. A run starts with two to four players and keeps that roster across
reconnects. `web/party.mjs` handles the lobby and socket. Exact owns ordered inputs and
prediction. `src/online.rs` applies checkpoints and confirmed frames, and `src/coop.rs`
steps the shared world once for all players. Build and Map are personal in co-op. Only
an explicit pause or a lost connection stops the room clock.

See `server/README.md` for the HTTPS, lobby, load and recovery checks. Run
`cargo test --locked --test duo --test squad --test network` for shared game changes and
`cargo test --locked --manifest-path server/Cargo.toml` for the host. The pilots in
`tests/pilot/clients.rs` and `web/check-court.mjs` compare all nine client histories
across the three roster sizes. `video/duo/README.md` covers recording and replay.
- The web page opts into Exact's frame reports in `page.mjs`. During adaptive play,
  `web/quality.mjs` uses the worker's submitted frames to size the 3D scene independently
  of the HUD. Pause, Build, the map and the results screen stop the listener.
  Graphics presets only touch graphics. `picture` carries local rendering options
  and `preferences` carries the ten existing runner settings.

## Commands

Run these commands from this directory. The game wrapper forwards them to the engine's tool.

| Command | What it does |
|---|---|
| `./game test [filter]` | The hostless tests. A filter that names no test is refused with the names. |
| `./game prove` | Compares native and wasm32 hashes for the drive in `tests/game.rs`. Uninterrupted runs, restores at every pin and fresh starts must agree at every pin. |
| `./game inspect` | Builds once, renders deterministic offscreen PNGs into `target/inspect/` (`start.png`, `settled.png`, plus any `inspect/*.script` or `--shot NAME:TICKS[:INPUT]`), and prints luminance, clipping, contrast, and pixel-delta diagnostics. |
| `./game ship` | Runs `test` and `prove`, checks delivery pages against their tier and `page-records.json`, then prints the directory to publish. |
| `./game dev` | The loop that reloads a running game. Until it is built, its refusal names the command that builds and serves the page once. |
| `./game guide` | Prints the engine's guide, as it is at this game's engine. Read it before writing. |
| `./game engine --at <path>` | Points this game at an engine checkout (the `engine` link, which is never committed). |
| `./game engine <commit>` | Moves the game to another engine commit, and keeps the move only where `test` and `prove` pass. |

`cargo run` opens the window. After every visual edit, use `./game inspect` to verify composition,
exposure and motion in the offscreen screenshots and lighting diagnostics in `target/inspect/`.

The pilot in `tests/pilot.rs` drives native keyboard and mouse events through three offensive
builds, three defense pairs, low-health escapes and two visits to the Court. Run
`OVERSLOP_RECORD=1 cargo test --locked --test pilot -- --nocapture` to write replay scripts
under `target/pilot/`. The default victory recording reaches round 31. With a fresh unbundled
development page, `bun web/check-inputs.mjs` checks WebAssembly input, `bun web/check-shell.mjs`
checks the page lifecycle and touch controls, and `bun web/replay.mjs` compares the recorded
native hash with WebAssembly. After `./game ship`, run `node web/replay.mjs --gpu-smoke` to check
the optimized page's first two frames with Dawn. See README.md for setup and capture commands.

For iOS and Android see `mobile/README.md`. The native bridge in `mobile/src/native.rs` runs
the Exact game and stereo mixer on its own thread. `src/handheld.rs` owns finger IDs and touch
input. `src/hud/touch.rs` draws the same controls. Run `cargo test --locked --manifest-path
mobile/Cargo.toml` and render the mobile inspection example after changes to this path.

## The engine

`Cargo.toml` names the engine once, `[package.metadata.exact-game] engine = "<commit>"`, and
every dependency on it is a path through the `engine` link. Every command first checks that
the link's checkout is at that commit with nothing changed, and that this game's
`rust-toolchain.toml`, its profiles, its `[workspace.package]` and its lock are the engine's.
Do not edit those to make a build pass. A command that refuses says which one differs.

## Lighting and look

`src/landscape/placement.rs` checks the baked meshes against the actual sites and terrain.
Run `./game test landscape::` when altering surfaces, props or their placement.

The custom Exact producer in `src/render.rs` draws the meshes and joint palettes generated by
`art/bake.py` and `art/frontier.py`. The Blender script `art/store.py` builds `assets/Store.blend`
and the 3 × 2 illustration atlas `assets/store.rgba`. The bottom row holds Powers. The eight
Arsenal portraits come from `art/arsenal.py`, which also builds `assets/Arsenal.blend`.
After the starter rig, bake `art/arsenal_motion.py` for the seven new sets of hand tracks.
`src/hud/illustration.rs` selects the corresponding tiles and draws mod and service icons.
The HUD and map live in `src/hud.rs` and `src/map.rs`.

`src/ink.wgsl`, `src/abilities.wgsl` and `src/effects.wgsl` shade the world, equipment, effects
and overlays. `src/powers/visual.rs` draws casts and fields. `src/enemies/strikes.rs` draws
regular enemy charges, travel and impacts. The audio cues in `src/audio.rs` use the bank
generated by `sound/synthesize.py` and `sound/arsenal.py`.

Check the recorded range sequence when editing rig contacts or animation clocks.

## Rules

- **A refusal names its fix.** Every refusal ends `fix: …` with the command or the edit. Do that.
- **Deterministic.** A tick uses `exact_game_core::math`, never host math, clocks or threads.
  Arithmetic that may wrap says so. `./game prove` is what shows it.
- **`present` only reads.** What is seen is declared from saved state. A tick never draws.
- **A pin moves only on purpose.** A changed rule moves the pins in `tests/game.rs` (the report
  prints the new values). `IDENTITY.logic` changes when an older save would mean something else.
- **Check first.** A new rule gets its line in the scenario, and a seeded failure the test
  refuses, before the rule is written.
