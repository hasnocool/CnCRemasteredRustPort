#!/usr/bin/env bash
# Re-translate cpp/extracted/keyframe_td (KeyFrame Tiberian Dawn twin).
#
# The hazard: Red Alert's 2KEYFRAM uses different buffer sizes and a different
# Check_Use_Compressed_Shapes (hardcoded true with #if 1). This unit MUST use
# the Tiberian Dawn constants: INITIAL_BIG_SHAPE_BUFFER_SIZE 12000*1024,
# THEATER_BIG_SHAPE_BUFFER_SIZE 1000*1024, and the GlobalMemoryStatus check.
# tools/prepare_keyframe_td.py runs first and asserts the extraction is still
# prepared: function.h routed at keyframestub.h, the extraction compiling with
# 0 errors, the closure reached, and the stub carrying this closure rather than
# the Red Alert one.
#
# tools/patch_keyframe_td_output.py is the second post-step. It asserts the
# shape and every shipped constant value, failing with the constant's name on
# a disagreement.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_keyframe_td.py" cpp/extracted/keyframe_td
find "$root/cpp/extracted/keyframe_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/keyframe_td
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/keyframe_td", "file": "keyframe.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","keyframe.cpp","-o","keyframe.o"]}]
JSON
rm -f keyframe.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o keyframe.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/keyframe_td/keyframe.raw.rs /tmp/cnc_keyframe_td.1.rs
python3 tools/patch_keyframe_td_output.py /tmp/cnc_keyframe_td.1.rs /tmp/cnc_keyframe_td.2.rs
cp /tmp/cnc_keyframe_td.2.rs rust/cnc_keyframe_td/src/generated.rs
cp cpp/extracted/keyframe_td/keyframe.raw.rs rust/cnc_keyframe_td/generated/keyframe.raw.rs
rm -f cpp/extracted/keyframe_td/compile_commands.json cpp/extracted/keyframe_td/keyframe.raw.rs keyframe.o
echo "done"