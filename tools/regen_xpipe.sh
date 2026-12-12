#!/usr/bin/env bash
# Re-translate cpp/extracted/xpipe (`BufferPipe`/`FilePipe` from
# REDALERT/XPIPE.CPP, standalone -- the same closure `cnc_xstraw` uses,
# minus the straw halves).
#
# Closure: `xpipe.cpp` plus `pipe.cpp`/`buff.cpp` (the stream layer)
# and `xstub.h` (the POSIX `FileClass`). `xpipe.cpp` is the **last**
# translation unit, so the post-step's numeric suffixes are stable for
# that order.
#
# `tools/prepare_xpipe.py` runs first and asserts the extraction is
# still prepared: verbatim apart from routing, the shared closure
# byte-identical to the xstraw extraction, and 0 compile errors.
#
# Post-steps, each asserted:
#   1. normalize_cpp2rust.py  -- generic cpp2rust fixes
#   2. patch_pipe_inherited.py -- `FilePipe::End`'s base call rewritten
#      onto `Pipe` (cpp2rust lowers it as infinite recursion)
#   3. patch_xpipe_output.py  -- fields/methods published, the buffer's
#      `delete[]` given its allocation length, `Pipe::End` re-emitted,
#      and the `libc` spellings moved onto `cnc_support::libcshim`.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_xpipe.py" cpp/extracted/xpipe
find "$root/cpp/extracted/xpipe" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/xpipe
python3 - "$root" <<'PY'
import json, os, sys

root = sys.argv[1]

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.",
        "-isystem", os.path.join(root, "cpp", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]

files = ["buff.cpp", "pipe.cpp", "xpipe.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f xpipe.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o xpipe.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/xpipe/xpipe.raw.rs /tmp/cnc_xpipe.1.rs
python3 tools/patch_pipe_inherited.py /tmp/cnc_xpipe.1.rs /tmp/cnc_xpipe.2.rs Pipe:FilePipe:End
python3 tools/patch_xpipe_output.py /tmp/cnc_xpipe.2.rs /tmp/cnc_xpipe.3.rs
mkdir -p rust/cnc_xpipe/generated
cp /tmp/cnc_xpipe.3.rs rust/cnc_xpipe/src/generated.rs
cp cpp/extracted/xpipe/xpipe.raw.rs rust/cnc_xpipe/generated/xpipe.raw.rs
rm -f cpp/extracted/xpipe/compile_commands.json cpp/extracted/xpipe/xpipe.raw.rs \
      cpp/extracted/xpipe/buff.o cpp/extracted/xpipe/pipe.o cpp/extracted/xpipe/xpipe.o
echo "done"
