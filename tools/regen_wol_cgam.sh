#!/usr/bin/env bash
# Re-translate cpp/extracted/wol_cgam (Red Alert's wol_cgam unit).
#
# WOL_CGAM.CPP wraps its whole body in `#ifdef WOLAPI_INTEGRATION`
# (WOL_CGAM.CPP:16-386) and has no header, so the measured live unit is
# 0 own live lines with an empty class set: no function, no global, no
# type. The translation is only the init marker.
#
# tools/prepare_wol_cgam.py runs first and asserts the extraction is still
# prepared: the cpp routed at wol_cgamstub.h, the single
# `#ifdef WOLAPI_INTEGRATION` guard, the empty closure, and 0 compile errors.
#
# tools/patch_wol_cgam_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_wol_cgam.py" cpp/extracted/wol_cgam

cd cpp/extracted/wol_cgam
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/wol_cgam", "file": "wol_cgam.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","wol_cgam.cpp","-o","wol_cgam.o"]}]
JSON2
rm -f wol_cgam.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o wol_cgam.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/wol_cgam/wol_cgam.raw.rs /tmp/cnc_wol_cgam.1.rs
python3 tools/patch_wol_cgam_output.py /tmp/cnc_wol_cgam.1.rs /tmp/cnc_wol_cgam.2.rs
cp /tmp/cnc_wol_cgam.2.rs rust/cnc_wol_cgam/src/generated.rs
mkdir -p rust/cnc_wol_cgam/generated
cp cpp/extracted/wol_cgam/wol_cgam.raw.rs rust/cnc_wol_cgam/generated/wol_cgam.raw.rs
rm -f cpp/extracted/wol_cgam/compile_commands.json cpp/extracted/wol_cgam/wol_cgam.raw.rs cpp/extracted/wol_cgam/wol_cgam.o
echo "done"
