#!/usr/bin/env bash
# Re-translate cpp/extracted/lcw with cpp2rust and regenerate the checked-in
# Rust sources. The extraction is already pre-transformed by tools/prepare_lcw.py;
# run that first if you re-copy the C++ source.
#
# Requires: clang, cpp2rust (override with CPP2RUST=/path/to/cpp2rust),
# cargo/rustfmt.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

# cpp2rust shells out to rustfmt; make sure cargo's bin dir is on PATH.
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
if [[ ! -x "$cpp2rust" ]]; then
  echo "cpp2rust not found at $cpp2rust (set CPP2RUST=...)" >&2
  exit 1
fi

echo "==> writing compile_commands.json"
cd cpp/extracted/lcw
python3 - <<'PY'
import json, os
args = [
    "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
    "-c", "lcw.cpp", "-o", "lcw.o",
]
json.dump(
    [{"directory": os.getcwd(), "file": "lcw.cpp", "arguments": args}],
    open("compile_commands.json", "w"),
    indent=1,
)
PY

echo "==> translating"
find "$root/cpp/extracted/lcw" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
rm -f lcw.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o lcw.raw.rs
cd "$root"

echo "==> normalising"
python3 tools/normalize_cpp2rust.py cpp/extracted/lcw/lcw.raw.rs /tmp/cnc_lcw.norm.rs

echo "==> applying semantic fixes"
python3 tools/patch_lcw_output.py /tmp/cnc_lcw.norm.rs rust/cnc_lcw/src/generated.rs

echo "==> archiving raw output"
cp cpp/extracted/lcw/lcw.raw.rs rust/cnc_lcw/generated/lcw.raw.rs

rm -f cpp/extracted/lcw/compile_commands.json cpp/extracted/lcw/lcw.raw.rs
echo "done"