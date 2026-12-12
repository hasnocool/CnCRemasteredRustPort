#!/usr/bin/env bash
# Re-translate cpp/extracted/mouse_td (`MouseClass` Tiberian Dawn).
# Closure: mouse.cpp, its mouse.h, and mousestub.h -- the de-virtualised
# ScrollClass, the countdown timer over a harness-owned tick source, the
# MOUSE.SHP load path and the cursor recorders. `mousestub.cpp` is the harness's
# second TU and is not translated.
#
# `tools/prepare_mouse_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, `stage.h`/`scroll.h` gone, the
# extraction compiles to 0 errors under the compile_commands flags, every
# closure name is reached, the stub carries exactly that closure, and the one
# raw vtable read is isolated in `mousestub.cpp` (not in the module's body).
#
# `tools/patch_mouse_td_output.py` is the second post-step and asserts the shape,
# the four pinned `MouseControl` entries, `MOUSE_NORMAL` 0, `MOUSE_AREA_GUARD`
# 33 and `MOUSE_COUNT` 34, rebinds the three base calls the flattening made
# recursive, and supplies the closure hooks the stub header declares.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_mouse_td.py" cpp/extracted/mouse_td
find "$root/cpp/extracted/mouse_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/mouse_td
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/mouse_td", "file": "mouse.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","mouse.cpp","-o","mouse.o"]}]
JSON
rm -f mouse.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o mouse.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/mouse_td/mouse.raw.rs /tmp/cnc_mouse_td.1.rs
python3 tools/patch_mouse_td_output.py /tmp/cnc_mouse_td.1.rs /tmp/cnc_mouse_td.2.rs
cp /tmp/cnc_mouse_td.2.rs rust/cnc_mouse_td/src/generated.rs
cp cpp/extracted/mouse_td/mouse.raw.rs rust/cnc_mouse_td/generated/mouse.raw.rs
rm -f cpp/extracted/mouse_td/compile_commands.json cpp/extracted/mouse_td/mouse.raw.rs cpp/extracted/mouse_td/mouse.o
echo "done"
