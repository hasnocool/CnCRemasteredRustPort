#!/usr/bin/env bash
# Re-translate cpp/extracted/scenario (`ScenarioClass` from REDALERT/SCENARIO.CPP).
#
# Closure: `scenario.cpp`, its `scenario.h`, `scenstub.h`/`scenstub.cpp` --
# the recorder object-model closure the 1713 own live lines reach -- and
# `fixed.h`/`fixed.cpp`, so the shipped `fixed` arithmetic is the one the
# fade maths and constructor use.
#
# `scenario.cpp` is the **last** translation unit, so the post-step's numeric
# suffixes are stable for that order.
#
# `tools/prepare_scenario.py` runs first and asserts the extraction is still
# prepared: umbrellas routed at the stub, every live member present, and 0
# compile errors in all TUs.
#
# `tools/patch_scenario_output.py` is the post-step: it asserts the shipped
# shape and publishes the fields and stable names the ABI needs.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_scenario.py" cpp/extracted/scenario
find "$root/cpp/extracted/scenario" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/scenario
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
files = ["fixed.cpp", "scenstub.cpp", "scenario.cpp"]
json.dump(
    [{"directory": root, "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f scenario.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o scenario.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/scenario/scenario.raw.rs /tmp/cnc_scenario.1.rs
python3 tools/patch_scenario_output.py /tmp/cnc_scenario.1.rs /tmp/cnc_scenario.2.rs
mkdir -p rust/cnc_scenario/generated
cp /tmp/cnc_scenario.2.rs rust/cnc_scenario/src/generated.rs
cp cpp/extracted/scenario/scenario.raw.rs rust/cnc_scenario/generated/scenario.raw.rs
rm -f cpp/extracted/scenario/compile_commands.json cpp/extracted/scenario/scenario.raw.rs \
      cpp/extracted/scenario/fixed.o cpp/extracted/scenario/scenstub.o \
      cpp/extracted/scenario/scenario.o
echo "done"
