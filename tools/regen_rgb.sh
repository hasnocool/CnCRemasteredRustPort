#!/usr/bin/env bash
# Re-translate cpp/extracted/rgb with cpp2rust and regenerate the checked-in
# Rust sources.
#
# The extraction is already prepared:
#   * palettec.h in cpp/extracted/rgb carries an inlined
#     PaletteClass::operator== (its real palettec.cpp needs function.h and
#     DirectDraw, which are outside this slice).
#   * tools/patch_rgb_output.py drops RGBClass::Set, which writes a global owned
#     by palette.cpp.
#
# Requires: clang, cpp2rust (override with CPP2RUST=/path/to/cpp2rust),
# cargo/rustfmt.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

# cpp2rust shells out to rustfmt; make sure cargo's bin dir is on PATH.
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
if [[ ! -x "$cpp2rust" ]]; then
  echo "cpp2rust not found at $cpp2rust (set CPP2RUST=...)" >&2
  exit 1
fi

echo "==> writing compile_commands.json"
cd cpp/extracted/rgb
python3 - <<'PY'
import json, os
args = [
    "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
    "-DTRUE_FALSE_DEFINED", "-DWIN32", "-DNDEBUG", "-D_WINDOWS",
    "-D_USRDLL", "-DREDALERT_EXPORTS", "-I.",
    "-isystem", "/home/hyperion/Projects/CnCRemasteredRustMigration/cpp/win32shim",
    "-c", "rgb.cpp", "-o", "rgb.o",
]
json.dump(
    [{"directory": os.getcwd(), "file": "rgb.cpp", "arguments": args}],
    open("compile_commands.json", "w"),
    indent=1,
)
PY

echo "==> translating"
rm -f rgb.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o rgb.raw.rs
cd "$root"

echo "==> normalising"
python3 tools/normalize_cpp2rust.py cpp/extracted/rgb/rgb.raw.rs /tmp/cnc_rgb.norm.rs

echo "==> applying semantic fixes"
python3 tools/patch_rgb_output.py /tmp/cnc_rgb.norm.rs rust/cnc_rgb/src/generated.rs

echo "==> archiving raw output"
cp cpp/extracted/rgb/rgb.raw.rs rust/cnc_rgb/generated/rgb.raw.rs

rm -f cpp/extracted/rgb/compile_commands.json cpp/extracted/rgb/rgb.raw.rs
echo "done"