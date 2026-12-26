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
 package) exec python3 scripts/pack.py "${2:-all}" ;;
 *) exit 2 ;;
esac
