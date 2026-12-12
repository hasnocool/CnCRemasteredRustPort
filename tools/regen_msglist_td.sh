#!/usr/bin/env bash
# Re-translate cpp/extracted/msglist_td (`MessageListClass`, Tiberian Dawn).
#
# The unit is `TIBERIANDAWN/MSGLIST.CPP` (358 own live lines): the constructor,
# destructor and `Init`, `Add_Message`'s duplicate and multi-segment merge,
# `Add_Edit`/`Get_Edit_Buf`, the timeout sweep in `Manage`, the key handling in
# `Input`, `Draw`, `Num_Messages` and `Set_Width`.
#
# Closure: `msglist.cpp`, its `msglist.h`, and `msgliststub.h` -- the
# de-virtualised `GadgetClass` with the shipped `LinkClass` list folded in, the
# `TextLabelClass` label, `TimerClass`/`TickCount`, `Keyboard::To_ASCII`, the
# two renderers, the mouse pair and the `DEFINES.H` message constants.
# `msgliststub.cpp` is the closure's state and display TU: the static record,
# the tick, the label constructor and `Draw_Me` bodies from `TXTLABEL.CPP`, and
# `cnc_draw_one`. It is translated with the module so the Rust side owns the
# same state.
#
# `tools/prepare_msglist_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, the stub include restored, Win32
# `long` pinned, every member present, and 0 compile errors.
#
# `tools/patch_msglist_td_output.py` is the post-step. It asserts the shipped
# shape (the flattened label fields and their widths, the list's members, the
# static buffers, the two draw bodies, the three removals, the five walks and
# the recursive base call) before it:
#
#   * restores the constructor and destructor the normaliser dropped,
#   * restores the `GadgetClass(x, y, 1, 1, 0, 0)` base call,
#   * routes the recursive `self.Draw_Me(forced)` at the base body,
#   * rebinds the raw-pointer upcasts the C++ side performs implicitly,
#   * guards the empty vararg read on the edit-line redraw,
#   * publishes the list's fields and the stable ABI names.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_msglist_td.py" cpp/extracted/msglist_td

cd cpp/extracted/msglist_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/msglist_td", "file": "msglist.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-ftrivial-auto-var-init=zero","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","msglist.cpp","-o","msglist.o"]},
 {"directory": "$root/cpp/extracted/msglist_td", "file": "msgliststub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-ftrivial-auto-var-init=zero","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","msgliststub.cpp","-o","msgliststub.o"]}]
JSON2
rm -f msglist.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o msglist.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/msglist_td/msglist.raw.rs /tmp/cnc_msglist_td.1.rs --hierarchy cpp/extracted/msglist_td/hierarchy.json
python3 tools/patch_msglist_td_output.py /tmp/cnc_msglist_td.1.rs /tmp/cnc_msglist_td.2.rs
cp /tmp/cnc_msglist_td.2.rs rust/cnc_msglist_td/src/generated.rs
mkdir -p rust/cnc_msglist_td/generated
cp cpp/extracted/msglist_td/msglist.raw.rs rust/cnc_msglist_td/generated/msglist_td.raw.rs
rm -f cpp/extracted/msglist_td/compile_commands.json cpp/extracted/msglist_td/msglist.raw.rs cpp/extracted/msglist_td/msglist.o cpp/extracted/msglist_td/msgliststub.o
echo "done"
