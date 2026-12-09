#!/usr/bin/env bash
# Re-translate cpp/extracted/shapebtn (`ShapeButtonClass`).
# Closure: shapebtn.cpp, its shapebtn.h, and shapebtnstub.h -- the
# de-virtualised GadgetClass/ControlClass/ToggleClass chain plus the display and
# shape recorders. `shapebtnstub.cpp` is the harness's second TU and is not
# translated.
#
# `tools/prepare_shapebtn.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, `toggle.h` gone, the extraction
# compiles to 0 errors under the compile_commands flags, every closure name is
# reached, and the stub carries exactly that closure (WINDOW_MAIN 0,
# SHAPE_NORMAL 0, the module's 0/1/2 shape enumerators).
#
# `tools/patch_shapebtn_output.py` is the second post-step and asserts the
# shape and every shipped constant, restoring the full flattened prefix, both
# base constructor chains, the qualified base draws and the LogicPage globals.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_shapebtn.py" cpp/extracted/shapebtn

cd cpp/extracted/shapebtn
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/shapebtn", "file": "shapebtn.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","shapebtn.cpp","-o","shapebtn.o"]}]
JSON2
rm -f shapebtn.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o shapebtn.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/shapebtn/shapebtn.raw.rs /tmp/cnc_shapebtn.1.rs
python3 tools/patch_shapebtn_output.py /tmp/cnc_shapebtn.1.rs /tmp/cnc_shapebtn.2.rs
mkdir -p rust/cnc_shapebtn/generated
cp /tmp/cnc_shapebtn.2.rs rust/cnc_shapebtn/src/generated.rs
cp cpp/extracted/shapebtn/shapebtn.raw.rs rust/cnc_shapebtn/generated/shapebtn.raw.rs
rm -f cpp/extracted/shapebtn/compile_commands.json cpp/extracted/shapebtn/shapebtn.raw.rs cpp/extracted/shapebtn/shapebtn.o
echo "done"
