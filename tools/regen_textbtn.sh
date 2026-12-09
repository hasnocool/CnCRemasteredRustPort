#!/usr/bin/env bash
# Re-translate cpp/extracted/textbtn (`TextButtonClass`, the Red Alert copy).
#
# The unit is eight members -- three constructors, `Draw_Me`, both `Set_Text`
# overloads, `Draw_Background` and `Draw_Text` -- and the closure is:
#
#   1. `function.h` is routed at `textbtn.h`, which includes `textbtnstub.h`
#      right after its guard. The stub carries exactly the closure: the
#      `GadgetClass` / `ControlClass` / `ToggleClass` bases (constructors and
#      redraw gates body-verbatim from `REDALERT/GADGET.CPP`, `CONTROL.CPP` and
#      `TOGGLE.CPP`), `TextPrintType`, `BoxStyleEnum`, `ColorType`'s
#      `TBLACK`/`BLACK`, `TXT_NONE`, `RemapControlType`,
#      `GraphicViewPortClass` / `LogicPage` / `SeenBuff`, `Draw_Box`,
#      `Text_String` and the font/display calls.
#   2. `textbtnstub.cpp` is the harness's second TU -- the display, font and
#      string recorders -- and is not translated.
#
# `tools/prepare_textbtn.py` runs first and asserts the extraction is still
# prepared: the umbrella routed at the stub, `toggle.h` gone, the stub after
# the guard, every member present, the stub carrying exactly the closure, and
# 0 compile errors under the exact flags for both TUs.
#
# `tools/patch_textbtn_output.py` is the post-step. It asserts the shipped
# shape (every flattened base field and its width, the three constructor
# signatures, one of every method, the five `TPF_` bits, `BOXSTYLE_DIS_RAISED`
# 3, `BLACK` 12) before it:
#
#   * completes the base flattening and restores the `ToggleClass(id, x, y, w,
#     h)` initialiser in both parameterised constructors,
#   * rebinds the recursive `self.Draw_Me(forced)` at the base body,
#   * rebinds `Flag_To_Redraw` at the flattened prefix,
#   * restores the lost default constructor,
#   * spells the missing closure globals and routes the display, font and
#     string calls onto the crate's recorders.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_textbtn.py" cpp/extracted/textbtn

cd cpp/extracted/textbtn
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/textbtn", "file": "textbtn.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","textbtn.cpp","-o","textbtn.o"]}]
JSON2
rm -f textbtn.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o textbtn.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/textbtn/textbtn.raw.rs /tmp/cnc_textbtn.1.rs
python3 tools/patch_textbtn_output.py /tmp/cnc_textbtn.1.rs /tmp/cnc_textbtn.2.rs
cp /tmp/cnc_textbtn.2.rs rust/cnc_textbtn/src/generated.rs
mkdir -p rust/cnc_textbtn/generated
cp cpp/extracted/textbtn/textbtn.raw.rs rust/cnc_textbtn/generated/textbtn.raw.rs
rm -f cpp/extracted/textbtn/compile_commands.json cpp/extracted/textbtn/textbtn.raw.rs cpp/extracted/textbtn/textbtn.o
echo "done"
