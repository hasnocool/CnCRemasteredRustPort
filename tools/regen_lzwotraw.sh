#!/usr/bin/env bash
# Re-translate cpp/extracted/lzwotraw (LZW output straw).
# Closure: lzwotraw.cpp, lzo1x_d.cpp (decompressor), lzo1x_c.cpp (compressor).
#
# Post-steps (same as LZOStraw):
#   1. normalize_cpp2rust.py        -- generic cpp2rust fixes
#   2. patch_pipe_inherited.py      -- base-qualified calls hit the base impl
#   3. patch_pipe_dispatch.py       -- Get dispatch through the chain
#   4. hand assembly                -- base impl brace, `}}` collapse, source
#                                      fixture shims
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/lzwotraw
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-c", file, "-o", file + ".o",
    ]

files = ["lzwotraw.cpp", "lzo1x_c.cpp", "lzo1x_d.cpp", "straw.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
find "$root/cpp/extracted/lzwotraw" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
rm -f lzwotraw.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o lzwotraw.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/lzwotraw/lzwotraw.raw.rs /tmp/cnc_lzwotraw.1.rs
python3 tools/patch_pipe_inherited.py /tmp/cnc_lzwotraw.1.rs /tmp/cnc_lzwotraw.2.rs Straw:LZWStraw
python3 tools/patch_pipe_dispatch.py /tmp/cnc_lzwotraw.2.rs /tmp/cnc_lzwotraw.3.rs "Straw:LZWStraw" --methods Get
python3 tools/patch_lzwotraw_output.py /tmp/cnc_lzwotraw.3.rs /tmp/cnc_lzwotraw.4.rs
cp /tmp/cnc_lzwotraw.4.rs rust/cnc_lzwotraw/src/generated.rs
cp cpp/extracted/lzwotraw/lzwotraw.raw.rs rust/cnc_lzwotraw/generated/lzwotraw.raw.rs
rm -f cpp/extracted/lzwotraw/compile_commands.json cpp/extracted/lzwotraw/lzwotraw.raw.rs
echo "done"