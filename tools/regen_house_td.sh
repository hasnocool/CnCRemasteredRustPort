#!/usr/bin/env bash
# Re-translate cpp/extracted/house_td (`HouseClass`, Tiberian Dawn).
#
# `TIBERIANDAWN/HOUSE.CPP` is the player/AI control record: production and
# factory queues, money/power/capacity, allies, special weapons, flag
# handling, save/INI persistence and the RA-AI expert system imported under
# `USE_RA_AI`. The unit includes `function.h`, the whole object model, plus
# `SidebarGlyphx.h` and `defines.h`; measured, its live lines reach the
# techno/building/unit/infantry/aircraft type tables, the team/factory
# surface, the map/cell/sidebar state and the multiplayer score globals.
#
#   1. `function.h` is routed at `house.h`, which includes `housestub.h`
#      after its guard. The stub restores the shipped defines and
#      de-virtualises the foreign object model as recorders (fixed answers,
#      stored RTTI/ClassOf observations), keeping every shipped body.
#   2. `housestub.cpp` is the harness's second TU and is not translated: it
#      defines the map, the collections, the type tables and the recorders;
#      `lib.rs` carries the same recorders on the Rust side.
#
# `tools/prepare_house_td.py` runs first and asserts the extraction is still
# prepared: the umbrella routed, the stub after the guard, both TUs at 0
# errors, every member present, the closure reached, and the pinned
# constants.
#
# `tools/patch_house_td_output.py` is the second post-step. It asserts the
# shipped shape before it restores the dropped base-class prefixes, defines
# the object-model state, and spells the derived-to-base pointer casts the
# flattened structs need.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_house_td.py" cpp/extracted/house_td
find "$root/cpp/extracted/house_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/house_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/house_td", "file": "house.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","house.cpp","-o","house.o"]}]
JSON2
rm -f house_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o house_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/house_td/house_td.raw.rs /tmp/cnc_house_td.1.rs --bitfields cpp/extracted/house_td/bitfields.json
python3 tools/patch_house_td_output.py /tmp/cnc_house_td.1.rs /tmp/cnc_house_td.2.rs
cp /tmp/cnc_house_td.2.rs rust/cnc_house_td/src/generated.rs
cp cpp/extracted/house_td/house_td.raw.rs rust/cnc_house_td/generated/house_td.raw.rs
rm -f cpp/extracted/house_td/compile_commands.json cpp/extracted/house_td/house_td.raw.rs cpp/extracted/house_td/house.o
echo "done"
