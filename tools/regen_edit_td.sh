#!/usr/bin/env bash
# Re-translate cpp/extracted/edit_td (`EditClass`, TiberianDawn).
# Closure: edit.cpp, its edit.h, and editstub.h/editstub.cpp -- the
# de-virtualised GadgetClass/ControlClass chain, the gadget statics, the
# drawing/font recorders and the keyboard ASCII seam. `editstub.cpp` is the
# harness's second TU and is compiled, not translated.
#
# `tools/prepare_edit_td.py` runs first and asserts the extraction is still
# prepared: it pins the TD `EditStyle`/`TPF_*` constants from EDIT.H/DEFINES.H
# and casts the `key &= ~WWKEY_VK_BIT` assignment cpp2rust cannot lower.
#
# `tools/patch_edit_td_output.py` is the second post-step and asserts the shape
# and every shipped behaviour, restoring the flattened base prefix and the two
# constructor chains, rebinding every qualified base call, scoping the
# `cnc_support` shims cpp2rust leaves bare, replacing `ControlClass::Draw_Me`
# with the shipped `CONTROL.CPP:193-200` body, and stripping the varargs tail
# off `Fancy_Text_Print` (`FUNCTION.H:448-449`).
#
# Run it twice; `generated.rs` and `generated/edit.raw.rs` must be identical.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_edit_td.py" cpp/extracted/edit_td

cd cpp/extracted/edit_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/edit_td", "file": "edit.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","edit.cpp","-o","edit.o"]},
 {"directory": "$root/cpp/extracted/edit_td", "file": "editstub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","editstub.cpp","-o","editstub.o"]}]
JSON2
rm -f edit.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o edit.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/edit_td/edit.raw.rs /tmp/cnc_edit_td.1.rs
python3 tools/patch_edit_td_output.py /tmp/cnc_edit_td.1.rs /tmp/cnc_edit_td.2.rs
cp /tmp/cnc_edit_td.2.rs rust/cnc_edit_td/src/generated.rs
mkdir -p rust/cnc_edit_td/generated
cp cpp/extracted/edit_td/edit.raw.rs rust/cnc_edit_td/generated/edit.raw.rs
rm -f cpp/extracted/edit_td/compile_commands.json cpp/extracted/edit_td/edit.raw.rs cpp/extracted/edit_td/edit.o cpp/extracted/edit_td/editstub.o
echo "done"