#!/usr/bin/env bash
# Re-translate cpp/extracted/msgbox (`GaugeClass`/`TriColorGaugeClass`,
# Red Alert copy).
# Closure: msgbox.cpp, its gauge.h, and gaugestub.h -- the de-virtualised
# GadgetClass/ControlClass chain. `msgboxstub.cpp` is the closure's state and
# display TU: the gadget statics, the cursor and the recorders. It is
# translated with the module so the Rust side owns the same state.
#
# `tools/prepare_msgbox.py` runs first and asserts the extraction is still
# prepared: `function.h`/`jshell.h` routed at the stub, the extraction compiles
# to 0 errors under the compile_commands flags for both TUs, every closure name
# is reached, and the stub carries exactly that closure (`RESFACTOR` 2, `TXT_NONE` 0,
# `TXT_OK` 23, the TPF flags and the key constants).
#
# `tools/patch_msgbox_output.py` is the second post-step and asserts the
# shipped shape and geometry, restores the three base constructors, rebinds the
# flattened base calls and exposes stable names for the translated closure
# state.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_msgbox.py" cpp/extracted/msgbox

cd cpp/extracted/msgbox
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/msgbox", "file": "msgbox.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-ftrivial-auto-var-init=zero","-DWIN32","-DENGLISH","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","msgbox.cpp","-o","msgbox.o"]},
 {"directory": "$root/cpp/extracted/msgbox", "file": "msgboxstub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-ftrivial-auto-var-init=zero","-DWIN32","-DENGLISH","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","msgboxstub.cpp","-o","msgboxstub.o"]}]
JSON2
rm -f msgbox.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o msgbox.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/msgbox/msgbox.raw.rs /tmp/cnc_msgbox.1.rs --hierarchy cpp/extracted/msgbox/hierarchy.json
python3 tools/patch_msgbox_output.py /tmp/cnc_msgbox.1.rs /tmp/cnc_msgbox.2.rs
cp /tmp/cnc_msgbox.2.rs rust/cnc_msgbox/src/generated.rs
cp cpp/extracted/msgbox/msgbox.raw.rs rust/cnc_msgbox/generated/msgbox.raw.rs
rm -f cpp/extracted/msgbox/compile_commands.json cpp/extracted/msgbox/msgbox.raw.rs cpp/extracted/msgbox/msgbox.o cpp/extracted/msgbox/msgboxstub.o
echo "done"
