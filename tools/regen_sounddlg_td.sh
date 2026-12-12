#!/usr/bin/env bash
# Re-translate cpp/extracted/sounddlg_td (`SoundControlsClass` /
# `MusicListClass`, the Tiberian Dawn sound-controls dialog).
#
# The unit is `SoundControlsClass::Init` (the factor-scaled geometry),
# `SoundControlsClass::Process` (the gadget list, the theme loop, the redraw
# pass, the input switch, the save/cleanup epilogue) and the local
# `MusicListClass`'s `Draw_Entry`:
#
#   1. `function.h` is routed at `sounddlg.h`, which includes
#      `sounddlgstub.h` right after its guard and no longer includes the
#      shipped `gadget.h`. The stub carries the eight gadget classes with the
#      shipped constructors and state arithmetic (`GadgetClass`/
#      `ControlClass`/`ToggleClass`/`TextButtonClass`/`ShapeButtonClass`/
#      `GaugeClass`/`SliderClass`/`ListClass`), the shipped `OptionsClass`
#      setters, the fixed-point helpers, a scripted key source and recorders
#      for the window layer; `sounddlgstub.cpp` is the second TU (recorders,
#      not translated).
#   2. `tools/prepare_sounddlg_td.py` runs first and asserts the extraction
#      is still prepared: umbrella routed, stub after the guard, all three
#      members present, the stub carrying exactly the closure, 0 compile
#      errors.
#   3. `tools/patch_sounddlg_td_output.py` is the post-step. It asserts the
#      shipped values and call sites, then:
#        * flattens the gadget base prefixes into their derived structs
#          (cpp2rust emits no base markers for this non-virtual shape),
#        * restores the base initialisers (`GadgetClass`, `ControlClass`,
#          `ToggleClass`, `GaugeClass`, `ListClass`),
#        * casts every flattened base call (`Add_Tail`, `Turn_On`/`Turn_Off`,
#          `Get_Value`, the `ListClass` item calls) and the derived locals
#          passed to them,
#        * rebuilds the function-local `static int _tabs[]` inside `Process`
#          and deletes the translator's global tabs machinery,
#        * rebinds the cleanup `delete []` to `cnc_free`,
#        * routes the lowered statics (`SeenBuff`, `AllSurfaces`, `Options`,
#          `Theme`, `LogicPage`, `GameToPlay`, the font globals) and every
#          recorder onto the crate, shipped argument expressions verbatim.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_sounddlg_td.py" cpp/extracted/sounddlg_td
find "$root/cpp/extracted/sounddlg_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/sounddlg_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/sounddlg_td", "file": "sounddlg.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","sounddlg.cpp","-o","sounddlg.o"]}]
JSON2
rm -f sounddlg.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o sounddlg.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/sounddlg_td/sounddlg.raw.rs /tmp/cnc_sounddlg_td.1.rs
python3 tools/patch_sounddlg_td_output.py /tmp/cnc_sounddlg_td.1.rs /tmp/cnc_sounddlg_td.2.rs
cp /tmp/cnc_sounddlg_td.2.rs rust/cnc_sounddlg_td/src/generated.rs
mkdir -p rust/cnc_sounddlg_td/generated
cp cpp/extracted/sounddlg_td/sounddlg.raw.rs rust/cnc_sounddlg_td/generated/sounddlg_td.raw.rs
rm -f cpp/extracted/sounddlg_td/compile_commands.json cpp/extracted/sounddlg_td/sounddlg.raw.rs cpp/extracted/sounddlg_td/sounddlg.o
echo "done"
