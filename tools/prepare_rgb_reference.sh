#!/usr/bin/env bash
# Build the C++ reference for the RGB harness.
#
# `RGBClass::Set` writes `PaletteClass::CurrentPalette`, a global that palette.cpp
# owns and that this extraction cannot link (palette.cpp needs function.h and
# DirectDraw). The Rust side drops the same function (tools/patch_rgb_output.py),
# so the C++ reference drops it too: both sides are compared without it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
python3 - <<'PY'
import pathlib
src = pathlib.Path('cpp/extracted/rgb/rgb.cpp').read_text()
start = src.find('void RGBClass::Set(int color) const')
assert start != -1, "RGBClass::Set not found"
brace = src.find('{', start)
depth = 0
for i in range(brace, len(src)):
    if src[i] == '{':
        depth += 1
    elif src[i] == '}':
        depth -= 1
        if depth == 0:
            end = i + 1
            break
src = src[:start] + src[end:]
pathlib.Path('/tmp/patched_rgb.cpp').write_text(src)
print("wrote /tmp/patched_rgb.cpp")
PY
