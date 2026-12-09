#!/usr/bin/env bash
# Re-translate cpp/extracted/connect_td (`ConnectionClass` from CONNECT.CPP).
# Closure: connect.cpp, its connect.h, and connectstub.h -- the clock the unit
# reads. `connectstub.cpp` is the harness's second TU and is not translated.
#
# `tools/prepare_connect_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at connect.h, the shipped time header gone, the
# extraction compiles to 0 errors under the compile_commands flags, every
# member is reached, and every shipped `unsigned long` is pinned to 32 bits so
# `sizeof(CommHeaderType)` stays the Win32 8.
#
# `tools/patch_connect_td_output.py` is the second post-step and asserts the shape
# and the shipped values, rebuilding the concrete struct cpp2rust's trait
# lowering does not produce, restoring the constructor allocation and the
# destructor, and routing the `TickCount` read onto the crate's clock knob.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_connect_td.py" cpp/extracted/connect_td

cd cpp/extracted/connect_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/connect_td", "file": "connect.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWWLIB32_H","-I.","-isystem","$root/cpp/win32shim","-c","connect.cpp","-o","connect.o"]}]
JSON2
rm -f connect.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o connect.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/connect_td/connect.raw.rs /tmp/cnc_connect_td.1.rs
python3 tools/patch_connect_td_output.py /tmp/cnc_connect_td.1.rs /tmp/cnc_connect_td.2.rs
cp /tmp/cnc_connect_td.2.rs rust/cnc_connect_td/src/generated.rs
cp cpp/extracted/connect_td/connect.raw.rs rust/cnc_connect_td/generated/connect.raw.rs
rm -f cpp/extracted/connect_td/compile_commands.json cpp/extracted/connect_td/connect.raw.rs cpp/extracted/connect_td/connect.o
echo "done"
