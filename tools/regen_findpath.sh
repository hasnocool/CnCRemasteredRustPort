#!/usr/bin/env bash
# Re-translate cpp/extracted/findpath (`FootClass` pathfinding from
# REDALERT/FINDPATH.CPP).
#
# Closure: `findpath.cpp` and its header, plus `findpathstub.h` -- the
# cell/coordinate/facing/move spellings at shipped widths, PathType, the
# AdjacentCell table, and the de-virtualised FootClass/Session/Map/Team
# surface with the CNC_Findpath_* recorder state. `findpathstub.cpp` is
# harness-only state and is not a translation unit.
#
#   1. `tools/prepare_findpath.py` runs first and asserts the extraction is
#      still prepared: umbrella routed, every member present, both TUs at
#      0 errors, shipped constants pinned.
#   2. `tools/patch_findpath_output.py` is the post-step: it asserts the
#      shipped shape and defines the stub globals/recordings in Rust.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_findpath.py" cpp/extracted/findpath
find "$root/cpp/extracted/findpath" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/findpath
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/findpath", "file": "findpath.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","findpath.cpp","-o","findpath.o"]}]
JSON2
rm -f findpath.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o findpath.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/findpath/findpath.raw.rs /tmp/cnc_findpath.1.rs
python3 tools/patch_findpath_output.py /tmp/cnc_findpath.1.rs /tmp/cnc_findpath.2.rs
mkdir -p rust/cnc_findpath/src rust/cnc_findpath/generated
cp /tmp/cnc_findpath.2.rs rust/cnc_findpath/src/generated.rs
cp cpp/extracted/findpath/findpath.raw.rs rust/cnc_findpath/generated/findpath.raw.rs
rm -f cpp/extracted/findpath/compile_commands.json cpp/extracted/findpath/findpath.raw.rs cpp/extracted/findpath/findpath.o
echo "done"
