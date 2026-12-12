#!/usr/bin/env bash
# Re-translate cpp/extracted/cstraw (`CacheStraw`). Closure: cstraw.cpp,
# straw.cpp (its base class), and buff.cpp + xstraw.cpp (the `Buffer` it stages
# through, and the source segment the harness links behind it).
#
# Four post-steps are asserted, in this order:
#   1. normalize_cpp2rust.py        -- generic cpp2rust fixes
#   2. patch_pipe_inherited.py      -- inherited calls must hit the base impl
#   3. patch_pipe_dispatch.py       -- Get dispatch through the chain
#   4. patch_cstraw_output.py       -- the closure-specific assembly: the base
#                                      impl braces, the source segment, the
#                                      shims, and the destructor that reclaims
#                                      the staging buffer
#
# The trimmed `xstraw`/`xpipe` (BufferStraw/BufferPipe only -- the `File`
# variants need FileClass) is the same one the lzw closures use.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/cstraw
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-c", file, "-o", file + ".o",
    ]

files = ["cstraw.cpp", "straw.cpp", "buff.cpp", "xstraw.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
find "$root/cpp/extracted/cstraw" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
rm -f cstraw.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o cstraw.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/cstraw/cstraw.raw.rs /tmp/cnc_cstraw.1.rs
python3 tools/patch_pipe_inherited.py /tmp/cnc_cstraw.1.rs /tmp/cnc_cstraw.2.rs Straw:CacheStraw
python3 tools/patch_pipe_dispatch.py /tmp/cnc_cstraw.2.rs /tmp/cnc_cstraw.3.rs "Straw:CacheStraw" --methods Get
python3 tools/patch_cstraw_output.py /tmp/cnc_cstraw.3.rs /tmp/cnc_cstraw.4.rs
cp /tmp/cnc_cstraw.4.rs rust/cnc_cstraw/src/generated.rs
cp cpp/extracted/cstraw/cstraw.raw.rs rust/cnc_cstraw/generated/cstraw.raw.rs
rm -f cpp/extracted/cstraw/compile_commands.json cpp/extracted/cstraw/cstraw.raw.rs
echo "done"