#!/usr/bin/env bash
# Re-translate cpp/extracted/slider (`SliderClass`, the Red Alert copy).
# Closure: slider.cpp, its slider.h, and sliderstub.h -- the de-virtualised
# Gadget/Control/Gauge base plus the shape-button peers and the display
# recorders. `sliderstub.cpp` is the harness's second TU and is not translated.
#
# `tools/prepare_slider.py` runs first and asserts the extraction is still
# prepared: the umbrella routed at slider.h, gauge.h/shapebtn.h replaced by the
# stub, the extraction compiles to 0 errors under the compile_commands flags
# for both TUs, every closure name is reached, and the stub carries the shipped
# gauge 255/0 start state, the 4-pixel thumb floor and the two box styles.
#
# `tools/patch_slider_output.py` is the second post-step and asserts the shape
# and every shipped value, restoring the base constructor and destructor,
# rebinding the base calls the flattening made recursive, and routing the
# virtual gauge members and the display calls onto the slider's overrides and
# the crate recorders.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_slider.py" cpp/extracted/slider

cd cpp/extracted/slider
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/slider", "file": "slider.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","slider.cpp","-o","slider.o"]}]
JSON2
rm -f slider.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o slider.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/slider/slider.raw.rs /tmp/cnc_slider.1.rs
python3 tools/patch_slider_output.py /tmp/cnc_slider.1.rs /tmp/cnc_slider.2.rs
cp /tmp/cnc_slider.2.rs rust/cnc_slider/src/generated.rs
mkdir -p rust/cnc_slider/generated
cp cpp/extracted/slider/slider.raw.rs rust/cnc_slider/generated/slider.raw.rs
rm -f cpp/extracted/slider/compile_commands.json cpp/extracted/slider/slider.raw.rs cpp/extracted/slider/slider.o
echo "done"
