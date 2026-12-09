#!/usr/bin/env bash
# Re-translate cpp/extracted/power_td (`PowerClass`, the Tiberian Dawn
# sidebar power bar).
#
# The unit is the constructor, `Init_Clear`, `One_Time`, `Draw_It`, `AI`,
# `Refresh_Cells`, `Power_Height` and the nested
# `PowerButtonClass::Action`:
#
#   1. `function.h` is routed at `power.h`, which includes `powerstub.h`.
#      The stub carries the flattened `RadarClass` base (the five qualified
#      calls), the `GadgetClass` the nested button derives from, the
#      `MouseClass Map` chain surface, the `HouseClass` power/drain state
#      and the display/shape/clip closure, de-virtualised;
#      `powerstub.cpp` is the second TU (the recorders, not translated).
#   2. `tools/prepare_power_td.py` runs first and asserts the extraction is
#      still prepared: umbrella routed, stub in place, all members present,
#      0 compile errors.
#   3. `tools/patch_power_td_output.py` is the post-step. It asserts the
#      shipped values and call sites, then:
#        * flattens the nested button's `GadgetClass` field prefix and
#          restores its shipped default-constructor state,
#        * consumes the lowered globals (`SeenBuff`, `LogicPage`,
#          `WindowList`, `PlayerPtr`, `Map`) onto the crate statics,
#        * routes the stub-defined recorders (`RadarClass`'s five calls,
#          `Flag_To_Redraw`, `Power_Fraction`, `Override_Mouse_Shape`,
#          `Help_Text`, `Action`, `Bound`, `CC_Draw_Shape`, `Hires_Retrieve`,
#          `MixFileClass::Retrieve`, `Get_Resolution_Factor`) onto the
#          crate, shipped argument expressions verbatim.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_power_td.py" cpp/extracted/power_td

cd cpp/extracted/power_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/power_td", "file": "power.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","power.cpp","-o","power.o"]}]
JSON2
rm -f power.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o power.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/power_td/power.raw.rs /tmp/cnc_power_td.1.rs
python3 tools/patch_power_td_output.py /tmp/cnc_power_td.1.rs /tmp/cnc_power_td.2.rs
cp /tmp/cnc_power_td.2.rs rust/cnc_power_td/src/generated.rs
mkdir -p rust/cnc_power_td/generated
cp cpp/extracted/power_td/power.raw.rs rust/cnc_power_td/generated/power_td.raw.rs
rm -f cpp/extracted/power_td/compile_commands.json cpp/extracted/power_td/power.raw.rs cpp/extracted/power_td/power.o
echo "done"
