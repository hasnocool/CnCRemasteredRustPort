#!/usr/bin/env bash
# Re-translate cpp/extracted/mpmgrw (Red Alert's mpmgrw unit).
#
# MPMGRW.CPP is wrapped whole in `#if (0)` (MPMGRW.CPP:16-297); MPMGRW.H
# declares MPlayerManClass but no definition is live, so the measured live unit is 0 own live lines
# with an empty class set: no function, no global, no type. The translation
# is only the init marker.
#
# tools/prepare_mpmgrw.py runs first and asserts the extraction is still
# prepared: the header routed at mpmgrwstub.h, the single `#if (0)` guard in
# mpmgrw.cpp, the empty closure, and 0 compile errors.
#
# tools/patch_mpmgrw_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_mpmgrw.py" cpp/extracted/mpmgrw

cd cpp/extracted/mpmgrw
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/mpmgrw", "file": "mpmgrw.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","mpmgrw.cpp","-o","mpmgrw.o"]}]
JSON2
rm -f mpmgrw.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o mpmgrw.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/mpmgrw/mpmgrw.raw.rs /tmp/cnc_mpmgrw.1.rs
python3 tools/patch_mpmgrw_output.py /tmp/cnc_mpmgrw.1.rs /tmp/cnc_mpmgrw.2.rs
cp /tmp/cnc_mpmgrw.2.rs rust/cnc_mpmgrw/src/generated.rs
mkdir -p rust/cnc_mpmgrw/generated
cp cpp/extracted/mpmgrw/mpmgrw.raw.rs rust/cnc_mpmgrw/generated/mpmgrw.raw.rs
rm -f cpp/extracted/mpmgrw/compile_commands.json cpp/extracted/mpmgrw/mpmgrw.raw.rs cpp/extracted/mpmgrw/mpmgrw.o
echo "done"