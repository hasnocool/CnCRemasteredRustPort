#!/usr/bin/env bash
# Re-translate cpp/extracted/idata (`InfantryTypeClass`, Red Alert).
#
# Closure: idata.cpp, its idata.h, and the two stub files -- the twenty-four
# live static table entries, the eighteen-argument constructor, the heap
# operators, `Init_Heap`, `Create_One_Of`, `Create_And_Place`, `Occupy_List`,
# `From_Name`, `One_Time`, `Full_Name`, `As_Reference`, `Read_INI` and
# `Dimensions`, plus the flattened
# `AbstractTypeClass`/`ObjectTypeClass`/`TechnoTypeClass` bases, the thirteen
# enumerations, the bounded `TFixedIHeapClass<InfantryTypeClass>`, the
# name-token `MFCD::Retrieve`, the recorder `InfantryClass`, `CCINIClass`,
# `Map`, `Cell_Coord`, `_makepath` and `stricmp`.
#
# `tools/prepare_idata.py` runs first and asserts the extraction is still
# prepared: `function.h`/`type.h` routed at `idata.h`, the twenty-four live
# entries, the extraction compiling to 0 errors, and a probe over every pinned
# enumeration, layout boundary, table entry, constructor write, shape token,
# dimension, full name, creation record and INI override.
#
# `tools/patch_idata_output.py` is the second post-step and asserts the shape
# and every shipped constant, then restores the flattened base prefix, the base
# constructor calls and the twenty-four heap allocations the translation
# dropped.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_idata.py" cpp/extracted/idata
find "$root/cpp/extracted/idata" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/idata
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/idata", "file": "idata.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-DNDEBUG","-I.","-c","idata.cpp","-o","idata.o"]},
 {"directory": "$root/cpp/extracted/idata", "file": "idatastub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-DNDEBUG","-I.","-c","idatastub.cpp","-o","idatastub.o"]}]
JSON
rm -f idata.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o idata.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/idata/idata.raw.rs /tmp/cnc_idata.1.rs
python3 tools/patch_idata_output.py /tmp/cnc_idata.1.rs /tmp/cnc_idata.2.rs
cp /tmp/cnc_idata.2.rs rust/cnc_idata/src/generated.rs
cp cpp/extracted/idata/idata.raw.rs rust/cnc_idata/generated/idata.raw.rs
rm -f cpp/extracted/idata/compile_commands.json cpp/extracted/idata/idata.raw.rs cpp/extracted/idata/idata.o cpp/extracted/idata/idatastub.o
echo "done"
