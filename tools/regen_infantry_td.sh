#!/usr/bin/env bash
# Re-translate cpp/extracted/infantry_td (`InfantryClass`, Tiberian Dawn).
#
# `TIBERIANDAWN/INFANTRY.CPP` is the TD infantry unit: fear/panic AI,
# animation states (stand/walk/fire/prone/crawl/box), occupy bits,
# per-cell processing, missions and INI persistence. It includes
# `function.h`, the whole object model; measured (1347 own live lines),
# its bodies reach the foot/techno/object/radio chain, the
# infantry/building/house type tables, the map/cell state and the
# ground/warhead tables.
#
#   1. `function.h` is routed at `infantry.h`, which includes `infantrystub.h`
#      after its guard. The stub restores the shipped defines and
#      de-virtualises the foreign object model as recorders (fixed answers,
#      stored RTTI/ClassOf observations), keeping every shipped body.
#   2. `infantrystub.cpp` is the harness's second TU and is not translated: it
#      defines the map, the collections, the type tables and the recorders;
#      `lib.rs` carries the same recorders on the Rust side.
#
# `tools/prepare_infantry_td.py` runs first and asserts the extraction is still
# prepared: the umbrella routed, the stub after the guard, both TUs at 0
# errors, every member present, the closure reached, and the pinned
# constants.
#
# `tools/patch_infantry_td_output.py` is the second post-step. It asserts the
# shipped shape before it restores the dropped base-class prefixes, defines
# the object-model state, and spells the derived-to-base pointer casts the
# flattened structs need.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_infantry_td.py" cpp/extracted/infantry_td
find cpp/extracted/infantry_td \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/infantry_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/infantry_td", "file": "infantry.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","infantry.cpp","-o","infantry.o"]}]
JSON2
rm -f infantry_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o infantry_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/infantry_td/infantry_td.raw.rs /tmp/cnc_infantry_td.1.rs --bitfields cpp/extracted/infantry_td/bitfields.json
python3 tools/patch_infantry_td_output.py /tmp/cnc_infantry_td.1.rs /tmp/cnc_infantry_td.2.rs
cp /tmp/cnc_infantry_td.2.rs rust/cnc_infantry_td/src/generated.rs
cp cpp/extracted/infantry_td/infantry_td.raw.rs rust/cnc_infantry_td/generated/infantry_td.raw.rs
rm -f cpp/extracted/infantry_td/compile_commands.json cpp/extracted/infantry_td/infantry_td.raw.rs cpp/extracted/infantry_td/infantry.o
echo "done"
