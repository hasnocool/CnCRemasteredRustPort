#!/usr/bin/env bash
# Re-translate cpp/extracted/list_td (`ListClass`, Tiberian Dawn).
#
# The unit is `TIBERIANDAWN/LIST.CPP`: the constructor, destructor, both
# `Add_Item` overloads, `Remove_Item(char const *)`, `Action`, `Draw_Me`,
# `Bump`, `Step`, `Get_Item`, `Current_Item`, `Current_Index`,
# `Peer_To_Peer`, `Set_View_Index`, `Add_Scroll_Bar`, `Remove_Scroll_Bar`,
# `Set_Tabs`, `Draw_Entry`, the `Add`/`Add_Head`/`Add_Tail`/`Remove` chain
# forwards, `Set_Selected_Index(int)` and `Step_Selected_Index`. Unlike the
# Red Alert twin there is no copy constructor, `Set_Position`,
# `Remove_Item(int)`, `Set_Selected_Index(char const *)` or
# `Flag_To_Redraw` override.
#
# Closure: `list.cpp`, its `list.h` (the vendor header whole; the TD
# header carries no `TListClass` template), and `liststub.h` -- the
# de-virtualised `LinkClass`/`GadgetClass`/`ControlClass` chain with
# `ToggleClass`, `ShapeButtonClass`, `GaugeClass` and `SliderClass`
# flattened to the reached surface, the `DynamicVectorClass` wall, and the
# display recorders. `liststub.cpp` is the closure's state and recorder TU;
# it is translated with the module so the Rust side owns the same state.
#
# `tools/prepare_list_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `list.h`, the stub include restored,
# every stub name present, no foreign names, and 0 compile errors in both
# TUs.
#
# `tools/patch_list_td_output.py` is the post-step. It asserts the shipped
# shape before it and publishes the list's fields and the stable ABI names.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_list_td.py" cpp/extracted/list_td

cd cpp/extracted/list_td
printf '%s\n' '[{"directory": "'"$root"'/cpp/extracted/list_td", "file": "list.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DENGLISH","-DWIN32","-DNDEBUG","-D_WINDOWS","-D_USRDLL","-DTIBERIANDAWN_EXPORTS","-ftrivial-auto-var-init=zero","-I.","-isystem","'"$root"'/cpp/win32shim","-c","list.cpp","-o","list.o"]},' > compile_commands.json
printf '%s\n' ' {"directory": "'"$root"'/cpp/extracted/list_td", "file": "liststub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DENGLISH","-DWIN32","-DNDEBUG","-D_WINDOWS","-D_USRDLL","-DTIBERIANDAWN_EXPORTS","-ftrivial-auto-var-init=zero","-I.","-isystem","'"$root"'/cpp/win32shim","-c","liststub.cpp","-o","liststub.o"]}]' >> compile_commands.json
rm -f list.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o list.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/list_td/list.raw.rs /tmp/cnc_list_td.1.rs
python3 tools/patch_list_td_output.py /tmp/cnc_list_td.1.rs /tmp/cnc_list_td.2.rs
cp /tmp/cnc_list_td.2.rs rust/cnc_list_td/src/generated.rs
mkdir -p rust/cnc_list_td/generated
cp cpp/extracted/list_td/list.raw.rs rust/cnc_list_td/generated/list.raw.rs
rm -f cpp/extracted/list_td/compile_commands.json cpp/extracted/list_td/compile_commands.json.head*.tmp cpp/extracted/list_td/list.raw.rs cpp/extracted/list_td/list.o cpp/extracted/list_td/liststub.o
echo "done"
