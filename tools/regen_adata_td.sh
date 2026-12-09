#!/usr/bin/env bash
# Re-translate cpp/extracted/adata_td (`AnimTypeClass`, Tiberian Dawn).
#
# Closure: adata.cpp, its adata.h, and the two stub files -- the unit's 85 live
# static table entries, the `Pointers` array, the twenty-four-argument
# constructor and `One_Time`, plus the flattened `AbstractTypeClass` /
# `ObjectTypeClass` bases, the five enumerations, the de-virtualised
# `RawFileClass` / `FileClass`, the name-token `MixFileClass::Retrieve` and the
# shipped `Load_Alloc_Data` body in `adatastub.cpp`.
#
# `tools/prepare_adata_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `adata.h`, the enum-increment pre-transform,
# the 101 shipped declarations (85 live entries), the extraction compiling to
# 0 errors, and a probe over every pinned enumeration, layout boundary, table
# entry, fresh construction and `One_Time` image token.
#
# `tools/patch_adata_td_output.py` is the second post-step and asserts the
# shape and every shipped constant, then restores the flattened base prefix and
# the base constructor calls the translation dropped.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_adata_td.py" cpp/extracted/adata_td

cd cpp/extracted/adata_td
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/adata_td", "file": "adata.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","adata.cpp","-o","adata.o"]},
 {"directory": "$root/cpp/extracted/adata_td", "file": "adatastub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","adatastub.cpp","-o","adatastub.o"]}]
JSON
rm -f adata.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o adata.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/adata_td/adata.raw.rs /tmp/cnc_adata_td.1.rs
python3 tools/patch_adata_td_output.py /tmp/cnc_adata_td.1.rs /tmp/cnc_adata_td.2.rs
cp /tmp/cnc_adata_td.2.rs rust/cnc_adata_td/src/generated.rs
cp cpp/extracted/adata_td/adata.raw.rs rust/cnc_adata_td/generated/adata_td.raw.rs
rm -f cpp/extracted/adata_td/compile_commands.json cpp/extracted/adata_td/adata.raw.rs cpp/extracted/adata_td/adata.o cpp/extracted/adata_td/adatastub.o
echo "done"
