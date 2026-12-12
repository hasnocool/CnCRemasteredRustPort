#!/usr/bin/env bash
# Re-translate cpp/extracted/udata_td (`UnitTypeClass`, Tiberian Dawn).
#
# Closure: udata.cpp, its udata.h, and the two stub files -- the twenty-two
# live static table entries, the `Pointers` array, the forty-eight-argument
# constructor, `Occupy_List`, `From_Name`, `One_Time`, the theater `Init`, the
# two creation routines, `Who_Can_Build_Me`, `As_Reference`, `Dimensions`,
# `Repair_Cost`, `Repair_Step` and `Max_Pips`, plus the flattened
# `AbstractTypeClass`/`ObjectTypeClass`/`TechnoTypeClass` bases, the twelve
# enumerations, the shipped `Weapons` table, the name-token
# `MixFileClass::Retrieve`, the theater table, the recorder `UnitClass` and the
# `Buildings` heap.
#
# `tools/prepare_udata_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `udata.h`, the twenty-two live entries, the
# extraction compiling to 0 errors, and a probe over every pinned enumeration,
# layout boundary, table entry, constructor write, shape token, theater token,
# creation record and `Who_Can_Build_Me` answer.
#
# `tools/patch_udata_td_output.py` is the second post-step and asserts the
# shape and every shipped constant, then restores the flattened base prefix and
# the base constructor calls the translation dropped.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_udata_td.py" cpp/extracted/udata_td
find "$root/cpp/extracted/udata_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/udata_td
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/udata_td", "file": "udata.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","udata.cpp","-o","udata.o"]},
 {"directory": "$root/cpp/extracted/udata_td", "file": "udatastub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","udatastub.cpp","-o","udatastub.o"]}]
JSON
rm -f udata_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o udata_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/udata_td/udata_td.raw.rs /tmp/cnc_udata_td.1.rs
python3 tools/patch_udata_td_output.py /tmp/cnc_udata_td.1.rs /tmp/cnc_udata_td.2.rs
cp /tmp/cnc_udata_td.2.rs rust/cnc_udata_td/src/generated.rs
cp cpp/extracted/udata_td/udata_td.raw.rs rust/cnc_udata_td/generated/udata_td.raw.rs
rm -f cpp/extracted/udata_td/compile_commands.json cpp/extracted/udata_td/udata_td.raw.rs cpp/extracted/udata_td/udata.o cpp/extracted/udata_td/udatastub.o
echo "done"
