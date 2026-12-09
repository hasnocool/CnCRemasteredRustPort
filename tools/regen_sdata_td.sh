#!/usr/bin/env bash
# Re-translate cpp/extracted/sdata_td (`SmudgeTypeClass`, Tiberian Dawn).
#
# Closure: sdata.cpp, its sdata.h, and the two stub files -- the fifteen static
# table entries, the `Pointers` array, the seven-argument constructor,
# `From_Name`, `Occupy_List`, the theater `Init`, the two creation routines,
# `Draw_It` and the empty `One_Time`, plus the flattened
# `AbstractTypeClass`/`ObjectTypeClass` bases, the four enumerations, the
# shipped theater table, the name-token `MixFileClass::Retrieve`, the recorder
# `SmudgeClass`/`CC_Draw_Shape`, `Cell_Coord`, `_makepath` and `stricmp`.
#
# `tools/prepare_sdata_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `sdata.h`, the fifteen shipped entries, the
# extraction compiling to 0 errors, and a probe over every pinned enumeration,
# layout boundary, table entry, constructor write, `Init` token, draw and
# creation record.
#
# `tools/patch_sdata_td_output.py` is the second post-step and asserts the
# shape and every shipped constant, then restores the flattened base prefix and
# the base constructor calls the translation dropped.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_sdata_td.py" cpp/extracted/sdata_td

cd cpp/extracted/sdata_td
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/sdata_td", "file": "sdata.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","sdata.cpp","-o","sdata.o"]},
 {"directory": "$root/cpp/extracted/sdata_td", "file": "sdatastub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","sdatastub.cpp","-o","sdatastub.o"]}]
JSON
rm -f sdata.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o sdata.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/sdata_td/sdata.raw.rs /tmp/cnc_sdata_td.1.rs
python3 tools/patch_sdata_td_output.py /tmp/cnc_sdata_td.1.rs /tmp/cnc_sdata_td.2.rs
cp /tmp/cnc_sdata_td.2.rs rust/cnc_sdata_td/src/generated.rs
cp cpp/extracted/sdata_td/sdata.raw.rs rust/cnc_sdata_td/generated/sdata_td.raw.rs
rm -f cpp/extracted/sdata_td/compile_commands.json cpp/extracted/sdata_td/sdata.raw.rs cpp/extracted/sdata_td/sdata.o cpp/extracted/sdata_td/sdatastub.o
echo "done"
