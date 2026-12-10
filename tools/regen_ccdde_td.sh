#!/usr/bin/env bash
# Re-translate cpp/extracted/ccdde_td (`DDEServerClass` from TIBERIANDAWN/CCDDE.CPP).
#
# Closure: `ccdde_td.cpp`, its `ccdde_td.h`/`dde_td.h`, and
# `ccddestub_td.h`/`ccddestub_td.cpp` -- the DDEML recorders, `Instance_Class`'s
# shipped live bodies, the flattened `TimerClass`, `WWDebugString` as a
# recorder, and `ntohl`/`htonl`.
#
# `ccdde_td.cpp` is the **last** translation unit, so the post-step's numeric
# suffixes are stable for that order.
#
# `tools/prepare_ccdde_td.py` runs first and asserts the extraction is still
# prepared: `<timer.h>` routed at the stub, the stub include inserted in
# `dde.h`, every live member present, and 0 compile errors in both TUs.
#
# `tools/patch_ccdde_td_output.py` is the post-step: it asserts the shipped
# shape and publishes the fields and stable names the ABI needs.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_ccdde_td.py" cpp/extracted/ccdde_td

cd cpp/extracted/ccdde_td
python3 - <<PY
import json, os
root = os.getcwd()
def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
        "-D_WINDOWS", "-D_USRDLL",
        "-ftrivial-auto-var-init=zero",
        "-I.", "-isystem", os.path.join(root, "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]
files = ["ccddestub_td.cpp", "ccdde_td.cpp"]
json.dump(
    [{"directory": root, "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f ccdde_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ccdde_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ccdde_td/ccdde_td.raw.rs /tmp/cnc_ccdde_td.1.rs
python3 tools/patch_ccdde_td_output.py /tmp/cnc_ccdde_td.1.rs /tmp/cnc_ccdde_td.2.rs
mkdir -p rust/cnc_ccdde_td/generated
cp /tmp/cnc_ccdde_td.2.rs rust/cnc_ccdde_td/src/generated.rs
cp cpp/extracted/ccdde_td/ccdde_td.raw.rs rust/cnc_ccdde_td/generated/ccdde_td.raw.rs
rm -f cpp/extracted/ccdde_td/compile_commands.json cpp/extracted/ccdde_td/ccdde_td.raw.rs \
      cpp/extracted/ccdde_td/ccddestub_td.o cpp/extracted/ccdde_td/ccdde_td.o
echo "done"
