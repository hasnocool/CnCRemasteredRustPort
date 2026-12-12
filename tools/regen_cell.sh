#!/usr/bin/env bash
# Re-translate cpp/extracted/cell (`CellClass`, Red Alert).
#
# `REDALERT/CELL.CPP` is the RA map grid cell: occupier/overlapper lists,
# tiberium/wall reduction, concrete and wall imagery, crate goodies, flag
# placement, movement-zone checks, tiberium growth/spread and per-player
# mapped/visible/jamming masks. The unit includes `function.h`, the whole
# object model; measured, its live lines reach the techno/foot/drive
# object chain (including vessels), the house/type tables, the map and
# sidebar state and the animation/trigger surface.
#
#   1. `function.h` is routed at `cell.h`, which includes `cellstub.h`
#      after its guard. The stub restores the shipped defines (including
#      `SORTDRAW`, `DEFINES.H:138`) and de-virtualises the foreign object
#      model as recorders (fixed answers, stored RTTI/ClassOf
#      observations), keeping every shipped body.
#   2. `cellstub.cpp` is the harness's second TU and is not translated:
#      it defines the map, the collections, the type tables and the
#      recorders; `lib.rs` carries the same recorders on the Rust side.
#
# `tools/prepare_cell.py` runs first and asserts the extraction is still
# prepared: the umbrella routed, the stub after the guard, both TUs at 0
# errors, every member present, the closure reached, and the pinned
# constants.
#
# `tools/patch_cell_output.py` is the second post-step. It asserts the
# shipped RA shape before it restores the dropped base-class prefixes,
# defines the object-model state, and spells the derived-to-base pointer
# casts the flattened structs need. The Flag.Occupy bitfields are
# lowered by the normalize pass from the manifest `prepare_cell.py`
# scans out of the extracted headers (`--bitfields`,
# `cpp/extracted/cell/bitfields.json`).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_cell.py" cpp/extracted/cell
find "$root/cpp/extracted/cell" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/cell
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/cell", "file": "cell.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","cell.cpp","-o","cell.o"]}]
JSON2
rm -f cell.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o cell.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/cell/cell.raw.rs /tmp/cnc_cell.1.rs --bitfields cpp/extracted/cell/bitfields.json
python3 tools/patch_cell_output.py /tmp/cnc_cell.1.rs /tmp/cnc_cell.2.rs
cp /tmp/cnc_cell.2.rs rust/cnc_cell/src/generated.rs
cp cpp/extracted/cell/cell.raw.rs rust/cnc_cell/generated/cell.raw.rs
rm -f cpp/extracted/cell/compile_commands.json cpp/extracted/cell/cell.raw.rs cpp/extracted/cell/cell.o
echo "done"
