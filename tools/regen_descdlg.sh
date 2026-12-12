#!/usr/bin/env bash
# Re-translate cpp/extracted/descdlg (`DescriptionClass`, the Red Alert dialog).
#
# The unit is one member, `DescriptionClass::Process`, and the closure is the
# gadget list and the window layer:
#
#   1. `function.h` is routed at `descdlg.h`, which includes `descdlgstub.h`
#      right after its guard. The stub carries the five gadget classes with the
#      shipped constructor and `Add_Tail`/`Draw_All`/`Draw_Me` bodies, a
#      scripted key source, and recorders for the window layer, the fixed font
#      metrics and the text lookup.
#   2. `tools/prepare_descdlg.py` runs first and asserts the extraction is
#      still prepared: umbrella routed, stub after the guard, the member
#      present, the stub carrying exactly the closure, 0 compile errors.
#   3. `tools/patch_descdlg_output.py` is the post-step. It asserts the shipped
#      values and call sites, then:
#        * the normaliser flattens the four gadget base prefixes into their
#          derived structs via hierarchy.json (hoist_only; cpp2rust emits no
#          base markers for this non-virtual shape),
#        * restores the base initialisers (`GadgetClass`, `ControlClass`,
#          `ToggleClass`),
#        * casts every flattened base call (`Flag_To_Redraw`, `Add_Tail`,
#          `Draw_All`, `Input`),
#        * routes the window/font/text/input closure onto the crate's
#          recorders.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_descdlg.py" cpp/extracted/descdlg

cd cpp/extracted/descdlg
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/descdlg", "file": "descdlg.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","descdlg.cpp","-o","descdlg.o"]}]
JSON2
rm -f descdlg.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o descdlg.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/descdlg/descdlg.raw.rs /tmp/cnc_descdlg.1.rs --hierarchy cpp/extracted/descdlg/hierarchy.json
python3 tools/patch_descdlg_output.py /tmp/cnc_descdlg.1.rs /tmp/cnc_descdlg.2.rs
cp /tmp/cnc_descdlg.2.rs rust/cnc_descdlg/src/generated.rs
mkdir -p rust/cnc_descdlg/generated
cp cpp/extracted/descdlg/descdlg.raw.rs rust/cnc_descdlg/generated/descdlg.raw.rs
rm -f cpp/extracted/descdlg/compile_commands.json cpp/extracted/descdlg/descdlg.raw.rs cpp/extracted/descdlg/descdlg.o
echo "done"
