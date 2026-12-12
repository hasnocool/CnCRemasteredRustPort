#!/usr/bin/env bash
# Re-translate cpp/extracted/startup_td (TIBERIANDAWN/STARTUP.CPP).
#   1. `tools/prepare_startup_td.py` derives startup.cpp (umbrella routed
#      at startup.h, ccdde.h dropped), asserts shipped constants/members,
#      compiles both TUs clean.
#   2. cpp2rust translates startupstub.cpp plus startup.cpp.
#   3. `tools/patch_startup_td_output.py` asserts shipped shape and
#      rewrites flattening/libc artefacts.
# Run it twice; generated.rs and generated/startup.raw.rs must match.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_startup_td.py" cpp/extracted/startup_td
find "$root/cpp/extracted/startup_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/startup_td
python3 - <<'PYEOF'
import json, os
def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DWIN32", "-I.", "-isystem",
        os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]
files = ["startupstub.cpp", "startup.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PYEOF
rm -f startup.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o startup.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/startup_td/startup.raw.rs /tmp/cnc_startup_td.1.rs
python3 tools/patch_startup_td_output.py /tmp/cnc_startup_td.1.rs /tmp/cnc_startup_td.2.rs
mkdir -p rust/cnc_startup_td/generated rust/cnc_startup_td/src
cp /tmp/cnc_startup_td.2.rs rust/cnc_startup_td/src/generated.rs
cp cpp/extracted/startup_td/startup.raw.rs rust/cnc_startup_td/generated/startup.raw.rs
rm -f cpp/extracted/startup_td/compile_commands.json cpp/extracted/startup_td/startup.raw.rs cpp/extracted/startup_td/startupstub.o cpp/extracted/startup_td/startup.o
echo "done"
