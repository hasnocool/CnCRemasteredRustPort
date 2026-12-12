#!/usr/bin/env bash
# Re-translate cpp/extracted/toggle_td (`ToggleClass`, the Tiberian Dawn twin).
# Closure: toggle.cpp, its toggle.h, and togglestub.h/togglestub.cpp -- the
# de-virtualised ControlClass plus the sticky pointer and the cursor state.
#
# `tools/prepare_toggle_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, `control.h` gone, the extraction
# compiles to 0 errors under the compile_commands flags for both TUs, every
# closure name is reached, and the stub carries exactly that closure
# (`LEFTPRESS` 1, `LEFTRELEASE` 4, `KN_NONE` 0, `KN_BUTTON` 0x8000, the sticky
# mask 1|4).
#
# `tools/patch_toggle_td_output.py` is the second post-step and asserts the
# shape and every shipped constant, restoring the base constructor, forwarding
# the flattened base methods, and rebinding the base `ControlClass::Action`
# call the flattening made recursive.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_toggle_td.py" cpp/extracted/toggle_td

cd cpp/extracted/toggle_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/toggle_td", "file": "toggle.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","toggle.cpp","-o","toggle.o"]},
 {"directory": "$root/cpp/extracted/toggle_td", "file": "togglestub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","togglestub.cpp","-o","togglestub.o"]}]
JSON2
rm -f toggle.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o toggle.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/toggle_td/toggle.raw.rs /tmp/cnc_toggle_td.1.rs --bitfields cpp/extracted/toggle_td/bitfields.json
python3 tools/patch_toggle_td_output.py /tmp/cnc_toggle_td.1.rs /tmp/cnc_toggle_td.2.rs
cp /tmp/cnc_toggle_td.2.rs rust/cnc_toggle_td/src/generated.rs
mkdir -p rust/cnc_toggle_td/generated
cp cpp/extracted/toggle_td/toggle.raw.rs rust/cnc_toggle_td/generated/toggle.raw.rs
rm -f cpp/extracted/toggle_td/compile_commands.json cpp/extracted/toggle_td/toggle.raw.rs cpp/extracted/toggle_td/toggle.o cpp/extracted/toggle_td/togglestub.o
echo "done"
