#!/usr/bin/env bash
# Re-translate cpp/extracted/cdfile_td (`CDFileClass`, Tiberian Dawn).
#
# Closure: `cdfile.cpp`, `cdfile.h` and `cdfilestub.h` -- the POSIX spelling of
# `RawFileClass`, non-virtual and inline, so the module's qualified base calls
# land on a definition -- plus `cdfilestub.cpp` (the `Get_CD_Index` probe).
#
# `tools/prepare_cdfile_td.py` runs first and asserts the extraction is still
# prepared: `function.h` and `rawfile.h` routed at the stub, the class
# de-virtualised, `long` pinned to 32 bits, every member present, 0 compile
# errors.
#
# `tools/patch_cdfile_td_output.py` is the post-step: the base's six fields
# hoisted to the derived's offset zero, the qualified base receivers cast, the
# fields published, and the `libc`/CRT spellings routed onto `cnc_support`.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_cdfile_td.py" cpp/extracted/cdfile_td

cd cpp/extracted/cdfile_td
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

files = ["cdfile.cpp", "cdfilestub.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f cdfile.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o cdfile.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/cdfile_td/cdfile.raw.rs /tmp/cnc_cdfile_td.1.rs
python3 tools/patch_cdfile_td_output.py /tmp/cnc_cdfile_td.1.rs /tmp/cnc_cdfile_td.2.rs
cp /tmp/cnc_cdfile_td.2.rs rust/cnc_cdfile_td/src/generated.rs
cp cpp/extracted/cdfile_td/cdfile.raw.rs rust/cnc_cdfile_td/generated/cdfile_td.raw.rs
rm -f cpp/extracted/cdfile_td/compile_commands.json \
      cpp/extracted/cdfile_td/cdfile.raw.rs \
      cpp/extracted/cdfile_td/cdfile.cpp.o cpp/extracted/cdfile_td/cdfilestub.cpp.o
echo "done"
