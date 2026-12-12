#!/usr/bin/env bash
# Re-translate cpp/extracted/menus_td (TIBERIANDAWN/MENUS.CPP, Main_Menu).
#
# Measured: 165 own live lines, class set [ControlClass, TextButtonClass]. The
# editor-menu block is compiled out by the shipped define set; the only live
# definition is Main_Menu. The closure is the button list (GadgetClass with
# LinkClass flattened, ControlClass, ToggleClass with Turn_On/Turn_Off, and
# TextButtonClass), the display/title layer, the surface monitor, the keyboard
# clear, Expansion_Present, DDEServer, Version_Number and the scripted key
# source, carried by menusstub.h and recorded by menusstub.cpp.
#
#   1. `tools/prepare_menus_td.py` runs first and asserts the extraction is
#      still prepared: routing, death of the editor block, pinned defines,
#      stub shape, 0 compile errors.
#   2. `tools/patch_menus_td_output.py` flattens the three gadget prefixes,
#      restores the base constructors, casts the flattened base calls and
#      routes the closure onto the crate's recorders.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_menus_td.py" cpp/extracted/menus_td
find "$root/cpp/extracted/menus_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/menus_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/menus_td", "file": "menus.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","menus.cpp","-o","menus.o"]}]
JSON2
rm -f menus.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o menus.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/menus_td/menus.raw.rs /tmp/cnc_menus_td.1.rs
python3 tools/patch_menus_td_output.py /tmp/cnc_menus_td.1.rs /tmp/cnc_menus_td.2.rs
mkdir -p rust/cnc_menus_td/src rust/cnc_menus_td/generated
cp /tmp/cnc_menus_td.2.rs rust/cnc_menus_td/src/generated.rs
cp cpp/extracted/menus_td/menus.raw.rs rust/cnc_menus_td/generated/menus.raw.rs
rm -f cpp/extracted/menus_td/compile_commands.json cpp/extracted/menus_td/menus.raw.rs cpp/extracted/menus_td/menus.o
echo "done"
