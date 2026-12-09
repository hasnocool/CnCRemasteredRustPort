#!/usr/bin/env bash
# Re-translate cpp/extracted/confdlg_td (`ConfirmationClass`, the Tiberian Dawn
# confirmation dialog).
#
# The unit is one member, `ConfirmationClass::Process` (two overloads). The
# live body is `Process(int) -> return Process(Text_String(text))` plus the
# full `Process(char const *)` confirmation dialog (`Format_Window_String`,
# `Dialog_Box`/`Draw_Caption`, `TextButtonClass` buttons via `Add_Tail`, the
# `KN_LEFT`/`KN_RIGHT`/`KN_ESC`/`KN_RETURN` switch and the scripted `Input`
# loop). The closure is the gadget list and the window layer:
#
#   1. `function.h` is routed at `confdlg.h`, which includes `confdlgstub.h`
#      right after its guard. The stub carries the gadget classes with the
#      Tiberian Dawn constructor and `Add_Tail`/`Draw_All`/`Draw_Me` bodies,
#      `AllSurfaces.SurfacesRestored`, the viewport's `Get_Width`/`Get_Height`,
#      a scripted key source, and recorders for the window layer, the text
#      formatter and the fixed font metrics.
#   2. `tools/prepare_confdlg_td.py` runs first and asserts the extraction is
#      still prepared: umbrella routed, stub after the guard, the member
#      present, the stub carrying exactly the closure, 0 compile errors.
#   3. `tools/patch_confdlg_td_output.py` is the post-step. It asserts the
#      shipped values and call sites, then flattens the gadget base prefixes,
#      restores the base initialisers and routes the closure.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_confdlg_td.py" cpp/extracted/confdlg_td

cd cpp/extracted/confdlg_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/confdlg_td", "file": "confdlg.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","confdlg.cpp","-o","confdlg.o"]}]
JSON2
rm -f confdlg.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o confdlg.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/confdlg_td/confdlg.raw.rs /tmp/cnc_confdlg_td.1.rs
python3 tools/patch_confdlg_td_output.py /tmp/cnc_confdlg_td.1.rs /tmp/cnc_confdlg_td.2.rs
cp /tmp/cnc_confdlg_td.2.rs rust/cnc_confdlg_td/src/generated.rs
mkdir -p rust/cnc_confdlg_td/generated
cp cpp/extracted/confdlg_td/confdlg.raw.rs rust/cnc_confdlg_td/generated/confdlg_td.raw.rs
rm -f cpp/extracted/confdlg_td/compile_commands.json cpp/extracted/confdlg_td/confdlg.raw.rs cpp/extracted/confdlg_td/confdlg.o
echo "done"
