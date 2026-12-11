#!/usr/bin/env bash
# Re-translate cpp/extracted/surface (Red Alert's surface unit).
#
# SURFACE.CPP is wrapped whole in `#if (0)//PG` (SURFACE.CPP:34-160), so
# the measured live unit is 0 own live lines with an empty class set: no
# function, no global, no type. The translation is only the init marker.
#
# tools/prepare_surface.py runs first and asserts the extraction is still
# prepared: the header routed at surfacestub.h, the single `#if (0)` guard
# in surface.cpp, the empty closure, and 0 compile errors.
#
# tools/patch_surface_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_surface.py" cpp/extracted/surface

cd cpp/extracted/surface
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/surface", "file": "surface.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","surface.cpp","-o","surface.o"]}]
JSON2
rm -f surface.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o surface.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/surface/surface.raw.rs /tmp/cnc_surface.1.rs
python3 tools/patch_surface_output.py /tmp/cnc_surface.1.rs /tmp/cnc_surface.2.rs
cp /tmp/cnc_surface.2.rs rust/cnc_surface/src/generated.rs
mkdir -p rust/cnc_surface/generated
cp cpp/extracted/surface/surface.raw.rs rust/cnc_surface/generated/surface.raw.rs
rm -f cpp/extracted/surface/compile_commands.json cpp/extracted/surface/surface.raw.rs cpp/extracted/surface/surface.o
echo "done"
