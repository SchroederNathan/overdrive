# Play OVERSLOP with a friend

Co-op runs in two WebGPU browsers. You can mix a mouse and keyboard with a touch device. Each player gets a full-screen view. Sol creates the invitation and Tide joins. A separate Rust process runs the arena for both players.

## First run

Finish [the engine setup](../README.md#run-locally) and [install the web build tools](../README.md#web). From the game root, run

```sh
./duo --build
```

This runs the game tests, compares replay hashes, builds both delivery pages and starts the release server. Use `./duo` to launch again. It reuses `web/dist` if present. Rebuild after pulling game or engine changes. The server checks that the browser advertises the same protocol revision.

1. Open the printed address in a WebGPU browser. The default is `http://127.0.0.1:8787`.
2. Select **Co-op** and **Copy invite**. For a local test, open the link in a separate browser profile. A loopback link only works on the same computer. [Host over HTTPS](#host-over-https) to invite someone on another network.
3. Your friend selects **Join friend**. Both select **Ready up**. On a phone, turn to landscape for the widest view.
4. Follow the colored teammate marker on the HUD and map. Build and Map leave the other player's controls and the enemies active. **P** or the pause button stops the room for both. Resume from the lobby.
5. Stand within 3 m of your downed friend with a clear line of sight for 1.5 seconds. They get back up with 50 HP. If you finish the wave first, they return beside you. When both players fall, both press **Enter** or tap **Retry** for a new run.

You face the same enemies and bosses and enter the gates together. Each player receives the bounty and has a separate wallet, purchases, powers and defenses. Only the player credited with a kill receives their personal kill effects. A player entering Build stays in the world and can still take damage.

## Host over HTTPS

Serve the page and `/coop` from the same dedicated origin. The game server binds to loopback only. Place nginx on the same machine with a public HTTPS certificate. A static upload alone supports solo play.

1. Point a hostname you control at the host. Allow incoming TCP 443 and provision its certificate.
2. Copy [nginx.conf](nginx.conf) into the nginx `http` block as an include. Replace `play.example.org` in the hostname and certificate paths. Use the same loopback port in both proxy locations. The sample applies join and concurrent socket limits per client IP, so use it at the public edge.
3. Check the configuration with `nginx -t` and reload nginx. Run the game under an unprivileged service account with a process supervisor. Keep the server and built page from the same checkout.

```sh
OVERSLOP_ORIGIN=https://play.example.org OVERSLOP_ROOMS=128 ./duo
```

4. Check `https://play.example.org/healthz` for `ok`. Open the **HTTPS** page, then copy a fresh invite. Test two browser profiles through the proxy before sharing it.

| Setting | Default | Meaning |
| --- | --- | --- |
| `OVERSLOP_ADDR` | `127.0.0.1:8787` | Plain HTTP listener on a loopback IP. Port 0 selects a free port. |
| `OVERSLOP_ORIGIN` | Local listener URL | Exact public origin including any nonstandard port, without a trailing slash or path. HTTP is accepted only for loopback. |
| `OVERSLOP_ROOMS` | `128` | Maximum rooms including waiting rooms. Accepts 1 through 4096. Size this from measurements on the intended host. |
| `OVERSLOP_DIST` | `web/dist` | Trusted page directory. The server exposes the named runtime files, icons and error descriptions. |

Each room owns its state in memory. A restart ends active runs. To scale out, dedicate one hostname or region to each process and keep its hostname in every invitation. Both sockets, including reconnects, must reach the same process. Round-robin routing across hosts would send friends to different room directories. Drain active games before upgrading. There is no room migration or persistent matchmaking service.

### Privacy and limits

- An invitation is a bearer link. Send it privately. The 192-bit value comes from the OS random source, travels in the URL fragment and is removed from the address bar on arrival. It is redeemed over the socket when the guest joins. Unused invitations expire after five minutes.
- Each player receives a different 192-bit reconnect ticket held in that tab's session storage. Reload the same tab to return. A disconnect freezes the game for up to 45 seconds. A connected room waits up to three minutes for players to ready up. **Leave room** ends the run for both.
- The host checks the browser origin and game protocol, assigns the slot and accepts input only. Clients cannot submit positions, clocks, credits, checkpoints or rewards. The room validates ordered samples and limits pending work. A slow reader or a player who stops sending controls loses their connection. TLS authenticates the host. State digests detect drift.
- Keep access logs free of socket messages and do not share active invite links in recordings. Use an isolated origin without third-party scripts. Private links do not verify a person's identity. For an open public service, plan operator monitoring, abuse controls and traffic filtering appropriate to the audience.

## Simulation and transport

[The room](src/room.rs) advances one [shared world](../src/coop.rs) at 60 Hz. [The lobby](src/lobby.rs) handles entry and ownership. After entry, input goes directly to a bounded queue for that room. The two browsers use [the same deterministic step](../src/online.rs) as the host.

| Binary message | Application bytes | Contents |
| --- | ---: | --- |
| Player control | 23 | Type and epoch, then an 18-byte Exact sample with sequence number, held and pressed buttons, movement and look |
| Host frame | 45 | Type and epoch, then a 40-byte Exact frame with tick and both applied samples |
| Checked host frame | 53 | Same frame plus the 64-bit world digest every 120 ticks |
| Checkpoint | Variable | Epoch, assigned seat, tick, digest and the encoded shared world |

A browser applies its own input immediately. It predicts the partner's held controls and keeps up to 32 pending samples. On a differing frame batch, it copies the confirmed world once and replays the remaining controls. While the window is full it holds the view, suppresses repeated sound and retains pending button presses. A digest mismatch stops prediction until a fresh checkpoint. A pause or reconnect starts a new epoch for both seats, so old packets cannot enter the resumed run. The other player's socket stays open.

### Engine references

- [Godot high-level multiplayer](https://docs.godotengine.org/en/stable/tutorials/networking/high_level_multiplayer.html) and [MultiplayerSynchronizer](https://docs.godotengine.org/en/stable/classes/class_multiplayersynchronizer.html) distinguish peer ownership and authority. Here the server assigns two seats and sends a common result to both.
- [Unity command streams](https://docs.unity.cn/Packages/com.unity.netcode@1.5/manual/command-stream.html) and [client prediction](https://docs.unity.cn/Packages/com.unity.netcode@1.5/manual/prediction.html) inform the tick-indexed controls. A replay reads only stored inputs and deterministic state.
- [Unreal networked movement](https://dev.epicgames.com/documentation/en-us/unreal-engine/understanding-networked-movement-in-the-character-movement-component-for-unreal-engine) describes saved moves, acknowledgments and correction. Exact confirms both players together so a correction includes enemies, purchases and revives.

The implementation is original Rust and JavaScript. [Exact PR #4774](https://github.com/expo/exact/pull/4774) adds input ordering, prediction, reconciliation and the byte codec changes to the engine. The game owns the transport, access policy, room lifetime and game rules.

## Verify a local build

The [co-op benchmarks](../docs/coop-benchmarks.md) include resource measurements, the simultaneous room test and commands for reproducing them.

Start with a [shipped page](../README.md#web) in `web/dist`. Run the following from the game root with Rust, Node.js 24.5 or later and WebGPU-capable Chromium. Set `CHROME` if the engine cannot find your Chromium executable.

```sh
cargo test --locked --test duo --test network
cargo test --locked --manifest-path server/Cargo.toml
cargo build --locked --release --manifest-path server/Cargo.toml --bin overslop-server --example load
node --test web/*.test.mjs
OVERSLOP_RECORD=1 cargo test --locked --test network confirm_the_court
node web/check-court.mjs
node web/check-duo.mjs
OVERSLOP_TOUCH=1 CAPTURE=target/duo/touch node web/check-duo.mjs
OVERSLOP_DROP=1 CAPTURE=target/duo/rejoin node web/check-duo.mjs
OVERSLOP_DELAY=80 OVERSLOP_SAMPLE=10000 CAPTURE=target/duo/delay node web/check-duo.mjs
OVERSLOP_LOAD=512 OVERSLOP_SAMPLE=10000 CAPTURE=target/duo/busy512 node web/check-duo.mjs
```

[The Court check](../web/check-court.mjs) compares both client simulations on every tick with native Rust. The [pilots](../tests/pilot/clients.rs) play 30 rounds and receive six host frames together. A final client step confirms entry to round 31. The check also requires each recording to diverge if its initial checkpoint is omitted. Pass a built page directory as the first argument to check another compiler.

The browser check starts its own loopback host on a free port and closes it on exit. Leave `OVERSLOP_ORIGIN` unset. If Cargo uses a custom target directory, set `OVERSLOP_SERVER` to its absolute `release/overslop-server` path. Each run saves screenshots and `clients.json` in `CAPTURE`. The default is `target/duo`.

The touch run uses a Chromium mobile viewport with touch input. The drop run closes the guest socket before the normal page reload. The delay run queues both directions for 80–110 ms each, preserving order. The sample interval is in milliseconds. The browser test checks matching epochs, ticks and digests at each checkpoint, continuous frames on both connections and no unexpected resync requests.

To exercise the example HTTPS proxy, install nginx with the HTTP SSL module and OpenSSL 3. Use `OVERSLOP_NGINX` and `OVERSLOP_OPENSSL` to select custom executables. The check creates a temporary certificate and uses only loopback addresses.

```sh
node server/check-https.mjs
```

Add `--browsers` to play through the same proxy with two isolated Chromium processes. The check trusts the temporary certificate’s public key for those processes only. It also checks that both sockets use the same secure origin as the page. For a touch guest, add `OVERSLOP_TOUCH=1`.

```sh
OVERSLOP_DROP=1 OVERSLOP_SAMPLE=10000 CAPTURE=target/duo/tls node server/check-https.mjs --browsers
```

The HTTPS check starts `./duo` by default. To check a particular build, set `OVERSLOP_SERVER` to the absolute path of the release binary or an extracted launcher such as `Play.command`. A bare binary reads the page from `OVERSLOP_DIST`. The packaged launcher selects its own page.
