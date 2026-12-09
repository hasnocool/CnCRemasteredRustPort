#!/usr/bin/env bash
# Re-translate cpp/extracted/target_td (`TARGET.CPP`, Tiberian Dawn).
#
# `TIBERIANDAWN/TARGET.CPP` is the target resolver: the twelve `As_*`
# conversions, `Target_Legal`, `As_Cell`, `As_Coord` and `As_Movement_Coord`.
# The unit includes `function.h`, the whole object model; measured, its live
# lines reach only the target encoding, the ten object pools, the `IsActive`
# flag, the `Is_Techno` predicate, the two virtual coordinate queries,
# `IsBadReadPtr`, `Coord_Cell` and `Cell_Coord`.
#
#   1. `function.h` is routed at `target.h`, which includes `targetstub.h`
#      after its guard. The stub de-virtualises the runtime classes as
#      recorders and supplies the shipped fixed-heap `Raw_Ptr` surface, the
#      target widths and the two coordinate helpers.
#   2. `targetstub.cpp` is the harness's second TU and is not translated: it
#      defines the ten pools.
#   3. The pools are defined in Rust by the patch script and in C++ by the stub
#      TU, so both sides run against the same state.
#
# `tools/prepare_target_td.py` runs first and asserts the extraction is still
# prepared: the umbrella routed, the stub after the guard, both TUs at 0
# errors, every conversion and the shipped bodies present, the closure
# reached, and the pinned widths (TARGET/CELL two bytes, COORDINATE four).
#
# `tools/patch_target_td_output.py` is the second post-step. It asserts the
# shipped shape -- the kind numbering, the 12-bit word, the twelve
# conversions, the seven object-kind arms and the recorders -- before it
# flattens the `ObjectClass` prefix into the derived runtime structs, restores
# the `As_Object` base upcasts, and defines the ten pools.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_target_td.py" cpp/extracted/target_td

cd cpp/extracted/target_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/target_td", "file": "target.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","target.cpp","-o","target.o"]}]
JSON2
rm -f target_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o target_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/target_td/target_td.raw.rs /tmp/cnc_target_td.1.rs
python3 tools/patch_target_td_output.py /tmp/cnc_target_td.1.rs /tmp/cnc_target_td.2.rs
cp /tmp/cnc_target_td.2.rs rust/cnc_target_td/src/generated.rs
cp cpp/extracted/target_td/target_td.raw.rs rust/cnc_target_td/generated/target_td.raw.rs
rm -f cpp/extracted/target_td/compile_commands.json cpp/extracted/target_td/target_td.raw.rs cpp/extracted/target_td/target.o
echo "done"
