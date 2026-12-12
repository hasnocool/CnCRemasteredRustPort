#!/usr/bin/env bash
# Re-translate cpp/extracted/power (`PowerClass`, the Red Alert sidebar power
# bar).
#
# The unit is the constructor initialiser list, `Init_Clear`, `One_Time`,
# `Draw_It`, `AI`, `Refresh_Cells`, `Power_Height`,
# `PowerButtonClass::Action` and `Flash_Power`:
#
#   1. `function.h` is routed at `power.h`, which includes `powerstub.h`.
#      The stub carries the flattened `RadarClass` base (the five qualified
#      calls and `Flag_To_Redraw`), the `GadgetClass` the nested button
#      derives from, the `MouseClass Map` chain surface (sidebar bit, remap
#      table, mouse/help members), the `HouseClass` power/drain state,
#      `MFCD::Retrieve` and the display/shape closure, de-virtualised;
#      `powerstub.cpp` is the second TU (the recorders, not translated).
#   2. `tools/prepare_power.py` runs first and asserts the extraction is still
#      prepared: umbrella routed, stub in place, all members present, 0
#      compile errors (2 TUs).
#   3. `tools/patch_power_output.py` is the post-step. It asserts the shipped
#      values and call sites, then:
#        * flattens the nested button's `GadgetClass` field prefix and
#          restores its shipped default-constructor state,
#        * consumes the lowered extern globals (`LogicPage`, `PlayerPtr`,
#          `Map`, `FadingRed`) onto the crate statics,
#        * routes the stub-defined recorders (`RadarClass`'s five calls,
#          `Flag_To_Redraw`, `Power_Fraction`, `Override_Mouse_Shape`,
#          `Help_Text`, `Action`, the colour scheme, `MFCD::Retrieve`,
#          `CC_Draw_Shape`, `Bound` and the display layer) onto the crate,
#          shipped argument expressions verbatim.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_power.py" cpp/extracted/power

cd cpp/extracted/power
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/power", "file": "power.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","power.cpp","-o","power.o"]}]
JSON2
rm -f power.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o power.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/power/power.raw.rs /tmp/cnc_power.1.rs --bitfields cpp/extracted/power/bitfields.json
python3 tools/patch_power_output.py /tmp/cnc_power.1.rs /tmp/cnc_power.2.rs
cp /tmp/cnc_power.2.rs rust/cnc_power/src/generated.rs
mkdir -p rust/cnc_power/generated
cp cpp/extracted/power/power.raw.rs rust/cnc_power/generated/power.raw.rs
rm -f cpp/extracted/power/compile_commands.json cpp/extracted/power/power.raw.rs cpp/extracted/power/power.o
echo "done"
