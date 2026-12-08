#!/usr/bin/env bash
# Re-translate cpp/extracted/straw with cpp2rust. STRAW.CPP is the composition
# base class: no inheritance of its own, no includes beyond its own header, so
# no pre-pass is needed.
#
# The crate's wrapper calls the generated methods, which are private to the
# generated module, through two thin shims. Those are re-added here after
# normalising so a re-translation stays reproducible.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
if [[ ! -x "$cpp2rust" ]]; then
  echo "cpp2rust not found at $cpp2rust (set CPP2RUST=...)" >&2
  exit 1
fi

echo "==> writing compile_commands.json"
cd cpp/extracted/straw
python3 - <<'PY'
import json, os
args = [
    "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
    "-DTRUE_FALSE_DEFINED", "-I.", "-c", "straw.cpp", "-o", "straw.o",
]
json.dump(
    [{"directory": os.getcwd(), "file": "straw.cpp", "arguments": args}],
    open("compile_commands.json", "w"),
    indent=1,
)
PY

echo "==> translating"
rm -f straw.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o straw.raw.rs
cd "$root"

echo "==> normalising"
python3 tools/normalize_cpp2rust.py cpp/extracted/straw/straw.raw.rs rust/cnc_straw/src/generated.rs

echo "==> adding private-method shims"
python3 - <<'PY'
import pathlib

p = pathlib.Path("rust/cnc_straw/src/generated.rs")
t = p.read_text()
if "shim" not in t:
    shim = (
        "\n    // The generated methods are private to this module; the wrapper's"
        " public\n    // API reaches them through these shims.\n"
        "    pub unsafe fn get_from_shim(this: &mut Self, straw: *mut Straw) {\n"
        "        Self::Get_From_3(this, straw)\n    }\n"
        "    pub unsafe fn get_shim(this: &mut Self, source: &mut [u8]) -> i32 {\n"
        "        Self::Get(this, source.as_mut_ptr().cast(), source.len() as i32)\n    }\n"
    )
    marker = "impl Straw {"
    assert marker in t, "insertion point missing"
    t = t.replace(marker, marker + shim, 1)
    p.write_text(t)
    print("shims added")
PY

echo "==> archiving raw output"
cp cpp/extracted/straw/straw.raw.rs rust/cnc_straw/generated/straw.raw.rs

rm -f cpp/extracted/straw/compile_commands.json cpp/extracted/straw/straw.raw.rs
echo "done"