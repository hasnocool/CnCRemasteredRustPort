#!/usr/bin/env bash
# Re-translate cpp/extracted/mapsel (the map-selection screen).
#
# `REDALERT/MAPSEL.CPP` is 110 own live lines. The whole map-selection UI is
# inside the shipped `#if (0)`, so `Map_Selection` is a null return; the live
# arithmetic is `Mouse_Over_Spot`'s 12x10 hit box over the shipped 2x14x3 point
# table, `Cycle_Call_Back_Delay`'s +/-20 palette pulse, and `Set_Mouse`'s two
# cursor geometries.
#
#   1. `function.h` is routed at `mapsel.h`, which the extraction writes from
#      `FUNCTION.H`'s declarations (the unit has no header of its own) and
#      which includes `mapselstub.h` right after its guard. The stub carries
#      exactly the measured closure: `CDTimerClass<SystemTimerClass>` with the
#      shipped `FTIMER.H` bodies, `PaletteClass`/`RGBClass` with the shipped
#      `Adjust` body, `GamePalette`/`BlackColor`, the two cursor reads and the
#      delay pump. `mapselstub.cpp` supplies the environment for the C++
#      harness.
#   2. The translator lowers the template instantiation concretely, so no
#      separate translation unit is needed; the only post-pass is the base
#      flattening, the out-of-line `RGBClass::Adjust`, the two palette
#      globals, and routing the four environment calls onto the crate.
#
# `tools/prepare_mapsel.py` runs first and asserts the extraction is still
# prepared: umbrella routed, every member and every dead-UI marker present,
# the stub's closure exact, and both translation units compiling.
#
# `tools/patch_mapsel_output.py` is the post-step; it asserts every shipped
# constant and body before rewriting.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_mapsel.py" cpp/extracted/mapsel

cd cpp/extracted/mapsel
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/mapsel", "file": "mapsel.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-c","mapsel.cpp","-o","mapsel.o"]}]
JSON
rm -f mapsel.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o mapsel.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/mapsel/mapsel.raw.rs /tmp/cnc_mapsel.1.rs
python3 tools/patch_mapsel_output.py /tmp/cnc_mapsel.1.rs /tmp/cnc_mapsel.2.rs
mkdir -p rust/cnc_mapsel/generated
cp /tmp/cnc_mapsel.2.rs rust/cnc_mapsel/src/generated.rs
cp cpp/extracted/mapsel/mapsel.raw.rs rust/cnc_mapsel/generated/mapsel.raw.rs
rm -f cpp/extracted/mapsel/compile_commands.json cpp/extracted/mapsel/mapsel.raw.rs cpp/extracted/mapsel/mapsel.o
echo "done"
