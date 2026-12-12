#!/usr/bin/env bash
# Re-translate cpp/extracted/statbtn (`StaticButtonClass`, the Red Alert copy).
#
# The unit is six members -- two constructors, `Draw_Me`, `Set_Text`,
# `Draw_Background` and `Draw_Text` -- and the closure is:
#
#   1. `function.h` is routed at `statbtn.h`, which includes `statbtnstub.h`
#      right after its guard. The stub carries exactly the closure: the
#      `GadgetClass` base (five-argument constructor, `Draw_Me`,
#      `Flag_To_Redraw`, `Get_Color_Scheme`, all body-verbatim from
#      `REDALERT/GADGET.CPP` / `GADGET.H`), `TextPrintType`, `TBLACK`,
#      `RemapControlType`, `GraphicViewPortClass` / `LogicPage` / `SeenBuff`,
#      `Buffer`, and the font/display calls.
#   2. `Buffer::Size` is pinned to `int32_t`: the shipped `long` is four bytes
#      on Win32 and eight on this host.
#   3. `statbtnstub.cpp` is the harness's second TU -- the shipped `Buffer`
#      bodies and the display/font recorders -- and is not translated.
#
# `tools/prepare_statbtn.py` runs first and asserts the extraction is still
# prepared: the umbrella routed, the stub after the guard, the pinned width,
# every member present, the stub carrying exactly the closure, and 0 compile
# errors under the exact flags for both TUs.
#
# `tools/patch_statbtn_output.py` is the post-step. It asserts the shipped
# shape (the flattened base fields and the module fields with their widths, the
# constructor signature, one of every method, `TPF_8POINT`/`TPF_CENTER`/
# `TPF_RIGHT` values) before it:
#
#   * routes the recursive `self.Draw_Me(forced)` at the base body through the
#     flattened prefix and restores the base initialiser,
#   * rewrites the leaked placement-new temporary so it constructs into
#     `Background`, which is the shipped `new(&Background) Buffer(...)`,
#   * restores the lost default constructor,
#   * spells the missing closure globals and `Buffer` constructors, and routes
#     the display calls onto the crate's recorders.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_statbtn.py" cpp/extracted/statbtn
find "$root/cpp/extracted/statbtn" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/statbtn
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/statbtn", "file": "statbtn.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","statbtn.cpp","-o","statbtn.o"]}]
JSON2
rm -f statbtn.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o statbtn.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/statbtn/statbtn.raw.rs /tmp/cnc_statbtn.1.rs
python3 tools/patch_statbtn_output.py /tmp/cnc_statbtn.1.rs /tmp/cnc_statbtn.2.rs
cp /tmp/cnc_statbtn.2.rs rust/cnc_statbtn/src/generated.rs
mkdir -p rust/cnc_statbtn/generated
cp cpp/extracted/statbtn/statbtn.raw.rs rust/cnc_statbtn/generated/statbtn.raw.rs
rm -f cpp/extracted/statbtn/compile_commands.json cpp/extracted/statbtn/statbtn.raw.rs cpp/extracted/statbtn/statbtn.o
echo "done"
