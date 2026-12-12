#!/usr/bin/env bash
# Re-translate cpp/extracted/sidebar_td (`SidebarClass` from TIBERIANDAWN/SIDEBAR.CPP,
# 1092 own live lines under shipped defines).
#
# Closure: sidebar_td.cpp, its sidebar_td.h, sidebarstub.h/sidebarmapstub.h and
# sidebarstub.cpp -- the recorder closure (gadget chain, power/display
# surface, factories, house, techno types, events, MFCD shapes, palette
# tables) translated with the unit so both halves of the differential
# harness run the same closure.
#
# `sidebar_td.cpp` is the last TU, so the post-step's numeric suffixes are
# stable for that order. `tools/prepare_sidebar_td.py` runs first and asserts
# the extraction is still prepared (see its docstring);
# `tools/patch_sidebar_td.py` is the post-step.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_sidebar_td.py" cpp/extracted/sidebar_td
find "$root/cpp/extracted/sidebar_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/sidebar_td
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-isystem",
        os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]

files = ["sidebarstub.cpp", "sidebar_td.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f sidebar_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o sidebar_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/sidebar_td/sidebar_td.raw.rs /tmp/cnc_sidebar_td.1.rs --bitfields cpp/extracted/sidebar_td/bitfields.json
python3 tools/patch_sidebar_td.py /tmp/cnc_sidebar_td.1.rs /tmp/cnc_sidebar_td.2.rs
mkdir -p rust/cnc_sidebar_td/generated
cp /tmp/cnc_sidebar_td.2.rs rust/cnc_sidebar_td/src/generated.rs
cp cpp/extracted/sidebar_td/sidebar_td.raw.rs rust/cnc_sidebar_td/generated/sidebar_td.raw.rs
rm -f cpp/extracted/sidebar_td/compile_commands.json cpp/extracted/sidebar_td/sidebar_td.raw.rs \
      cpp/extracted/sidebar_td/sidebarstub.o cpp/extracted/sidebar_td/sidebar_td.o
echo "done"
