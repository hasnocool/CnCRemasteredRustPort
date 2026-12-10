#!/usr/bin/env bash
# Re-translate cpp/extracted/keyboard (WWKeyboardClass, REDALERT/KEYBOARD.CPP).
#
# The KEYBOARD.CPP twin of cnc_key's KEY.CPP unit: same ring, live void
# Message_Handler, plain Clear, no Put_Mouse_Message/Available_Buffer_Room.
# `tools/prepare_keyboard.py` asserts the extraction is vendor KEYBOARD.CPP
# modulo the monoc.h routing and To_ASCII's WORD-width buffer;
# `tools/patch_keyboard_output.py` applies the key patch's BUFFER spelling,
# To_ASCII snapshot and Win32 closure (this TU's extern numbering), and
# asserts the twin differences survived. The crate's lib.rs re-exports
# cnc_key's class and carries the two differing bodies by hand; this script
# writes rust/cnc_keyboard/src/generated.rs regardless, as the translation
# record the harness is measured against.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_keyboard.py" cpp/extracted/keyboard

cd cpp/extracted/keyboard
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/keyboard", "file": "keyboard.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-isystem","$root/cpp/win32shim","-c","keyboard.cpp","-o","keyboard.o"]}]
JSON
rm -f keyboard.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o keyboard.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/keyboard/keyboard.raw.rs /tmp/cnc_keyboard.1.rs
python3 tools/patch_keyboard_output.py /tmp/cnc_keyboard.1.rs /tmp/cnc_keyboard.2.rs
mkdir -p rust/cnc_keyboard/src rust/cnc_keyboard/generated
cp /tmp/cnc_keyboard.2.rs rust/cnc_keyboard/src/generated.rs
cp cpp/extracted/keyboard/keyboard.raw.rs rust/cnc_keyboard/generated/keyboard.raw.rs
rm -f cpp/extracted/keyboard/compile_commands.json cpp/extracted/keyboard/keyboard.raw.rs cpp/extracted/keyboard/keyboard.o
echo "done"
