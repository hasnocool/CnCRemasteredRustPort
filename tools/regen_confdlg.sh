#!/usr/bin/env bash
# Re-translate cpp/extracted/confdlg (`ConfirmationClass`, the Red Alert
# confirmation dialog).
#
# The unit is one member, `ConfirmationClass::Process(int)`, and the shipped
# build's whole body is `text; return true;`. The closure is empty: the real
# dialog is inside `#if (0)` and the class has no base, no fields and no
# members to flatten.
#
#   1. `function.h` is routed at `confdlg.h`, which includes `confdlgstub.h`
#      right after its guard; the unused `gadget.h` include is replaced by the
#      stub, so the gadget hierarchy never enters the translation.
#   2. `tools/prepare_confdlg.py` runs first and asserts the extraction is
#      still prepared: umbrella routed, gadget include gone, stub after the
#      guard, the live member present, the stub's closure still empty, and 0
#      compile errors.
#   3. `tools/patch_confdlg_output.py` is the post-step. It asserts the shipped
#      enum (`BUTTON_YES = 1`, `BUTTON_NO = 2`), the empty class, the one
#      definition and its exact `text; return true;` body, then keeps the
#      discarded argument as `let _ = text;` so the shipped no-op stays visible
#      without the `path_statements` lint.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_confdlg.py" cpp/extracted/confdlg

cd cpp/extracted/confdlg
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/confdlg", "file": "confdlg.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","confdlg.cpp","-o","confdlg.o"]}]
JSON2
rm -f confdlg.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o confdlg.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/confdlg/confdlg.raw.rs /tmp/cnc_confdlg.1.rs
python3 tools/patch_confdlg_output.py /tmp/cnc_confdlg.1.rs /tmp/cnc_confdlg.2.rs
cp /tmp/cnc_confdlg.2.rs rust/cnc_confdlg/src/generated.rs
mkdir -p rust/cnc_confdlg/generated
cp cpp/extracted/confdlg/confdlg.raw.rs rust/cnc_confdlg/generated/confdlg.raw.rs
rm -f cpp/extracted/confdlg/compile_commands.json cpp/extracted/confdlg/confdlg.raw.rs cpp/extracted/confdlg/confdlg.o
echo "done"
