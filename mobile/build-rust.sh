#!/bin/sh
# Xcode and Gradle both ask Cargo for the same game and the appropriate ABI.
set -eu
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
pin=$(sed -n 's/^engine = "\([0-9a-f]*\)"$/\1/p' ../Cargo.toml)
if [ ! -f ../engine/game/dev/game.mjs ] || [ -z "$pin" ] ||
   [ "$(git -C ../engine rev-parse HEAD)" != "$pin" ] ||
   [ -n "$(git -C ../engine status --porcelain)" ]; then
    echo "Wrong or modified Exact3 checkout. fix: run ./game engine --at <clean checkout of $pin> from the project root" >&2
    exit 2
fi
case "$1" in
    iphoneos) target=aarch64-apple-ios ;;
    iphonesimulator) target=aarch64-apple-ios-sim ;;
    android)
        target=aarch64-linux-android
        export CC_aarch64_linux_android="$2/aarch64-linux-android28-clang"
        export AR_aarch64_linux_android="$2/llvm-ar"
        export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CC_aarch64_linux_android"
        ;;
    *) echo "Unknown platform. fix: use iphoneos, iphonesimulator or android" >&2; exit 2 ;;
esac
set -- build --release --locked --target "$target" --target-dir target
if [ "$target" = aarch64-apple-ios-sim ]; then
    config=$(python3 ios/simulator.py)
    set -- "$@" --config "$config"
fi
exec cargo "$@"
