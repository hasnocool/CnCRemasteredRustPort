#!/usr/bin/env bash
# Re-translate cpp/extracted/house (`HouseClass`, Red Alert).
#
# `REDALERT/HOUSE.CPP` is the player/AI control record: production and
# factory queues, money/power/capacity, allies, super weapons, vessel
# tracking, flag handling, save/INI persistence and the expert-system AI.
# The unit includes `function.h`, the whole object model, plus
# `vortex.h` and `SidebarGlyphx.h`; measured, its live lines reach the
# techno/building/unit/infantry/aircraft/vessel type tables, the
# team/factory surface, the map/cell/sidebar state and the multiplayer
# score globals.
#
#   1. `function.h` is routed at `house.h`, which includes `housestub.h`
#      after its guard. The stub restores the shipped defines
#      (`CHEAT_KEYS`, `FIXIT_ANTS`, `FIXIT_CSII`, `FIXIT_CARRIER`) and
#      de-virtualises the foreign object model as recorders (fixed
#      answers, stored RTTI/ClassOf observations), keeping every shipped
#      body. The four MSVC-style heap member definitions gain `template<>`
#      so clang accepts them.
#   2. `housestub.cpp` is the harness's second TU and is not translated: it
#      defines the map, the collections, the type tables and the recorders;
#      `lib.rs` carries the same recorders on the Rust side.
#
# `tools/prepare_house.py` runs first and asserts the extraction is still
# prepared: verbatim modulo routing, the stub after the guard, both TUs at
# 0 errors, every member present, the closure reached, and the pinned
# constants.
#
# `tools/patch_house_output.py` is the second post-step. It asserts the
# shipped shape before it restores the dropped base-class prefixes, defines
# the object-model state, and spells the derived-to-base pointer casts the
# flattened structs need.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_house.py" cpp/extracted/house
find "$root/cpp/extracted/house" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/house
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/house", "file": "house.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","house.cpp","-o","house.o"]}]
JSON2
rm -f house.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o house.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/house/house.raw.rs /tmp/cnc_house.1.rs --bitfields cpp/extracted/house/bitfields.json
python3 tools/patch_house_output.py /tmp/cnc_house.1.rs /tmp/cnc_house.2.rs
cp /tmp/cnc_house.2.rs rust/cnc_house/src/generated.rs
cp cpp/extracted/house/house.raw.rs rust/cnc_house/generated/house.raw.rs
rm -f cpp/extracted/house/compile_commands.json cpp/extracted/house/house.raw.rs cpp/extracted/house/house.o
echo "done"
