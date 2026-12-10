#!/usr/bin/env bash
# Re-translate cpp/extracted/goptions (`GameOptionsClass`, the Red Alert
# game options dialog).
#
# Closure: goptions.cpp, its goptions.h, and goptionsstub.h -- the flattened
# `GadgetClass`/`ControlClass`/`ToggleClass`/`TextButtonClass` gadget list
# with the shipped constructor, `Add_Tail`, `Draw_All`, `Delete_List`,
# `Turn_On`/`Turn_Off` and `Set_Text` bodies, the narrowed `OptionsClass`
# base (only `Save_Settings` is reached), and the scripted session/scenario/
# palette/theme/map/sub-dialog closure. `goptionsstub.cpp` is the harness's
# second TU and is not translated.
#
# `tools/prepare_goptions.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, the shipped dialog headers gone,
# the extraction compiles to 0 errors under the shipped release defines,
# every closure name is reached, and the stub carries exactly that closure
# with the shipped input constants (`RESFACTOR` 2, `WINDOW_EDITOR` 5,
# `TPF_BUTTON` 0x0116, `KN_ESC` 0x1B, `KN_UP` 0x26, `KN_DOWN` 0x28,
# `KN_RETURN` 0x0D, `KN_BUTTON` 0x8000, `LEFTPRESS` 1, `RIGHTPRESS` 0x10,
# `GAME_NORMAL` 0, `GAME_INTERNET` 4, `GAME_SKIRMISH` 5,
# `THEME_PICK_ANOTHER` -2).
#
# `tools/patch_goptions_output.py` is the second post-step. It asserts the
# shape and every shipped constant, rebuilds the flattened gadget prefixes,
# restores the dropped base constructors, rebinds the flattened base calls,
# and routes the closure inputs onto the crate recorders.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_goptions.py" cpp/extracted/goptions

cd cpp/extracted/goptions
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/goptions", "file": "goptions.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DENGLISH","-DWIN32","-DNDEBUG","-D_WINDOWS","-D_USRDLL","-DREDALERT_EXPORTS","-I.","-isystem","$root/cpp/win32shim","-c","goptions.cpp","-o","goptions.o"]}]
JSON2
rm -f goptions.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o goptions.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/goptions/goptions.raw.rs /tmp/cnc_goptions.1.rs
python3 tools/patch_goptions_output.py /tmp/cnc_goptions.1.rs /tmp/cnc_goptions.2.rs
cp /tmp/cnc_goptions.2.rs rust/cnc_goptions/src/generated.rs
mkdir -p rust/cnc_goptions/generated
cp cpp/extracted/goptions/goptions.raw.rs rust/cnc_goptions/generated/goptions.raw.rs
rm -f cpp/extracted/goptions/compile_commands.json cpp/extracted/goptions/goptions.raw.rs cpp/extracted/goptions/goptions.o
echo "done"
