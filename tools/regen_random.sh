#!/usr/bin/env bash
# Re-translate cpp/extracted/random with cpp2rust and regenerate the checked-in
# Rust sources. The extraction is already pre-transformed by tools/prepare_random.py;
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
cd cpp/extracted/random
python3 - <<'PY'
import json, os
args = [
    "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
    "-c", "random.cpp", "-o", "random.o",
]
json.dump(
    [{"directory": os.getcwd(), "file": "random.cpp", "arguments": args}],
    open("compile_commands.json", "w"),
    indent=1,
)
PY

echo "==> translating"
find "$root/cpp/extracted/random" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
rm -f random.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o random.raw.rs
cd "$root"

echo "==> normalising"
python3 tools/normalize_cpp2rust.py cpp/extracted/random/random.raw.rs rust/cnc_random/src/generated.rs

echo "==> archiving raw output"
cp cpp/extracted/random/random.raw.rs rust/cnc_random/generated/random.raw.rs

rm -f cpp/extracted/random/compile_commands.json cpp/extracted/random/random.raw.rs
echo "done"