#!/usr/bin/env bash
# Re-translate cpp/extracted/bfiofile (`BufferIOFileClass`). Closure:
# bfiofile.cpp plus bfiofile.h, which reaches `RawFileClass`'s data and raw
# members through bfiostub.h.
#
# `tools/prepare_bfiofile.py` runs first and asserts the extraction is still
# prepared: `rawfile.h` routed at the POSIX stub, the class de-virtualised,
# `long` pinned to 32 bits.
#
# Two post-steps, each asserted:
#   1. normalize_cpp2rust.py     -- generic cpp2rust fixes
#   2. patch_bfiofile_output.py  -- the base's six fields hoisted to the
#                                  derived's offset zero (which is what makes
#                                  the module's seven qualified base calls'
#                                  receiver cast sound), that same cast spelled,
#                                  the buffer's `delete[]` given its allocation
#                                  length, and the `libc` spellings moved onto
#                                  `cnc_support::libcshim`.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_bfiofile.py" cpp/extracted/bfiofile

cd cpp/extracted/bfiofile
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

files = ["bfiofile.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f bfiofile.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o bfiofile.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/bfiofile/bfiofile.raw.rs /tmp/cnc_bfiofile.1.rs
python3 tools/patch_bfiofile_output.py /tmp/cnc_bfiofile.1.rs /tmp/cnc_bfiofile.2.rs
cp /tmp/cnc_bfiofile.2.rs rust/cnc_bfiofile/src/generated.rs
cp cpp/extracted/bfiofile/bfiofile.raw.rs rust/cnc_bfiofile/generated/bfiofile.raw.rs
rm -f cpp/extracted/bfiofile/compile_commands.json cpp/extracted/bfiofile/bfiofile.raw.rs
echo "done"