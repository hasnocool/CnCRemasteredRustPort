#!/usr/bin/env bash
# Re-translate cpp/extracted/adata (`AnimTypeClass`, Red Alert).
#
# Closure: adata.cpp, its adata.h, and the two stub files -- the 86 static
# table entries, the twenty-six-argument constructor, the heap operators,
# `Init_Heap`, `One_Time`, `Init`, `Anim_Name` and `As_Reference`, plus the
# flattened `AbstractTypeClass`/`ObjectTypeClass` bases, the five
# enumerations, the bounded `TFixedIHeapClass`, the name-token
# `MFCD::Retrieve`, `_makepath`, `Theaters` and `fixed`.
#
# `tools/prepare_adata.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `adata.h`, the 86 shipped entries, the
# extraction compiling to 0 errors, and a probe over every pinned enumeration,
# layout boundary, table entry, constructor write, `One_Time` token and
# `Init` theatre token.
#
# `tools/patch_adata_output.py` is the second post-step and asserts the shape
# and every shipped constant, then restores the flattened base prefix, the base
# constructor calls and the heap allocations the translation dropped.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_adata.py" cpp/extracted/adata

cd cpp/extracted/adata
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/adata", "file": "adata.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","adata.cpp","-o","adata.o"]},
 {"directory": "$root/cpp/extracted/adata", "file": "adatastub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","adatastub.cpp","-o","adatastub.o"]}]
JSON
rm -f adata.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o adata.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/adata/adata.raw.rs /tmp/cnc_adata.1.rs
python3 tools/patch_adata_output.py /tmp/cnc_adata.1.rs /tmp/cnc_adata.2.rs
cp /tmp/cnc_adata.2.rs rust/cnc_adata/src/generated.rs
cp cpp/extracted/adata/adata.raw.rs rust/cnc_adata/generated/adata.raw.rs
rm -f cpp/extracted/adata/compile_commands.json cpp/extracted/adata/adata.raw.rs cpp/extracted/adata/adata.o cpp/extracted/adata/adatastub.o
echo "done"
