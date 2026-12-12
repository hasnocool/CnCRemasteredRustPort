#!/usr/bin/env bash
# Re-translate cpp/extracted/sidebarglyphx (`SidebarGlyphxClass` from
# REDALERT/SIDEBARGlyphx.CPP, 308 own live lines under shipped defines).
#
# Closure: sidebarglyphx.cpp, its sidebarglyphx.h, sidebarglyphxstub.h and
# sidebarglyphxstub.cpp -- the recorder closure (factories, house, techno
# types, events, speech, Straw/Pipe buffer) translated with the unit so both
# halves of the differential harness run the same closure.
#
# `sidebarglyphx.cpp` is the last TU, so the post-step's numeric suffixes are
# stable for that order. `tools/prepare_sidebarglyphx.py` runs first and
# asserts the extraction is still prepared (see its docstring);
# `tools/patch_sidebarglyphx.py` is the post-step.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_sidebarglyphx.py" cpp/extracted/sidebarglyphx
find "$root/cpp/extracted/sidebarglyphx" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/sidebarglyphx
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-isystem",
        os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]

files = ["sidebarglyphxstub.cpp", "sidebarglyphx.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f sidebarglyphx.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o sidebarglyphx.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/sidebarglyphx/sidebarglyphx.raw.rs /tmp/cnc_sidebarglyphx.1.rs
python3 tools/patch_sidebarglyphx.py /tmp/cnc_sidebarglyphx.1.rs /tmp/cnc_sidebarglyphx.2.rs
mkdir -p rust/cnc_sidebarglyphx/generated
cp /tmp/cnc_sidebarglyphx.2.rs rust/cnc_sidebarglyphx/src/generated.rs
cp cpp/extracted/sidebarglyphx/sidebarglyphx.raw.rs rust/cnc_sidebarglyphx/generated/sidebarglyphx.raw.rs
rm -f cpp/extracted/sidebarglyphx/compile_commands.json cpp/extracted/sidebarglyphx/sidebarglyphx.raw.rs \
      cpp/extracted/sidebarglyphx/sidebarglyphxstub.o cpp/extracted/sidebarglyphx/sidebarglyphx.o
echo "done"
