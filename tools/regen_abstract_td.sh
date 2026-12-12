#!/usr/bin/env bash
# Re-translate cpp/extracted/abstract_td (`AbstractClass`/`AbstractTypeClass`,
# the Tiberian Dawn copy). Closure: abstract.cpp, its abstract.h, and
# abstractstub.h/abstractstub.cpp -- the de-virtualised building radius, the
# target fixture register, the shipped `Distance` fallback and the shutdown hook.
#
# `tools/prepare_abstract_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the module header, `delete this` replaced by
# the closure hook, the raw vtable read/restore pinned to 32 bits, both TUs
# compiling to 0 errors, every closure name reached, and the shipped constants
# pinned (RTTI_ABSTRACTTYPE 10, MOVE_OK 0, DIR_MAX 254, BSIZE_COUNT 9, the
# 32-bit COORDINATE and 16-bit CELL/TARGET).
#
# `tools/patch_abstract_td_output.py` is the second post-step and asserts the
# shape, the shipped building tables, the radius arithmetic, the two strncpy
# sites and the first-word restore. The five inline virtuals are emitted by
# cpp2rust itself: prepare moves their bodies out-of-line into abstract.cpp
# (`tools/inline_virtuals.py`) and writes hierarchy.json for the normaliser.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_abstract_td.py" cpp/extracted/abstract_td
find "$root/cpp/extracted/abstract_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/abstract_td
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/abstract_td", "file": "abstract.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","abstract.cpp","-o","abstract.o"]},
 {"directory": "$root/cpp/extracted/abstract_td", "file": "abstractstub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","abstractstub.cpp","-o","abstractstub.o"]}]
JSON
rm -f abstract.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o abstract.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/abstract_td/abstract.raw.rs /tmp/cnc_abstract_td.1.rs --hierarchy cpp/extracted/abstract_td/hierarchy.json
python3 tools/patch_abstract_td_output.py /tmp/cnc_abstract_td.1.rs /tmp/cnc_abstract_td.2.rs
cp /tmp/cnc_abstract_td.2.rs rust/cnc_abstract_td/src/generated.rs
mkdir -p rust/cnc_abstract_td/generated
cp cpp/extracted/abstract_td/abstract.raw.rs rust/cnc_abstract_td/generated/abstract.raw.rs
rm -f cpp/extracted/abstract_td/compile_commands.json cpp/extracted/abstract_td/abstract.raw.rs cpp/extracted/abstract_td/abstract.o cpp/extracted/abstract_td/abstractstub.o
echo "done"
