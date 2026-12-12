#!/usr/bin/env bash
# Re-translate cpp/extracted/tab (`TabClass`, Red Alert).
# Closure: tab.cpp, its tab.h, and tabstub.h -- the flattened `SidebarClass`
# plus the display, mix-file and countdown recorders. `tabstub.cpp` is the
# harness's second TU and is not translated.
#
# `tools/prepare_tab.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `tab.h`, `sidebar.h`/`credits.h` gone, the
# two `CDTimerClass<FrameTimerClass>` members flattened, the unreached
# `NoInitClass` constructor dropped, the extraction compiles to 0 errors under
# the compile_commands flags (including the shipped `WIN32` define), every
# closure name is reached, and the stub carries exactly that closure
# (`KN_LMOUSE` 0x1001, `RESFACTOR` 2, `TICKS_PER_MINUTE` 900, the 141/142
# labels, the 0x0008/0x0100/0x4000 print flags).
#
# `tools/patch_tab_output.py` is the second post-step and asserts the shape
# and every shipped constant, making the flattened fields public and rebinding
# each recorded closure call.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_tab.py" cpp/extracted/tab
find "$root/cpp/extracted/tab" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/tab
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/tab", "file": "tab.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-isystem","$root/cpp/win32shim","-c","tab.cpp","-o","tab.o"]}]
JSON2
rm -f tab.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o tab.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/tab/tab.raw.rs /tmp/cnc_tab.1.rs
python3 tools/patch_tab_output.py /tmp/cnc_tab.1.rs /tmp/cnc_tab.2.rs
cp /tmp/cnc_tab.2.rs rust/cnc_tab/src/generated.rs
cp cpp/extracted/tab/tab.raw.rs rust/cnc_tab/generated/tab.raw.rs
rm -f cpp/extracted/tab/compile_commands.json cpp/extracted/tab/tab.raw.rs cpp/extracted/tab/tab.o
echo "done"
