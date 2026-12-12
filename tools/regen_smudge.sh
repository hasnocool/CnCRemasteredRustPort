#!/usr/bin/env bash
# Re-translate cpp/extracted/smudge (`SmudgeClass`).
#
# `REDALERT/SMUDGE.CPP` is six out-of-line members -- `Init`, `Mark`, `Disown`,
# `Read_INI`, `Write_INI`, the pool `new`/`delete` and the constructor -- over
# the shipped smudge type table. The unit includes `function.h`, the whole
# object model; measured, its 140 own live lines reach only the names
# `cpp/extracted/smudge/smudgestub.h` supplies.
#
#   1. `function.h` is routed at `smudge.h`, which includes `smudgestub.h`
#      after its guard. The stub flattens the reached base members, the type
#      table, the map/cell layer, the INI stub and the concrete smudge pool.
#      Two pre-passes live in the extraction: the two `delete this` sites are
#      spelled `CNC_Smudge_Delete_This(this)`, and `Class` is the reached
#      pointer rather than the shipped `CCPtr` indirection.
#   2. `tools/prepare_smudge.py` runs first and asserts the extraction is still
#      prepared: umbrella routed, both TUs at 0 errors, every member present,
#      and the stub carrying exactly the closure with the shipped constants.
#   3. `tools/patch_smudge_output.py` asserts the shipped shape -- RTTI 17,
#      the smudge numbering, MARK 0/1, the 128 by 128 map, the 16-bit CELL --
#      then hoists the type's base fields, restores the base constructors,
#      de-virtualises the single-derivative dispatch, spells `Read_INI`'s
#      `new` through the pool, and publishes the six globals.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_smudge.py" cpp/extracted/smudge

cd cpp/extracted/smudge
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/smudge", "file": "smudge.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-isystem","$root/cpp/win32shim","-c","smudge.cpp","-o","smudge.o"]}]
JSON2
rm -f smudge.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o smudge.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/smudge/smudge.raw.rs /tmp/cnc_smudge.1.rs --hierarchy cpp/extracted/smudge/hierarchy.json
python3 tools/patch_smudge_output.py /tmp/cnc_smudge.1.rs /tmp/cnc_smudge.2.rs
mkdir -p rust/cnc_smudge/generated
cp /tmp/cnc_smudge.2.rs rust/cnc_smudge/src/generated.rs
cp cpp/extracted/smudge/smudge.raw.rs rust/cnc_smudge/generated/smudge.raw.rs
rm -f cpp/extracted/smudge/compile_commands.json cpp/extracted/smudge/smudge.raw.rs cpp/extracted/smudge/smudge.o
echo "done"
