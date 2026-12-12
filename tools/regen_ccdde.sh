#!/usr/bin/env bash
# Re-translate cpp/extracted/ccdde (`DDEServerClass` from REDALERT/CCDDE.CPP).
#
# Closure: `ccdde.cpp`, its `ccdde.h`/`dde.h`, and
# `ccddestub.h`/`ccddestub.cpp` -- the DDEML recorders, `Instance_Class`'s
# shipped live bodies, the flattened `TimerClass`, `WWDebugString` as a
# recorder, and `ntohl`/`htonl`.
#
# `ccdde.cpp` is the **last** translation unit, so the post-step's numeric
# suffixes are stable for that order.
#
# `tools/prepare_ccdde.py` runs first and asserts the extraction is still
# prepared: `<timer.h>` routed at the stub, the stub include inserted in
# `dde.h`, every live member present, and 0 compile errors in both TUs.
#
# `tools/patch_ccdde_output.py` is the post-step: it asserts the shipped
# shape and publishes the fields and stable names the ABI needs.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_ccdde.py" cpp/extracted/ccdde
find "$root/cpp/extracted/ccdde" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/ccdde
python3 - <<PY
import json, os
root = os.getcwd()
def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
        "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS",
        "-ftrivial-auto-var-init=zero",
        "-I.", "-isystem", os.path.join(root, "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]
files = ["ccddestub.cpp", "ccdde.cpp"]
json.dump(
    [{"directory": root, "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f ccdde.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ccdde.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ccdde/ccdde.raw.rs /tmp/cnc_ccdde.1.rs
python3 tools/patch_ccdde_output.py /tmp/cnc_ccdde.1.rs /tmp/cnc_ccdde.2.rs
mkdir -p rust/cnc_ccdde/generated
cp /tmp/cnc_ccdde.2.rs rust/cnc_ccdde/src/generated.rs
cp cpp/extracted/ccdde/ccdde.raw.rs rust/cnc_ccdde/generated/ccdde.raw.rs
rm -f cpp/extracted/ccdde/compile_commands.json cpp/extracted/ccdde/ccdde.raw.rs \
      cpp/extracted/ccdde/ccddestub.o cpp/extracted/ccdde/ccdde.o
echo "done"
