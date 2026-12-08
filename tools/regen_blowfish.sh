#!/usr/bin/env bash
# Re-translate cpp/extracted/blowfish with cpp2rust and regenerate the checked-in
# Rust sources. The extraction is already pre-transformed (`tools/prepare_blowfish.py`
# for blowfish/lcwuncmp; rect needs no pre-pass); run that first if you re-copy
# the C++ source.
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
cd cpp/extracted/blowfish
python3 - <<'PY'
import json, os
args = [
    "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
    "-DTRUE_FALSE_DEFINED", "-DWIN32", "-DNDEBUG", "-D_WINDOWS",
    "-D_USRDLL", "-DREDALERT_EXPORTS", "-I.",
    "-isystem", "/home/hyperion/Projects/CnCRemasteredRustMigration/cpp/win32shim",
    "-c", "blowfish.cpp", "-o", "blowfish.o",
]
json.dump(
    [{"directory": os.getcwd(), "file": "blowfish.cpp", "arguments": args}],
    open("compile_commands.json", "w"),
    indent=1,
)
PY

echo "==> translating"
rm -f blowfish.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o blowfish.raw.rs
cd "$root"

echo "==> normalising"
python3 tools/normalize_cpp2rust.py cpp/extracted/blowfish/blowfish.raw.rs rust/cnc_blowfish/src/generated.rs

echo "==> archiving raw output"
cp cpp/extracted/blowfish/blowfish.raw.rs rust/cnc_blowfish/generated/blowfish.raw.rs

rm -f cpp/extracted/blowfish/compile_commands.json cpp/extracted/blowfish/blowfish.raw.rs
echo "done"
