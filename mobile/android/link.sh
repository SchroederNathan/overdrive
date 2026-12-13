#!/bin/sh
set -eu
case "$(uname -s)" in
  Darwin) host=darwin-x86_64 ;;
  Linux) host=linux-x86_64 ;;
  *) echo "Unsupported NDK host. fix: build from macOS or Linux" >&2; exit 2 ;;
esac
tools="$1/toolchains/llvm/prebuilt/$host/bin"
out="$2/arm64-v8a"
mkdir -p "$out"
../build-rust.sh android "$tools"
"$tools/aarch64-linux-android28-clang" -shared -fPIC -O2 -Wall -Werror \
    -Wl,--no-undefined,--gc-sections,-soname,liboverslop.so,-z,max-page-size=16384 \
    -I.. bridge.c ../target/aarch64-linux-android/release/liboverslop_mobile.a \
    -landroid -llog -ldl -lm -o "$out/liboverslop.so"
