#!/usr/bin/env bash
# Re-translate cpp/extracted/hsv with cpp2rust and regenerate the checked-in
# Rust sources.
#
# Extraction notes (these are already applied to the files in the repo):
#   * The closure carries a second copy of rgb.cpp, because `operator RGBClass()`
#     is defined there and only declared in hsv.h. That copy is stored with
#     `RGBClass::Set` already removed.
#   * palettec.h carries an inlined `PaletteClass::operator==` (the real
#     palettec.cpp needs function.h and DirectDraw).
#   * tools/patch_hsv_output.py drops `HSVClass::Set`, which is nothing but the
#     conversion plus a write to the palette global.
#   * The crate needs field accessors on the generated RGBClass; this script
#     adds them after normalising so a re-translation stays reproducible.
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

echo "==> writing compile_commands.json (two translation units)"
cd cpp/extracted/hsv
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DWIN32", "-DNDEBUG", "-D_WINDOWS",
        "-D_USRDLL", "-DREDALERT_EXPORTS", "-I.",
        "-isystem",
        "/home/hyperion/Projects/CnCRemasteredRustMigration/cpp/win32shim",
        "-c", file, "-o", file + ".o",
    ]

files = ["hsv.cpp", "rgb.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"),
    indent=1,
)
PY

echo "==> translating"
rm -f hsv.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o hsv.raw.rs
cd "$root"

echo "==> normalising"
python3 tools/normalize_cpp2rust.py cpp/extracted/hsv/hsv.raw.rs /tmp/cnc_hsv.norm.rs

echo "==> applying semantic fixes"
python3 tools/patch_hsv_output.py /tmp/cnc_hsv.norm.rs rust/cnc_hsv/src/generated.rs

echo "==> adding field accessors"
python3 - <<'PY'
import pathlib

p = pathlib.Path("rust/cnc_hsv/src/generated.rs")
text = p.read_text()
if "pub fn red" not in text:
    accessors = """impl RGBClass {
    pub fn red(&self) -> u8 { self.Red }
    pub fn green(&self) -> u8 { self.Green }
    pub fn blue(&self) -> u8 { self.Blue }
}

"""
    marker = "\nimpl RGBClass {\n"
    assert marker in text, "no insertion point"
    text = text.replace(marker, "\n" + accessors + "impl RGBClass {\n", 1)
    p.write_text(text)
    print("accessors added")
PY

echo "==> archiving raw output"
cp cpp/extracted/hsv/hsv.raw.rs rust/cnc_hsv/generated/hsv.raw.rs

rm -f cpp/extracted/hsv/compile_commands.json cpp/extracted/hsv/hsv.raw.rs
echo "done"