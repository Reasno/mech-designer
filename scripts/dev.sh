#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-${MECH_CACHE:-/tmp/mech-designer-build}/native}"
case "${1:-run}" in
 run) shift || true; cargo run --release --locked -- "$@" ;;
 build) cargo build --release --locked ;;
 test) cargo test --no-default-features --locked ;;
 web) exec scripts/web.sh ;;
 macos) shift; exec scripts/macos.sh "$@" ;;
 package)
    shift
    case "${1:-}" in
      "") exec "${PYTHON:-python3}" scripts/pack.py targets aarch64-unknown-linux-gnu wasm32-unknown-emscripten ;;
      all|verify|stage|install-web) exec "${PYTHON:-python3}" scripts/pack.py "$@" ;;
    esac
    for target do
      case "$target" in
        aarch64-apple-darwin|x86_64-apple-darwin)
          [[ $(uname -s) == Darwin ]] || { echo "Build $target on macOS" >&2; exit 2; }
          scripts/macos.sh "$target" ;;
        aarch64-unknown-linux-gnu) scripts/arm.sh ;;
        wasm32-unknown-emscripten) scripts/web.sh ;;
        *) echo "Unsupported package target: $target" >&2; exit 2 ;;
      esac
    done
    exec "${PYTHON:-python3}" scripts/pack.py targets "$@" ;;
 *) exit 2 ;;
esac
