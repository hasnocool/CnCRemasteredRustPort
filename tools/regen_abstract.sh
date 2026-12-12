#!/usr/bin/env bash
# Re-translate cpp/extracted/abstract (`AbstractClass`/`AbstractTypeClass`,
# the Red Alert copy). Closure: abstract.cpp, its abstract.h, and
# abstractstub.h/abstractstub.cpp -- the de-virtualised building radius, the
# target fixture register and the shipped `Distance` body.
#
# `tools/prepare_abstract.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the module header, both TUs compiling to 0
# errors, every closure name reached, and the shipped constants pinned
# (RTTI_UNITTYPE 29, MOVE_OK 0, DIR_MAX 255, BSIZE_COUNT 9, HOUSE_MULTI8 19,
# the 0xFFFFF ownable union, the 32-bit COORDINATE/TARGET and 16-bit CELL).
#
# `tools/patch_abstract_output.py` is the second post-step and asserts the
# shape, the shipped building tables, the radius arithmetic, the two strncpy
# sites and the distance arithmetic. The six inline virtuals are emitted by
# cpp2rust itself: prepare moves their bodies out-of-line into abstract.cpp
# (`tools/inline_virtuals.py`) and writes hierarchy.json for the normaliser.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_abstract.py" cpp/extracted/abstract

cd cpp/extracted/abstract
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/abstract", "file": "abstract.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","abstract.cpp","-o","abstract.o"]},
 {"directory": "$root/cpp/extracted/abstract", "file": "abstractstub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","abstractstub.cpp","-o","abstractstub.o"]}]
JSON
rm -f abstract.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o abstract.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/abstract/abstract.raw.rs /tmp/cnc_abstract.1.rs --hierarchy cpp/extracted/abstract/hierarchy.json
python3 tools/patch_abstract_output.py /tmp/cnc_abstract.1.rs /tmp/cnc_abstract.2.rs
cp /tmp/cnc_abstract.2.rs rust/cnc_abstract/src/generated.rs
mkdir -p rust/cnc_abstract/generated
cp cpp/extracted/abstract/abstract.raw.rs rust/cnc_abstract/generated/abstract.raw.rs
rm -f cpp/extracted/abstract/compile_commands.json cpp/extracted/abstract/abstract.raw.rs cpp/extracted/abstract/abstract.o cpp/extracted/abstract/abstractstub.o
echo "done"
