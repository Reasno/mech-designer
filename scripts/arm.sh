#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."; project=$PWD; cache=${MECH_CACHE:-/tmp/mech-designer-build}
export PATH="$HOME/.cargo/bin:$PATH"
: "${GIZLET_RAYLIB_LIB:?point GIZLET_RAYLIB_LIB at Runtime 1 ARM64 libraylib.so}"
mkdir -p "$cache"; export CARGO_TARGET_DIR="$cache/arm"
if [[ -z "${ZIG:-}" ]]; then if command -v zig >/dev/null; then ZIG=$(command -v zig); else ZIG=$(uvx --from ziglang==0.15.2 python-zig env | python3 scripts/zig-cc env zig_exe); fi; fi
export ZIG; ziglib=$("$ZIG" env | python3 scripts/zig-cc env lib_dir);sysroot=$(rustc --print sysroot)
export CC_aarch64_unknown_linux_gnu="$project/scripts/zig-cc" CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER="$project/scripts/zig-cc"
export BINDGEN_EXTRA_CLANG_ARGS_aarch64_unknown_linux_gnu="-isystem \"$ziglib/libc/include/aarch64-linux-gnu\" -isystem \"$ziglib/libc/include/generic-glibc\" -isystem \"$ziglib/libc/include/any-linux-any\""
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUSTFLAGS="--remap-path-prefix=$project=/src --remap-path-prefix=$HOME/.cargo=/cargo --remap-path-prefix=$sysroot=/rust --remap-path-prefix=$cache=/build"
cargo build --release --locked --target aarch64-unknown-linux-gnu --features gizlet-os
cargo metadata --locked --offline --filter-platform aarch64-unknown-linux-gnu --format-version 1 --features gizlet-os > "$cache/arm-meta.json"
