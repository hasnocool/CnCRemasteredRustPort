#!/usr/bin/env bash
# Re-translate cpp/extracted/dial8 (`Dial8Class`, Red Alert).
# Closure: dial8.cpp, its dial8.h, and dial8stub.h -- the de-virtualised
# ControlClass plus the display/mouse/facing recorders. `dial8stub.cpp` is the
# harness's second TU and is not translated.
#
# `tools/prepare_dial8.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the module's own header, the extraction
# compiles to 0 errors under the compile_commands flags, every closure name is
# reached, and the stub carries exactly that closure (`BOXSTYLE_DOWN` 0,
# `BOXSTYLE_RAISED` 1, the 1|2|4 mask, the 0x8000 button bit).
#
# `tools/patch_dial8_output.py` is the second post-step and asserts the shape
# and every shipped constant, restoring the base constructor and rebinding the
# base `ControlClass::Draw_Me`/`Action`/`Sticky_Process`/`Flag_To_Redraw` calls
# the flattening made recursive.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_dial8.py" cpp/extracted/dial8

cd cpp/extracted/dial8
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/dial8", "file": "dial8.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","dial8.cpp","-o","dial8.o"]}]
JSON2
rm -f dial8.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o dial8.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/dial8/dial8.raw.rs /tmp/cnc_dial8.1.rs
python3 tools/patch_dial8_output.py /tmp/cnc_dial8.1.rs /tmp/cnc_dial8.2.rs
cp /tmp/cnc_dial8.2.rs rust/cnc_dial8/src/generated.rs
cp cpp/extracted/dial8/dial8.raw.rs rust/cnc_dial8/generated/dial8.raw.rs
rm -f cpp/extracted/dial8/compile_commands.json cpp/extracted/dial8/dial8.raw.rs cpp/extracted/dial8/dial8.o
echo "done"
