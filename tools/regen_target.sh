#!/usr/bin/env bash
# Re-translate cpp/extracted/target (`TARGET.CPP`, Red Alert).
#
# `REDALERT/TARGET.CPP` is the target resolver: the four `TargetClass`
# constructors, the `xTargetClass` conversions, the free `As_*`
# conversions, `Target_Legal`, `As_Cell`, `As_Coord` and
# `As_Movement_Coord`, the two `As_Target` packers, `As_TechnoType` and
# `As_TriggerType`. The unit includes `function.h`, the whole object
# model; measured, its live lines reach only the target encoding, the
# fourteen object pools, the nine type-class reference tables, the cell
# map, the `IsActive` flag, the `Is_Techno` predicate, the two coordinate
# queries and the coordinate helpers.
#
#   1. `function.h` is routed at `target.h`, which includes `targetstub.h`
#      after its guard. The stub de-virtualises the runtime classes as
#      recorders and supplies the shipped fixed-heap `Raw_Ptr` surface, the
#      24/8-bit target widths and the coordinate helpers.
#   2. `targetstub.cpp` is the harness's second TU and is not translated: it
#      defines the pools, the reference tables and the map.
#   3. The pools, map and tables are defined in Rust by the patch script
#      and in C++ by the stub TU, so both sides run against the same state.
#
# `tools/prepare_target.py` runs first and asserts the extraction is still
# prepared: the umbrella routed, the stub after the guard, both TUs at 0
# errors, every conversion and the shipped bodies present, the closure
# reached, and the pinned widths (TARGET/CELL two and four bytes,
# TARGET_MANTISSA 24).
#
# `tools/patch_target_output.py` is the second post-step. It asserts the
# shipped shape -- the RTTI numbering, the packed target word, the
# conversions, the object-switch arms and the recorders -- before it
# flattens the base prefixes into the derived runtime structs, restores
# the base upcasts, and defines the pools, map and reference tables.
# The TARGET/CELL composite bitfields are lowered by the normalize pass
# from the manifest `prepare_target.py` scans out of the stub headers
# (`--bitfields`, `cpp/extracted/target/bitfields.json`).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_target.py" cpp/extracted/target

cd cpp/extracted/target
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/target", "file": "target.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-isystem","$root/cpp/win32shim","-c","target.cpp","-o","target.o"]}]
JSON2
rm -f target.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o target.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/target/target.raw.rs /tmp/cnc_target.1.rs --bitfields cpp/extracted/target/bitfields.json
python3 tools/patch_target_output.py /tmp/cnc_target.1.rs /tmp/cnc_target.2.rs
cp /tmp/cnc_target.2.rs rust/cnc_target/src/generated.rs
cp cpp/extracted/target/target.raw.rs rust/cnc_target/generated/target.raw.rs
rm -f cpp/extracted/target/compile_commands.json cpp/extracted/target/target.raw.rs cpp/extracted/target/target.o
echo "done"
