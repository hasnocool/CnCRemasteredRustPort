#!/usr/bin/env bash
# Re-translate cpp/extracted/dtable with cpp2rust. DTABLE.CPP is pure lookup
# data: no includes, no classes. The only pre-pass is the Win32 width pin
# (`long` -> int32_t), applied by tools/prepare_data_tables.py.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/dtable
python3 - <<'PY'
import json, os
args = ["clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-c", "dtable.cpp", "-o", "dtable.o"]
json.dump([{"directory": os.getcwd(), "file": "dtable.cpp", "arguments": args}],
          open("compile_commands.json", "w"), indent=1)
PY
rm -f dtable.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o dtable.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/dtable/dtable.raw.rs rust/cnc_dtable/src/generated.rs
cp cpp/extracted/dtable/dtable.raw.rs rust/cnc_dtable/generated/dtable.raw.rs
rm -f cpp/extracted/dtable/compile_commands.json cpp/extracted/dtable/dtable.raw.rs
echo "done"
