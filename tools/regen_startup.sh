#!/usr/bin/env bash
# Re-translate cpp/extracted/startup (REDALERT/STARTUP.CPP).
#
#   1. `tools/prepare_startup.py` derives startup.cpp from the pristine
#      source (umbrella routed at startup.h, ccdde/ipx95 dropped),
#      asserts the shipped constants and members, and compiles both
#      translation units clean.
#   2. cpp2rust translates startupstub.cpp plus startup.cpp (the
#      recorder/scripted closure, compiled not hand-translated).
#   3. `tools/patch_startup_output.py` asserts every shipped behaviour
#      before rewriting the translator's flattening artefacts.
#
# Run it twice; `generated.rs` and `generated/startup.raw.rs` must be
# identical.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_startup.py" cpp/extracted/startup
find "$root/cpp/extracted/startup" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/startup
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-I.", "-isystem",
        os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]

files = ["startupstub.cpp", "startup.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f startup.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o startup.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/startup/startup.raw.rs /tmp/cnc_startup.1.rs
python3 tools/patch_startup_output.py /tmp/cnc_startup.1.rs /tmp/cnc_startup.2.rs
mkdir -p rust/cnc_startup/generated
cp /tmp/cnc_startup.2.rs rust/cnc_startup/src/generated.rs
cp cpp/extracted/startup/startup.raw.rs rust/cnc_startup/generated/startup.raw.rs
rm -f cpp/extracted/startup/compile_commands.json cpp/extracted/startup/startup.raw.rs cpp/extracted/startup/startupstub.o cpp/extracted/startup/startup.o
echo "done"
