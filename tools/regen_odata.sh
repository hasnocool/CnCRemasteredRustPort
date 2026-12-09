#!/usr/bin/env bash
# Re-translate cpp/extracted/odata (`REDALERT/ODATA.CPP`).
#
# Closure: `odata.cpp`, `odatastub.h` (the type bases, the fixed heap,
# `OverlayTypeClass`, the theatre table, `Map`, the recorders) and
# `odatastub.cpp`.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_odata.py" cpp/extracted/odata

cd cpp/extracted/odata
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

files = ["odata.cpp", "odatastub.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f odata.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o odata.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/odata/odata.raw.rs /tmp/cnc_odata.1.rs
python3 tools/patch_odata_output.py /tmp/cnc_odata.1.rs /tmp/cnc_odata.2.rs
cp /tmp/cnc_odata.2.rs rust/cnc_odata/src/generated.rs
cp cpp/extracted/odata/odata.raw.rs rust/cnc_odata/generated/odata.raw.rs
rm -f cpp/extracted/odata/compile_commands.json \
      cpp/extracted/odata/odata.raw.rs \
      cpp/extracted/odata/odata.cpp.o \
      cpp/extracted/odata/odatastub.cpp.o
echo "done"
