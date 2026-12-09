#!/usr/bin/env bash
# Re-translate cpp/extracted/warhead (`WarheadTypeClass`, Red Alert).
#
# Closure: warhead.cpp, its warhead.h, and warheadstub.h -- the unit's four
# bodies plus the flattened `ArmorType`/`WarheadType`, `fixed`,
# `TFixedIHeapClass<WarheadTypeClass>` and the four `CCINIClass` readers
# `Read_INI` reaches. One TU; no second translation unit is touched.
#
# `tools/prepare_warhead.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `warhead.h`, the stub inserted, the two
# mechanical pre-transforms (enum increment, `strtok`), the extraction
# compiling to 0 errors, and a probe over every pinned enumeration, boundary
# and ASCII `fixed` spelling.
#
# `tools/patch_warhead_output.py` is the second post-step and asserts the shape
# and every shipped constant, then restores the heap's default constructor
# (the normaliser drops cpp2rust's `DefaultConstructibleUnsafe` impl) and
# removes the residual `libcc2rs::register_static_destructor`.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_warhead.py" cpp/extracted/warhead

cd cpp/extracted/warhead
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/warhead", "file": "warhead.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","warhead.cpp","-o","warhead.o"]}]
JSON
rm -f warhead.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o warhead.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/warhead/warhead.raw.rs /tmp/cnc_warhead.1.rs
python3 tools/patch_warhead_output.py /tmp/cnc_warhead.1.rs /tmp/cnc_warhead.2.rs
cp /tmp/cnc_warhead.2.rs rust/cnc_warhead/src/generated.rs
cp cpp/extracted/warhead/warhead.raw.rs rust/cnc_warhead/generated/warhead.raw.rs
rm -f cpp/extracted/warhead/compile_commands.json cpp/extracted/warhead/warhead.raw.rs cpp/extracted/warhead/warhead.o
echo "done"
