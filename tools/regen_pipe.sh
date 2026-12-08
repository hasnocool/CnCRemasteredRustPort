#!/usr/bin/env bash
# Re-translate cpp/extracted/pipe with cpp2rust. PIPE.CPP is the write-side twin
# of STRAW.CPP: no inheritance of its own, no includes beyond its own header, so
# no pre-pass is needed.
#
# The crate's wrapper calls the generated methods, which are private to the
# generated module, through three thin shims. Those are re-added here after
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
cd cpp/extracted/pipe
python3 - <<'PY'
import json, os
args = [
    "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
    "-DTRUE_FALSE_DEFINED", "-I.", "-c", "pipe.cpp", "-o", "pipe.o",
]
json.dump(
    [{"directory": os.getcwd(), "file": "pipe.cpp", "arguments": args}],
    open("compile_commands.json", "w"),
    indent=1,
)
PY

echo "==> translating"
rm -f pipe.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o pipe.raw.rs
cd "$root"

echo "==> normalising"
python3 tools/normalize_cpp2rust.py cpp/extracted/pipe/pipe.raw.rs rust/cnc_pipe/src/generated.rs

echo "==> adding private-method shims"
python3 - <<'PY'
import pathlib

p = pathlib.Path("rust/cnc_pipe/src/generated.rs")
t = p.read_text()
if "shim" not in t:
    shim = (
        "\n    // The generated methods are private to this module; the wrapper's"
        " public\n    // API reaches them through these shims.\n"
        "    pub unsafe fn put_to_shim(this: &mut Self, pipe: *mut Pipe) {\n"
        "        Self::Put_To_5(this, pipe)\n    }\n"
        "    pub unsafe fn put_shim(this: &mut Self, source: &[u8]) -> i32 {\n"
        "        Self::Put(this, source.as_ptr().cast(), source.len() as i32)\n    }\n"
        "    pub unsafe fn flush_shim(this: &mut Self) -> i32 {\n"
        "        Self::Flush(this)\n    }\n"
    )
    marker = "impl Pipe {"
    assert marker in t, "insertion point missing"
    t = t.replace(marker, marker + shim, 1)
    p.write_text(t)
    print("shims added")
PY

echo "==> archiving raw output"
cp cpp/extracted/pipe/pipe.raw.rs rust/cnc_pipe/generated/pipe.raw.rs

rm -f cpp/extracted/pipe/compile_commands.json cpp/extracted/pipe/pipe.raw.rs
echo "done"