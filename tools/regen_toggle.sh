#!/usr/bin/env bash
# Re-translate cpp/extracted/toggle (`ToggleClass` from REDALERT/TOGGLE.CPP).
# Closure: toggle.cpp, its toggle.h, and togglestub.h -- the de-virtualised
# ControlClass (with GadgetClass's reached members flattened in).
# `togglestub.cpp` is the harness's second TU and is not translated.
#
# `tools/prepare_toggle.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the header, `control.h` replaced by the
# stub, the extraction compiles to 0 errors under the compile_commands flags,
# every closure name is reached, and the stub carries exactly that closure
# (`LEFTPRESS` 1, `LEFTRELEASE` 4, `KN_NONE` 0, `KN_BUTTON` 0x8000).
#
# `tools/patch_toggle_output.py` is the second post-step and asserts the shape
# and every shipped branch, restoring the base constructor call, defining the
# sticky pointer, and rebinding the flattened base calls.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_toggle.py" cpp/extracted/toggle

cd cpp/extracted/toggle
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/toggle", "file": "toggle.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","toggle.cpp","-o","toggle.o"]}]
JSON2
rm -f toggle.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o toggle.raw.rs
cd "$root"
mkdir -p rust/cnc_toggle/generated
python3 tools/normalize_cpp2rust.py cpp/extracted/toggle/toggle.raw.rs /tmp/cnc_toggle.1.rs --bitfields cpp/extracted/toggle/bitfields.json
python3 tools/patch_toggle_output.py /tmp/cnc_toggle.1.rs /tmp/cnc_toggle.2.rs
cp /tmp/cnc_toggle.2.rs rust/cnc_toggle/src/generated.rs
cp cpp/extracted/toggle/toggle.raw.rs rust/cnc_toggle/generated/toggle.raw.rs
rm -f cpp/extracted/toggle/compile_commands.json cpp/extracted/toggle/toggle.raw.rs cpp/extracted/toggle/toggle.o
echo "done"
