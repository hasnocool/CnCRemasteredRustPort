#!/usr/bin/env bash
# Re-translate cpp/extracted/edit (`EditClass`, Red Alert).
# Closure: edit.cpp, its edit.h, and editstub.h/editstub.cpp -- the
# de-virtualised GadgetClass/ControlClass chain, the gadget statics, the
# drawing/font recorders and the keyboard ASCII seam. `editstub.cpp` is the
# harness's second TU and is compiled, not translated.
#
# `tools/prepare_edit.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at edit.h, the stub inserted, the extraction
# compiles to 0 errors under the compile_commands flags for both TUs, every
# closure name is reached, and the stub carries exactly that closure.
#
# `tools/patch_edit_output.py` is the second post-step and asserts the shape
# and every shipped behaviour, restoring the flattened base prefix and the two
# constructor chains and rebinding every qualified base call.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_edit.py" cpp/extracted/edit

cd cpp/extracted/edit
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/edit", "file": "edit.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","edit.cpp","-o","edit.o"]},
 {"directory": "$root/cpp/extracted/edit", "file": "editstub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","editstub.cpp","-o","editstub.o"]}]
JSON2
rm -f edit.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o edit.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/edit/edit.raw.rs /tmp/cnc_edit.1.rs
python3 tools/patch_edit_output.py /tmp/cnc_edit.1.rs /tmp/cnc_edit.2.rs
cp /tmp/cnc_edit.2.rs rust/cnc_edit/src/generated.rs
mkdir -p rust/cnc_edit/generated
cp cpp/extracted/edit/edit.raw.rs rust/cnc_edit/generated/edit.raw.rs
rm -f cpp/extracted/edit/compile_commands.json cpp/extracted/edit/edit.raw.rs cpp/extracted/edit/edit.o cpp/extracted/edit/editstub.o
echo "done"
