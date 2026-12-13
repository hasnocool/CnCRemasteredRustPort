#!/usr/bin/env bash
# Re-translate cpp/extracted/unit_td (`UnitClass`, Tiberian Dawn).
#
# `TIBERIANDAWN/UNIT.CPP` is the TD vehicle unit: drive/locomotion tracks
# and speed, the move/attack/harvest/unload/guard/hunt/enter missions,
# tiberium harvesting and transport loading. It includes `function.h`, the
# whole object model; measured (1916 own live lines), its bodies reach the
# techno/foot/drive/turret/tarcom chain, the unit/building/house type
# tables, the map/cell state and the ground/warhead tables.
#
#   1. `function.h` is routed at `unit.h`, which includes `unitstub.h`
#      after its guard. The stub restores the shipped defines and
#      de-virtualises the foreign object model as recorders (fixed answers,
#      stored RTTI/ClassOf observations), keeping every shipped body.
#   2. `unitstub.cpp` is the harness's second TU and is not translated: it
#      defines the map, the collections, the type tables and the recorders;
#      `lib.rs` carries the same recorders on the Rust side.
#
# `tools/prepare_unit_td.py` runs first and asserts the extraction is still
# prepared: the umbrella routed, the stub after the guard, both TUs at 0
# errors, every member present, the closure reached, and the pinned
# constants.
#
# `tools/patch_unit_td_output.py` is the second post-step. It asserts the
# shipped shape before it restores the dropped base-class prefixes, defines
# the object-model state, and spells the derived-to-base pointer casts the
# flattened structs need.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_unit_td.py" cpp/extracted/unit_td
find "$root/cpp/extracted/unit_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/unit_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/unit_td", "file": "unit.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","unit.cpp","-o","unit.o"]}]
JSON2
rm -f unit_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o unit_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/unit_td/unit_td.raw.rs /tmp/cnc_unit_td.1.rs --bitfields cpp/extracted/unit_td/bitfields.json
python3 tools/patch_unit_td_output.py /tmp/cnc_unit_td.1.rs /tmp/cnc_unit_td.2.rs
cp /tmp/cnc_unit_td.2.rs rust/cnc_unit_td/src/generated.rs
cp cpp/extracted/unit_td/unit_td.raw.rs rust/cnc_unit_td/generated/unit_td.raw.rs
rm -f cpp/extracted/unit_td/compile_commands.json cpp/extracted/unit_td/unit_td.raw.rs cpp/extracted/unit_td/unit.o
echo "done"
