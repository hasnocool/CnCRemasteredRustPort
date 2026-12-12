#!/usr/bin/env bash
# Re-translate cpp/extracted/coord_td (the coordinate system, Tiberian Dawn twin).
#
# The twin's constants are the hazard, and both post-steps assert them:
# `MAP_CELL_W`/`MAP_CELL_H` are 64 (Red Alert's are 128) and `DIR_MAX` is 254
# (Red Alert's is 255). `tools/prepare_coord_td.py` runs first and asserts the
# extraction is still prepared: `function.h` routed at `coord.h`, the two MSVC
# `__asm` blocks re-spelled as integer expressions, the dead `#pragma aux` block
# gone, the extraction compiling with 0 errors, the closure reached, and the
# stub carrying this closure rather than the Red Alert one.
#
# `tools/patch_coord_td_output.py` is the second post-step. It asserts the
# shape, the one `Coord_Spillage_List` overload, and every shipped constant
# value, failing with the constant's name on a disagreement.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_coord_td.py" cpp/extracted/coord_td
find "$root/cpp/extracted/coord_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/coord_td
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/coord_td", "file": "coord.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","coord.cpp","-o","coord.o"]}]
JSON
rm -f coord.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o coord.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/coord_td/coord.raw.rs /tmp/cnc_coord_td.1.rs
python3 tools/patch_coord_td_output.py /tmp/cnc_coord_td.1.rs /tmp/cnc_coord_td.2.rs
cp /tmp/cnc_coord_td.2.rs rust/cnc_coord_td/src/generated.rs
cp cpp/extracted/coord_td/coord.raw.rs rust/cnc_coord_td/generated/coord.raw.rs
rm -f cpp/extracted/coord_td/compile_commands.json cpp/extracted/coord_td/coord.raw.rs coord.o
echo "done"
