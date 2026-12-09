#!/usr/bin/env bash
# Re-translate cpp/extracted/visudlg_td (`VisualControlsClass`, the Tiberian
# Dawn visual-controls dialog twin).
#
# The unit is two members, `VisualControlsClass::Init` and
# `VisualControlsClass::Process`, and the closure is the gadget list, the four
# sliders, the two text buttons and the options store:
#
#   1. `function.h` is routed at `visudlg.h`, which includes `visudlgstub.h`
#      right after its guard and no longer includes the shipped `gadget.h`.
#      The stub carries the six gadget classes with the shipped constructors
#      and `Add_Tail`/`Draw_All`/`Draw_Me`/`Set_Value`/`Bump` bodies, the
#      shipped `OptionsClass` accessors, the fixed-point helpers, a scripted
#      key source and recorders for the window layer.
#   2. `tools/prepare_visudlg_td.py` runs first and asserts the extraction is
#      still prepared: umbrella routed, stub after the guard, both members
#      present, the stub carrying exactly the closure, 0 compile errors.
#   3. `tools/patch_visudlg_td_output.py` is the post-step. It asserts the
#      shipped values and call sites, then:
#        * flattens the five gadget base prefixes into their derived structs
#          (cpp2rust emits no base markers for this non-virtual shape),
#        * restores the base initialisers (`GadgetClass`, `ControlClass`,
#          `ToggleClass`, `GaugeClass`),
#        * casts every flattened base call (`Flag_To_Redraw`, `Add_Tail`,
#          `Draw_All`, `Input`, `Get_Value`, `Set_Value`, `Turn_On`,
#          `Turn_Off`) and the derived locals passed to them,
#        * routes the options/game/surface/seen-buffer globals, the window
#          layer, the input/loop sources and the recorders onto the crate,
#        * appends the translated variadic `Fancy_Text_Print` wrapper.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_visudlg_td.py" cpp/extracted/visudlg_td

cd cpp/extracted/visudlg_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/visudlg_td", "file": "visudlg.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","visudlg.cpp","-o","visudlg.o"]}]
JSON2
rm -f visudlg.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o visudlg.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/visudlg_td/visudlg.raw.rs /tmp/cnc_visudlg_td.1.rs
python3 tools/patch_visudlg_td_output.py /tmp/cnc_visudlg_td.1.rs /tmp/cnc_visudlg_td.2.rs
cp /tmp/cnc_visudlg_td.2.rs rust/cnc_visudlg_td/src/generated.rs
mkdir -p rust/cnc_visudlg_td/generated
cp cpp/extracted/visudlg_td/visudlg.raw.rs rust/cnc_visudlg_td/generated/visudlg.raw.rs
rm -f cpp/extracted/visudlg_td/compile_commands.json cpp/extracted/visudlg_td/visudlg.raw.rs cpp/extracted/visudlg_td/visudlg.o
echo "done"
