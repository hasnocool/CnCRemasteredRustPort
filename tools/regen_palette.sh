#!/usr/bin/env bash
# Re-translate cpp/extracted/palette (PaletteClass, plus the RGBClass::Set and
# HSVClass::Set methods that depend on it).
#
# The closure is two translation units: palettec.cpp and rgb.cpp. `palettec.cpp`
# originally included `function.h` (the OO core) and pulled in the timer and
# DirectDraw for `PaletteClass::Set`; those includes and that one method are
# removed at the source level with the reason recorded there, because
# `PaletteClass` itself is inheritance-free and needs neither.
#
# Two post-steps are asserted:
#   1. normalize_cpp2rust.py  -- generic cpp2rust fixes
#   2. the CurrentPalette redirect
#
# `PaletteClass::CurrentPalette` is a reference to a `PaletteClass` whose storage
# is the `CurrentPalette[]` byte array declared in pal.asm -- an external symbol
# with no declaration in this translation unit, exactly like the LCW_Comp ASM
# routine. Rather than stub an array nobody owns, `RGBClass::Set` is redirected to
# the crate's own process-global, which is where that storage lives now. The
# generated CurrentPalette_3/_4 statics are dropped with it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/palette
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-c", file, "-o", file + ".o",
    ]

files = ["palettec.cpp", "rgb.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"),
    indent=1,
)
PY
rm -f palettec.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o palettec.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/palette/palettec.raw.rs /tmp/cnc_palette.1.rs
python3 tools/patch_palette_output.py /tmp/cnc_palette.1.rs rust/cnc_palette/src/generated.rs
cp cpp/extracted/palette/palettec.raw.rs rust/cnc_palette/generated/palettec.raw.rs
rm -f cpp/extracted/palette/compile_commands.json cpp/extracted/palette/palettec.raw.rs
echo "done"
