#!/usr/bin/env bash
# Re-translate cpp/extracted/msglist (`MessageListClass`, Red Alert).
#
# The unit is `REDALERT/MSGLIST.CPP`: the constructor, destructor, `Init`,
# `Reset`, `Add_Message` (the shipped body is mostly `#if (0)`; the live tail
# forwards to the remastered `On_Message` hook), `Get_Message`/`Get_Label`,
# `Concat_Message`, the edit line, the timeout sweep in `Manage`, the key
# handling in `Input`, `Draw`, `Num_Messages`, `Set_Width`, `Trim_Message` and
# `Compute_Y`.
#
# Closure: `msglist.cpp`, its `msglist.h`, and `msgliststub.h` -- the
# de-virtualised `GadgetClass` with the shipped `LinkClass` list folded in,
# `TextLabelClass`, `TickCount`, `Keyboard->To_ASCII`, the `ColorRemaps`
# table, the renderers, the mouse pair, `On_Message` and the `DEFINES.H`
# constants. `msgliststub.cpp` is the closure's state and display TU: the
# record, the remap table, the tick, the label constructor and `Draw_Me`
# bodies from `TXTLABEL.CPP`, and `cnc_draw_one`. It is translated with the
# module so the Rust side owns the same state.
#
# `tools/prepare_msglist.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, the stub include restored, Win32
# widths pinned, the three one-bit flags flattened, every member present, and
# 0 compile errors.
#
# `tools/patch_msglist_output.py` is the post-step. It asserts the shipped
# shape before it:
#
#   * restores the constructor and destructor the normaliser dropped,
#   * restores the `GadgetClass(x, y, 1, 1, 0, 0)` base call,
#   * routes the recursive `self.Draw_Me(forced)` at the base body,
#   * rebinds the raw-pointer upcasts the C++ side performs implicitly,
#   * publishes the list's fields and the stable ABI names.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_msglist.py" cpp/extracted/msglist

cd cpp/extracted/msglist
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/msglist", "file": "msglist.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DWIN32","-ftrivial-auto-var-init=zero","-I.","-isystem","$root/cpp/win32shim","-c","msglist.cpp","-o","msglist.o"]},
 {"directory": "$root/cpp/extracted/msglist", "file": "msgliststub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DWIN32","-ftrivial-auto-var-init=zero","-I.","-isystem","$root/cpp/win32shim","-c","msgliststub.cpp","-o","msgliststub.o"]}]
JSON2
rm -f msglist.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o msglist.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/msglist/msglist.raw.rs /tmp/cnc_msglist.1.rs --hierarchy cpp/extracted/msglist/hierarchy.json
python3 tools/patch_msglist_output.py /tmp/cnc_msglist.1.rs /tmp/cnc_msglist.2.rs
cp /tmp/cnc_msglist.2.rs rust/cnc_msglist/src/generated.rs
mkdir -p rust/cnc_msglist/generated
cp cpp/extracted/msglist/msglist.raw.rs rust/cnc_msglist/generated/msglist.raw.rs
rm -f cpp/extracted/msglist/compile_commands.json cpp/extracted/msglist/msglist.raw.rs cpp/extracted/msglist/msglist.o cpp/extracted/msglist/msgliststub.o
echo "done"
