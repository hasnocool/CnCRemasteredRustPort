#!/usr/bin/env bash
# Re-translate cpp/extracted/dde (`Instance_Class` from REDALERT/DDE.CPP).
#
# Closure: `dde.cpp`, its `dde.h`, and `ddestub.h`/`ddestub.cpp` -- the
# DDEML handle types, the four DDEML entry points as recorders, and the
# `CF_TEXT`/`XTYP_POKE` codes. The shipped `#if (0)` bodies (the real
# `DdeInitialize` constructor path, `Register_Server`, the
# `dde_callback` switch) stay dead; nothing here resurrects them.
#
# `dde.cpp` is the **last** translation unit, so the post-step's numeric
# suffixes are stable for that order.
#
# `tools/prepare_dde.py` runs first and asserts the extraction is still
# prepared: the stub include inserted after the guard, every live
# member present, and 0 compile errors in both TUs.
#
# `tools/patch_dde_output.py` is the post-step: it asserts the shipped
# shape and publishes the fields and stable names the ABI needs.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_dde.py" cpp/extracted/dde
find "$root/cpp/extracted/dde" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/dde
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
files = ["ddestub.cpp", "dde.cpp"]
json.dump(
    [{"directory": root, "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f dde.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o dde.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/dde/dde.raw.rs /tmp/cnc_dde.1.rs
python3 tools/patch_dde_output.py /tmp/cnc_dde.1.rs /tmp/cnc_dde.2.rs
mkdir -p rust/cnc_dde/generated
cp /tmp/cnc_dde.2.rs rust/cnc_dde/src/generated.rs
cp cpp/extracted/dde/dde.raw.rs rust/cnc_dde/generated/dde.raw.rs
rm -f cpp/extracted/dde/compile_commands.json cpp/extracted/dde/dde.raw.rs \
      cpp/extracted/dde/ddestub.o cpp/extracted/dde/dde.o
echo "done"
