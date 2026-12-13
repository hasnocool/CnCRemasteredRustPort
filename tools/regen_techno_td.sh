#!/usr/bin/env bash
# Re-translate cpp/extracted/techno_td (`TechnoClass`, Tiberian Dawn).
#
# `TIBERIANDAWN/TECHNO.CPP` is the common record between buildings and
# units: targeting, cloak, cargo/door/crew state, damage, drawing and
# mission handling, plus the `TechnoTypeClass` cost/build tables. The unit
# includes `function.h`, the whole object model; measured, its live lines
# reach the foot/building/unit/infantry/aircraft surface, the house record,
# the map/cell state and the weapons/warheads tables.
#
#   1. `function.h` is routed at `techno.h`, which includes `technostub.h`
#      after its guard. The stub restores the shipped defines and
#      de-virtualises the foreign object model as recorders (fixed answers,
#      stored RTTI/ClassOf observations), keeping every shipped body. The
#      `TechnoClass` definition lives in the stub because the recorder
#      classes derive from it.
#   2. `technostub.cpp` is the harness's second TU and is not translated: it
#      defines the map, the collections, the type tables and the recorders;
#      `lib.rs` carries the same recorders on the Rust side.
#
# `tools/prepare_techno_td.py` runs first and asserts the extraction is still
# prepared: the umbrella routed, the stub after the guard, both TUs at 0
# errors, every member present, the closure reached, and the pinned
# constants.
#
# `tools/patch_techno_td_output.py` is the second post-step. It asserts the
# shipped shape before it restores the dropped base-class prefixes, defines
# the object-model state, and spells the derived-to-base pointer casts the
# flattened structs need.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_techno_td.py" cpp/extracted/techno_td
find "$root/cpp/extracted/techno_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/techno_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/techno_td", "file": "techno.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","techno.cpp","-o","techno.o"]}]
JSON2
rm -f techno_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o techno_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/techno_td/techno_td.raw.rs /tmp/cnc_techno_td.1.rs --bitfields cpp/extracted/techno_td/bitfields.json
python3 tools/patch_techno_td_output.py /tmp/cnc_techno_td.1.rs /tmp/cnc_techno_td.2.rs
cp /tmp/cnc_techno_td.2.rs rust/cnc_techno_td/src/generated.rs
cp cpp/extracted/techno_td/techno_td.raw.rs rust/cnc_techno_td/generated/techno_td.raw.rs
rm -f cpp/extracted/techno_td/compile_commands.json cpp/extracted/techno_td/techno_td.raw.rs cpp/extracted/techno_td/techno.o
echo "done"
