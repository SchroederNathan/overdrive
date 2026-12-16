# Host OVERSLOP rooms

One Rust service runs **Crosswind for 2–8 players** and **basin co-op for 2–4 players**. Each player uses their own WebGPU browser with a mouse and keyboard or touch controls. The co-op roster uses the first four couriers.

| Join order | Assigned courier | Color |
| --- | --- | --- |
| Host | Sol | Amber |
| First friend | Tide | Teal |
| Second friend | Gale | Violet |
| Third friend | Ember | Coral |

The server assigns each courier automatically. Everyone starts with the same abilities. Returning players keep their courier and any co-op purchases.

## First run

Finish [the engine setup](../README.md#run-locally) and [install the web build tools](../README.md#web). From the game root, run

```sh
./duo --build
```

This runs the game tests, compares replay hashes, builds both delivery pages and starts the release server. Use `./duo` to launch again. It reuses `web/dist` if present. Rebuild after pulling game or engine changes. The server checks that the browser advertises the same protocol revision.

1. Open the printed address in a WebGPU browser. The default is `http://127.0.0.1:8787`.
2. For local testing, use a separate browser profile or window for each player. [Host over HTTPS](#host-over-https) for other devices.
3. Choose **Arena** to play Crosswind or **Co-op** for a private squad.

## Crosswind

Open [the public arena](https://overslop-play.nathanschroeder.dev/?arena), visit `http://127.0.0.1:8787/?arena` for local play or select **Arena** on your HTTPS host. The two panels appear as tabs on small screens. **Route map** shows the grapple points, launch pads, speed strips and health pickups.

- **Server browser** lists public lobbies with open seats on this host. The busiest appear first. Filter by mode or search by name or the six-character code. Select **Join** to take a seat. The list refreshes every five seconds while visible. If a lobby closes or fills up, return to the browser and pick another.
- Under **Host & practice**, choose **Team deathmatch** or **Free for all**. **Host public lobby** advertises your lobby to everyone on that server. Leave the name blank for a suggested name. Custom names take up to 28 English letters, digits, spaces, underscores, apostrophes and hyphens, including at least one letter or digit. Keep personal details out of the name.
- For a friends-only game, choose **Host private match**. Use **Copy invite** for one friend at a time. Each link works once. Wait for a friend to join before copying the next link. Friends select **Join match**.
- **Practice with bots** runs locally with seven bots, including when the server list is unavailable.

1. Each guest selects **Ready up**. The lobby marks each player's courier with **YOU**. Guests wait for the host to start.
2. Start with 2, 4, 6 or 8 connected players for even teams, or any count from 2 to 8 for free-for-all. Nobody chooses a character. In join order the couriers are Sol, Tide, Gale, Ember, Mint, Dune, Iris and Rook. Sun and Surf alternate in team games. Each player sees cyan diamonds and names for allies and red triangles for visible rivals. In free-for-all, every other player is a rival.
3. Hold **E** to grapple, release to swing out, press **Q** to dash and **C** to slide. **M** or **Tab** shows standings. **P** opens your menu. The clock keeps running as long as someone is connected.
4. Win by scoring 40 as a team or 20 on your own, or lead when the six-minute clock expires. A tie goes to sudden death with a two-minute limit. The results screen accepts **Rematch** votes for 90 seconds. All players must vote.

In a public lobby, **Leave** frees a guest's seat immediately. A lost connection reserves it for up to 45 seconds. If the host disconnects, the listing disappears until the host returns. The lobby closes if its host leaves or fails to reconnect in time. A full lobby reappears if a seat opens.

At the opening countdown the server removes the listing, drops absent guests and assigns the remaining couriers in seat order. From this point your seat stays yours. Reload the same tab to return after a disconnect. You sit out while away. An empty room can recover for up to 45 seconds. The lobby expires five minutes after creation. Reconnecting never extends the lobby or results deadline.

Crosswind starts even when sound or mouse capture is delayed. If capture is blocked, use the arrow keys to aim and **J** to fire or select **Enable mouse**. If no frames arrive, the page attempts to restart the game clock and then offers **Reload**. WebGPU requires a compatible browser with hardware acceleration.

## Co-op

1. Select **Co-op → Copy invite**. Your friend selects **Join squad**. Invite up to three friends. On a phone, turn to landscape for the widest view.
2. Each guest selects **Ready up**. Once all guests are ready, the host selects **Start with 2**, **Start with 3** or **Start with 4**. The server locks the roster.
3. Follow each teammate’s color and name on the HUD and map. Build and Map leave the fight running. **P** or the pause button stops the whole room. Select **Resume** to rejoin.
4. Stand within 3 m of a fallen teammate with a clear line of sight for 1.5 seconds to restore 50 HP. A player can revive multiple teammates at once. Another helper does not shorten the timer. Finish the wave and any fallen teammates return beside a survivor. If everyone falls, all players press **Enter** or tap **Retry** to try again.

You face the same enemies and bosses and enter the gates together. Each player receives the bounty and has a separate wallet, purchases, powers and defenses. Only the player credited with a kill receives their personal kill effects. A player entering Build stays in the world and can still take damage.

## Host over HTTPS

For a first deployment, use a small Linux VM in the region closest to your players. Serve the page, `GET /lobbies` and the `/coop` WebSocket from the same dedicated origin. The game server binds to loopback only. Place nginx on the same machine with a public HTTPS certificate. A static upload supports solo play and bot practice. Online rooms need a running server and WebSocket upgrades. Keep the server list uncached.

1. Point a hostname you control at the host. Allow incoming TCP 443 and provision its certificate.
2. Copy [nginx.conf](nginx.conf) into the nginx `http` block as an include. Replace `play.example.org` in the hostname and certificate paths. Use the same loopback port in both proxy locations. The sample applies join and concurrent socket limits per client IP, so use it at the public edge.
3. Check the configuration with `nginx -t` and reload nginx. Run the game under an unprivileged service account with a process supervisor. Keep the server and built page from the same checkout.

```sh
OVERSLOP_ORIGIN=https://play.example.org OVERSLOP_ROOMS=16 ./duo
```

4. Check `https://play.example.org/healthz` for `ok`. Open the **HTTPS** page, then copy a fresh invite. Test two browser profiles through the proxy before sharing it.

| Setting | Default | Meaning |
| --- | --- | --- |
| `OVERSLOP_ADDR` | `127.0.0.1:8787` | Plain HTTP listener on a loopback IP. Port 0 selects a free port. |
| `OVERSLOP_ORIGIN` | Local listener URL | Exact public origin including any nonstandard port, without a trailing slash or path. HTTP is accepted only for loopback. |
| `OVERSLOP_ROOMS` | `128` | Maximum rooms including waiting rooms. Accepts 1 through 4096. The example starts at 16. Size this from measurements on the intended host. |
| `OVERSLOP_DIST` | `web/dist` | Trusted page directory. The server exposes the named runtime files, icons and error descriptions. |

Each room owns its state in memory. A restart ends active runs. To scale out, dedicate one hostname or region to each process and keep its hostname in every invitation. Every connection in a room, including reconnects, must reach the same process. Round-robin routing across hosts would send friends to different room directories. Drain active games before upgrading. There is no room migration or persistent matchmaking service.

### Privacy and limits

- Only an explicit public host request creates a listing. Its fields are a public ID, name, mode, connected player count and open seat count. Searches run in the browser. The list omits private matches, co-op rooms, invitations and reconnect tickets. A public code helps players find a listing. The server checks availability again when they join.
- An invitation is a bearer link. Send it privately. The 192-bit value comes from the OS random source, travels in the URL fragment and is removed from the address bar on arrival. It is redeemed over the socket when the guest joins. Only the host gets new links. All invitations expire at the first start or five minutes after room creation, whichever comes first.
- Each player receives a different 192-bit reconnect ticket held in that tab's session storage. Reload the same tab to return. In basin co-op a disconnect freezes the game for up to 45 seconds. A connected co-op room waits up to three minutes for players to ready up. **End run** closes the room for everyone.
- The host checks the browser origin and game protocol, assigns the slot and accepts input only. Clients cannot submit positions, clocks, credits, checkpoints or rewards. The room validates ordered samples and limits pending work. A slow reader or a player who stops sending controls loses their connection. TLS authenticates the host. Co-op state digests detect drift. Competitive state comes directly from the server.
- Keep the operating system and proxy patched. Enable upstream traffic filtering and restrict administrative access. Exclude socket messages from logs and active invite links from recordings. Use an isolated origin without third-party scripts. Private links do not verify a person's identity.

## Simulation and transport

The [lobby](src/lobby.rs) sizes each room's inbox for a complete input window plus one disconnect per possible player. At 32 commands per window, that allows 264 events for Crosswind and 132 for co-op. A full client window stops new submissions until the host acknowledges a command. The next submission uses the next consecutive sequence number.

### Competitive rooms

The [server browser](src/browser.rs) caches one JSON snapshot per server. A membership change invalidates the snapshot. Reads never enter the simulation queues. The web client uses `host` with a name and mode to publish a lobby and `enter` with the full public ID to join it. Both use the same WebSocket as private rooms.

[The arena server](src/arena.rs) advances [Crosswind](../src/crosswind.rs) at 60 Hz. It broadcasts the state every other tick and on the final tick. A stalled peer has a bounded outbound queue. A reconnect replaces only that seat’s input stream and increments its epoch. A rematch resets the clock, history and controls.

| Binary message | Application bytes | Contents |
| --- | ---: | --- |
| Player control | 31 | Type and epoch, 18-byte Exact sample and the latest opaque snapshot receipt |
| Join or reconnect | Variable | Epoch, seat and full match state |
| State update | Variable | Epoch, eight sequence acknowledgments, full match state and a receipt |

[Each browser](../src/crosswind/session.rs) predicts its own movement immediately. It accepts a newer state from the same match and replays up to 32 outstanding controls. The server owns player health, scoring, respawns and shared pickups. Lag compensation uses a [six-snapshot history](src/arena/history.rs), bounded by observed round trips and 12 ticks (200 ms). A client supplies no timestamp. The server checks line of sight and excludes former lives and disconnected players. Unknown or stale receipts use the current state.

### Co-op rooms

[The room](src/room.rs) advances one [shared world](../src/coop.rs) at 60 Hz. [The lobby](src/lobby.rs) handles entry and ownership. After entry, input goes directly to a bounded queue for that room. All browsers use [the same deterministic step](../src/online.rs) as the host.

| Binary message | Application bytes | Contents |
| --- | ---: | --- |
| Player control | 23 | Type and epoch, then an 18-byte Exact sample with sequence number, held and pressed buttons, movement and look |
| Host frame | 49, 67 or 85 | Type and epoch, tick, roster length and one 18-byte Exact sample per player |
| Checked host frame | 57, 75 or 93 | Same frame plus the 64-bit world digest every 120 ticks |
| Checkpoint | Variable | Epoch, assigned seat, tick, digest and the encoded shared world |

A browser applies its own input immediately. It predicts each teammate’s held controls and keeps up to 32 pending samples. On a differing frame batch, it copies the confirmed world once and replays the remaining controls. While the window is full it holds the view, suppresses repeated sound and retains pending button presses. A digest mismatch stops prediction until a fresh checkpoint. A pause or reconnect starts a new epoch for the entire squad, so old packets cannot enter the resumed run. Connected teammates keep their sockets open. A reconnect must keep the existing roster, the original slot and a nondecreasing host tick.

### Engine references

- [Godot high-level multiplayer](https://docs.godotengine.org/en/stable/tutorials/networking/high_level_multiplayer.html) and [MultiplayerSynchronizer](https://docs.godotengine.org/en/stable/classes/class_multiplayersynchronizer.html) distinguish peer ownership and authority. Here the server controls admission and sends the same result to every player.
- [Unity command streams](https://docs.unity3d.com/Packages/com.unity.netcode@1.5/manual/command-stream.html) and [client prediction](https://docs.unity3d.com/Packages/com.unity.netcode@1.5/manual/prediction.html) inform the tick-indexed controls. A replay reads only stored inputs and deterministic state.
- [Unreal networked movement](https://dev.epicgames.com/documentation/en-us/unreal-engine/understanding-networked-movement-in-the-character-movement-component-for-unreal-engine) describes saved moves, acknowledgments and correction. Crosswind replays only the local courier’s pending movement. In co-op, Exact confirms all players together so a correction includes enemies, purchases and revives.

The implementation is original Rust and JavaScript. [Exact PR #4774](https://github.com/expo/exact/pull/4774) adds input ordering, prediction, reconciliation and the byte codec changes to the engine. The game owns the transport, access policy, room lifetime and game rules.

## Verify a local build

The [Crosswind benchmarks](../docs/crosswind-benchmarks.md) cover the two competitive modes. The [co-op benchmarks](../docs/coop-benchmarks.md) include resource measurements, the simultaneous room test and commands for reproducing them.

Start with a [shipped page](../README.md#web) in `web/dist`. Run the following from the game root with Rust, Node.js 24.5 or later and WebGPU-capable Chromium. Set `CHROME` if the engine cannot find your Chromium executable.

```sh
cargo test --locked --test crosswind --test duo --test squad --test network
cargo test --locked --manifest-path server/Cargo.toml
cargo test --locked --manifest-path server/Cargo.toml --example load
cargo build --locked --release --manifest-path server/Cargo.toml --bin overslop-server --example load
node --test web/*.test.mjs
node web/replay.mjs --arena
OVERSLOP_PLAYERS=8 node web/check-arena.mjs teams
OVERSLOP_PLAYERS=8 node web/check-arena.mjs free
OVERSLOP_PUBLIC=1 OVERSLOP_PLAYERS=8 node web/check-arena.mjs teams
OVERSLOP_PLAYERS=8 OVERSLOP_FULL=1 CAPTURE=target/crosswind/complete node web/check-arena.mjs teams
OVERSLOP_RECORD=1 cargo test --locked --test network confirm_the_court
node web/check-court.mjs
OVERSLOP_PLAYERS=2 CAPTURE=target/squad/pair node web/check-duo.mjs
OVERSLOP_PLAYERS=3 CAPTURE=target/squad/trio-check node web/check-duo.mjs
OVERSLOP_PLAYERS=4 CAPTURE=target/squad/four node web/check-duo.mjs
OVERSLOP_TOUCH=1 CAPTURE=target/squad/touch node web/check-duo.mjs
OVERSLOP_DROP=1 CAPTURE=target/squad/rejoin node web/check-duo.mjs
OVERSLOP_DROP=all CAPTURE=target/squad/full-drop node web/check-duo.mjs
OVERSLOP_DELAY=80 OVERSLOP_SAMPLE=10000 CAPTURE=target/squad/delay node web/check-duo.mjs
OVERSLOP_LOAD=128 OVERSLOP_SAMPLE=10000 CAPTURE=target/squad/busy128 node web/check-duo.mjs
```

[The arena check](../web/check-arena.mjs) drives one Chromium process per seat by default. It exercises both lobby roles, the route map, movement, standings, reconnect and matching snapshots. `OVERSLOP_FULL=1` uses two browsers and six WebSocket pilots to play through the vote and the next countdown. `OVERSLOP_DIRECT=1` tests the `/?arena` shortcut. `OVERSLOP_PRACTICE=1` visits bot practice before hosting.

On macOS with Playwright WebKit and Chromium installed, run the entry, directory and mixed-engine checks. The entry and match tests sample the composited scene and compare pixels after a camera turn. Each mixed-engine match runs first with default settings, then with adaptive resolution off, sound loading delayed and mouse capture unavailable for both players. The directory tests create temporary loopback lobbies, close one during a join and check recovery after an unavailable list.

```sh
node web/check-entry.mjs webkit
node web/check-entry.mjs chromium
node web/check-list.mjs webkit
node web/check-list.mjs chromium
node web/check-browser.mjs
```

[The Court check](../web/check-court.mjs) compares all nine client simulations across the three roster sizes on every tick with native Rust. The [pilots](../tests/pilot/clients.rs) play 30 rounds and receive six host frames together. A final client step confirms entry to round 31. The check also requires each recording to diverge if its initial checkpoint is omitted. Pass a built page directory as the first argument to check another compiler.

The co-op browser check starts its own loopback host on a free port and closes it on exit. Leave `OVERSLOP_ORIGIN` unset. If Cargo uses a custom target directory, set `OVERSLOP_SERVER` to its absolute `release/overslop-server` path. Each run saves screenshots and `clients.json` in `CAPTURE`. The default is `target/squad`. The check defaults to four players and accepts `OVERSLOP_PLAYERS=2`, `3` or `4`.

The touch run uses a Chromium mobile viewport with touch input. Set `OVERSLOP_DROP=1` to close the last guest’s socket before the normal page reload. Set it to `all` to disconnect the entire squad. This requires the last socket to close before any browser opens a new one. The delay run queues both directions for 80–110 ms each, preserving order. The sample interval is in milliseconds.

The check compares every shared frame byte for byte and requires identical checkpoints except for the assigned seat. It checks for frame gaps on each connection and unexpected resync requests. `broadcasts.json` reports the number of frames shared by all players across all checkpoints and the measured gap during a full disconnect.

To exercise the example HTTPS proxy, install nginx with the HTTP SSL module and OpenSSL 3. Use `OVERSLOP_NGINX` and `OVERSLOP_OPENSSL` to select custom executables. The check creates a temporary certificate and uses only loopback addresses.

```sh
node server/check-https.mjs
OVERSLOP_PLAYERS=8 node server/check-https.mjs --arena teams
OVERSLOP_PLAYERS=3 OVERSLOP_TOUCH=1 OVERSLOP_DELAY=70 node server/check-https.mjs --arena free
```

Use `--browsers` for a co-op run through the same proxy with up to four isolated Chromium processes. The check trusts the temporary certificate’s public key for those processes only. It also checks that all sockets use the same secure origin as the page. For a touch guest, add `OVERSLOP_TOUCH=1`.

```sh
OVERSLOP_DROP=1 OVERSLOP_SAMPLE=10000 CAPTURE=target/squad/tls node server/check-https.mjs --browsers
```

The HTTPS check starts `./duo` by default. To check a particular build, set `OVERSLOP_SERVER` to the absolute path of the release binary or an extracted launcher such as `Play.command`. A bare binary reads the page from `OVERSLOP_DIST`. The packaged launcher selects its own page.
