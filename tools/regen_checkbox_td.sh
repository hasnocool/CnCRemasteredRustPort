#!/usr/bin/env bash
# Re-translate cpp/extracted/checkbox_td (`CheckBoxClass` Tiberian Dawn twin).
# Closure: checkbox.cpp, its checkbox.h, and checkboxstub.h -- the de-virtualised
# ToggleClass plus the display recorders. `checkboxstub.cpp` is the harness's
# second TU and is not translated.
#
# `tools/prepare_checkbox_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, `toggle.h` gone, the extraction
# compiles to 0 errors under the compile_commands flags, every closure name is
# reached, and the stub carries exactly that closure (`BOXSTYLE_GREEN_DOWN` 6,
# `DKGREY` 13, `BLACK` 12, the constructor's 7 by 7).
#
# `tools/patch_checkbox_td_output.py` is the second post-step and asserts the
# shape and every shipped constant, restoring the constructor and rebinding the
# base `ToggleClass::Draw_Me` call the flattening made recursive.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_checkbox_td.py" cpp/extracted/checkbox_td

cd cpp/extracted/checkbox_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/checkbox_td", "file": "checkbox.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","checkbox.cpp","-o","checkbox.o"]}]
JSON2
rm -f checkbox.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o checkbox.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/checkbox_td/checkbox.raw.rs /tmp/cnc_checkbox_td.1.rs
python3 tools/patch_checkbox_td_output.py /tmp/cnc_checkbox_td.1.rs /tmp/cnc_checkbox_td.2.rs
cp /tmp/cnc_checkbox_td.2.rs rust/cnc_checkbox_td/src/generated.rs
cp cpp/extracted/checkbox_td/checkbox.raw.rs rust/cnc_checkbox_td/generated/checkbox.raw.rs
rm -f cpp/extracted/checkbox_td/compile_commands.json cpp/extracted/checkbox_td/checkbox.raw.rs cpp/extracted/checkbox_td/checkbox.o
echo "done"
