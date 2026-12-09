#!/usr/bin/env bash
# Re-translate cpp/extracted/special_td (`Special_Dialog`, the Tiberian Dawn
# special-options panel).
#
# The unit is one function, `Special_Dialog`, and the closure is the gadget
# list, the checkbox paint, the event post and the window/display layer:
#
#   1. `function.h` is routed at `special.h`, which includes `specialstub.h`
#      after the shipped `SpecialClass` definition. The stub carries the five
#      gadget classes with the Tiberian Dawn constructor, `Add`/`Draw_All`/
#      `Draw_Me` bodies, `Turn_On`/`Turn_Off`, the checkbox paint, the
#      special-flags `EventClass`, the `OutList` queue, `Special`, the
#      `AllSurfaces.SurfacesRestored` redraw, a scripted key source, and
#      recorders for the window/display layer.
#   2. `tools/prepare_special_td.py` runs first and asserts the extraction is
#      still prepared: umbrella routed, stub after the class, the dialog body
#      present, the stub carrying exactly the closure, 0 compile errors.
#   3. `tools/patch_special_td_output.py` is the post-step. It asserts the
#      shipped values and call sites, then:
#        * flattens the four gadget base prefixes into their derived structs,
#        * restores the base initialisers (`GadgetClass`, `ControlClass`,
#          `ToggleClass`),
#        * casts every flattened base call (`Flag_To_Redraw`, `Add`,
#          `Turn_On`/`Turn_Off`),
#        * dispatches `Draw_All` on the gadget kind so the checkbox paint runs,
#        * routes the window/display/event/font/text/input closure onto the
#          crate's recorders and reuses the crate's checkbox storage.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_special_td.py" cpp/extracted/special_td

cd cpp/extracted/special_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/special_td", "file": "special.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","special.cpp","-o","special.o"]}]
JSON2
rm -f special.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o special.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/special_td/special.raw.rs /tmp/cnc_special_td.1.rs
python3 tools/patch_special_td_output.py /tmp/cnc_special_td.1.rs /tmp/cnc_special_td.2.rs
cp /tmp/cnc_special_td.2.rs rust/cnc_special_td/src/generated.rs
mkdir -p rust/cnc_special_td/generated
cp cpp/extracted/special_td/special.raw.rs rust/cnc_special_td/generated/special_td.raw.rs
rm -f cpp/extracted/special_td/compile_commands.json cpp/extracted/special_td/special.raw.rs cpp/extracted/special_td/special.o
echo "done"
