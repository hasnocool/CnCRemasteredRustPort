#!/usr/bin/env bash
# Re-translate cpp/extracted/special (`SpecialClass::Init`, the password paint,
# `Fetch_Password` and `Fetch_Difficulty` from REDALERT/SPECIAL.CPP).
#
# The unit's live code is the option defaults, the obscured edit paint and the
# two password/difficulty dialogs. The closure is the de-virtualised gadget
# chain (Gadget/Control/TextButton/Edit/PWEdit/Slider), the window and text
# layer, the font metrics and the scripted key source:
#
#   1. `function.h` is routed at `special.h`, which includes `specialstub.h`
#      after the shipped `SpecialClass`. The stub carries the gadget chain with
#      the Red Alert constructor and `Add`/`Draw_All`/`Draw_Me`/`Set_Focus`
#      bodies, the `EditClass` and `SliderClass` arithmetic, and recorders for
#      the window/text/font/input closure.
#   2. `tools/prepare_special.py` runs first and asserts the extraction is
#      still prepared: umbrella routed, stub after the class, the shipped
#      bodies present, the stub carrying exactly the closure, 0 compile
#      errors.
#   3. `tools/patch_special_output.py` is the post-step. It asserts the
#      shipped values and call sites, then:
#        * rewrites the two `object_unsafe!` constructor macros,
#        * flattens the four base prefixes into their derived structs,
#        * restores the base initialisers (`GadgetClass`, `ControlClass`,
#          `EditClass`),
#        * casts every flattened base call (`Flag_To_Redraw`, `Has_Focus`,
#          `Add`, `Draw_All`, `Input`, `Set_Focus`),
#        * routes the window/display/font/text/input closure onto the crate's
#          recorders.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_special.py" cpp/extracted/special

cd cpp/extracted/special
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/special", "file": "special.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","special.cpp","-o","special.o"]}]
JSON2
rm -f special.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o special.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/special/special.raw.rs /tmp/cnc_special.1.rs
python3 tools/patch_special_output.py /tmp/cnc_special.1.rs /tmp/cnc_special.2.rs
cp /tmp/cnc_special.2.rs rust/cnc_special/src/generated.rs
mkdir -p rust/cnc_special/generated
cp cpp/extracted/special/special.raw.rs rust/cnc_special/generated/special.raw.rs
rm -f cpp/extracted/special/compile_commands.json cpp/extracted/special/special.raw.rs cpp/extracted/special/special.o
echo "done"
