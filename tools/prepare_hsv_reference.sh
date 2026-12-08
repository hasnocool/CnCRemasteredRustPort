#!/usr/bin/env bash
# Build the C++ reference file the HSV harness links.
#
# `RGBClass::Set` and `HSVClass::Set` both write the palette global that
# `palette.cpp` owns, which the Rust side drops as well (see
# tools/patch_rgb_output.py and tools/patch_hsv_output.py). `cpp/extracted/hsv/
# rgb.cpp` is already stored with `RGBClass::Set` removed, so only
# `HSVClass::Set` has to be stripped here.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

python3 - <<'PY'
import pathlib

src = pathlib.Path('cpp/extracted/hsv/hsv.cpp').read_text()
signature = 'void HSVClass::Set(int color) const'
start = src.find(signature)
assert start != -1, signature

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

pathlib.Path('/tmp/patched_hsv.cpp').write_text(src[:start] + src[end:])
print("wrote /tmp/patched_hsv.cpp (HSVClass::Set removed)")
PY