#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="${MECH_CACHE:-/tmp/mech-designer-build}/native"
dist=${MECH_DIST:-$PWD/dist}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if [[ $# == 0 ]]; then set -- aarch64-apple-darwin x86_64-apple-darwin; fi
for target do
    app="$work/$target/app"
    mkdir -p "$app/assets" "$work/$target/save"
    unzip -q "$dist/"*-"$target"-full.gzl -d "$app"
    unzip -q "$dist/"*-assets-game.gzla -d "$app/assets"
    binary="$app/bin/mech-designer"
    codesign --verify --strict "$binary"
    file "$binary"
    otool -L "$binary" | awk 'NR>1 && $1 !~ /^\/(System\/Library|usr\/lib)\// {print; bad=1} END {exit bad}'
    export MECH_MAC_APP="$app" MECH_MAC_SCRATCH="$work/$target/save"
    unset GIZLET_BACKGROUND_MODE GIZLET_VIRTUAL_INPUT
    if [[ $target == x86_64-apple-darwin ]]; then export GIZLET_BACKGROUND_MODE=1; fi
    cargo test --release --locked --test macos_background -- --ignored --nocapture
done
