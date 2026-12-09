#!/usr/bin/env bash
# Re-translate cpp/extracted/control (`ControlClass`, Red Alert).
# Closure: control.cpp, its control.h, and controlstub.h -- the de-virtualised
# GadgetClass (constructors, Action, Draw_Me, Sticky_Process, Get_ID) plus the
# recorded Peer_To_Peer. `controlstub.cpp` is the harness's second TU and is
# compiled, not translated.
#
# `tools/prepare_control.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at control.h, `gadget.h` gone, the extraction
# compiles to 0 errors under the compile_commands flags, every closure name is
# reached, and the stub carries exactly that closure (`KN_NONE` 0,
# `KN_BUTTON` 0x8000, the three FlagEnum bits).
#
# `tools/patch_control_output.py` is the second post-step and asserts the shape
# and every shipped behaviour, restoring the copy constructor and the
# `Peer->Draw_Me()` notification the flattening cannot spell.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_control.py" cpp/extracted/control

cd cpp/extracted/control
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/control", "file": "control.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","control.cpp","-o","control.o"]}]
JSON2
rm -f control.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o control.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/control/control.raw.rs /tmp/cnc_control.1.rs
python3 tools/patch_control_output.py /tmp/cnc_control.1.rs /tmp/cnc_control.2.rs
mkdir -p rust/cnc_control/generated
cp /tmp/cnc_control.2.rs rust/cnc_control/src/generated.rs
cp cpp/extracted/control/control.raw.rs rust/cnc_control/generated/control.raw.rs
rm -f cpp/extracted/control/compile_commands.json cpp/extracted/control/control.raw.rs cpp/extracted/control/control.o
echo "done"
