#!/usr/bin/env bash
# Re-translate cpp/extracted/bigcheck (Red Alert's bigcheck unit).
#
# BIGCHECK.CPP wraps its whole body in `#ifdef WOLAPI_INTEGRATION`
# (BIGCHECK.CPP:19-81) and BIGCHECK.H carries the matching guard (line 19),
# so the measured live unit is 0 own live lines with an empty class set:
# no function, no global, no type. The translation is only the init marker.
#
# tools/prepare_bigcheck.py runs first and asserts the extraction is still
# prepared: the header routed at bigcheckstub.h, the single
# `#ifdef WOLAPI_INTEGRATION` guard in both files, the empty closure, and
# 0 compile errors.
#
# tools/patch_bigcheck_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_bigcheck.py" cpp/extracted/bigcheck

cd cpp/extracted/bigcheck
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/bigcheck", "file": "bigcheck.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","bigcheck.cpp","-o","bigcheck.o"]}]
JSON2
rm -f bigcheck.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o bigcheck.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/bigcheck/bigcheck.raw.rs /tmp/cnc_bigcheck.1.rs
python3 tools/patch_bigcheck_output.py /tmp/cnc_bigcheck.1.rs /tmp/cnc_bigcheck.2.rs
cp /tmp/cnc_bigcheck.2.rs rust/cnc_bigcheck/src/generated.rs
mkdir -p rust/cnc_bigcheck/generated
cp cpp/extracted/bigcheck/bigcheck.raw.rs rust/cnc_bigcheck/generated/bigcheck.raw.rs
rm -f cpp/extracted/bigcheck/compile_commands.json cpp/extracted/bigcheck/bigcheck.raw.rs cpp/extracted/bigcheck/bigcheck.o
echo "done"
