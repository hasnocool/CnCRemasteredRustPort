#!/usr/bin/env bash
# Re-translate cpp/extracted/sidebar (`SidebarClass` from REDALERT/SIDEBAR.CPP,
# 1058 own live lines under shipped defines).
#
# Closure: sidebar.cpp, its sidebar.h, sidebarstub.h/sidebarmapstub.h and
# sidebarstub.cpp -- the recorder closure (gadget chain, power/display
# surface, factories, house, techno types, events, MFCD shapes, palette
# tables) translated with the unit so both halves of the differential
# harness run the same closure.
#
# `sidebar.cpp` is the last TU, so the post-step's numeric suffixes are
# stable for that order. `tools/prepare_sidebar.py` runs first and asserts
# the extraction is still prepared (see its docstring);
# `tools/patch_sidebar.py` is the post-step.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_sidebar.py" cpp/extracted/sidebar
find "$root/cpp/extracted/sidebar" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/sidebar
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-isystem",
        os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]

files = ["sidebarstub.cpp", "sidebar.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f sidebar.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o sidebar.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/sidebar/sidebar.raw.rs /tmp/cnc_sidebar.1.rs --bitfields cpp/extracted/sidebar/bitfields.json
python3 tools/patch_sidebar.py /tmp/cnc_sidebar.1.rs /tmp/cnc_sidebar.2.rs
mkdir -p rust/cnc_sidebar/generated
cp /tmp/cnc_sidebar.2.rs rust/cnc_sidebar/src/generated.rs
cp cpp/extracted/sidebar/sidebar.raw.rs rust/cnc_sidebar/generated/sidebar.raw.rs
rm -f cpp/extracted/sidebar/compile_commands.json cpp/extracted/sidebar/sidebar.raw.rs \
      cpp/extracted/sidebar/sidebarstub.o cpp/extracted/sidebar/sidebar.o
echo "done"
