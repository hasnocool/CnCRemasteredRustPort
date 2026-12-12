#!/usr/bin/env bash
# Re-translate cpp/extracted/ramfile (`RAMFileClass`). Closure: ramfile.cpp plus
# ramfile.h, which reaches the data-less `FileClass` ABC in ramfilestub.h.
#
# `tools/prepare_ramfile.py` runs first and asserts the extraction is still
# prepared: `function.h` dropped (upstream spells it upper-case on a
# case-sensitive filesystem, so both spellings go), the ABC routed at the stub,
# the class **de-virtualised** -- the line that recovers the twelve method bodies
# cpp2rust would otherwise drop -- and Win32 `long` pinned to 32 bits.
#
# Two post-steps, each asserted:
#   1. normalize_cpp2rust.py    -- generic cpp2rust fixes
#   2. patch_ramfile_output.py  -- the object's state published for the wrapper,
#                                 and `libc::SEEK_*` onto the shim's spelling.
#                                 The destructor is re-emitted in the wrapper,
#                                 not here: the normaliser strips it, and the
#                                 `delete[]` it spells (an allocation of
#                                 `MaxLength` bytes) is the wrapper's business.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_ramfile.py" cpp/extracted/ramfile
find "$root/cpp/extracted/ramfile" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/ramfile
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

files = ["ramfile.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f ramfile.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ramfile.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ramfile/ramfile.raw.rs /tmp/cnc_ramfile.1.rs
python3 tools/patch_ramfile_output.py /tmp/cnc_ramfile.1.rs /tmp/cnc_ramfile.2.rs
cp /tmp/cnc_ramfile.2.rs rust/cnc_ramfile/src/generated.rs
cp cpp/extracted/ramfile/ramfile.raw.rs rust/cnc_ramfile/generated/ramfile.raw.rs
rm -f cpp/extracted/ramfile/compile_commands.json cpp/extracted/ramfile/ramfile.raw.rs
echo "done"
