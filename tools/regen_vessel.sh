#!/usr/bin/env bash
# Re-translate cpp/extracted/vessel (`VesselClass`, Red Alert).
#
# `REDALERT/VESSEL.CPP` (2450 lines) is the RA sea vessel: Can_Enter_Cell
# water movement, Shape_Number/Draw_It (turret shapes, carrier deck),
# AI/Per_Cell_Process, repair (shipyard/subpen), sonar recloak, LST
# door/unload missions, retreat, INI persistence and the FIXIT_CARRIER
# aircraft-carrier launch/restock. It includes `function.h`, the whole
# object model; its bodies reach the drive/foot/techno chain, the
# vessel/building/house type tables, the map/cell state and the
# ground/warhead tables.
#
#   1. `function.h` is routed at `vessel.h`, which includes
#      `vesselstub.h` after its guard. The stub restores the shipped
#      defines (FIXIT_CARRIER, CHEAT_KEYS) and de-virtualises the
#      foreign object model as recorders (fixed answers), keeping
#      every shipped body. The two function-local anonymous enums
#      (Mission_Unload, Mission_Retreat) are hoisted to file scope.
#   2. `vesselstub.cpp` is the harness's second TU and is not
#      translated: it defines the map, the collections, the type
#      tables and the recorders; `lib.rs` carries the same recorders
#      on the Rust side.
#
# `tools/prepare_vessel.py` runs first and asserts the extraction is
# still prepared: the umbrella routed, the stub after the guard, both
# TUs at 0 errors, every member present, the closure reached, and the
# pinned constants.
#
# `tools/patch_vessel_output.py` is the second post-step. It asserts
# the shipped shape before it restores the dropped base-class
# prefixes, defines the object-model state, and asserts the braces
# balance.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_vessel.py" cpp/extracted/vessel
find "$root/cpp/extracted/vessel" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/vessel
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/vessel", "file": "vessel.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","vessel.cpp","-o","vessel.o"]}]
JSON2
rm -f vessel.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o vessel.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/vessel/vessel.raw.rs /tmp/cnc_vessel.1.rs --bitfields cpp/extracted/vessel/bitfields.json
python3 tools/patch_vessel_output.py /tmp/cnc_vessel.1.rs /tmp/cnc_vessel.2.rs
cp /tmp/cnc_vessel.2.rs rust/cnc_vessel/src/generated.rs
cp cpp/extracted/vessel/vessel.raw.rs rust/cnc_vessel/generated/vessel.raw.rs
rm -f cpp/extracted/vessel/compile_commands.json cpp/extracted/vessel/vessel.raw.rs cpp/extracted/vessel/vessel.o
echo "done"
