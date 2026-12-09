#!/usr/bin/env bash
# Re-translate cpp/extracted/cheklist (`CheckListClass`, the Red Alert
# check-mark list box).
#
# Closure: cheklist.cpp, its cheklist.h, and chekliststub.h -- the flattened
# `ControlClass`/`ListClass` base (shipped constructors, `Action`,
# `Add_Item`/`Remove_Item`/`Current_Item`/`Get_Item`/
# `Set_Selected_Index`/`Step_Selected_Index`/`Set_View_Index`, the reached
# `DynamicVectorClass` surface) plus the display/input inputs (`Get_Mouse_Y`,
# `Bound`, the font-derived line height) and `GadgetClass::Get_Color_Scheme`.
# `chekliststub.cpp` is the harness's second TU and is not translated.
#
# `tools/prepare_cheklist.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, `list.h` gone, the extraction
# compiles to 0 errors under the shipped release defines, every closure name
# is reached, and the stub carries exactly that closure with the shipped input
# constants (`CHECK_CHAR` '\3', `UNCHECK_CHAR` ' ', `LEFTPRESS` 1,
# `LEFTRELEASE` 4, `KEYBOARD` 0x100, `KN_UP` 0x26, `KN_DOWN` 0x28,
# `KN_BUTTON` 0x8000, `TPF_MEDIUM_COLOR` 0x1000, `TPF_BRIGHT_COLOR` 0x2000,
# `TPF_USE_GRAD_PAL` 0x4000, `TBLACK` 0, `TXT_NONE` 0).
#
# `tools/patch_cheklist_output.py` is the second post-step. It asserts the
# shape and every shipped constant, rebuilds the flattened two-level layout,
# restores both dropped base constructors and the destructor, rebinds the
# base calls the flattening made recursive, and routes the closure inputs
# onto the crate recorders.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_cheklist.py" cpp/extracted/cheklist

cd cpp/extracted/cheklist
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/cheklist", "file": "cheklist.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DENGLISH","-DWIN32","-DNDEBUG","-D_WINDOWS","-D_USRDLL","-DREDALERT_EXPORTS","-I.","-isystem","$root/cpp/win32shim","-c","cheklist.cpp","-o","cheklist.o"]}]
JSON2
rm -f cheklist.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o cheklist.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/cheklist/cheklist.raw.rs /tmp/cnc_cheklist.1.rs
python3 tools/patch_cheklist_output.py /tmp/cnc_cheklist.1.rs /tmp/cnc_cheklist.2.rs
cp /tmp/cnc_cheklist.2.rs rust/cnc_cheklist/src/generated.rs
mkdir -p rust/cnc_cheklist/generated
cp cpp/extracted/cheklist/cheklist.raw.rs rust/cnc_cheklist/generated/cheklist.raw.rs
rm -f cpp/extracted/cheklist/compile_commands.json cpp/extracted/cheklist/cheklist.raw.rs cpp/extracted/cheklist/cheklist.o
echo "done"
