#!/usr/bin/env bash
# Re-translate cpp/extracted/udata (`UnitTypeClass`, Red Alert).
#
# Closure: udata.cpp, its udata.h, and the two stub files -- the fourteen
# static table entries, the `Pointers` array, the eighteen-argument
# constructor, `Init`, `From_Name`, the two creation routines, `Occupy_List`
# and `Overlap_List`, plus the flattened `AbstractTypeClass`/
# `ObjectTypeClass` bases, the four enumerations, the shipped theater table,
# the name-token `MixFileClass::Retrieve`, the `Get_Radar_Icon` recorder, the
# recorder `TerrainClass`, `XYP_COORD`, `_makepath` and `stricmp`.
#
# `tools/prepare_udata.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `udata.h`, the fourteen shipped entries,
# the extraction compiling to 0 errors, and a probe over every pinned
# enumeration, layout boundary, table entry, constructor write, offset list,
# `Init` token, radar request and creation record.
#
# `tools/patch_udata_output.py` is the second post-step and asserts the
# shape and every shipped constant, then restores the flattened base prefix and
# the base constructor calls the translation dropped.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_udata.py" cpp/extracted/udata

cd cpp/extracted/udata
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/udata", "file": "udata.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","udata.cpp","-o","udata.o"]},
 {"directory": "$root/cpp/extracted/udata", "file": "udatastub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","udatastub.cpp","-o","udatastub.o"]}]
JSON
rm -f udata.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o udata.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/udata/udata.raw.rs /tmp/cnc_udata.1.rs
python3 tools/patch_udata_output.py /tmp/cnc_udata.1.rs /tmp/cnc_udata.2.rs
cp /tmp/cnc_udata.2.rs rust/cnc_udata/src/generated.rs
cp cpp/extracted/udata/udata.raw.rs rust/cnc_udata/generated/udata.raw.rs
rm -f cpp/extracted/udata/compile_commands.json cpp/extracted/udata/udata.raw.rs cpp/extracted/udata/udata.o cpp/extracted/udata/udatastub.o
echo "done"
