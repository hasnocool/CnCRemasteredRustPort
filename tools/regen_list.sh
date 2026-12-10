#!/usr/bin/env bash
# Re-translate cpp/extracted/list (`ListClass`, Red Alert).
#
# The unit is `REDALERT/LIST.CPP`: the constructor, copy constructor,
# destructor, `Set_Position`, both `Add_Item` overloads, both `Remove_Item`
# overloads, `Action`, `Draw_Me`, `Bump`, `Step`, `Get_Item`,
# `Current_Item`, `Current_Index`, `Peer_To_Peer`, `Set_View_Index`,
# `Add_Scroll_Bar`, `Remove_Scroll_Bar`, `Set_Tabs`, `Draw_Entry`, the
# `Add`/`Add_Head`/`Add_Tail`/`Remove` chain forwards, `Set_Selected_Index`
# (both overloads), `Step_Selected_Index` and `Flag_To_Redraw`.
#
# Closure: `list.cpp`, its `list.h` (the vendor header's `ListClass`
# declaration; the `TListClass<T>` template that follows in `LIST.H` is not
# part of this unit), and `liststub.h` -- the de-virtualised
# `LinkClass`/`GadgetClass`/`ControlClass` chain with `ToggleClass`,
# `ShapeButtonClass`, `GaugeClass` and `SliderClass` flattened to the
# reached surface, the `DynamicVectorClass<char const *>` wall, and the
# display recorders. `liststub.cpp` is the closure's state and recorder TU;
# it is translated with the module so the Rust side owns the same state.
#
# `tools/prepare_list.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `list.h`, the stub include restored, the
# header guard closed, every stub name present, no foreign names, and 0
# compile errors in both TUs.
#
# `tools/patch_list_output.py` is the post-step. It asserts the shipped
# shape before it and publishes the list's fields and the stable ABI names.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_list.py" cpp/extracted/list

cd cpp/extracted/list
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/list", "file": "list.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DENGLISH","-DWIN32","-DNDEBUG","-D_WINDOWS","-D_USRDLL","-DREDALERT_EXPORTS","-ftrivial-auto-var-init=zero","-I.","-isystem","$root/cpp/win32shim","-c","list.cpp","-o","list.o"]},
 {"directory": "$root/cpp/extracted/list", "file": "liststub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DENGLISH","-DWIN32","-DNDEBUG","-D_WINDOWS","-D_USRDLL","-DREDALERT_EXPORTS","-ftrivial-auto-var-init=zero","-I.","-isystem","$root/cpp/win32shim","-c","liststub.cpp","-o","liststub.o"]}]
JSON2
rm -f list.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o list.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/list/list.raw.rs /tmp/cnc_list.1.rs
python3 tools/patch_list_output.py /tmp/cnc_list.1.rs /tmp/cnc_list.2.rs
cp /tmp/cnc_list.2.rs rust/cnc_list/src/generated.rs
mkdir -p rust/cnc_list/generated
cp cpp/extracted/list/list.raw.rs rust/cnc_list/generated/list.raw.rs
rm -f cpp/extracted/list/compile_commands.json cpp/extracted/list/list.raw.rs cpp/extracted/list/list.o cpp/extracted/list/liststub.o
echo "done"
