#!/usr/bin/env bash
# Re-translate cpp/extracted/cheklist_td (`CheckListClass`, the Tiberian Dawn
# check-mark list box).
#
# Closure: cheklist.cpp, its cheklist.h, and chekliststub.h -- the flattened
# `ControlClass`/`ListClass` base (shipped constructors, `Action`,
# `Set_Selected_Index`, `Step_Selected_Index`, `Set_View_Index`, the reached
# `DynamicVectorClass` surface) plus the display/input inputs (`Get_Mouse_Y`,
# `Bound`, the font-derived line height). `chekliststub.cpp` is the harness's
# second TU and is not translated.
#
# `tools/prepare_cheklist_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, `list.h` gone, the extraction
# compiles to 0 errors under the compile_commands flags, every closure name is
# reached, and the stub carries exactly that closure with the shipped input
# constants (`CHECK_CHAR` '\3', `UNCHECK_CHAR` ' ', `LEFTPRESS` 1,
# `LEFTRELEASE` 4, `KEYBOARD` 0x100, `KN_UP` 0x1026, `KN_DOWN` 0x1028,
# `KN_BUTTON` 0x8000).
#
# `tools/patch_cheklist_td_output.py` is the second post-step. It asserts the
# shape and every shipped constant, rebuilds the flattened two-level layout,
# restores both dropped base constructors, and rebinds the base `Action` and
# `Flag_To_Redraw` calls the flattening made recursive.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_cheklist_td.py" cpp/extracted/cheklist_td

cd cpp/extracted/cheklist_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/cheklist_td", "file": "cheklist.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","cheklist.cpp","-o","cheklist.o"]}]
JSON2
rm -f cheklist.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o cheklist.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/cheklist_td/cheklist.raw.rs /tmp/cnc_cheklist_td.1.rs
python3 tools/patch_cheklist_td_output.py /tmp/cnc_cheklist_td.1.rs /tmp/cnc_cheklist_td.2.rs
cp /tmp/cnc_cheklist_td.2.rs rust/cnc_cheklist_td/src/generated.rs
mkdir -p rust/cnc_cheklist_td/generated
cp cpp/extracted/cheklist_td/cheklist.raw.rs rust/cnc_cheklist_td/generated/cheklist.raw.rs
rm -f cpp/extracted/cheklist_td/compile_commands.json cpp/extracted/cheklist_td/cheklist.raw.rs cpp/extracted/cheklist_td/cheklist.o
echo "done"
