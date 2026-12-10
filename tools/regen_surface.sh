#!/usr/bin/env bash
# Re-translate cpp/extracted/surface (the Red Alert Surface class).
#
# `SURFACE.CPP` is compiled out in the shipped build (`#if (0)//PG` wraps the
# whole file; 0 own live lines). The pre-pass resurrects the body verbatim --
# dropping the guard, routing the includes at the extraction header, and
# repairing the one out-of-scope `width` the shipped loop copies -- against
# stub `Buffer` / `Rect` classes carrying the shipped bodies.
#
# Stages, verbatim:
#   prepare -> compile_commands.json -> rm raw -> cpp2rust -> normalize -> patch
#   -> copy both files -> cleanup
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_surface.py" cpp/extracted/surface

cd cpp/extracted/surface
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/surface", "file": "surface.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","surface.cpp","-o","surface.o"]}]
JSON2
rm -f surface.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o surface.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/surface/surface.raw.rs /tmp/cnc_surface.1.rs
python3 tools/patch_surface_output.py /tmp/cnc_surface.1.rs /tmp/cnc_surface.2.rs
mkdir -p rust/cnc_surface/generated
cp /tmp/cnc_surface.2.rs rust/cnc_surface/src/generated.rs
cp cpp/extracted/surface/surface.raw.rs rust/cnc_surface/generated/surface.raw.rs
rm -f cpp/extracted/surface/compile_commands.json cpp/extracted/surface/surface.raw.rs cpp/extracted/surface/surface.o
echo "done"
