#!/usr/bin/env bash
# Re-translate cpp/extracted/rawfile_td (`RawFileClass`). Closure: rawfile.cpp
# plus rawfile.h, which reaches the DOS file API through rawfilestub.h
# (stdio-spelled `_dos_*` helpers).
#
# `tools/prepare_rawfile_td.py` runs first and asserts the extraction is still
# prepared: `wwfile.h` dropped, the class de-virtualised (with the data-less
# ABC in place cpp2rust lowers an empty impl and drops every body), the const
# filename member and the `Allocated` bitfield spelled plainly, and Win32
# `long` pinned to 32 bits.
#
# Two post-steps, each asserted:
#   1. normalize_cpp2rust.py    -- generic cpp2rust fixes
#   2. patch_rawfile_td_output.py  -- the object's state published for the
#                                 wrapper, the stripped default constructor
#                                 re-emitted, and the DOS/stdio spellings
#                                 moved onto `cnc_support::libcshim` plus the
#                                 crate's `cnc_dos_getftime`/`cnc_dos_setftime`.
#                                 The destructor is re-emitted in the wrapper,
#                                 not here: the normaliser strips it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_rawfile_td.py" cpp/extracted/rawfile_td
find "$root/cpp/extracted/rawfile_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/rawfile_td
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

files = ["rawfile.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f rawfile.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o rawfile.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/rawfile_td/rawfile.raw.rs /tmp/cnc_rawfile_td.1.rs
python3 tools/patch_rawfile_td_output.py /tmp/cnc_rawfile_td.1.rs /tmp/cnc_rawfile_td.2.rs
cp /tmp/cnc_rawfile_td.2.rs rust/cnc_rawfile_td/src/generated.rs
mkdir -p rust/cnc_rawfile_td/generated
cp cpp/extracted/rawfile_td/rawfile.raw.rs rust/cnc_rawfile_td/generated/rawfile.raw.rs
rm -f cpp/extracted/rawfile_td/compile_commands.json cpp/extracted/rawfile_td/rawfile.raw.rs
echo "done"
