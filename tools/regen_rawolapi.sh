#!/usr/bin/env bash
# Re-translate cpp/extracted/rawolapi (Red Alert's rawolapi unit).
#
# RAWOLAPI.CPP wraps its whole body in `#ifdef WOLAPI_INTEGRATION`
# (RAWOLAPI.CPP:16-2099) and RAWOLAPI.H carries the matching guard (line 16 to line 337),
# so the measured live unit is 0 own live lines with an empty class set:
# no function, no global, no type. The translation is only the init marker.
#
# tools/prepare_rawolapi.py runs first and asserts the extraction is still
# prepared: the header routed at rawolapistub.h, the single
# `#ifdef WOLAPI_INTEGRATION` guard in both files, the empty closure, and
# 0 compile errors.
#
# tools/patch_rawolapi_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_rawolapi.py" cpp/extracted/rawolapi

cd cpp/extracted/rawolapi
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/rawolapi", "file": "rawolapi.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","rawolapi.cpp","-o","rawolapi.o"]}]
JSON2
rm -f rawolapi.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o rawolapi.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/rawolapi/rawolapi.raw.rs /tmp/cnc_rawolapi.1.rs
python3 tools/patch_rawolapi_output.py /tmp/cnc_rawolapi.1.rs /tmp/cnc_rawolapi.2.rs
cp /tmp/cnc_rawolapi.2.rs rust/cnc_rawolapi/src/generated.rs
mkdir -p rust/cnc_rawolapi/generated
cp cpp/extracted/rawolapi/rawolapi.raw.rs rust/cnc_rawolapi/generated/rawolapi.raw.rs
rm -f cpp/extracted/rawolapi/compile_commands.json cpp/extracted/rawolapi/rawolapi.raw.rs cpp/extracted/rawolapi/rawolapi.o
echo "done"
