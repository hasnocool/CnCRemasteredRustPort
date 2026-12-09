#!/usr/bin/env bash
# Re-translate cpp/extracted/tab_td (`TabClass`, Tiberian Dawn).
# Closure: tab.cpp, its tab.h, and tabstub.h -- the flattened `SidebarClass`
# plus the display/dialog recorders. `tabstub.cpp` is the harness's second TU
# and is not translated.
#
# `tools/prepare_tab_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `tab.h`, `sidebar.h`/`credits.h` gone, the
# unreached IOMAP.CPP hooks dropped, the extraction compiles to 0 errors under
# the compile_commands flags, every closure name is reached, and the stub
# carries exactly that closure (`Eva_Width` 80 * factor, `Tab_Height` 0,
# `TXT_TAB_BUTTON_CONTROLS` 179, the 0x0008/0x0100/0x4000 print flags).
#
# `tools/patch_tab_td_output.py` is the second post-step and asserts the shape
# and every shipped constant, making the flattened fields public and rebinding
# each recorded closure call.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_tab_td.py" cpp/extracted/tab_td

cd cpp/extracted/tab_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/tab_td", "file": "tab.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","tab.cpp","-o","tab.o"]}]
JSON2
rm -f tab.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o tab.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/tab_td/tab.raw.rs /tmp/cnc_tab_td.1.rs
python3 tools/patch_tab_td_output.py /tmp/cnc_tab_td.1.rs /tmp/cnc_tab_td.2.rs
cp /tmp/cnc_tab_td.2.rs rust/cnc_tab_td/src/generated.rs
cp cpp/extracted/tab_td/tab.raw.rs rust/cnc_tab_td/generated/tab.raw.rs
rm -f cpp/extracted/tab_td/compile_commands.json cpp/extracted/tab_td/tab.raw.rs cpp/extracted/tab_td/tab.o
echo "done"
