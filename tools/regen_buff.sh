#!/usr/bin/env bash
# Re-translate cpp/extracted/buff (`Buffer`). Closure: buff.cpp alone -- the
# class holds a pointer, a size, and a flag, and includes nothing but its own
# header and <stddef.h>.
#
# Post-steps, in order, each asserted:
#   1. normalize_cpp2rust.py    -- generic cpp2rust fixes
#   2. patch_buff_output.py     -- the `delete[]` that must be the `Box<[c_char]>`
#                                 the self-allocating constructor made
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/buff
python3 "$root/tools/prepare_buff.py" .
find "$root/cpp/extracted/buff" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DNDEBUG", "-I.", "-c", file, "-o", file + ".o",
    ]

files = ["buff.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f buff.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o buff.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/buff/buff.raw.rs /tmp/cnc_buff.1.rs
python3 tools/patch_buff_output.py /tmp/cnc_buff.1.rs /tmp/cnc_buff.2.rs
cp /tmp/cnc_buff.2.rs rust/cnc_buff/src/generated.rs
cp cpp/extracted/buff/buff.raw.rs rust/cnc_buff/generated/buff.raw.rs
rm -f cpp/extracted/buff/compile_commands.json cpp/extracted/buff/buff.raw.rs
cd rust && cargo build -p cnc_buff 2>&1 | grep -E "^(error|warning: unused)" -A4 | head -10 || true
echo "done"