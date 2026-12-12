#!/usr/bin/env bash
# Re-translate cpp/extracted/idata_td (`InfantryTypeClass`, Tiberian Dawn).
#
# Closure: idata.cpp, its idata.h, and the two stub files -- the twenty static
# table entries and their DO tables, the `Pointers` array, the
# twenty-seven-argument constructor, `From_Name`, `One_Time`, `Init`, the two
# creation routines, `Occupy_List`, `Who_Can_Build_Me` and `Full_Name`, plus
# the flattened `AbstractTypeClass`/`ObjectTypeClass`/`TechnoTypeClass` bases,
# the ten enumerations, the `Weapons` table, the recorder `InfantryClass` /
# `HouseClass` / `BuildingClass`, `Map`, the name-token
# `MixFileClass::Retrieve`, `_makepath`, `sprintf`, `stricmp` and `Theaters`.
#
# `tools/prepare_idata_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `idata.h`, the twenty shipped entries, the
# extraction compiling to 0 errors, and a probe over every pinned enumeration,
# layout boundary, table entry, constructor write, `One_Time` token and
# creation record.
#
# `tools/patch_idata_td_output.py` is the second post-step and asserts the
# shape and every shipped constant, then restores the flattened base prefix and
# the base constructor calls the translation dropped.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_idata_td.py" cpp/extracted/idata_td
find "$root/cpp/extracted/idata_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/idata_td
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/idata_td", "file": "idata.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","idata.cpp","-o","idata.o"]},
 {"directory": "$root/cpp/extracted/idata_td", "file": "idatastub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","idatastub.cpp","-o","idatastub.o"]}]
JSON
rm -f idata.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o idata.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/idata_td/idata.raw.rs /tmp/cnc_idata.1.rs
python3 tools/patch_idata_td_output.py /tmp/cnc_idata.1.rs /tmp/cnc_idata.2.rs
cp /tmp/cnc_idata.2.rs rust/cnc_idata_td/src/generated.rs
cp cpp/extracted/idata_td/idata.raw.rs rust/cnc_idata_td/generated/idata_td.raw.rs
rm -f cpp/extracted/idata_td/compile_commands.json cpp/extracted/idata_td/idata.raw.rs cpp/extracted/idata_td/idata.o cpp/extracted/idata_td/idatastub.o
echo "done"
