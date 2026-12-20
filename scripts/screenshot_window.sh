#!/usr/bin/env bash
# Screenshot only the opened launcher / game / editor windows on Hyprland.
#
# Usage:
#   scripts/screenshot_window.sh [options] [PATTERN]
#
# PATTERN: case-insensitive extended regex matched against the window
#          title AND class. Default targets the C&C launcher titles
#          ("Red Alert", "Command & Conquer", "C&C Launcher").
#          Pass e.g. 'Mobius|Editor' for editor windows, or a game
#          window title once the runtime host exists.
#
# Options:
#   -o DIR     output directory (default: tools/shots, gitignored)
#   -a         capture ALL matching windows, not just the first
#   -l         list matching windows (class, title, geometry), no capture
#   -n         do not focus the window first (default focuses, so windows
#              parked on hidden workspaces still render)
#
# Exit codes: 0 captured (or listed), 1 no matching window, 2 capture
# tool failure.
#
# Requires: hyprctl, jq, grim, socat, magick (Hyprland session).
#
# NOTE: this system's `hyprctl dispatch` is wrapped by a lua shim that
# rejects the `focuswindow address:...` syntax, so focus goes through
# the raw Hyprland IPC socket instead.
set -euo pipefail

pattern='cnc_launcher|Red Alert|Command & Conquer|C&C Launcher'
# Repo-relative, gitignored (repo rule §3.3: output under tools/, never root)
outdir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)/tools/shots"
all=0
list=0
focus=1

while getopts 'o:aln' opt; do
  case "$opt" in
    o) outdir=$OPTARG ;;
    a) all=1 ;;
    l) list=1 ;;
    n) focus=0 ;;
    *) echo "usage: $0 [-o DIR] [-a] [-l] [-n] [PATTERN]" >&2; exit 2 ;;
  esac
done
shift $((OPTIND - 1))
[[ $# -gt 0 ]] && pattern=$1

for tool in hyprctl jq grim socat magick; do
  command -v "$tool" >/dev/null || { echo "missing tool: $tool" >&2; exit 2; }
done

ipc_sock="${XDG_RUNTIME_DIR}/hypr/${HYPRLAND_INSTANCE_SIGNATURE}/.socket.sock"
focus_window() {
  printf 'dispatch focuswindow address:%s\n' "$1" \
    | socat - UNIX-CONNECT:"$ipc_sock" >/dev/null
}

# Mapped windows only; skip unmapped (minimized/hidden) entries.
windows=$(hyprctl clients -j | jq -r --arg re "$pattern" '
  .[] | select(.mapped and ((.title | test($re; "i")) or
                            (.class | test($re; "i")) or
                            (.initialClass | test($re; "i")) or
                            (.initialTitle | test($re; "i"))))
  # No field may be empty: read collapses consecutive tabs and would
  # shift title/coords (bit us once with an empty class).
  | [(.address | if length == 0 then "-" else . end),
     (.class | if length == 0 then "-" else . end),
     (.title | if length == 0 then "-" else . end),
     ((.at[0]|tostring) | if length == 0 then "0" else . end),
     ((.at[1]|tostring) | if length == 0 then "0" else . end),
     ((.size[0]|tostring) | if length == 0 then "0" else . end),
     ((.size[1]|tostring) | if length == 0 then "0" else . end)]
  | @tsv')

if [[ -z $windows ]]; then
  echo "no window matching /$pattern/i" >&2
  exit 1
fi

if (( list )); then
  printf 'address\tclass\ttitle\tgeometry\n'
  awk -F '\t' '{ printf "%s\t%s\t%s\t%s,%s %sx%s\n", $1, $2, $3, $4, $5, $6, $7 }' <<<"$windows"
  exit 0
fi

mkdir -p "$outdir"
count=0
rc=0
while IFS=$'\t' read -r addr class title x y w h; do
  if (( focus )); then
    # Best-effort: a window already visible needs no focus, and hidden
    # ones that refuse it capture as whatever is on screen.
    if ! focus_window "$addr"; then
      echo "warn: could not focus $title ($addr); capturing as-is" >&2
    fi
    sleep 0.4   # let the compositor render the newly visible workspace
  fi
  slug=$(printf '%s' "$class" | tr -c 'A-Za-z0-9._-' '-' | sed 's/^-*$//')
  [[ -z $slug ]] && slug=window
  out="$outdir/${slug}-$(printf '%s' "$addr" | sed 's/^0x//')-$count.png"
  # hyprctl reports logical layout coords; grim grabs physical output
  # buffer pixels. Translate into the containing output's local space,
  # scaled, or the region lands outside it and grim exits 7.
  mon=$(hyprctl monitors -j | jq -r --argjson cx "$((x + w / 2))" --argjson cy "$((y + h / 2))" '
    map(select(($cx >= .x) and ($cx < .x + (.width / .scale | floor)) and
               ($cy >= .y) and ($cy < .y + (.height / .scale | floor))))
    | .[0].name // empty')
  # This grim forbids combining -o with -g, and a global -g region cannot
  # address a scaled monitor (Hyprland layout coords are logical, grim's
  # virtual screen is physical). Capture the containing output whole,
  # then crop to the window in its local physical coords.
  if [[ -n $mon ]]; then
    full=$(mktemp "${TMPDIR:-/tmp}/cnc_shot_full.XXXXXX.png")
    if ! grim -o "$mon" "$full"; then
      rm -f "$full"
      echo "grim failed for $title ($addr)" >&2
      rc=2
      continue
    fi
    read -r px py pw ph < <(hyprctl monitors -j | jq -r --argjson wx "$x" --argjson wy "$y" \
      --argjson ww "$w" --argjson wh "$h" --arg name "$mon" '
      .[] | select(.name == $name) |
      [ (($wx - .x) * .scale | floor),
        (($wy - .y) * .scale | floor),
        ($ww * .scale | floor),
        ($wh * .scale | floor) ] | @tsv')
    if magick "$full" -crop "${pw}x${ph}+${px}+${py}" +repage "$out"; then
      rm -f "$full"
    else
      rm -f "$full"
      echo "crop failed for $title ($addr)" >&2
      rc=2
      continue
    fi
  else
    if ! grim -g "${x},${y} ${w}x${h}" "$out"; then
      echo "grim failed for $title ($addr)" >&2
      rc=2
      continue
    fi
  fi
  echo "captured: $title ($addr) -> $out"
  count=$((count + 1))
  (( all )) || break
done <<<"$windows"

exit $rc
