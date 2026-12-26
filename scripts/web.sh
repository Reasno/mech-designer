#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."; project=$PWD; cache=${MECH_CACHE:-/tmp/mech-designer-build}
export PATH="$HOME/.cargo/bin:$PATH"
: "${EMSCRIPTEN_ROOT:?point EMSCRIPTEN_ROOT at the Emscripten directory containing emcc}"
export PATH="$EMSCRIPTEN_ROOT:$PATH" CARGO_TARGET_DIR="$cache/web"
mkdir -p "$cache"
cargo fetch --locked
cargo metadata --locked --format-version 1 --filter-platform wasm32-unknown-emscripten > "$cache/web-meta.json"
device=$(python3 -c 'import json,pathlib,sys; p=next(x for x in json.load(open(sys.argv[1]))["packages"] if x["name"]=="gizlet-device-input"); print(pathlib.Path(p["manifest_path"]).parent)' "$cache/web-meta.json")
sysroot=$(rustc --print sysroot)
export BINDGEN_EXTRA_CLANG_ARGS_wasm32_unknown_emscripten="--sysroot=$EMSCRIPTEN_ROOT/cache/sysroot"
export EMCC_CFLAGS="-O3 -sUSE_GLFW=3 -sGL_ENABLE_GET_PROC_ADDRESS=1 -ffile-prefix-map=$HOME/.cargo=/cargo -ffile-prefix-map=$cache=/build -ffile-prefix-map=$EMSCRIPTEN_ROOT=/emscripten"
export CARGO_TARGET_WASM32_UNKNOWN_EMSCRIPTEN_RUSTFLAGS="--remap-path-prefix=$project=/src --remap-path-prefix=$HOME/.cargo=/cargo --remap-path-prefix=$sysroot=/rust --remap-path-prefix=$cache=/build -C link-arg=-sUSE_GLFW=3 -C link-arg=-sALLOW_MEMORY_GROWTH=1 -C link-arg=-sINITIAL_MEMORY=67108864 -C link-arg=-sSTACK_SIZE=4194304 -C link-arg=-sFILESYSTEM=1 -C link-arg=--js-library -C link-arg=$device/web/src/emscripten.js -C link-arg=--js-library -C link-arg=$project/web/library.js -C link-arg=--pre-js -C link-arg=$project/web/pre.js"
cargo build --release --locked --target wasm32-unknown-emscripten
out=$cache/player; mkdir -p "$out/sdk"
cp "$CARGO_TARGET_DIR/wasm32-unknown-emscripten/release/mech-designer.js" "$out/game.js"
cp "$CARGO_TARGET_DIR/wasm32-unknown-emscripten/release/mech_designer.wasm" "$out/"
cp web/index.html web/boot.js web/player.js "$out/"
cp "$device"/web/src/{index,guest,host,rules,spec}.js "$out/sdk/"
cp "$device/LICENSE" "$out/sdk/LICENSE"
cp "$EMSCRIPTEN_ROOT/LICENSE" "$cache/emscripten-license.txt"
python3 scripts/pack.py stage
