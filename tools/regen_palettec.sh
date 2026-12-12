#!/usr/bin/env bash
# Re-translate cpp/extracted/palettec (`PaletteClass`'s eight routines plus the
# two `RGBClass` bodies the palette arithmetic calls, Red Alert).
#
# The unit is 102 own live lines over two shipped TUs -- `PALETTEC.CPP` and
# `RGB.CPP`. The closure is the de-virtualised `WinTimerClass` (the fade's
# clock), the `CurrentPalette[768]` storage `pal.asm` keeps, the shipped
# `Set_Palette` (its DirectDraw half is the one thing the closure cannot
# carry, so the stub is the documented first half: the 768 bytes), `FTIMER.H`
# with its 16 dependent-base member uses qualified, and the `HSVClass` the
# `RGBClass` conversion builds:
#
#   1. `function.h`, `palette.h` and the `wwlib32.h` umbrella are routed out;
#      the stub supplies `WinTimerClass` and `CurrentPalette`. `Set_Palette`
#      is declared by the unit itself.
#   2. `tools/prepare_palettec.py` runs first and asserts the extraction is
#      still prepared: no routed-out include survives, the 16 qualification
#      sites held (18 errors to 0), every member the shipped source defines
#      still present, 0 compile errors (3 TUs: palettec.cpp, rgb.cpp and the
#      stub's palettecstub.cpp, which the translation carries too -- its
#      `CurrentPalette`/`WindowsTimer`/`Set_Palette` are the module's file
#      layer).
#   3. `tools/patch_palettec_output.py` is the post-step. It asserts the
#      shipped values (`COLOR_COUNT` 256, both `MAX_VALUE` 255s, the 4294967295
#      `Started` sentinel, the `>> 2` gun scale, the modulo-256 index, the
#      60 Hz default, `WindowsTimer` null, the 768-byte `Set_Palette` copy),
#      publishes every field, flattens `BasicTimerClass<SystemTimerClass>`
#      into `CDTimerClass<SystemTimerClass>` (the shipped layout puts the
#      base's `Timer`/`Started` first at offset zero), restores the two timer
#      constructors cpp2rust drops (both initialise a base), and re-types the
#      fade's callback `extern "C"`.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_palettec.py" cpp/extracted/palettec
find "$root/cpp/extracted/palettec" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/palettec
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/palettec", "file": "palettec.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DENGLISH","-DWIN32","-DNDEBUG","-D_WINDOWS","-D_USRDLL","-DREDALERT_EXPORTS","-I.","-c","palettec.cpp","-o","palettec.o"]},
{"directory": "$root/cpp/extracted/palettec", "file": "rgb.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DENGLISH","-DWIN32","-DNDEBUG","-D_WINDOWS","-D_USRDLL","-DREDALERT_EXPORTS","-I.","-c","rgb.cpp","-o","rgb.o"]},
{"directory": "$root/cpp/extracted/palettec", "file": "palettecstub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DENGLISH","-DWIN32","-DNDEBUG","-D_WINDOWS","-D_USRDLL","-DREDALERT_EXPORTS","-I.","-c","palettecstub.cpp","-o","palettecstub.o"]}]
JSON2
rm -f palettec.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o palettec.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/palettec/palettec.raw.rs /tmp/cnc_palettec.1.rs
python3 tools/patch_palettec_output.py /tmp/cnc_palettec.1.rs /tmp/cnc_palettec.2.rs
cp /tmp/cnc_palettec.2.rs rust/cnc_palettec/src/generated.rs
mkdir -p rust/cnc_palettec/generated
cp cpp/extracted/palettec/palettec.raw.rs rust/cnc_palettec/generated/palettec.raw.rs
rm -f cpp/extracted/palettec/compile_commands.json cpp/extracted/palettec/palettec.raw.rs cpp/extracted/palettec/palettec.o cpp/extracted/palettec/rgb.o cpp/extracted/palettec/palettecstub.o
echo "done"
