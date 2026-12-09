#!/usr/bin/env bash
# Re-translate cpp/extracted/slider_td (`SliderClass`, Tiberian Dawn twin).
# Closure: slider.cpp, its slider.h, and sliderstub.h -- the de-virtualised
# GadgetClass/ControlClass/GaugeClass chain plus the ShapeButtonClass peer and
# the MixFileClass lookup. `sliderstub.cpp` is the closure's state and display
# TU: the gadget statics, the two shape-button peers, the shape lookup and the
# recorders. It is translated with the module so the Rust side owns the same
# state.
#
# `tools/prepare_slider_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, the shipped gauge/shapebtn headers
# gone, the extraction compiles to 0 errors under the compile_commands flags for
# both TUs, every closure name is reached, and the stub carries exactly that
# closure (`BOXSTYLE_GREEN_DOWN` 6, `BOXSTYLE_GREEN_RAISED` 7,
# `CC_BRIGHT_GREEN` 167, the FlagEnum bits and the key constants).
#
# `tools/patch_slider_td_output.py` is the second post-step and asserts the
# shape, the constants and the shipped pixel arithmetic, restores the four base
# constructors, rebinds the qualified base and virtual calls the flattening made
# recursive, and exposes stable names for the translated closure state.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_slider_td.py" cpp/extracted/slider_td

cd cpp/extracted/slider_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/slider_td", "file": "slider.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","slider.cpp","-o","slider.o"]},
 {"directory": "$root/cpp/extracted/slider_td", "file": "sliderstub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","sliderstub.cpp","-o","sliderstub.o"]}]
JSON2
rm -f slider.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o slider.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/slider_td/slider.raw.rs /tmp/cnc_slider_td.1.rs
python3 tools/patch_slider_td_output.py /tmp/cnc_slider_td.1.rs /tmp/cnc_slider_td.2.rs
cp /tmp/cnc_slider_td.2.rs rust/cnc_slider_td/src/generated.rs
cp cpp/extracted/slider_td/slider.raw.rs rust/cnc_slider_td/generated/slider.raw.rs
rm -f cpp/extracted/slider_td/compile_commands.json cpp/extracted/slider_td/slider.raw.rs cpp/extracted/slider_td/slider.o cpp/extracted/slider_td/sliderstub.o
echo "done"
