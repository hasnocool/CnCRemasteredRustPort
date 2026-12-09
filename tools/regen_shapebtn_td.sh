#!/usr/bin/env bash
# Re-translate cpp/extracted/shapebtn_td (`ShapeButtonClass` Tiberian Dawn).
# Closure: shapebtn.cpp, its shapebtn.h, and shapebtnstub.h -- the
# de-virtualised ControlClass/ToggleClass bases plus the shape-file helpers.
# `shapebtnstub.cpp` is the harness's second TU and is not translated.
#
# `tools/prepare_shapebtn_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, `toggle.h` gone, the extraction
# compiles to 0 errors under the compile_commands flags, every closure name is
# reached, and the stub carries exactly that closure (`UP_SHAPE` 0,
# `DOWN_SHAPE` 1, `DISABLED_SHAPE` 2, `WINDOW_MAIN` 0, `SHAPE_NORMAL` 0).
#
# `tools/patch_shapebtn_td_output.py` is the second post-step and asserts the
# shape and every shipped constant, flattening the two base levels and
# restoring the shipped constructors and the qualified `ControlClass::Draw_Me`
# call the translation left recursive.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_shapebtn_td.py" cpp/extracted/shapebtn_td

cd cpp/extracted/shapebtn_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/shapebtn_td", "file": "shapebtn.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","shapebtn.cpp","-o","shapebtn.o"]}]
JSON2
rm -f shapebtn.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o shapebtn.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/shapebtn_td/shapebtn.raw.rs /tmp/cnc_shapebtn_td.1.rs
python3 tools/patch_shapebtn_td_output.py /tmp/cnc_shapebtn_td.1.rs /tmp/cnc_shapebtn_td.2.rs
cp /tmp/cnc_shapebtn_td.2.rs rust/cnc_shapebtn_td/src/generated.rs
cp cpp/extracted/shapebtn_td/shapebtn.raw.rs rust/cnc_shapebtn_td/generated/shapebtn_td.raw.rs
rm -f cpp/extracted/shapebtn_td/compile_commands.json cpp/extracted/shapebtn_td/shapebtn.raw.rs cpp/extracted/shapebtn_td/shapebtn.o
echo "done"
