#!/usr/bin/env bash
# Re-translate cpp/extracted/infantry (`UnitClass`, Red Alert).
#
# `REDALERT/UNIT.CPP` (5351 lines) is the RA vehicle unit: drive/locomotion
# (tracks, speed, per-cell process), missions (move/attack/harvest/unload/
# guard/hunt/enter/repair/guard-area), tiberium harvesting, ore/gem
# loading, transport loading, mobile-gap-generator shroud handling and
# INI persistence. It includes `function.h`, the whole object model;
# its bodies reach the techno/foot/drive chain, the unit/building/house
# type tables, the map/cell state and the ground/warhead tables.
#
#   1. `function.h` is routed at `unit.h`, which includes `unitstub.h`
#      after its guard. The stub restores the shipped defines and
#      de-virtualises the foreign object model as recorders (fixed
#      answers), keeping every shipped body. The three function-local
#      anonymous enums are hoisted to file scope.
#   2. `unitstub.cpp` is the harness's second TU and is not translated:
#      it defines the map, the collections, the type tables and the
#      recorders; `lib.rs` carries the same recorders on the Rust side.
#
# `tools/prepare_infantry.py` runs first and asserts the extraction is still
# prepared: the umbrella routed, the stub after the guard, both TUs at 0
# errors, every member present, the closure reached, and the pinned
# constants.
#
# `tools/patch_infantry_output.py` is the second post-step. It asserts the
# shipped shape before it restores the dropped base-class prefixes,
# defines the object-model state, and asserts the braces balance.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_infantry.py" cpp/extracted/infantry
find cpp/extracted/infantry \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/infantry
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/infantry", "file": "infantry.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","infantry.cpp","-o","infantry.o"]}]
JSON2
rm -f infantry.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o infantry.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/infantry/infantry.raw.rs /tmp/cnc_infantry.1.rs --bitfields cpp/extracted/infantry/bitfields.json
python3 tools/patch_infantry_output.py /tmp/cnc_infantry.1.rs /tmp/cnc_infantry.2.rs
cp /tmp/cnc_infantry.2.rs rust/cnc_infantry/src/generated.rs
cp cpp/extracted/infantry/infantry.raw.rs rust/cnc_infantry/generated/infantry.raw.rs
rm -f cpp/extracted/infantry/compile_commands.json cpp/extracted/infantry/infantry.raw.rs cpp/extracted/infantry/infantry.o
echo "done"
