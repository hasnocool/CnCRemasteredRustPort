#!/usr/bin/env bash
# Re-translate cpp/extracted/help (`HelpClass`, Red Alert).
# Closure: help.cpp, its help.h, and helpstub.h -- the flattened
# `TabClass`/`DisplayClass` prefix plus the display, timer and string
# recorders. `helpstub.cpp` is the harness's second TU and is not translated.
#
# `tools/prepare_help.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `help.h`, `tab.h` gone, the unreached
# `NoInitClass` constructor dropped, the extraction compiles to 0 errors under
# the compile_commands flags, every closure name is reached, and the stub
# carries exactly that closure (TXT_NONE 0, REFRESH_EOL 32767, HELP_DELAY 60,
# X_OFFSET 12, LTGREY 14, BLACK 12, HELP_TEXT_COLOR 80, RESFACTOR 2,
# TPF_MAP 0x0007, TPF_NOSHADOW 0x0010, the 60-entry overlap buffer, 32-bit
# COORDINATE and timer and 16-bit LEPTON).
#
# `tools/patch_help_output.py` is the second post-step and asserts the shape
# and every shipped constant, making the module's fields public, restoring the
# constructor's LTGREY, and rebinding each recorded closure call.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_help.py" cpp/extracted/help

cd cpp/extracted/help
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/help", "file": "help.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","help.cpp","-o","help.o"]}]
JSON
rm -f help.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o help.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/help/help.raw.rs /tmp/cnc_help.1.rs
python3 tools/patch_help_output.py /tmp/cnc_help.1.rs /tmp/cnc_help.2.rs
cp /tmp/cnc_help.2.rs rust/cnc_help/src/generated.rs
cp cpp/extracted/help/help.raw.rs rust/cnc_help/generated/help.raw.rs
rm -f cpp/extracted/help/compile_commands.json cpp/extracted/help/help.raw.rs cpp/extracted/help/help.o
echo "done"
