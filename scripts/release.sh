#!/usr/bin/env bash
# Cross-compiles every binary for each release target into dist/, using cargo-zigbuild.
# With APPLE_NATIVE=true, Apple targets build only on macOS, natively, and the rest only elsewhere.
# Usage: scripts/release.sh "<binary...>" [target...]

set -euo pipefail
cd "$(dirname "$0")/.."

rust_target() {
    case "$1" in
        windows-arm64)       echo "aarch64-pc-windows-gnullvm" ;;
        windows-x86)         echo "i686-pc-windows-gnu" ;;
        windows-x64)         echo "x86_64-pc-windows-gnu" ;;
        linux-arm32)         echo "armv7-unknown-linux-musleabihf" ;;
        linux-arm64)         echo "aarch64-unknown-linux-musl" ;;
        linux-x86)           echo "i686-unknown-linux-musl" ;;
        linux-x64)           echo "x86_64-unknown-linux-musl" ;;
        macOS-intel)         echo "x86_64-apple-darwin" ;;
        macOS-apple-silicon) echo "aarch64-apple-darwin" ;;
        *) echo "Unknown release target: $1" >&2; return 1 ;;
    esac
}

# whether this host builds the target, which is always the case unless APPLE_NATIVE splits them
builds_here() {
    if [ "${APPLE_NATIVE:-false}" != true ]; then
        return 0
    fi
    local apple=false on_mac=false
    [[ "$1" == *-apple-darwin ]] && apple=true
    [ "$host" = Darwin ] && on_mac=true
    [ "$apple" = "$on_mac" ]
}

read -r -a binaries <<< "$1"
shift
host="$(uname -s)"

# the gnullvm standard library unwinds with libunwind, which zig only links when asked
export CARGO_TARGET_AARCH64_PC_WINDOWS_GNULLVM_RUSTFLAGS="-C link-arg=-lunwind"

rm -rf dist
mkdir -p dist
for target in "$@"; do
    triple="$(rust_target "$target")"
    suffix=""
    if [[ "$target" == windows-* ]]; then
        suffix=".exe"
    fi
    if ! builds_here "$triple"; then
        echo "Skipping $target: it is built on the other runner"
        continue
    fi
    echo "Building $target"
    rustup target add "$triple"
    if [ "${APPLE_NATIVE:-false}" = true ] && [ "$host" = Darwin ]; then
        # zig cannot link Apple frameworks, so the Mac uses its own linker
        cargo build --locked --workspace --release --target "$triple"
    else
        # Linux builds link musl statically, so they run on any distribution
        cargo zigbuild --locked --workspace --release --target "$triple"
    fi
    for binary in "${binaries[@]}"; do
        cp "target/$triple/release/$binary$suffix" "dist/$binary-$target$suffix"
    done
done
