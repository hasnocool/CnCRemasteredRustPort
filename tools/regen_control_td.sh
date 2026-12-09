#!/usr/bin/env bash
# Re-translate cpp/extracted/control_td (`ControlClass`, the Tiberian Dawn
# copy). Closure: control.cpp, its control.h, and controlstub.h/controlstub.cpp
# -- the de-virtualised GadgetClass plus the sticky pointer and the peer
# notification recorder.
#
# `tools/prepare_control_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, `gadget.h` gone, the extraction
# compiles to 0 errors under the compile_commands flags for both TUs, every
# closure name is reached, and the stub carries exactly that closure
# (`LEFTPRESS` 1, `LEFTRELEASE` 4, `RIGHTPRESS` 16, `KN_NONE` 0, `KN_BUTTON`
# 0x8000).
#
# `tools/patch_control_td_output.py` is the second post-step and asserts the
# shape and every shipped constant, restoring the base `GadgetClass`
# constructor and rebinding the base `Draw_Me`/`Action` calls the flattening
# made recursive.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_control_td.py" cpp/extracted/control_td

cd cpp/extracted/control_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/control_td", "file": "control.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","control.cpp","-o","control.o"]},
 {"directory": "$root/cpp/extracted/control_td", "file": "controlstub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","controlstub.cpp","-o","controlstub.o"]}]
JSON2
rm -f control.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o control.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/control_td/control.raw.rs /tmp/cnc_control_td.1.rs
python3 tools/patch_control_td_output.py /tmp/cnc_control_td.1.rs /tmp/cnc_control_td.2.rs
cp /tmp/cnc_control_td.2.rs rust/cnc_control_td/src/generated.rs
mkdir -p rust/cnc_control_td/generated
cp cpp/extracted/control_td/control.raw.rs rust/cnc_control_td/generated/control.raw.rs
rm -f cpp/extracted/control_td/compile_commands.json cpp/extracted/control_td/control.raw.rs cpp/extracted/control_td/control.o cpp/extracted/control_td/controlstub.o
echo "done"
