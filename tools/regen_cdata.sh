#!/usr/bin/env bash
# Re-translate cpp/extracted/cdata (`TemplateTypeClass`, Red Alert).
#
# Closure: cdata.cpp, its cdata.h, and the two stub files -- the 402 static
# table entries, the fixed-heap `Init_Heap`/`_Watcom_Ugh_Hack` construction,
# the four-argument constructor, `From_Name`, `Land_Type`, `Occupy_List`,
# `Init`, `Coord_Fixup`, the two creation routines and the empty `One_Time`,
# plus the flattened `AbstractTypeClass` / `ObjectTypeClass` bases, the six
# enumerations, the theater suffix table, the name-token
# `MixFileClass::Retrieve`/`MFCD::Retrieve`, the deterministic icon set queries
# and the fixed heap.
#
# `tools/prepare_cdata.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `cdata.h`, the two enum loops rewritten, the
# 402 shipped entries, both TUs compiling to 0 errors, and a probe over the
# pinned enumerations, layout, heap, table entries, `From_Name`, `Init` tokens,
# occupy list, `Land_Type`, `Coord_Fixup` and creation records.
#
# `tools/patch_cdata_output.py` is the second post-step and asserts the shape
# and every shipped constant, then restores the flattened base prefixes, the
# base constructor calls, the fixed-heap allocations and the base casts.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_cdata.py" cpp/extracted/cdata

cd cpp/extracted/cdata
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/cdata", "file": "cdata.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","cdata.cpp","-o","cdata.o"]},
 {"directory": "$root/cpp/extracted/cdata", "file": "cdatastub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","cdatastub.cpp","-o","cdatastub.o"]}]
JSON
rm -f cdata.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o cdata.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/cdata/cdata.raw.rs /tmp/cnc_cdata.1.rs
python3 tools/patch_cdata_output.py /tmp/cnc_cdata.1.rs /tmp/cnc_cdata.2.rs
cp /tmp/cnc_cdata.2.rs rust/cnc_cdata/src/generated.rs
cp cpp/extracted/cdata/cdata.raw.rs rust/cnc_cdata/generated/cdata.raw.rs
rm -f cpp/extracted/cdata/compile_commands.json cpp/extracted/cdata/cdata.raw.rs cpp/extracted/cdata/cdata.o cpp/extracted/cdata/cdatastub.o
echo "done"
