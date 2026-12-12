#!/usr/bin/env bash
# Re-translate cpp/extracted/ccfile_td (`CCFileClass`, the Tiberian Dawn copy).
#
# Closure: `ccfile.cpp`, `ccfile.h`, `ccfilestub.h` (the raw file layer over
# stdio, the synthetic `MixFileClass::Offset` probe, the `function.h` globals
# and the `WIN32LIB` spellings) and `ccfilestub.cpp` (the probe).
#
# `tools/prepare_ccfile_td.py` runs first and asserts the extraction is still
# prepared: the umbrella and the three base headers routed at the stub, the
# restored `ccfile.h` include, `long` pinned to 32 bits, every member present,
# and 0 compile errors.
#
# `tools/patch_ccfile_td_output.py` is the post-step. It asserts the shipped
# shape before it casts the qualified base receivers, restores the default
# constructor and the `Handles[10]` initialiser, renames the filename
# constructor, and routes the `libc`/`exit` spellings onto the shim.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_ccfile_td.py" cpp/extracted/ccfile_td
find "$root/cpp/extracted/ccfile_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/ccfile_td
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

files = ["ccfile.cpp", "ccfilestub.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f ccfile.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ccfile.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ccfile_td/ccfile.raw.rs /tmp/cnc_ccfile_td.1.rs
python3 tools/patch_ccfile_td_output.py /tmp/cnc_ccfile_td.1.rs /tmp/cnc_ccfile_td.2.rs
cp /tmp/cnc_ccfile_td.2.rs rust/cnc_ccfile_td/src/generated.rs
cp cpp/extracted/ccfile_td/ccfile.raw.rs rust/cnc_ccfile_td/generated/ccfile_td.raw.rs
rm -f cpp/extracted/ccfile_td/compile_commands.json \
      cpp/extracted/ccfile_td/ccfile.raw.rs \
      cpp/extracted/ccfile_td/ccfile.cpp.o cpp/extracted/ccfile_td/ccfilestub.cpp.o
echo "done"
