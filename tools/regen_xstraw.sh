#!/usr/bin/env bash
# Re-translate cpp/extracted/xstraw (`BufferStraw`/`FileStraw` *and*
# `BufferPipe`/`FilePipe`, which are the matched pair the module files are: the
# same closure serves both, so one crate carries both modules). Closure:
# xstraw.cpp and xpipe.cpp plus xstraw.h/xpipe.h, which reach the stream layer
# (straw.cpp, pipe.cpp, buff.cpp) and the file layer through xstub.h.
#
# `tools/prepare_xstraw.py` runs first and asserts the extraction is still
# prepared: `wwfile.h` routed at the POSIX FileClass stub, `FUNCTION.H` dropped,
# `long` pinned to 32 bits, and the `File` variants -- the whole point of the
# unit -- present in both headers.
#
# Two post-steps, each asserted:
#   1. normalize_cpp2rust.py  -- generic cpp2rust fixes
#   2. patch_xstraw_output.py -- every struct's state published for the wrapper,
#                               the buffer's `delete[]` given its allocation
#                               length, and the `libc` spellings moved onto
#                               `cnc_support::libcshim`.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_xstraw.py" cpp/extracted/xstraw
find "$root/cpp/extracted/xstraw" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/xstraw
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

files = ["xstraw.cpp", "xpipe.cpp", "straw.cpp", "pipe.cpp", "buff.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f xstraw.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o xstraw.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/xstraw/xstraw.raw.rs /tmp/cnc_xstraw.1.rs
# `FilePipe::End` is the one member that exists to intercept the traffic: it
# calls `Pipe::End()`, and cpp2rust lowers that as `self.End()`, which is
# infinite recursion. The pipe families' pass rewrites it onto the base.
python3 tools/patch_pipe_inherited.py /tmp/cnc_xstraw.1.rs /tmp/cnc_xstraw.2.rs Pipe:FilePipe:End
python3 tools/patch_xstraw_output.py /tmp/cnc_xstraw.2.rs /tmp/cnc_xstraw.3.rs
cp /tmp/cnc_xstraw.3.rs rust/cnc_xstraw/src/generated.rs
cp cpp/extracted/xstraw/xstraw.raw.rs rust/cnc_xstraw/generated/xstraw.raw.rs
rm -f cpp/extracted/xstraw/compile_commands.json cpp/extracted/xstraw/xstraw.raw.rs
echo "done"