#!/usr/bin/env bash
# Re-translate cpp/extracted/fixed with cpp2rust and regenerate the checked-in
# Rust sources. The extraction is already pre-transformed by tools/prepare_fixed.py;
# run that first if you re-copy the C++ source.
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
cd cpp/extracted/fixed
python3 - <<'PY'
import json, os
args = [
    "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
    "-DTRUE_FALSE_DEFINED", "-c", "fixed.cpp", "-o", "fixed.o",
]
json.dump(
    [{"directory": os.getcwd(), "file": "fixed.cpp", "arguments": args}],
    open("compile_commands.json", "w"),
    indent=1,
)
PY

echo "==> translating"
rm -f fixed.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o fixed.raw.rs
cd "$root"

echo "==> normalising"
python3 tools/normalize_cpp2rust.py cpp/extracted/fixed/fixed.raw.rs /tmp/cnc_fixed.norm.rs

echo "==> applying semantic fixes"
python3 tools/patch_fixed_output.py /tmp/cnc_fixed.norm.rs rust/cnc_fixed/src/generated.rs

echo "==> archiving raw output"
cp cpp/extracted/fixed/fixed.raw.rs rust/cnc_fixed/generated/fixed.raw.rs

rm -f cpp/extracted/fixed/compile_commands.json cpp/extracted/fixed/fixed.raw.rs
echo "done"