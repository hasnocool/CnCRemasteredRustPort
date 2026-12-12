#!/usr/bin/env bash
# Re-translate cpp/extracted/lzw (`REDALERT/LZW.CPP` and its buffer closure).
#
# The unit is the LZW engine: `LZWEngine` plus `LZW_Compress` / `LZW_Uncompress`.
# Measured: 127 own live lines, the only class name is the nested `CodeClass`.
# Its closure is the buffer/straw/pipe layer it drives -- `Buffer` (BUFF.CPP),
# `Straw`/`Pipe` (STRAW.CPP, PIPE.CPP), and the buffer terminators
# `BufferStraw`/`BufferPipe` (XSTRAW.CPP, XPIPE.CPP, trimmed to the shipped
# buffer bodies; the file-backed halves reach `FileClass` and stay in the C++
# core).
#
# Stages, verbatim:
#   prepare -> compile_commands.json -> rm raw -> cpp2rust -> normalize -> patch
#   -> copy both files -> cleanup
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_lzw.py" cpp/extracted/lzw
find "$root/cpp/extracted/lzw" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/lzw
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-c", file, "-o", file + ".o",
    ]

files = ["lzw.cpp", "buff.cpp", "straw.cpp", "pipe.cpp", "xstraw.cpp", "xpipe.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f lzw.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o lzw.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/lzw/lzw.raw.rs /tmp/cnc_lzw.1.rs
python3 tools/patch_lzw_output.py /tmp/cnc_lzw.1.rs /tmp/cnc_lzw.2.rs
mkdir -p rust/cnc_lzw/generated
cp /tmp/cnc_lzw.2.rs rust/cnc_lzw/src/generated.rs
cp cpp/extracted/lzw/lzw.raw.rs rust/cnc_lzw/generated/lzw.raw.rs
rm -f cpp/extracted/lzw/compile_commands.json cpp/extracted/lzw/lzw.raw.rs cpp/extracted/lzw/*.o
echo "done"
