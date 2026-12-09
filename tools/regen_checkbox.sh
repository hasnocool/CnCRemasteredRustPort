#!/usr/bin/env bash
# Re-translate cpp/extracted/checkbox (`CheckBoxClass` from REDALERT/CHECKBOX.CPP).
# Closure: checkbox.cpp, its checkbox.h, and checkboxstub.h -- the de-virtualised
# ToggleClass over the flattened ControlClass, plus the display recorders.
# `checkboxstub.cpp` is the harness's second TU and is not translated.
#
# `tools/prepare_checkbox.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, `toggle.h` gone, the extraction
# compiles to 0 errors under the compile_commands flags, every closure name is
# reached, and the stub carries exactly that closure (`BOXSTYLE_DOWN` 0,
# `DKGREY` 13, `LTGREEN` 4, `BLACK` 12, `LEFTPRESS` 1, `LEFTRELEASE` 4,
# `KN_NONE` 0, `KN_BUTTON` 0x8000, the constructor's 7 by 7).
#
# `tools/patch_checkbox_output.py` is the second post-step and asserts the
# shape and every shipped constant and branch, restoring both constructors,
# flattening the base fields into the two structs, and rebinding the qualified
# base calls the de-virtualisation made necessary.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_checkbox.py" cpp/extracted/checkbox

cd cpp/extracted/checkbox
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/checkbox", "file": "checkbox.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","checkbox.cpp","-o","checkbox.o"]}]
JSON2
rm -f checkbox.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o checkbox.raw.rs
cd "$root"
mkdir -p rust/cnc_checkbox/generated
python3 tools/normalize_cpp2rust.py cpp/extracted/checkbox/checkbox.raw.rs /tmp/cnc_checkbox.1.rs
python3 tools/patch_checkbox_output.py /tmp/cnc_checkbox.1.rs /tmp/cnc_checkbox.2.rs
cp /tmp/cnc_checkbox.2.rs rust/cnc_checkbox/src/generated.rs
cp cpp/extracted/checkbox/checkbox.raw.rs rust/cnc_checkbox/generated/checkbox.raw.rs
rm -f cpp/extracted/checkbox/compile_commands.json cpp/extracted/checkbox/checkbox.raw.rs cpp/extracted/checkbox/checkbox.o
echo "done"
