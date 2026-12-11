#!/usr/bin/env bash
# Re-translate cpp/extracted/wolapiob (Red Alert's wolapiob unit).
#
# WOLAPIOB.CPP wraps its whole body in `#ifdef WOLAPI_INTEGRATION`
# (WOLAPIOB.CPP:16-3432) and WOLAPIOB.H carries the matching guard (line 16),
# so the measured live unit is 0 own live lines with an empty class set:
# no function, no global, no type. The translation is only the init marker.
#
# tools/prepare_wolapiob.py runs first and asserts the extraction is still
# prepared: the header routed at wolapiobstub.h, the single
# `#ifdef WOLAPI_INTEGRATION` guard in both files, the empty closure, and
# 0 compile errors.
#
# tools/patch_wolapiob_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_wolapiob.py" cpp/extracted/wolapiob

cd cpp/extracted/wolapiob
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/wolapiob", "file": "wolapiob.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","wolapiob.cpp","-o","wolapiob.o"]}]
JSON2
rm -f wolapiob.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o wolapiob.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/wolapiob/wolapiob.raw.rs /tmp/cnc_wolapiob.1.rs
python3 tools/patch_wolapiob_output.py /tmp/cnc_wolapiob.1.rs /tmp/cnc_wolapiob.2.rs
cp /tmp/cnc_wolapiob.2.rs rust/cnc_wolapiob/src/generated.rs
mkdir -p rust/cnc_wolapiob/generated
cp cpp/extracted/wolapiob/wolapiob.raw.rs rust/cnc_wolapiob/generated/wolapiob.raw.rs
rm -f cpp/extracted/wolapiob/compile_commands.json cpp/extracted/wolapiob/wolapiob.raw.rs cpp/extracted/wolapiob/wolapiob.o
echo "done"
