#!/usr/bin/env bash
# Re-translate cpp/extracted/rotbmp (Red Alert's rotate-bitmap unit).
#
# ROTBMP.CPP is wrapped whole in `#if (0)//PG` (ROTBMP.CPP:35-414), and its
# `#include "rotbmp.h"` is inside that guard too, so the measured live unit
# is 0 own live lines with an empty class set: no function, no global, no
# type. The translation is only the init marker.
#
# tools/prepare_rotbmp.py runs first and asserts the extraction is still
# prepared: the header routed at rotbmpstub.h, the single `#if (0)` guard,
# the empty closure, and 0 compile errors.
#
# tools/patch_rotbmp_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_rotbmp.py" cpp/extracted/rotbmp

cd cpp/extracted/rotbmp
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/rotbmp", "file": "rotbmp.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","rotbmp.cpp","-o","rotbmp.o"]}]
JSON2
rm -f rotbmp.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o rotbmp.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/rotbmp/rotbmp.raw.rs /tmp/cnc_rotbmp.1.rs
python3 tools/patch_rotbmp_output.py /tmp/cnc_rotbmp.1.rs /tmp/cnc_rotbmp.2.rs
cp /tmp/cnc_rotbmp.2.rs rust/cnc_rotbmp/src/generated.rs
mkdir -p rust/cnc_rotbmp/generated
cp cpp/extracted/rotbmp/rotbmp.raw.rs rust/cnc_rotbmp/generated/rotbmp.raw.rs
rm -f cpp/extracted/rotbmp/compile_commands.json cpp/extracted/rotbmp/rotbmp.raw.rs cpp/extracted/rotbmp/rotbmp.o
echo "done"