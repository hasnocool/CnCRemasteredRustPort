#!/usr/bin/env bash
# Re-translate cpp/extracted/mixfile_td (`MixFileClass`, the Tiberian Dawn MIX
# archive reader).
#
# Closure: `TIBERIANDAWN/MIXFILE.CPP` plus its own `MIXFILE.H`, the shipped
# `LINK.H`/`LINK.CPP` list it derives from, and the POSIX substitution header
# `mixfilestub.h` (the six `CCFileClass` members it opens archives with) with
# `mixfilestub.cpp` (the one closure member that carries behaviour:
# `Calculate_CRC`, the C spelling of `MiscAsm.cpp`'s rotate-and-add).
#
# `tools/prepare_mixfile_td.py` runs first and asserts the extraction is still
# prepared: the umbrella and six DOS headers gone, the stub in their place, the
# Win32 `long` pinned (the 6-byte header and 12-byte index depend on it), the
# `FileHeader` packed, and all three sources compiling to 0 errors under the
# flags below.
#
# `tools/patch_mixfile_td_output.py` is the second post-step, and it asserts
# every shipped layout constant -- the `FileHeader` field order/offsets/size,
# the `SubBlock` order/offsets/size, the null list root and the stub globals --
# before re-binding the dropped `LinkClass` base and the list overloads.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_mixfile_td.py" cpp/extracted/mixfile_td
find "$root/cpp/extracted/mixfile_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/mixfile_td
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

files = ["mixfile.cpp", "link.cpp", "mixfilestub.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f mixfile.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o mixfile.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/mixfile_td/mixfile.raw.rs /tmp/cnc_mixfile_td.1.rs --hierarchy cpp/extracted/mixfile_td/hierarchy.json
python3 tools/patch_mixfile_td_output.py /tmp/cnc_mixfile_td.1.rs /tmp/cnc_mixfile_td.2.rs
cp /tmp/cnc_mixfile_td.2.rs rust/cnc_mixfile_td/src/generated.rs
cp cpp/extracted/mixfile_td/mixfile.raw.rs rust/cnc_mixfile_td/generated/mixfile.raw.rs
rm -f cpp/extracted/mixfile_td/compile_commands.json cpp/extracted/mixfile_td/mixfile.raw.rs
echo "done"
