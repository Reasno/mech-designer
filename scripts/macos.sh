#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
cache=${MECH_CACHE:-/tmp/mech-designer-build}
export CARGO_TARGET_DIR="$cache/macos"
export MACOSX_DEPLOYMENT_TARGET=${MACOSX_DEPLOYMENT_TARGET:-11.0}
sysroot=$(rustc --print sysroot)
export RUSTFLAGS="--remap-path-prefix=$PWD=/src --remap-path-prefix=$HOME/.cargo=/cargo --remap-path-prefix=$sysroot=/rust --remap-path-prefix=$cache=/build"
export CFLAGS="-ffile-prefix-map=$PWD=/src -ffile-prefix-map=$HOME/.cargo=/cargo -ffile-prefix-map=$cache=/build -ffile-prefix-map=/private$cache=/build"
if [[ $# == 0 ]]; then set -- aarch64-apple-darwin x86_64-apple-darwin; fi
for target do
    case "$target" in
        aarch64-apple-darwin|x86_64-apple-darwin) ;;
        *) echo "Unsupported macOS target: $target" >&2; exit 2 ;;
    esac
    cargo build --locked --release --target "$target" --bin mech-designer
    cargo metadata --locked --filter-platform "$target" --format-version 1 > "$cache/$target-meta.json"
    binary="$CARGO_TARGET_DIR/$target/release/mech-designer"
    codesign --force --sign - --identifier com.reasno.mech-designer --timestamp=none "$binary"
    codesign --verify --strict "$binary"
done
