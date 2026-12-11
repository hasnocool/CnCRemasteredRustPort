#!/usr/bin/env bash
# Re-translate cpp/extracted/dibutil (Red Alert's DIB utility unit).
#
# DIBUTIL.CPP is wrapped whole in `#if (0)` (DIBUTIL.CPP:57-1313), so the
# measured live unit is 0 own live lines with an empty class set: no
# function, no global, no type. The translation is only the init marker.
#
# tools/prepare_dibutil.py runs first and asserts the extraction is still
# prepared: the header routed at dibutilstub.h, the single `#if (0)` guard
# in dibutil.cpp, the empty closure, and 0 compile errors.
#
# tools/patch_dibutil_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_dibutil.py" cpp/extracted/dibutil

cd cpp/extracted/dibutil
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/dibutil", "file": "dibutil.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","dibutil.cpp","-o","dibutil.o"]}]
JSON2
rm -f dibutil.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o dibutil.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/dibutil/dibutil.raw.rs /tmp/cnc_dibutil.1.rs
python3 tools/patch_dibutil_output.py /tmp/cnc_dibutil.1.rs /tmp/cnc_dibutil.2.rs
cp /tmp/cnc_dibutil.2.rs rust/cnc_dibutil/src/generated.rs
mkdir -p rust/cnc_dibutil/generated
cp cpp/extracted/dibutil/dibutil.raw.rs rust/cnc_dibutil/generated/dibutil.raw.rs
rm -f cpp/extracted/dibutil/compile_commands.json cpp/extracted/dibutil/dibutil.raw.rs cpp/extracted/dibutil/dibutil.o
echo "done"
