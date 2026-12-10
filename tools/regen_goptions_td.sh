#!/usr/bin/env bash
# Re-translate cpp/extracted/goptions_td (`GameOptionsClass`, the Tiberian
# Dawn game options dialog, plus its own `Draw_Caption`).
#
# Closure: goptions.cpp, its goptions.h, and goptionsstub.h -- the flattened
# `GadgetClass`/`ControlClass`/`ToggleClass`/`TextButtonClass` gadget list
# with the shipped constructor, `Add_Tail`, `Draw_All`, `Delete_List`,
# `Turn_On`/`Turn_Off` and `Set_Text` bodies, the narrowed `OptionsClass`
# base (only the constructor is reached), and the scripted game/scenario/
# palette/theme/map/sub-dialog closure. `goptionsstub.cpp` is the harness's
# second TU and is not translated.
#
# `tools/prepare_goptions_td.py` runs first and asserts the extraction is
# still prepared: `function.h` routed at the stub, the shipped dialog headers
# gone, the memset macro planted, the extraction compiles to 0 errors, every
# closure name is reached, and the stub carries exactly that closure with
# the shipped input constants (`WINDOW_EDITOR` 5, `BOXSTYLE_GREEN_BORDER`
# 11, the `OPTION_*` filigree numbers, `CC_GREEN` 3, `DKGREY` 13,
# `KN_ESC` 0x101B, `KN_UP` 0x1026, `KN_DOWN` 0x1028, `KN_RETURN` 0x100D,
# `KN_BUTTON` 0x8000, `GAME_NORMAL` 0, `GAME_INTERNET` 4,
# `THEME_PICK_ANOTHER` -2).
#
# `tools/patch_goptions_td_output.py` is the second post-step. It asserts the
# shape and every shipped constant, rebuilds the flattened gadget prefixes,
# restores the dropped base constructors, rebinds the flattened base calls,
# rewrites the boxed-varargs fancy-print and sprintf calls onto the crate
# recorders, and routes the closure inputs onto the crate recorders.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_goptions_td.py" cpp/extracted/goptions_td

cd cpp/extracted/goptions_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/goptions_td", "file": "goptions.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","goptions.cpp","-o","goptions.o"]}]
JSON2
rm -f goptions.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o goptions.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/goptions_td/goptions.raw.rs /tmp/cnc_goptions_td.1.rs
python3 tools/patch_goptions_td_output.py /tmp/cnc_goptions_td.1.rs /tmp/cnc_goptions_td.2.rs
cp /tmp/cnc_goptions_td.2.rs rust/cnc_goptions_td/src/generated.rs
mkdir -p rust/cnc_goptions_td/generated
cp cpp/extracted/goptions_td/goptions.raw.rs rust/cnc_goptions_td/generated/goptions.raw.rs
rm -f cpp/extracted/goptions_td/compile_commands.json cpp/extracted/goptions_td/goptions.raw.rs cpp/extracted/goptions_td/goptions.o
echo "done"
