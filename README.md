# OVERSLOP

**[Play OVERSLOP](https://overslop.nathanschroeder.dev)** · **[Watch Voltage](https://overslop.nathanschroeder.dev/voltage/)** · [Daybreak](https://overslop.nathanschroeder.dev/daybreak/) · [Aftershock](https://overslop.nathanschroeder.dev/trailer/) · [iOS and Android](mobile/README.md) · [Making of Voltage](video/voltage/README.md)

The Hollow King has opened the floodgates. His machines follow you anywhere in the basin. Pick a route through the falls, fight across the quarry rooftops, and use the King's own machinery to swing past his guard. OVERSLOP is an open-world first-person roguelike built in Rust with [Expo Exact](https://github.com/expo/exact).

[![OVERSLOP — Voltage, a 30-second fight through the basin and the Hollow Court](docs/voltage.jpg)](https://overslop.nathanschroeder.dev/voltage/)

**Voltage** opens on a slide under a flyer and ends in midair, face to face with the Hollow King. [Recreate the 23 takes and original score](video/voltage/README.md).

**Daybreak** follows a swift past the airships, rides a pressure lift through Oasis Falls and dives into the Hollow Court. [Recreate the shots](video/daybreak/README.md) from the game's input recordings.

In [Aftershock](https://overslop.nathanschroeder.dev/trailer/), the same jump carries you from desktop to touch. [See how Blender puts the game on four screens](video/aftershock/README.md). Earlier films include the [basin flyover](video/OVERSLOP-Basin.mp4) and [Slipstream](video/OVERSLOP-Slipstream.mp4), with [replayable movement chains](video/slipstream/README.md).

## Crosswind multiplayer arena

[![Sol swings over the promenade toward the clock on Sun Bridge](docs/crosswind.jpg)](web/routes.webp)

[Play Crosswind](https://overslop-play.nathanschroeder.dev/?arena) or open `/?arena` on your own [game server](server/README.md).

- **Server browser** shows public lobbies on this host. Search for a name or six-character code, filter by mode, then choose **Join** and **Ready up**.
- **Host & practice** lets you choose the mode. **Host public lobby** lists your room under the name you enter or the suggested name. **Host private match** gives you a separate invitation for each friend. Start once everyone is ready. Team deathmatch requires an even player count.
- **Practice with bots** starts locally with seven bots. On the native desktop build, **I** starts team practice and **U** starts free-for-all practice.

If the browser blocks mouse capture, aim with the arrow keys and press **J** to fire, or select **Enable mouse**. If graphics stop during entry, use **Reload** in the same tab to recover your seat.

| Mode | Players | Score to win |
| --- | --- | --- |
| Team deathmatch | 1v1, 2v2, 3v3 or 4v4 | 40 as a team |
| Free for all | 2–8 | 20 individually |

**Cyan diamonds and names** identify teammates on either side. **Red outlines and downward triangles** mark rivals. A wall hides the rival marker. In free-for-all, everyone else is a rival.

A full-health duel takes at least 1.28 seconds with Yellowjacket or 1.58 seconds with Arc Comet, measured from the first hit by one opponent. Multiple opponents can tag you faster. On Standard, practice bots need 350 ms of continuous sight before firing and take time to follow sudden changes of direction. Relaxed gives you 500 ms and Veteran gives you 150 ms.

After a three-second countdown you have six minutes. A tie at time goes to sudden death for up to two minutes. Respawn takes 2.5 seconds. The brief shield ends early if you attack. Hold **M** or **Tab** for standings. **P** opens your menu while the live match keeps running.

Hold **Shift** to sprint. Press **Q** to dash, **Space** to jump and **C** to slide. Hold **E** to catch a gold grapple point or hook a solid surface up to 32 m away. Release while swinging to carry your speed into a turn. You can reach 34 m/s. Use **X** to swap and **R** to reload.

Open **Route map** before a match to see the three lanes of the 78 × 52 m harbor.

- **Glasshouse** has a blue launch pad at each end. Clear the planters and catch a cable over the glass roof.
- **Sun Bridge** has a fast lower arcade and an exposed upper crossing. The green cross sits above the arches.
- **Market** has shorter sightlines between stalls. From the speed strip, swing past the awnings or cut through an alley to the bridge.

There are 73 gold grapple points, four launch pads and six speed strips. Each of the five shared health pickups restores up to 35 HP and reappears after 10 seconds. Everyone starts on equal terms. The server assigns your courier automatically.

[Host a match](server/README.md#crosswind) · [See the map study](art/crosswind/keyframe.jpg) · [Recreate the films](video/crosswind/README.md) · [See the benchmarks](docs/crosswind-benchmarks.md)

## Play with up to three friends

[![Sol, Tide, Gale and Ember in a private co-op game](docs/duo.jpg)](server/README.md)

1. Open a co-op server in a WebGPU browser. Select **Co-op → Copy invite** and send the link to one friend.
2. They select **Join squad**. Each link works once. Copy a fresh invite for each additional friend.
3. Guests select **Ready up**. The host selects **Start with 2**, **Start with 3** or **Start with 4**. The roster locks when the run starts.

**Couriers are assigned automatically.** The host plays Sol. In join order, friends play Tide, Gale and Ember. Each player sees **YOU** on their portrait. A reconnect in the same tab restores the same courier.

Every player earns the bounty for each defeat and spends their own credits. **Build and Map keep the fight running.** Press **P** or tap Pause to stop the whole squad. Stand within 3 m of a fallen friend with a clear line of sight for 1.5 seconds to revive them. Clear the wave and fallen teammates return even if you could not reach them. When everyone falls, the squad votes to retry.

After [setting up Exact](#run-locally) and [the web toolchain](#web), run `./duo --build`. Use `./duo` for subsequent launches. The default address works on one computer. [Host over HTTPS](server/README.md#host-over-https) for friends on other devices. Co-op supports keyboard, mouse and touch in WebGPU browsers. The original basin remains playable solo on web, desktop and mobile.

[Record a live session or replay the Hollow Court](video/duo/README.md) from any courier’s camera. [See the co-op benchmarks](docs/coop-benchmarks.md) for host load, browser frame rates, input delay and replay checks.

## Your first run

For solo play, select **Play** in a WebGPU browser with hardware acceleration enabled. You start at one of eight crossroads with the Yellowjacket and **100 credits (CR)**. Press **B** to pause the run and open Build. On Mods, press **3** for Dynamo. Dynamo costs 100 CR and gives you 18 shield points that recharge between hits. If you'd prefer a power first, press **X** from Mods and **1** to buy Gravity Bomb. Press **B** to resume, then **T** to cast an equipped power.

The first nine machines arrive after one second of play. The next wave finds you wherever you go. Explore 1 km² of interlinked trails across Oasis Falls, Cloud-Reach, Rust Ridge and Titan Gate. Take the high route over a cable bridge or stone arch, or slide underneath. Press **M** to pause and check the map for launch pads, your heading and your current build. Once ten or fewer hostiles remain, the map and radar show their positions.

Your grapple works from the first jump. Aim at a surface more than 2 m away and within **88 m**. When the center dot turns cyan, hold **E** to swing. A direct hit always takes priority. Aim just past an edge and a hollow cyan diamond shows the nearby surface the line will catch. This works on bridge cables and moving airships, too. An open-sky cast reels back into the glove. Release and press again to try another target. Steer through a swing and release to coast, or jump to launch.

Hold **C** before touchdown to slide on landing. Sprint and jump alongside a wall to run across it, then jump again to kick away. For a short **wall climb**, face the wall and hold **W + Space** through your jump. The cyan bar by your speed shows how much lift is left. You get one pull of up to 0.6 seconds before you need to land. Release to drop, tap jump again to kick away, or keep holding to mantle a reachable lip. Try the six-metre roof at the Bath Exchange.

### Find your bearings

[![Oasis Falls, Cloud-Reach, Rust Ridge and Titan Gate, captured in the game. Open the basin map.](docs/basin.jpg)](docs/map.jpg)

Press **M** to open the [basin map](docs/map.jpg). The four district names are on the map. The panel on the right names your current neighborhood, one of 23 in the basin. The yellow lines trace 87 crossings, including 66 plank bridges and 21 stone arches. Run under a crossing to stay on the road or climb up for a longer swing. Look for painted boards at intersections and check the next roof for a cable, an airship or a lantern line you can hook.

**Green marks launch pads. Cyan marks the 12 pressure lifts.** Circle behind a waterfall and follow the blue chevrons. Run or slide over the center of the turbine and keep moving toward the arch. The lift carries your speed up the wall. At the bell, dodge out over the falls, catch a roof with **E** and hold **C** before landing. Steering away or grappling early lets you break out of the lift.

![Swinging toward a high ledge at Oasis Falls after riding a pressure lift](docs/lift.jpg)

| District | What to look for | Where to go |
| --- | --- | --- |
| Oasis Falls | Copper waterwheels, citrus stalls and fountain courts | Skim the lily beds along the ferries or ride the intake lift and swing from the headgate. |
| Cloud-Reach | Striped traders, pink canopies and windsocks | Catch an airship hull. The line moves with the ship as it rolls above the moorings. |
| Rust Ridge | Bucket wheels, ore hoppers and yellow freight roads | Run the cut above the quarry or hook a moving block on the crane. |
| Titan Gate | Violet willows and rotating brass orreries | Cross the colonnades on either side of the Court for a view of the seal under the eclipse. |

### Trigger OVERSLOP

Sprint forward, **slide (C)**, **jump (Space)** while you still have speed, then **dodge (Q)** in midair. The three marks above your health fill as you link different moves. Each new move gives you two seconds to add the next one. Repeating a move leaves the timer running.

Slides, running jumps at 7 m/s or faster, wall runs or climbs, mantles, grapples, dodges and launch pads all count. Turning from a wall run into a climb keeps the same wall link. Mantling the roof earns a separate link. Link any three to trigger **four seconds of OVERSLOP**. During that window, defeating a machine releases an electric blast that deals 26 damage to enemies within 6 m of it. Cover blocks the blast, and it can trigger once every half-second.

## Build your run

Open **Build** during a fight or between rounds. In solo play, the action and the next wave's countdown stop until you resume. In co-op, your teammates and enemies keep moving while you shop. Regular enemies pay **4 CR** each. Clearing a round pays **20 CR** plus **15 CR** if you lost no health, even if your shield took a hit. A clear also restores up to 6 HP, or 20 HP on a boss round.

![Round 16 in the Powers tab with Gravity Bomb, four mods, both defense slots filled and 67 credits](docs/build.jpg)

### Healing and shields

Open **B → Mods** to mix healing and shield upgrades into your build. You have two dedicated slots alongside your eight regular mods. All six defensive choices stay in place when you reroll. Your choices last until the end of the run. Select an installed module again to buy its second rank for the original price plus 100 CR.

![The Mods grid with three rolling offers, six defensive modules and the two supply buttons](docs/defense.jpg)

| Card | Cost | Trigger | Rank I | Rank II |
| --- | ---: | --- | --- | --- |
| 2 · Mend | 85 CR | Avoid hits for 4 seconds | Heal 3 HP/s up to 70 HP | Heal 5 HP/s up to 85 HP |
| 4 · Pacemaker | 90 CR | Travel 30 m above 9 m/s | Heal 3 HP | Heal 5 HP |
| 8 · Siphon | 95 CR | Every third kill | Heal 6 HP | Heal 9 HP |
| 3 · Dynamo | 100 CR | Start with 18 shield, then avoid hits for 3 seconds | Recharge 4/s up to 18 | Recharge 6/s up to 26 |
| 6 · Backfeed | 85 CR | Cast an equipped power | Add 12 shield | Add 20 shield |
| 7 · Failsafe | 95 CR | Survive a hit that leaves you at 1–35 HP | Add 22 shield, 30 s cooldown | Add 30 shield, 20 s cooldown |

For an immediate recovery, **F · Pit Stop** repairs up to 25 HP for 75 CR. **G · Reserve** fills the shield to 30 for 110 CR. Both are on the menu from the first round. Each uses no slot and restocks after a clear.

Pair **Pacemaker and Dynamo** to recover while you pull away from the pack. For a build that spends more time in the fight, combine **Siphon and Backfeed** with a power and Recycle. The bars above your movement meter track your recovery. Even a fully shielded hit resets the Mend and Dynamo timers. Stored shield caps at 30. Kinetic Guard adds a separate eight-point shield that takes damage first and expires after one second.

### Arsenal and Powers

Press **B**, then **E** from Mods to open Arsenal. Choose **1–8** or click a card. Each purchase equips the item. Select the equipped card again to buy **Mk 2 for 180 CR** and **Mk 3 for 310 CR**. Each rank adds 20% of base damage along with the card's listed upgrade. During play, **X** cycles through owned items. Each keeps its own ammo count. The reload reminder appears at 25% or less.

![The eight Arsenal cards, with Arc Comet equipped at Mk 3](docs/arsenal.jpg)

| Card | Item | Price | Effect and upgrades |
| --- | --- | ---: | --- |
| 1 | Arc Comet | 90 CR | Lightning jumps to two more machines. Mk 2 adds four charges and Mk 3 extends each jump to 15 m. |
| 2 | Solar Flare | 95 CR | Scorches a group around the impact. Each rank widens the eruption by a meter. |
| 3 | Void Prism | 100 CR | Freezes two machines in a line. Each rank adds one more target. |
| 4 | Sidewinder | 65 CR | Every third pulse arcs to nearby machines. Mk 2 adds six charges and Mk 3 triggers the arc every other pulse. |
| 5 | Wildfire | 85 CR | Ignites a fan of enemies. Mk 2 adds two charges and Mk 3 widens the fan. |
| 6 | Fang | 60 CR | Sweeps nearby machines without using ammo. Mk 2 extends reach and Mk 3 speeds up the next swing. |
| 7 | Breacher-12 | 100 CR | Shatters a cluster with a shockwave. Mk 2 adds two charges and Mk 3 expands the wave to 6 m. |
| 8 | Yellowjacket | Starter | Gains a bonus at 8 m/s. Mk 2 adds eight charges and Mk 3 doubles the speed bonus. |

The **Powers** tab equips an independent ability on **T**. Select it again for the same Mk 2 and Mk 3 prices. You can switch back to anything you own for free. Swapping powers keeps the current cooldown and lets a cast in progress finish.

| Power | Price | Effect |
| --- | ---: | --- |
| Gravity Bomb | 100 CR | Pulls regular enemies together for 1.2 seconds before imploding. Recharges in 10 seconds. |
| Fire Bomb | 85 CR | Erupts on impact and burns the area for 3 seconds. Recharges in 8 seconds. |
| Storm Grenade | 95 CR | Chains lightning through up to six enemies and interrupts regular attacks. Recharges in 9 seconds. |

### Mods and services

Choose up to **eight mods** from a pool of 18. Cards **1**, **5** and **9** rotate. Each installed mod adds 15 CR to the price of the next one. Rerolling costs 20 CR, then 10 CR more each time up to 100 CR. Each clear deals fresh cards and resets the reroll price. Your level counts installed mods and every rank of the weapons, powers and defense modules you own.

- **Slide into a crowd** with Frost Trail. Shatter makes frozen enemies explode on defeat, and Overdraft pays 5 extra CR for each close kill.
- **Chain wall runs and dodges** with Slipstream. Each wall run refreshes your dodge. Static Dash shocks enemies and Kinetic Guard grants a brief shield when you dodge.
- **Keep casting** with Capacitor and Recycle. Capacitor cuts the base cooldown by 25% and every kill takes another half-second off the remaining time. Add Supernova for 35% more radius or Aftershock for a second, weaker pulse.

Once all eight mod slots are full, the three rotating offers become service cards. Pit Stop and Reserve keep their stock. Overclock costs 130 CR. Overclock halves the cooldown of your next three casts.

## Survive the waves

Ordinary packs grow from 9 to 24 enemies. Three machines can wind up at once in the first ten rounds. That limit rises by one every ten rounds to a maximum of six, with one spot reserved for a living boss. The rest keep moving and flanking. Health keeps scaling after the pack fills, and later waves pursue faster and rest less between attacks.

Regular enemies signal each attack for at least 40 ticks, or two thirds of a second. Watch the light gathering at a hand, furnace or lens. Each charge commits to a point and releases before impact. From round three, support machines can lead your movement. They commit to a target for the final 0.6 seconds. Change direction after their aim locks.

A double chirp and a segmented arrow near the reticle warn you about the most urgent incoming strike, even behind you. Each notch lasts a tenth of a second. The arrow turns red for the last 14 ticks. The first wave also shows when to dodge or move while your dodge is recharging.

Goliath lands in a ring of debris. World-Breaker arrives through a spinning breach. Each has a distinct sound and a title that settles into the health bar. Track the boss on radar even while more than ten machines remain.

Bosses alternate between two attacks and speed up at half health. The warning names the attack and suggests a move. A **red countdown** shows when the attack would hit your current position. Moving clear removes the clock. Each pattern has its own sound for the windup and the impact. Even in the second phase you get at least 55 ticks to react. A phase change cannot shorten a warning already in progress.

| Round | Boss and defeat reward | How to evade the attacks |
| --- | --- | --- |
| Every 5 | Goliath · 50 CR | Jump the expanding **Seismic Slam** wave. Dodge sideways out of the **Fault Line** lanes. |
| Every 20 | World-Breaker · 85 CR | Leave the **Starfall** circles. Jump over **Crush Ring** as it closes around you. |
| Every 30 | Hollow King · 125 CR | Jump or grapple over the rotating **Crown Sweep**. Dodge diagonally between the crossing lanes of **Royal Decree**. |

The World-Breaker replaces Goliath every 20 rounds. The Court takes priority over both, including on round 60. When the seal opens, it carries you into the Hollow Court. Defeat the King and his guard to return to your previous location with your build intact. The run continues until you fall. On defeat, the camera drops in slow motion and the final results appear. Turn down Camera Motion to reduce the fall, or press **Enter** at any point to retry.

![The Hollow King rising as the gate opens in round 30](docs/hollow-king.jpg)

## Controls

| Input | Action |
| --- | --- |
| W A S D | Move |
| Hold Shift | Sprint |
| Hold V or double-tap and hold Shift | Tactical sprint |
| Space | Jump, mantle a ledge or kick off a wall |
| Hold W + Space | Climb a wall, then mantle if the lip is within reach |
| C | Slide while moving or hold in the air to slide on landing |
| Q | Dodge on the ground or in midair |
| Mouse or arrow keys | Aim |
| Left click or J | Fire. Hold for repeated shots. |
| Right click or Y | Punch with your left hand. Any loadout can punch during a reload. |
| E or K | Hold to grapple, release to coast, jump to launch |
| R | Reload early. Empty weapons reload automatically. |
| X / T | Cycle owned weapons / cast your power |
| F / G | Inspect the weapon / check the gloves |
| B | Open Build or resume play |
| Q / E in Build | Browse tabs |
| X in Build | Open Powers from Mods or return to Mods |
| 1–9 in Mods, 1–8 in Arsenal, 1–3 in Powers | Buy, equip or upgrade a card |
| F / G in Mods | Repair health / fill shield |
| R in Mods | Pay to reroll the three offers |
| M | Open or close the map |
| P | Pause or resume |
| Esc in the browser | Pause and release the pointer |
| Enter after defeat | Start a fresh solo run or vote to retry in co-op |

You can also move the mouse in Build and click a tab, card, Reroll or Resume. If the browser blocks pointer capture, click again or select the keyboard option.

On touchscreens, drag on the left to move and on the right to look. Push farther to sprint and past the stick's edge for tactical sprint. Hold **Hook** to grapple. Push forward and hold **Jump** to climb a wall. Tap **Build**, then a tab and a card. Tap **Resume** to return to the fight, **Power** to cast and **Swap** to switch weapons.

### Settings

Open **Settings** from the title screen, Crosswind lobby browser or pause menu. During a game, press **Esc** or **P** first. Select **Apply** and resume. The browser remembers your choices on this device when local storage is available. **Cancel** discards your edits. **Reset all** restores the defaults across all three tabs after you apply.

#### Graphics

Start with **Balanced**. On a high refresh display, turn on **Show FPS** to see the browser worker’s submission rate and current 3D scale. Try **Performance** if busy fights still feel uneven. A preset keeps your controls, difficulty, motion settings, FPS readout and audio mix.

| Preset | 3D scale | Adaptive target | Scenery and effects |
| --- | --- | --- | --- |
| Performance | 55–85% | Auto | Lightweight scenery, character outlines, no contact shadows |
| Balanced | 65–100% | Auto | Medium detail, nearby ink, fine textures and shadows |
| High | 80–100% | 60 FPS | Full scenery and ink, softer light and layered clouds |
| Ultra | Fixed 125% | Off | Full detail with supersampling |

**Adaptive resolution** adjusts only the 3D pass. Text, markers and menus stay sharp. **Auto** follows the frame rates the worker sustains, targeting 60, 80, 90 or 120 FPS. If the display settles at a lower refresh rate, the scene gradually sharpens again. Browser and display limits still apply. The target guides scaling and does not cap the frame rate. Opening Build, the map or the pause menu stops measurement.

- **Resolution limit** sets the maximum scale. Turn off adaptive resolution to set a fixed **Resolution scale**. The slider runs from 60% to 150%. **Minimum scale** sets the lowest adaptive setting. The game tries to keep at least 960 × 540 pixels unless your limit is smaller.
- At 100% the canvas follows the screen aspect ratio and pixel density up to 3×, within the pixel budget of 2560 × 1440 on desktop or 1920 × 1080 on touch devices. At 150%, a 16∶9 desktop can reach 3840 × 2160. The world uses 4× MSAA before scaling.
- **Advanced graphics** lets you adjust scene detail, lighting, cloud detail, ink outlines, fine surface detail and contact shadows separately. The preset name changes to **Custom** when your combination differs from the four presets. Every setting keeps team colors and character outlines.

#### Gameplay and Audio

- Choose **Relaxed**, **Standard** or **Veteran** next to **Practice with bots** or in **Gameplay**. Changes take effect when you resume your practice match. Your score stays intact. Online rooms ignore bot difficulty.
- **Motion smoothing** blends Practice camera and player movement between 60 Hz simulation steps on fast displays. Turn it off to display the most recent tick immediately.
- Vertical FOV starts at **78°** and adjusts from 60° to 96°. Reduce camera motion, adjust look sensitivity or invert vertical look. Choose **E**, **Z** or **H** for the grapple. **K** remains an alternative, and **Q / E** always change tabs in Build.
- **Master volume** controls everything from wind and music to impacts and boss cues. **Mute all sound** keeps your chosen master and music levels for when you unmute. **Music volume** changes just the score.
- In the desktop app, press **P**, then **O**. Use **W / S** to select a row, **A / D** to adjust, **R** for defaults, **O** to go back and **P** to resume. Settings carry through retries until you quit.

## Run locally

Install [Git](https://git-scm.com/), [rustup](https://rustup.rs/) and [Bun](https://bun.com/) 1.4.5 or newer. Rustup reads [rust-toolchain.toml](rust-toolchain.toml) to install Rust 1.100.1 and the WebAssembly target. Linux builds also need the ALSA development headers and `pkg-config`. On macOS, install Xcode and run `xcodebuild -downloadComponent MetalToolchain` if `xcrun metal -v` cannot find the Metal compiler.

OVERSLOP uses the game engine from [expo/exact](https://github.com/expo/exact). Fetch the revision in [Cargo.toml](Cargo.toml) into a dedicated sibling directory. If you already have the game, start at `git init` from the game directory.

```sh
git clone https://github.com/SchroederNathan/overslop.git
cd overslop
git init ../overslop-engine
git -C ../overslop-engine remote add origin https://github.com/expo/exact.git
pin=$(sed -n 's/^engine = "\([0-9a-f]*\)"$/\1/p' Cargo.toml)
git -C ../overslop-engine fetch --depth=1 --no-tags origin "$pin"
git -C ../overslop-engine checkout --detach "$pin"
(cd ../overslop-engine && bun install --frozen-lockfile)
./game engine --at ../overslop-engine
```

The last command points the local `engine` link at the checkout after checking the revision. Keep that checkout clean. The game repository includes the baked assets and audio.

When a later pull changes the pin, repeat the commands from `pin=…` onward. Run `./game test` to verify the checkout. The game tools keep compiled files separate for each engine revision.

If Exact reports **Cargo build settings conflict with the game** because of global compiler wrappers or an Apple silicon runner, use a clean Cargo directory for this shell. With a standard rustup install, run these commands from the game root.

```sh
unset RUSTC_WRAPPER CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_HOME="$PWD/target/exact-cargo"
./game test
```

This leaves your global Cargo configuration in place. Keep using the same shell for subsequent builds.

### iPhone, iPad and Android

See the [mobile build and control guide](mobile/README.md) for the Xcode project, Android Gradle wrapper, signing and touch tests. The native apps work offline. Tap the radar for the map, the ammo counter to reload, or the pause button for settings. Drag the Fire, Punch or Grapple button to keep aiming while holding it.

### Desktop

```sh
cargo run --release --locked --target-dir "target/$(git -C engine rev-parse HEAD)"
```

### Web

Build and serve the playtest from the game directory.

```sh
project="$PWD"
(cd engine && bun game/web/build.mjs --game "$project" --development --serve)
```

Open [127.0.0.1:8000](http://127.0.0.1:8000). WebGPU requires a secure context such as loopback or HTTPS. Omit `--serve` to build the unbundled development page. Web builds need at least 15 GiB free.

For a release, install the pinned nightly compiler and optimizer once, then run the shipping checks.

```sh
rustup toolchain install nightly-2026-08-21 --profile minimal --component rust-src --component llvm-tools
(cd engine && bun game/scripts/optimizer.mjs --install)
./game ship
```

This tests the game and verifies replay hashes, checks both compiler builds against the [asset size records](page-records.json) and writes the optimized page to `web/dist`. With Chromium and a supported GPU, use `./game ship --webgpu hardware` to render both releases. [Check WebGPU startup](#check-the-webgpu-renderer) before publishing. Publish the files listed in the generated byte report plus `names.json` and `refusals.json` with `index.html` at the site root. Desktop and web both use 4× MSAA. The GPU startup check verifies that the release renderer allocates multisampled color and depth attachments.

To keep Voltage at `/voltage/`, Daybreak at `/daybreak/` and Aftershock at `/trailer/`, include [all three players and their shared seek handler](video/voltage/README.md#publish-all-three-films) in the same deployment. The game page loads no video.

## Tests and replays

The native window, web game and offline capture share the same 60 Hz [simulation](src/sim.rs). [Movement](src/motion.rs) and [enemy navigation](src/enemies.rs) use the same [terrain](src/world.rs). The [renderer](src/render.rs) combines the [landscape](src/landscape.rs), [ink shader](src/ink.wgsl), [effects](src/effects.wgsl) and [HUD](src/hud.rs).

The [pilot](tests/pilot.rs) plays through the native keyboard and mouse input path. It buys gear, spends credits on mods, casts powers and reacts to incoming attacks. The Arc Comet and Gravity Bomb recording pairs Dynamo with Pacemaker and enters round 31. Three defense runs upgrade all six modules across three pairs and clear the Court. Two other runs clear 16 rounds with Solar Flare and Fire Bomb, then Void Prism and Storm Grenade. A longer run verifies the second Court and the return to the basin in round 61. Each of these runs replays the same input and compares final state hashes.

Separate scenarios cover the eight entries, traversal, shop pauses, rejected purchases, death and retry. In the wounded-run test the pilot takes real hits, then sprints for nine seconds without a kill. It compares health and shield recovery against the same escape with no module. The [build tests](src/build.rs) cover stock, upgrades and service eligibility. The [defense tests](src/build/defense/tests.rs) exercise all 30 purchase orders, cooldowns and shield priority. [Mod tests](src/build/triggers.rs) check chain reactions and payouts. The [power tests](src/powers/tests.rs) cover charge, flight, impact and cooldowns, and the [boss tests](src/enemies/boss.rs) check all six attack patterns and their counters.

| Command | What it checks |
| --- | --- |
| `./game test` | Unit tests, gameplay scenarios and pilot runs. Append a test name to filter. |
| `./game prove` | Native and WebAssembly hashes at each checkpoint in the [portable replay](tests/game.rs), including save restoration. |
| `./game inspect` | Offscreen PNGs in `target/inspect/` with lighting and pixel diagnostics. |

For the page lifecycle check, build the unbundled development page first. The input and replay checks also work with the optimized release. Generate fresh input recordings from the same checkout, then run the web checks.

```sh
OVERSLOP_RECORD=1 ./game test
bun web/check-inputs.mjs
bun web/check-shell.mjs
node --test web/quality.test.mjs
node web/check-cadence.mjs
bun web/replay.mjs
bun web/replay.mjs --movement
bun web/replay.mjs --defense
```

The first two Bun checks exercise WebAssembly input, the pause settings message, rebinding the grapple, the page lifecycle and touch navigation in Build. The quality tests cover sustained low FPS, recovery, small displays and interrupted play. The default replay plays `target/pilot/victory.script` through the start of round 31 and compares the final state to `target/pilot/victory.hash`.

`--movement` checks a missed sky cast, a near-miss catch and a sprint into a wall climb, mantle and rooftop slide. The [third recording](tests/pilot/circuit.rs) links a climb, two assisted catches, two wall runs, a kick and a dodge into the lift behind Oasis Falls. The fourth recording punches once during a running reload and again while firing. The fifth connects with the first pack. Add `--gpu` with Node to draw all five through Dawn. For an 8.5-second capture, use `circuit.hash` and `circuit.script` in place of the victory files below.

`--defense` replays nine more runs with their original seeds. Four compare the same escape at low health, two cover repair stock and a Failsafe retry, and three take all six modules through the Court in different pairs. Every run must match its native state hash. Pass a downloaded release directory after the flag to check the published game.

To check enemy movement, run `./game test looking_back_during_a_retreat`. The pilot sprints, slides through a half turn, and backs up while watching the pack. It checks every tick for sudden jumps by nearby or visible enemies. After recording the pilot, use `target/pilot/pursuit.script` and 780 frames in the capture command below to watch the same chase.

To reproduce the run through the pressure lift, run `./game test slide_onto_the_turbine`. The [recorded input](video/daybreak/headgate.script) drives the slide, launch, air dodge, swing and second slide through the same keyboard and mouse bindings as the game.

### Check the WebGPU renderer

Run this after `./game ship` with a current version of Node and a WebGPU adapter. The startup check uses Dawn to compile the shipped shaders and read back the first view. It turns the camera, reduces the 3D scene to 75% and 45%, then restores full resolution. At each step it verifies the active color, depth and HUD surfaces. It needs no pilot files. A shader can pass native validation and still fail on the web, even when every gameplay hash matches.

```sh
npm install --prefix web --ignore-scripts --no-save --no-package-lock webgpu@0.6.2
node web/replay.mjs --gpu-smoke
```

For a full run, record the pilot as described above and run `node web/replay.mjs --gpu`. Both commands accept a release directory after the flag. The full replay waits for every GPU frame and reports offscreen timings. These exclude browser composition, display refresh and the audio mixer.

Run `node web/check-play.mjs` with a WebGPU-capable Chromium installed to test the built page in a browser. Set `CHROME` to its executable if Exact cannot find it. The check plays with pointer capture, limits the game worker to about 30 FPS, checks the active 3D and HUD surfaces, and listens to both channels of the audio worklet through pause, mute, resume and reload. It also accepts a local release directory and needs no server.

### Capture the run

With [FFmpeg](https://ffmpeg.org/) installed, run these commands after recording the pilot. The [capture example](examples/capture.rs) renders one frame per tick and writes synchronized audio. The first value in `victory.hash` gives the exact tick count. To record another starting location with a separate input script, append `--entry N` after the WAV path, where N is 0–7.

```sh
set -o pipefail
frames=$(cut -d ' ' -f 1 target/pilot/victory.hash)
cargo run --locked --example capture -- 1280 720 "$frames" target/pilot/victory.script target/game.wav |
  ffmpeg -y -f rawvideo -framerate 60 -pixel_format rgba -video_size 1280x720 -i pipe:0 \
    -vf format=yuv420p -c:v libx264 -crf 17 -preset fast target/game.mp4
ffmpeg -y -i target/game.mp4 -i target/game.wav -c:v copy -c:a aac -b:a 192k -movflags +faststart target/overslop.mp4
```

To compare individual poses without drawing the intervening frames, pass `--at` and a strictly increasing list of completed ticks. This example writes three frames and prints their state hashes to stderr. The first frame follows tick 1. Input and optional WAV recording continue for the entire run.

```sh
cargo run --locked --example capture -- 1280 720 780 target/pilot/pursuit.script --at 1,428,714 |
  ffmpeg -y -f rawvideo -pixel_format rgba -video_size 1280x720 -i pipe:0 target/pursuit-%02d.png
```

To measure native offscreen rendering on a segment of that run, pass the width, height, starting tick, number of frames and script to the [benchmark](examples/benchmark.rs).

```sh
cargo run --release --locked --example benchmark -- 1280 720 300 300 target/pilot/victory.script
```

## Art and sound

[Crosswind’s art pipeline](video/crosswind/README.md#the-map-and-couriers) builds the 3D harbor, Blender and glTF scenes, lane guide and the four rigs in [Racers.blend](assets/Racers.blend). The [Mint and Dune](art/couriers/mint-dune.jpg) and [Iris and Rook](art/couriers/iris-rook.jpg) studies show the second row of the lobby.

[Couriers.blend](assets/Couriers.blend) holds four original, editable 20-joint rigs. Sol wears amber, Tide wears teal, Gale wears violet and Ember wears coral. Antigravity CLI generated the [Sol and Tide concept](art/couriers/concept.jpg) and the [Gale and Ember concept](art/couriers/gale-ember.jpg) from [the first prompt](art/couriers/prompt.txt) and [the follow-up](art/couriers/gale-ember.txt). The tool did not report an exact image model version. Blender MCP ran [the bake](art/couriers/bake.py) in a separate scene. The game reads the packed geometry and joint data. Run these commands from the game root with Blender and Pillow installed.

```sh
blender --background --factory-startup --python art/couriers/bake.py
python3 art/couriers/portraits.py
```

For a portable preview, [export the rigs](art/couriers/export.py) from the saved scene. The exporter writes `Sol.glb`, `Tide.glb`, `Gale.glb` and `Ember.glb` to `target/squad/results`. Each includes a one-second in-place sprint loop with two ground contacts. In the game, [the pose solver](src/render/courier.rs) responds to the actual terrain and the player's movement.

```sh
blender --background --factory-startup assets/Couriers.blend --python-exit-code 1 --python art/couriers/export.py
```

The [ink shader](src/ink.wgsl) separates sunlit faces from cool shadows, then layers on painted cracks, mineral seams, enamel wear and hatching. Solid objects use expanded silhouettes. Leaves, flags and turbine blades use their exposed edges so the ink follows the animation. The [sky](src/effects.wgsl) carries four moving cloud layers and a ringed eclipse above Titan Gate.

The renderer [projects the static scenery](src/landscape/light.rs) from the sun and from overhead into one texture at startup. [Direct light](src/light.wgsl) samples it at the height of each surface, including moving characters. [Reservoir reflections](src/water.wgsl) follow rays through the overhead height and color data, so a cliff behind you can appear in the water. Moving actors are absent from that projection. The shader adds rippling gravel, foam, lily shadows and the player's wake. This works without hardware ray tracing.

The [placement tests](src/landscape/placement.rs) check baked feet, cliff crowns, sign visibility, street clearances and reservoir fittings across the basin. When changing a mesh, rerun `./game test landscape::` and inspect the affected sites.

The [power effects](src/powers/visual.rs) and [ability shader](src/abilities.wgsl) follow the [saved cast](src/powers.rs) from the glove to the impact point. They draw the gravity vortex, ground fire and linked lightning. [Enemy strikes](src/enemies/strikes.rs) and [boss warnings](src/enemies/telegraphs.rs) use the attack clocks and target positions from the simulation.

Open [Yellowjacket.blend](assets/Yellowjacket.blend) in Blender 5.2 or import [Yellowjacket.glb](assets/Yellowjacket.glb) and use its FPS camera. The 60 fps timeline contains Ready (frame 1), Fire (2–9), Reload (10–113), Inspect (114–257) and Gloves (258–413).

[Cast.blend](assets/Cast.blend) holds the 15 articulated machines. The [actor scripts](art/actors) build their armor and 314 named bones. [The bake check](art/check_cast.py) reopens the Blender file and compares it with the exported joint data. The [gait solver](src/enemies/gait.rs) plants feet during pursuit and the [creature shader](src/creatures.wgsl) poses the links at draw time.

[Frontier.blend](assets/Frontier.blend) contains the field kit. Object scales normalize the meshes for browsing. The underlying coordinates retain the units used by the game.

[Basin.blend](assets/Basin.blend) holds the floating markets, vegetation and geology. [Skyline.blend](assets/Skyline.blend) adds the distant divide and the airships. [Wards.blend](assets/Wards.blend) and [Freight.blend](assets/Freight.blend) provide the street fronts and depot fittings. [Passages.blend](assets/Passages.blend) supplies the walkable arches. The runtime reads each arch's actual crest to place feet and resolve grapple contacts.

The [mesh packer](build.rs) stores repeated vertex data once. The [loader](src/landscape/archive.rs) can skip whole models while taking measurements for light and collision. To change a bridge or a mooring, check the [roof routes](src/world/routes.rs), [moving grapple contacts](src/world/grips.rs) and [district placements](src/landscape/districts.rs) together.

[Arsenal.blend](assets/Arsenal.blend) contains seven additional articulated models. The [Arsenal bake](art/arsenal.py) exports their meshes and the eight shop portraits. The [animation bake](art/arsenal_motion.py) creates the hand and item tracks used by [the runtime](src/grapple/arsenal.rs). The [Store library](assets/Store.blend) and [store bake](art/store.py) provide the original miniatures and Powers illustrations.

Save manual edits separately before rebuilding. The [rig bake](art/bake.py) rewrites the Blender scene, glTF export, meshes and joint poses. The [frontier bake](art/frontier.py) builds the robots, equipment and landmarks, calls [biome.py](art/biome.py) for vegetation and scenery and [arena.py](art/arena.py) for the Court and district props, then writes `assets/frontier.bin` and the Blender library.

```sh
blender -b --factory-startup --python-exit-code 1 -P art/bake.py
blender -b --factory-startup --python-exit-code 1 -P art/arsenal.py
blender -b --factory-startup --python-exit-code 1 -P art/arsenal_motion.py
blender -b --factory-startup --python-exit-code 1 -P art/frontier.py
for kit in basin wards passages skyline sanctum bazaar freight trail updraft headgates sluices borough strand mains check_cast; do
  blender -b --factory-startup --python-exit-code 1 -P "art/${kit}.py"
done
blender -b --factory-startup --python-exit-code 1 -P art/store.py
```

On macOS the Blender executable is usually `/Applications/Blender.app/Contents/MacOS/Blender`. Use [uv](https://docs.astral.sh/uv/) to regenerate the [surface masks](art/surfaces.py) in `assets/surfaces.rgba`, the [grain, enamel, stone and cloud masks](art/glaze.py) in `assets/glaze.rgba`, the [leaf and bark masks](art/leaves.py), [mineral tile](art/reef.py), [wall stencils and gravel](art/prints.py), the [signed distance font atlas](art/letters.py) in `assets/letters.bin` and the [sound bank](sound/synthesize.py). Only the font step needs a copy of [Barlow Condensed ExtraBold](https://github.com/google/fonts/tree/main/ofl/barlowcondensed) ([font license](assets/Barlow-OFL.txt)). Replace the font path below with the downloaded file.

```sh
uv run --with pillow python art/surfaces.py
uv run --with pillow python art/glaze.py
uv run --with pillow python art/leaves.py
uv run --with pillow python art/reef.py
uv run --with pillow python art/prints.py
uv run --with pillow --with scipy python art/letters.py /path/to/BarlowCondensed-ExtraBold.ttf
uv run sound/synthesize.py
uv run sound/arsenal.py
uv run sound/score.py
uv run sound/encounters.py
uv run sound/updraft.py
uv run sound/glove.py
uv run art/handheld.py
uv run art/icons.py
```

The [build script](build.rs) packs the [mono cues](src/audio/cues.rs) from their original WAV files. It separates the high and low bytes of third differences so HTTP compression can exploit the repeating values. The mixer restores the samples once at startup. Run `./game test packed_cues_recover` to compare every sample and rate with the source audio.

The [interactive score](src/audio/score.rs) arranges the [launch trailer](video/OVERSLOP-Launch.mp4) theme *Cold Start* in three stereo layers at 150 BPM. The rhythm eases between waves, the second layer rises with speed and the brass swells during OVERSLOP and as bosses lose health. All three share the beat. The [score generator](sound/score.py) packs the notes into `sound/score.bin` and renders the OVERSLOP activation cue.

The [Hollow Court](src/arena.rs) runs its gate animation for 350 ticks. Its mono 12 kHz cue follows the lock, the moving doors and the arrival of the King. OVERSLOP activation and five [power cues](src/audio.rs) also run at 12 kHz. The glove sweep plays on cast, the vortex builds toward implosion, and eruption and thunder mark fire and lightning impacts. The [Arsenal generator](sound/arsenal.py) adds 24 cues at 12 kHz for the new equipment and titan entrances. The Yellowjacket reload combines synthesized fabric movement with [CC0 recordings of latches, rattles and impacts](sound/foley/README.md).
