#!/usr/bin/env bash
# One-shot render capture: launch the wgpu launcher on the map screen,
# wait for its window, capture it via scripts/screenshot_window.sh,
# echo the PNG path, kill the launcher.
#
# Usage:
#   scripts/render_shot.sh [--game ra|td] <scenario-path>
#   scripts/render_shot.sh --help
#
# --game ra (default) waits for a window titled like "Red Alert";
# --game td waits for one titled like "Command & Conquer".
#
# NOTE: the launcher CLI (--screen map --map <path> --game-dir <dir>)
# lands with checkbox R0.2; this script is written against that CLI now
# and FR0 proves it live.
#
# Exit codes: 0 captured, 1 no window/timeout, 2 tool failure.
set -euo pipefail

usage() {
  cat <<'EOF'
usage: scripts/render_shot.sh [--game ra|td] <scenario-path>
       scripts/render_shot.sh --help

Launch the launcher on the map screen for <scenario-path>, wait for the
game window (bounded: 60 tries x 0.5s), capture it into tools/shots/ via
scripts/screenshot_window.sh, echo the PNG path, and kill the launcher.

Options:
  --game ra|td   window title to wait for (default: ra)
                 ra -> "Red Alert", td -> "Command & Conquer"
  --help         print this usage and exit 0

Exit codes: 0 captured, 1 no window/timeout, 2 tool failure.
EOF
}

game=ra
while [[ $# -gt 0 ]]; do
  case "$1" in
    --help|-h) usage; exit 0 ;;
    --game)
      [[ $# -ge 2 ]] || { echo "error: --game needs a value (ra|td)" >&2; exit 2; }
      game=$2; shift 2 ;;
    --game=*) game=${1#*=}; shift ;;
    --) shift; break ;;
    -*) echo "error: unknown option: $1" >&2; usage >&2; exit 2 ;;
    *) break ;;
  esac
done

case "$game" in
  ra) title_re='Red Alert' ;;
  td) title_re='Command & Conquer' ;;
  *) echo "error: --game must be ra or td (got: $game)" >&2; exit 2 ;;
esac

[[ $# -eq 1 ]] || { echo "error: expected exactly one <scenario-path>" >&2; usage >&2; exit 2; }
scenario=$1

worktree="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
shot_tool="$worktree/scripts/screenshot_window.sh"
game_dir=/home/hyperion/.local/share/Steam/steamapps/common/CnCRemastered

for tool in cargo; do
  command -v "$tool" >/dev/null || { echo "missing tool: $tool" >&2; exit 2; }
done
[[ -x $shot_tool ]] || { echo "missing or non-executable: $shot_tool" >&2; exit 2; }

pid=""
cleanup() {
  if [[ -n $pid ]] && kill -0 "$pid" 2>/dev/null; then
    kill "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
  fi
}
trap cleanup EXIT INT TERM

( cd "$worktree/rust" && exec cargo run -q -p cnc_launcher -- \
    --screen map --map "$scenario" --game-dir "$game_dir" ) &
pid=$!

found=0
for ((i = 0; i < 60; i++)); do
  if ! kill -0 "$pid" 2>/dev/null; then
    echo "error: launcher exited before window appeared" >&2
    exit 1
  fi
  if "$shot_tool" -l "$title_re" >/dev/null 2>&1; then
    found=1
    break
  fi
  sleep 0.5
done

if (( ! found )); then
  echo "error: no window matching /$title_re/i after 30s" >&2
  exit 1
fi

shot_out=$("$shot_tool" "$title_re") || { echo "error: capture failed" >&2; exit 2; }
printf '%s\n' "$shot_out" >&2
png=$(printf '%s\n' "$shot_out" | sed -n 's/^captured: .* -> //p' | tail -n1)
[[ -n $png ]] || { echo "error: could not parse PNG path from capture output" >&2; exit 2; }

cleanup
pid=""
echo "$png"
exit 0
