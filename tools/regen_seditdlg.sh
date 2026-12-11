#!/usr/bin/env bash
# Re-translate cpp/extracted/seditdlg (Red Alert's seditdlg unit).
#
# SEDITDLG.CPP wraps its whole body in `#ifdef WOLAPI_INTEGRATION`
# (SEDITDLG.CPP:16-383) and SEDITDLG.H carries the matching guard (line 16 to line 53),
# so the measured live unit is 0 own live lines with an empty class set:
# no function, no global, no type. The translation is only the init marker.
#
# tools/prepare_seditdlg.py runs first and asserts the extraction is still
# prepared: the header routed at seditdlgstub.h, the single
# `#ifdef WOLAPI_INTEGRATION` guard in both files, the empty closure, and
# 0 compile errors.
#
# tools/patch_seditdlg_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_seditdlg.py" cpp/extracted/seditdlg

cd cpp/extracted/seditdlg
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/seditdlg", "file": "seditdlg.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","seditdlg.cpp","-o","seditdlg.o"]}]
JSON2
rm -f seditdlg.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o seditdlg.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/seditdlg/seditdlg.raw.rs /tmp/cnc_seditdlg.1.rs
python3 tools/patch_seditdlg_output.py /tmp/cnc_seditdlg.1.rs /tmp/cnc_seditdlg.2.rs
cp /tmp/cnc_seditdlg.2.rs rust/cnc_seditdlg/src/generated.rs
mkdir -p rust/cnc_seditdlg/generated
cp cpp/extracted/seditdlg/seditdlg.raw.rs rust/cnc_seditdlg/generated/seditdlg.raw.rs
rm -f cpp/extracted/seditdlg/compile_commands.json cpp/extracted/seditdlg/seditdlg.raw.rs cpp/extracted/seditdlg/seditdlg.o
echo "done"
