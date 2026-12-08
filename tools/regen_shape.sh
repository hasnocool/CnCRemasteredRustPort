#!/usr/bin/env bash
# Re-translate cpp/extracted/shape (`Set_Shape_Buffer` and the two shape
# globals). Closure: shape.cpp alone -- there is no shape.h; the declarations
# are `extern "C"` in the .cpp itself.
#
# Post-steps, in order, each asserted:
#   1. normalize_cpp2rust.py    -- generic cpp2rust fixes
#   2. patch_shape_output.py    -- the 32-bit `long` pin survived, the statics
#                                 and the setter are all present, and no
#                                 runtime machinery was left behind
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/shape
python3 "$root/tools/prepare_shape.py" .
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DNDEBUG", "-I.", "-c", file, "-o", file + ".o",
    ]

files = ["shape.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f shape.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o shape.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/shape/shape.raw.rs /tmp/cnc_shape.1.rs
python3 tools/patch_shape_output.py /tmp/cnc_shape.1.rs /tmp/cnc_shape.2.rs
cp /tmp/cnc_shape.2.rs rust/cnc_shape/src/generated.rs
cp cpp/extracted/shape/shape.raw.rs rust/cnc_shape/generated/shape.raw.rs
rm -f cpp/extracted/shape/compile_commands.json cpp/extracted/shape/shape.raw.rs
cd rust && cargo build -p cnc_shape 2>&1 | grep -E "^(error|warning: unused)" -A4 | head -10 || true
echo "done"