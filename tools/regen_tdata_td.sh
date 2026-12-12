#!/usr/bin/env bash
# Re-translate cpp/extracted/tdata_td (`TerrainTypeClass`, Tiberian Dawn).
#
# Closure: tdata.cpp, its tdata.h, and the two stub files -- the thirty-two
# static table entries, the `Pointers` array, the eighteen-argument
# constructor, `Init`, `From_Name`, the two creation routines, `Occupy_List`
# and `Overlap_List`, plus the flattened `AbstractTypeClass`/
# `ObjectTypeClass` bases, the four enumerations, the shipped theater table,
# the name-token `MixFileClass::Retrieve`, the `Get_Radar_Icon` recorder, the
# recorder `TerrainClass`, `XYP_COORD`, `_makepath` and `stricmp`.
#
# `tools/prepare_tdata_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `tdata.h`, the thirty-two shipped entries,
# the extraction compiling to 0 errors, and a probe over every pinned
# enumeration, layout boundary, table entry, constructor write, offset list,
# `Init` token, radar request and creation record.
#
# `tools/patch_tdata_td_output.py` is the second post-step and asserts the
# shape and every shipped constant, then restores the flattened base prefix and
# the base constructor calls the translation dropped.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_tdata_td.py" cpp/extracted/tdata_td
find "$root/cpp/extracted/tdata_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/tdata_td
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/tdata_td", "file": "tdata.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","tdata.cpp","-o","tdata.o"]},
 {"directory": "$root/cpp/extracted/tdata_td", "file": "tdatastub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","tdatastub.cpp","-o","tdatastub.o"]}]
JSON
rm -f tdata.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o tdata.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/tdata_td/tdata.raw.rs /tmp/cnc_tdata_td.1.rs
python3 tools/patch_tdata_td_output.py /tmp/cnc_tdata_td.1.rs /tmp/cnc_tdata_td.2.rs
cp /tmp/cnc_tdata_td.2.rs rust/cnc_tdata_td/src/generated.rs
cp cpp/extracted/tdata_td/tdata.raw.rs rust/cnc_tdata_td/generated/tdata_td.raw.rs
rm -f cpp/extracted/tdata_td/compile_commands.json cpp/extracted/tdata_td/tdata.raw.rs cpp/extracted/tdata_td/tdata.o cpp/extracted/tdata_td/tdatastub.o
echo "done"
