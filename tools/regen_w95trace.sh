#!/usr/bin/env bash
# Re-translate cpp/extracted/w95trace (`OutputDebugStringW95` from
# REDALERT/W95TRACE.CPP).
#
# Closure: `w95trace.cpp`, its `w95trace.h`, and
# `w95tracestub.h`/`w95tracestub.cpp` (`LPCTSTR`; `<process.h>` resolves
# to the empty stub in `cpp/measure_stubs/`). The shipped implementation
# is `#if 0`; only the empty variadic signature is live.
#
# `w95trace.cpp` is the **last** translation unit, so the post-step's numeric
# suffixes are stable for that order.
#
# `tools/prepare_w95trace.py` runs first and asserts the extraction is still
# prepared: the stub include inserted, the live signature present, the
# `#if 0` guard intact, and 0 compile errors in both TUs.
#
# `tools/patch_w95trace_output.py` is the post-step: it asserts the shipped
# shape and publishes the stable names the ABI needs.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_w95trace.py" cpp/extracted/w95trace

cd cpp/extracted/w95trace
python3 - <<PY
import json, os
root = os.getcwd()
def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED",
        "-ftrivial-auto-var-init=zero",
        "-I.", "-I", os.path.join(root, "..", "..", "measure_stubs"),
        "-isystem", os.path.join(root, "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]
files = ["w95tracestub.cpp", "w95trace.cpp"]
json.dump(
    [{"directory": root, "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f w95trace.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o w95trace.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/w95trace/w95trace.raw.rs /tmp/cnc_w95trace.1.rs
python3 tools/patch_w95trace_output.py /tmp/cnc_w95trace.1.rs /tmp/cnc_w95trace.2.rs
mkdir -p rust/cnc_w95trace/generated
cp /tmp/cnc_w95trace.2.rs rust/cnc_w95trace/src/generated.rs
cp cpp/extracted/w95trace/w95trace.raw.rs rust/cnc_w95trace/generated/w95trace.raw.rs
rm -f cpp/extracted/w95trace/compile_commands.json cpp/extracted/w95trace/w95trace.raw.rs \
      cpp/extracted/w95trace/w95tracestub.o cpp/extracted/w95trace/w95trace.o
echo "done"
