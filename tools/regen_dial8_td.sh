#!/usr/bin/env bash
# Re-translate cpp/extracted/dial8_td (`Dial8Class`, the Tiberian Dawn dial).
# Closure: dial8.cpp, its dial8.h, and dial8stub.h -- the de-virtualised
# ControlClass (with the reached GadgetClass members flattened in) and the
# display/mouse/facing surface. `dial8stub.cpp` is the harness's second TU and
# is not translated.
#
# `tools/prepare_dial8_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, the extraction compiles to 0
# errors under the compile_commands flags for both TUs, every closure name is
# reached, and the stub carries exactly that closure (`LEFTPRESS` 1,
# `LEFTHELD` 2, `LEFTRELEASE` 4, `KN_BUTTON` 0x8000, `BOXSTYLE_GREEN_DOWN` 6,
# `BOXSTYLE_GREEN_RAISED` 7, `CC_GREEN_SHADOW` 140, `CC_LIGHT_GREEN` 159).
#
# `tools/patch_dial8_td_output.py` is the post-step. It asserts the shipped
# shape before it rewrites anything:
#
#   * restores the shipped `ControlClass(id, x, y, w, h, 1|2|4, true)` base
#     initialiser the translation drops,
#   * rebinds the recursive `self.Draw_Me`/`self.Action`/`self.Sticky_Process`
#     and the qualified `Flag_To_Redraw` to the flattened base,
#   * routes `LogicPage == &SeenBuff` and the `LogicPage->Draw_Line` receiver
#     onto the crate's display helper,
#   * defines the `GADGET.CPP:64` sticky pointer and the recorders for the
#     display/mouse/facing calls.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_dial8_td.py" cpp/extracted/dial8_td

cd cpp/extracted/dial8_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/dial8_td", "file": "dial8.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","dial8.cpp","-o","dial8.o"]}]
JSON2
rm -f dial8.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o dial8.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/dial8_td/dial8.raw.rs /tmp/cnc_dial8_td.1.rs
python3 tools/patch_dial8_td_output.py /tmp/cnc_dial8_td.1.rs /tmp/cnc_dial8_td.2.rs
cp /tmp/cnc_dial8_td.2.rs rust/cnc_dial8_td/src/generated.rs
mkdir -p rust/cnc_dial8_td/generated
cp cpp/extracted/dial8_td/dial8.raw.rs rust/cnc_dial8_td/generated/dial8.raw.rs
rm -f cpp/extracted/dial8_td/compile_commands.json cpp/extracted/dial8_td/dial8.raw.rs cpp/extracted/dial8_td/dial8.o
echo "done"
