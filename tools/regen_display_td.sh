#!/usr/bin/env bash
# Re-translate cpp/extracted/display_td_td (`DisplayClass` from TIBERIANDAWN/DISPLAY.CPP,
# 1910 own live lines under shipped defines).
#
# Closure: display_td.cpp, its display_td.h, displaystub.h/displaymapstub.h and
# displaystub.cpp -- the de-virtualised recorder closure (MapClass base,
# cell/object/house model, layers, gadget, palette/MFCD/INI recorders)
# translated with the unit so both halves of the differential harness run
# the same closure.
#
# `display_td.cpp` is the last TU, so the post-step's numeric suffixes are
# stable for that order. `tools/prepare_display_td.py` runs first and asserts
# the extraction is still prepared; `tools/patch_display_td.py` is the post-step.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_display_td.py" cpp/extracted/display_td
find "$root/cpp/extracted/display_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/display_td
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-isystem",
        os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]

files = ["displaystub.cpp", "display_td.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f display_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o display_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/display_td/display_td.raw.rs /tmp/cnc_display_td.1.rs
python3 tools/patch_display_td.py /tmp/cnc_display_td.1.rs /tmp/cnc_display_td.2.rs
mkdir -p rust/cnc_display_td/generated
cp /tmp/cnc_display_td.2.rs rust/cnc_display_td/src/generated.rs
cp cpp/extracted/display_td/display_td.raw.rs rust/cnc_display_td/generated/display_td.raw.rs
rm -f cpp/extracted/display_td/compile_commands.json cpp/extracted/display_td/display_td.raw.rs \
      cpp/extracted/display_td/displaystub.o cpp/extracted/display_td/display_td.o
echo "done"
