#!/usr/bin/env bash
# Re-translate cpp/extracted/tdata (`TerrainTypeClass`, Red Alert).
#
# Closure: tdata.cpp, its tdata.h, and the two stub files -- the thirty-five
# static table entries, the `Pointers` array, the eighteen-argument
# constructor, `Init`, `From_Name`, the two creation routines, `Occupy_List`
# and `Overlap_List`, plus the flattened `AbstractTypeClass`/
# `ObjectTypeClass` bases, the four enumerations, the shipped theater table,
# the name-token `MixFileClass::Retrieve`, the `Get_Radar_Icon` recorder, the
# recorder `TerrainClass`, `XYP_COORD`, `_makepath` and `stricmp`.
#
# `tools/prepare_tdata.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `tdata.h`, the thirty-five shipped entries,
# the extraction compiling to 0 errors, and a probe over every pinned
# enumeration, layout boundary, table entry, constructor write, offset list,
# `Init` token, radar request and creation record.
#
# `tools/patch_tdata_output.py` is the second post-step and asserts the
# shape and every shipped constant, then restores the flattened base prefix and
# the base constructor calls the translation dropped.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_tdata.py" cpp/extracted/tdata

cd cpp/extracted/tdata
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/tdata", "file": "tdata.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","tdata.cpp","-o","tdata.o"]},
 {"directory": "$root/cpp/extracted/tdata", "file": "tdatastub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","tdatastub.cpp","-o","tdatastub.o"]}]
JSON
rm -f tdata.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o tdata.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/tdata/tdata.raw.rs /tmp/cnc_tdata.1.rs
python3 tools/patch_tdata_output.py /tmp/cnc_tdata.1.rs /tmp/cnc_tdata.2.rs
cp /tmp/cnc_tdata.2.rs rust/cnc_tdata/src/generated.rs
cp cpp/extracted/tdata/tdata.raw.rs rust/cnc_tdata/generated/tdata.raw.rs
rm -f cpp/extracted/tdata/compile_commands.json cpp/extracted/tdata/tdata.raw.rs cpp/extracted/tdata/tdata.o cpp/extracted/tdata/tdatastub.o
echo "done"
