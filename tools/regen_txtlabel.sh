#!/usr/bin/env bash
# Re-translate cpp/extracted/txtlabel (`TextLabelClass`, the Red Alert copy).
#
# The unit is two members -- the constructor and the overridden `Draw_Me` --
# and the closure is small:
#
#   1. `function.h` is routed at `txtlabel.h`, which includes `txtlabelstub.h`
#      right after its guard. The stub carries exactly the closure: the
#      `GadgetClass` base (six-argument constructor and `Draw_Me`, both
#      body-verbatim from `REDALERT/GADGET.CPP`), `TextPrintType`,
#      `RemapControlType`, `TBLACK`, and the two renderers.
#   2. `UserData1`/`UserData2` are pinned to `uint32_t`: the shipped
#      `unsigned long` is four bytes on Win32 and eight on this host.
#   3. The two renderers are declared, not defined: drawing is not this unit's
#      arithmetic. `patch_txtlabel_output.py` defines recording stand-ins so
#      the differential harness sees which renderer `Draw_Me` chose.
#
# `tools/prepare_txtlabel.py` runs first and asserts the extraction is still
# prepared: the umbrella routed, the stub after the guard, the pinned widths,
# every member present, the stub carrying exactly the closure, and 0 compile
# errors under the exact flags.
#
# `tools/patch_txtlabel_output.py` is the post-step. It asserts the shipped
# shape (the flattened base fields and their widths, the constructor signature,
# `Color` as a `RemapControlType *`, one `Draw_Me` and one `Set_Text`) before
# it:
#
#   * routes the recursive `self.Draw_Me(forced)` at the base body through the
#     flattened prefix,
#   * restores `GadgetClass(x, y, 1, 1, 0, 0)`, which the translation drops,
#   * publishes the two shipped public methods,
#   * appends the renderer recorders.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_txtlabel.py" cpp/extracted/txtlabel

cd cpp/extracted/txtlabel
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/txtlabel", "file": "txtlabel.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","txtlabel.cpp","-o","txtlabel.o"]}]
JSON2
rm -f txtlabel.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o txtlabel.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/txtlabel/txtlabel.raw.rs /tmp/cnc_txtlabel.1.rs
python3 tools/patch_txtlabel_output.py /tmp/cnc_txtlabel.1.rs /tmp/cnc_txtlabel.2.rs
cp /tmp/cnc_txtlabel.2.rs rust/cnc_txtlabel/src/generated.rs
mkdir -p rust/cnc_txtlabel/generated
cp cpp/extracted/txtlabel/txtlabel.raw.rs rust/cnc_txtlabel/generated/txtlabel.raw.rs
rm -f cpp/extracted/txtlabel/compile_commands.json cpp/extracted/txtlabel/txtlabel.raw.rs cpp/extracted/txtlabel/txtlabel.o
echo "done"
