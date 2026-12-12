#!/usr/bin/env bash
# Re-translate cpp/extracted/sidebarglyphx_td (`SidebarGlyphxClass` from
# TIBERIANDAWN/SIDEBARGlyphx.CPP, 314 own live lines under shipped defines).
#
# Closure: sidebarglyphx_td.cpp, its sidebarglyphx_td.h, sidebarglyphxstub.h and
# sidebarglyphxstub.cpp -- the recorder closure (factories, house, techno
# types, events, speech, FileClass buffer) translated with the unit so both
# halves of the differential harness run the same closure.
#
# `sidebarglyphx_td.cpp` is the last TU, so the post-step's numeric suffixes are
# stable for that order. `tools/prepare_sidebarglyphx_td.py` runs first and
# asserts the extraction is still prepared (see its docstring);
# `tools/patch_sidebarglyphx_td.py` is the post-step.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_sidebarglyphx_td.py" cpp/extracted/sidebarglyphx_td
find "$root/cpp/extracted/sidebarglyphx_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/sidebarglyphx_td
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-isystem",
        os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]

files = ["sidebarglyphxstub.cpp", "sidebarglyphx_td.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f sidebarglyphx_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o sidebarglyphx_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/sidebarglyphx_td/sidebarglyphx_td.raw.rs /tmp/cnc_sidebarglyphx_td.1.rs
python3 tools/patch_sidebarglyphx_td.py /tmp/cnc_sidebarglyphx_td.1.rs /tmp/cnc_sidebarglyphx_td.2.rs
mkdir -p rust/cnc_sidebarglyphx_td/generated
cp /tmp/cnc_sidebarglyphx_td.2.rs rust/cnc_sidebarglyphx_td/src/generated.rs
cp cpp/extracted/sidebarglyphx_td/sidebarglyphx_td.raw.rs rust/cnc_sidebarglyphx_td/generated/sidebarglyphx_td.raw.rs
rm -f cpp/extracted/sidebarglyphx_td/compile_commands.json cpp/extracted/sidebarglyphx_td/sidebarglyphx_td.raw.rs \
      cpp/extracted/sidebarglyphx_td/sidebarglyphxstub.o cpp/extracted/sidebarglyphx_td/sidebarglyphx_td.o
echo "done"
