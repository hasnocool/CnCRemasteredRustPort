#!/usr/bin/env bash
# Re-translate cpp/extracted/vdata (`VesselTypeClass`, Red Alert).
#
# Closure: vdata.cpp, its vdata.h, and the two stub files -- the five static
# table entries, the `Pointers` array, the seven-argument constructor,
# `From_Name`, `Occupy_List`, the theater `Init`, the two creation routines,
# `Draw_It` and the empty `One_Time`, plus the flattened
# `AbstractTypeClass`/`ObjectTypeClass` bases, the four enumerations, the
# shipped theater table, the name-token `MixFileClass::Retrieve`, the recorder
# `SmudgeClass`/`CC_Draw_Shape`, `Cell_Coord`, `_makepath` and `stricmp`.
#
# `tools/prepare_vdata.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `vdata.h`, the five shipped entries, the
# extraction compiling to 0 errors, and a probe over every pinned enumeration,
# layout boundary, table entry, constructor write, `Init` token, draw and
# creation record.
#
# `tools/patch_vdata_output.py` is the second post-step and asserts the
# shape and every shipped constant, then restores the flattened base prefix and
# the base constructor calls the translation dropped.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_vdata.py" cpp/extracted/vdata

cd cpp/extracted/vdata
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/vdata", "file": "vdata.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","vdata.cpp","-o","vdata.o"]},
 {"directory": "$root/cpp/extracted/vdata", "file": "vdatastub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","vdatastub.cpp","-o","vdatastub.o"]}]
JSON
rm -f vdata.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o vdata.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/vdata/vdata.raw.rs /tmp/cnc_vdata.1.rs
python3 tools/patch_vdata_output.py /tmp/cnc_vdata.1.rs /tmp/cnc_vdata.2.rs
cp /tmp/cnc_vdata.2.rs rust/cnc_vdata/src/generated.rs
cp cpp/extracted/vdata/vdata.raw.rs rust/cnc_vdata/generated/vdata.raw.rs
rm -f cpp/extracted/vdata/compile_commands.json cpp/extracted/vdata/vdata.raw.rs cpp/extracted/vdata/vdata.o cpp/extracted/vdata/vdatastub.o
echo "done"
