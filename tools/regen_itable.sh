#!/usr/bin/env bash
# Re-translate cpp/extracted/itable with cpp2rust. ITABLE.CPP is pure lookup
# data: no includes, no classes. The only pre-pass is the Win32 width pin
# (`long` -> int32_t), applied by tools/prepare_data_tables.py.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/itable
python3 - <<'PY'
import json, os
args = ["clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-c", "itable.cpp", "-o", "itable.o"]
json.dump([{"directory": os.getcwd(), "file": "itable.cpp", "arguments": args}],
          open("compile_commands.json", "w"), indent=1)
PY
rm -f itable.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o itable.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/itable/itable.raw.rs rust/cnc_itable/src/generated.rs
cp cpp/extracted/itable/itable.raw.rs rust/cnc_itable/generated/itable.raw.rs
rm -f cpp/extracted/itable/compile_commands.json cpp/extracted/itable/itable.raw.rs
echo "done"
