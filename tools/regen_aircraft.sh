#!/usr/bin/env bash
# Re-translate cpp/extracted/aircraft (`AircraftClass`, Red Alert).
#
# `REDALERT/AIRCRAFT.CPP` is the RA aircraft flight model: takeoff/landing,
# homing, LZ detection, attack/unload/hunt/retreat/move/enter/guard missions,
# rotor drawing, paradrop cargo and the AI sub-steps. The unit includes `function.h`,
# the whole object model; measured, its live lines reach the
# techno/building/unit/infantry/aircraft type tables, the team/factory
# surface, the map/cell/sidebar state and the multiplayer score globals.
#
#   1. `function.h` is routed at `aircraft.h`, which includes
#      `aircraftstub.h` after its guard. The stub restores the shipped
#      defines and de-virtualises the foreign object model as recorders
#      (fixed answers, stored RTTI/ClassOf observations), keeping every
#      shipped body.
#   2. `aircraftstub.cpp` is the harness's second TU and is not translated:
#      it defines the map, the collections, the type tables and the
#      recorders; `lib.rs` carries the same recorders on the Rust side.
#
# `tools/prepare_aircraft.py` runs first and asserts the extraction is
# still prepared: the umbrella routed, the stub after the guard, both TUs
# at 0 errors, every member present, the closure reached, and the pinned
# constants.
#
# `tools/patch_aircraft_output.py` is the second post-step. It asserts
# the shipped shape before it restores the dropped base-class prefixes,
# defines the object-model state, and spells the derived-to-base pointer
# casts the flattened structs need.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_aircraft.py" cpp/extracted/aircraft
find cpp/extracted/aircraft \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/aircraft
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/aircraft", "file": "aircraft.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","aircraft.cpp","-o","aircraft.o"]}]
JSON2
rm -f aircraft.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o aircraft.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/aircraft/aircraft.raw.rs /tmp/cnc_aircraft.1.rs --bitfields cpp/extracted/aircraft/bitfields.json
python3 tools/patch_aircraft_output.py /tmp/cnc_aircraft.1.rs /tmp/cnc_aircraft.2.rs
cp /tmp/cnc_aircraft.2.rs rust/cnc_aircraft/src/generated.rs
cp cpp/extracted/aircraft/aircraft.raw.rs rust/cnc_aircraft/generated/aircraft.raw.rs
rm -f cpp/extracted/aircraft/compile_commands.json cpp/extracted/aircraft/aircraft.raw.rs cpp/extracted/aircraft/aircraft.o
echo "done"
