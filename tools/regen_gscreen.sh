#!/usr/bin/env bash
# Re-translate cpp/extracted/gscreen (`GScreenClass`, Red Alert).
# Closure: gscreen.cpp, its gscreen.h, and gscreenstub.h/gscreenstub.cpp -- the
# de-virtualised input list, the display pages, the window/map/session
# recorders and the scripted key sources. `gscreenstub.cpp` is the harness's
# second TU and is compiled, not translated.
#
# `tools/prepare_gscreen.py` runs first and asserts the extraction is still
# prepared: it pins the RA `THEATER_NONE`/`ICON_PIXEL_W`/gadget/key constants
# from the shipped headers and checks the header adaptations (the unused pure
# hooks are dropped, `AI`/`Draw_It` carry the recorder seam).
#
# `tools/patch_gscreen_output.py` is the second post-step and asserts the
# shape and every shipped behaviour, restoring the flattened
# `GraphicViewPortClass` prefix, the removed buffer-constructor spelling, the
# buffer-to-viewport casts, and publishing the members the crate wrapper
# calls. The inline `AI`/`Draw_It` bodies are emitted by cpp2rust itself:
# prepare moves them out-of-line into gscreen.cpp
# (`tools/inline_virtuals.py`) and writes hierarchy.json for the normaliser.
#
# Run it twice; `generated.rs` and `generated/gscreen.raw.rs` must be identical.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_gscreen.py" cpp/extracted/gscreen
find "$root/cpp/extracted/gscreen" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/gscreen
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/gscreen", "file": "gscreen.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","gscreen.cpp","-o","gscreen.o"]},
 {"directory": "$root/cpp/extracted/gscreen", "file": "gscreenstub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","gscreenstub.cpp","-o","gscreenstub.o"]}]
JSON2
rm -f gscreen.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o gscreen.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/gscreen/gscreen.raw.rs /tmp/cnc_gscreen.1.rs --hierarchy cpp/extracted/gscreen/hierarchy.json
python3 tools/patch_gscreen_output.py /tmp/cnc_gscreen.1.rs /tmp/cnc_gscreen.2.rs
cp /tmp/cnc_gscreen.2.rs rust/cnc_gscreen/src/generated.rs
mkdir -p rust/cnc_gscreen/generated
cp cpp/extracted/gscreen/gscreen.raw.rs rust/cnc_gscreen/generated/gscreen.raw.rs
rm -f cpp/extracted/gscreen/compile_commands.json cpp/extracted/gscreen/gscreen.raw.rs cpp/extracted/gscreen/gscreen.o cpp/extracted/gscreen/gscreenstub.o
echo "done"
