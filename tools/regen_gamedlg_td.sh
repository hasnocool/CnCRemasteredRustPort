#!/usr/bin/env bash
# Re-translate cpp/extracted/gamedlg_td (`GameControlsClass`, the Tiberian
# Dawn game-controls dialog).
#
# The unit is one member, `GameControlsClass::Process`, and the closure is the
# five-gadget list, the slider state arithmetic and the option/event globals:
#
#   1. `function.h` is routed at `gamedlg.h`, which includes `gamedlgstub.h`
#      right after its guard. The stub carries the six gadget classes with the
#      Tiberian Dawn constructor and `Add_Tail`/`Draw_All`/`Draw_Me`/
#      `Set_Maximum`/`Set_Thumb_Size`/`Set_Value`/`Recalc_Thumb`/`Bump`/`Step`
#      bodies, `OptionsClass` and the `GAMESPEED` queue, the viewport's
#      `Get_Width`/`Get_Height`, a scripted key source, and recorders for the
#      window layer, the text printer/lookup and the three dialog launches.
#   2. `tools/prepare_gamedlg_td.py` runs first and asserts the extraction is
#      still prepared: umbrella routed, stub after the guard, the member
#      present, the stub carrying exactly the closure, 0 compile errors.
#   3. `tools/patch_gamedlg_td_output.py` is the post-step. It asserts the
#      shipped values and call sites, then:
#        * flattens the five base prefixes into their derived structs
#          (cpp2rust emits no base markers for this non-virtual shape),
#        * restores the base initialisers (`GadgetClass`, `ControlClass`,
#          `ToggleClass`, `GaugeClass`),
#        * casts every flattened base call (`Flag_To_Redraw`, `Add_Tail`,
#          `Draw_All`, `Input`, the button toggles, `Get_Value`),
#        * routes the window/surface/option/event/font/text/input closure onto
#          the crate's recorders.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_gamedlg_td.py" cpp/extracted/gamedlg_td

cd cpp/extracted/gamedlg_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/gamedlg_td", "file": "gamedlg.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","gamedlg.cpp","-o","gamedlg.o"]}]
JSON2
rm -f gamedlg.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o gamedlg.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/gamedlg_td/gamedlg.raw.rs /tmp/cnc_gamedlg_td.1.rs
python3 tools/patch_gamedlg_td_output.py /tmp/cnc_gamedlg_td.1.rs /tmp/cnc_gamedlg_td.2.rs
cp /tmp/cnc_gamedlg_td.2.rs rust/cnc_gamedlg_td/src/generated.rs
mkdir -p rust/cnc_gamedlg_td/generated
cp cpp/extracted/gamedlg_td/gamedlg.raw.rs rust/cnc_gamedlg_td/generated/gamedlg_td.raw.rs
rm -f cpp/extracted/gamedlg_td/compile_commands.json cpp/extracted/gamedlg_td/gamedlg.raw.rs cpp/extracted/gamedlg_td/gamedlg.o
echo "done"
