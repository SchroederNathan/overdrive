# OVERSLOP on iPhone, iPad and Android

Both apps run the Rust game locally. They share the same 60 Hz simulation, meshes, shaders, sound bank and purchases as desktop. No account, web server or internet connection is needed to play. Preferences persist on this device. Starting a fresh process starts a fresh run.

The game renders with 4× MSAA at up to 960 pixels high on phones and 1200 on tablets, with a 2304-pixel width limit. It preserves the display aspect ratio and uses the native resolution on smaller screens. Touch targets follow the view and safe areas independently of the render resolution.

## Two-thumb controls

![The touch-only pilot returns to Oasis Falls in round 31, with Dynamo and Pacemaker equipped](../docs/phone.jpg)

Play in landscape. Drag anywhere on the left to place the movement stick. Push farther to sprint, then past its edge to tactical sprint. Drag on the right to turn. You can also drag from an action button to keep aiming while holding it.

| Touch | Action |
| --- | --- |
| Fire | Hold to keep firing. Tap the ammo counter to reload. |
| Fist | Tap to punch once with any loadout. A reload resumes when your hand returns. |
| Up chevrons | Tap to jump. Hold while moving into a wall to climb. Release and tap again to kick off. |
| Right chevrons | Dodge, including midair. |
| Slide | Hold before landing to slide on contact. |
| Hook | Hold to swing. A cyan diamond marks an assisted catch near an edge. Release to coast or jump to launch. |
| Lightning | Open Powers, then cast the equipped power. |
| Opposing arrows | Open Arsenal, then cycle your equipment. |
| Build | Pause the run and tap a card to buy, upgrade or equip it. |
| Radar | Open the map. Tap anywhere to return. |
| Pause | Adjust graphics, movement, aim, master volume, mute and music. |
| New Run | Retry when the results appear. |

Leaving a run pauses it and releases every held control. Returning to a menu preserves that menu. Android Back closes the active panel or toggles pause during a run.

## Build

[Connect the pinned Exact3 checkout](../README.md#run-locally) first. Run the following commands from the repository root. Each platform builds the Rust static library with its own locked workspace and rechecks the engine revision. Assets are already baked.

### iOS

Use a Mac with Apple silicon, Xcode with the iOS SDK and rustup. The project targets iOS 16 and later on arm64 devices.

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
xcodebuild -project mobile/ios/OVERSLOP.xcodeproj -scheme OVERSLOP \
  -configuration Release -destination 'generic/platform=iOS Simulator' \
  -derivedDataPath "$PWD/target/ios" CODE_SIGNING_ALLOWED=NO build
```

The simulator app is at `target/ios/Build/Products/Release-iphonesimulator/OVERSLOP.app`. For a physical iPhone or iPad, open [OVERSLOP.xcodeproj](ios/OVERSLOP.xcodeproj), select your development team in Signing & Capabilities and run on the selected device. A simulator binary cannot run on a physical phone.

The pinned Exact3 checkout selects wgpu 30.0.2 on the iOS simulator to avoid an unsupported Metal probe. Physical devices use wgpu 31.0.1. Both use the [same Cargo build command](build-rust.sh).

### Android

Use macOS or Linux, JDK 17, Android SDK 37, NDK 27.1.12297006 and rustup. Set `ANDROID_HOME` to the installed SDK or set `sdk.dir` in an untracked `mobile/android/local.properties`. The app targets ARM64 phones and tablets with Android 9 or newer, Vulkan 1.1 and multitouch.

```sh
rustup target add aarch64-linux-android
(cd mobile/android && ./gradlew :app:assembleDebug :app:lintDebug :app:assembleRelease)
```

The locally signed test app is at `mobile/android/app/build/outputs/apk/debug/app-debug.apk`. The Gradle release build is unsigned. Both use optimized Rust code. No signing key is included.

## Verify a change

```sh
cargo test --manifest-path mobile/Cargo.toml --locked
cargo run --manifest-path mobile/Cargo.toml --locked --example inspect -- target/phone 1560 720
```

The tests drive actual game inputs, including two simultaneous fingers, taps between refreshes, grip acquisition, cancellation, settings changes, inactive panels and restart. The inspection writes raw RGBA frames and verifies that the device mixer produces stereo samples. Repeat it at 1600 × 720 and 1024 × 768 to check a different phone and a tablet.

### Watch a first run end

This [two-finger recording](examples/knockout.touch) buys Dynamo on Mods, dodges the first attack and takes down two machines. Let it play through the fatal hit at frame 1322. The camera drops, the results appear and the second thumb starts a fresh run at frame 1482. The following commands use FFmpeg to save the native game view and its stereo mix with music off.

```sh
set -o pipefail
cargo build --locked --manifest-path mobile/Cargo.toml --example take
out=mobile/target/pilot
mkdir -p "$out"
mobile/target/debug/examples/take 1440 720 90 34 0 0 1544 1 \
  mobile/examples/knockout.touch "$out/knockout.f32" 2>"$out/knockout.log" |
  ffmpeg -v error -y -f rawvideo -video_size 1440x720 -pixel_format rgba -framerate 60 -i - \
    -c:v libx264 -crf 18 -threads 3 -preset veryfast -pix_fmt yuv420p "$out/picture.mp4"
ffmpeg -v error -y -i "$out/picture.mp4" -f f32le -ar 48000 -ac 2 -i "$out/knockout.f32" \
  -c:v copy -c:a aac -b:a 192k -movflags +faststart "$out/knockout.mp4"
```

The movie is `mobile/target/pilot/knockout.mp4`. The frame numbers above start at zero. The log shows the player's position, health and simulation tick on each frame.

### Replay a full run

The [touch pilot](tests/court.rs) steers with one thumb and lifts the other from Fire to jump, dodge or cast. It buys and upgrades Dynamo and Pacemaker from Mods, fights through the Hollow Court and returns to the basin in round 31. The test runs the app session and audio mixer on the host without a GPU.

To save the gestures and render the final frame, run these commands from the repository root with FFmpeg available. The pilot records the duration in `court.frames`, including the hands-off wait for the next round after the final touch.

```sh
OVERSLOP_RECORD=1 cargo test --manifest-path mobile/Cargo.toml --locked --test court -- --nocapture
cargo build --locked --manifest-path mobile/Cargo.toml --example take
frames=$(cat mobile/target/pilot/court.frames)
mobile/target/debug/examples/take 1440 720 90 34 0 "$((frames - 1))" "$frames" 1 \
  mobile/target/pilot/court.touch mobile/target/pilot/return.f32 > mobile/target/pilot/return.rgba
ffmpeg -y -f rawvideo -video_size 1440x720 -pixel_format rgba -i mobile/target/pilot/return.rgba \
  -frames:v 1 mobile/target/pilot/return.png
```

The [capture example](examples/take.rs) accepts a half-open frame range. It advances from the start of the run before drawing the requested frames. Each output tick includes 800 stereo frames of 48 kHz floating-point audio.

Before distributing a build, play on each target. Buy a shield, jump while firing, switch tabs, tap the radar, adjust FOV, return from the home screen, let a wave end the run and retry. Verify that the new run has 100 HP, 100 credits and your saved FOV.
