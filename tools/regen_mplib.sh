#!/usr/bin/env bash
# Re-translate cpp/extracted/mplib (the nine MGen VxD register wrappers
# from REDALERT/MPLIB.CPP).
#
# Closure: `mplib.cpp` and `mplibstub.h`/`mplibstub.cpp` -- `union REGS`,
# the `int386` recorder, `RTQ_NODE` and the `MGENVXD_*` constants (the
# vendor headers are absent from the shipped tree; see `mplibstub.h`).
#
# `mplib.cpp` is the **last** translation unit, so the post-step's numeric
# suffixes are stable for that order.
#
# `tools/prepare_mplib.py` runs first and asserts the extraction is still
# prepared: the vendor includes routed at the stub, every live function
# present, and 0 compile errors in both TUs.
#
# `tools/patch_mplib_output.py` is the post-step: it asserts the shipped
# shape and publishes the names the ABI needs.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_mplib.py" cpp/extracted/mplib

cd cpp/extracted/mplib
python3 - <<PY
import json, os
root = os.getcwd()
def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED",
        "-ftrivial-auto-var-init=zero",
        "-I.", "-isystem", os.path.join(root, "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]
files = ["mplibstub.cpp", "mplib.cpp"]
json.dump(
    [{"directory": root, "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f mplib.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o mplib.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/mplib/mplib.raw.rs /tmp/cnc_mplib.1.rs
python3 tools/patch_mplib_output.py /tmp/cnc_mplib.1.rs /tmp/cnc_mplib.2.rs
mkdir -p rust/cnc_mplib/generated
cp /tmp/cnc_mplib.2.rs rust/cnc_mplib/src/generated.rs
cp cpp/extracted/mplib/mplib.raw.rs rust/cnc_mplib/generated/mplib.raw.rs
rm -f cpp/extracted/mplib/compile_commands.json cpp/extracted/mplib/mplib.raw.rs \
      cpp/extracted/mplib/mplibstub.o cpp/extracted/mplib/mplib.o
echo "done"
