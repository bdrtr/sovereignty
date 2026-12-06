#!/usr/bin/env bash
# The nightly AI–AI run (design document, section 12, "Otomatik denge testi"): builds the game,
# plays 100 computer-against-computer matches headless and keeps their records under
# target/night/<date>/. It exits non-zero when a match could not play or anything logged an error.
#
#   scripts/night.sh [matches]          # 100 by default
#
# To run it every night at 03:00, add to `crontab -e`:
#   0 3 * * * cd /path/to/sovereignty && scripts/night.sh > target/night/last.log 2>&1
set -euo pipefail
cd "$(dirname "$0")/.."
matches="${1:-100}"
out="target/night/$(date +%F)"
cargo build --release
env -u DISPLAY -u WAYLAND_DISPLAY ./target/release/sovereignty --night "$matches" --out "$out"
