#!/usr/bin/env bash
# Re-translate cpp/extracted/const_td (the Tiberian Dawn constant tables).
#
# `TIBERIANDAWN/CONST.CPP` includes `function.h`, the umbrella that pulls in the
# whole object model. Measured: 248 own live lines, class set
# `['WarheadTypeClass', 'WeaponTypeClass']` -- both only the element type of a
# constant table. The closure is the two plain type-class layouts, the two
# structures, the Win32 widths and the enumerator values the initializers
# spell; `conststub.h` carries exactly those, transcribed from `DEFINES.H`,
# `TYPE.H`, `COMPAT.H` and `WIN32LIB/WWSTD.H`.
#
# `tools/prepare_const_td.py` runs first and asserts the extraction is still
# prepared: the umbrella routed at `const.h`, all 18 globals present, the stub
# carrying the closure, the extraction compiling to 0 errors, and a probe over
# every pinned width, count, enumerator, layout and table boundary.
#
# `tools/patch_const_td_output.py` is the second post-step, and its assertions
# are the tables' shape: every total size, every boundary sentinel, every remap
# interior hole, the Win32 widths and the two structure layouts.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_const_td.py" cpp/extracted/const_td

cd cpp/extracted/const_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/const_td", "file": "const.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","const.cpp","-o","const.o"]}]
JSON2
rm -f const.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o const.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/const_td/const.raw.rs /tmp/cnc_const_td.1.rs
python3 tools/patch_const_td_output.py /tmp/cnc_const_td.1.rs /tmp/cnc_const_td.2.rs
cp /tmp/cnc_const_td.2.rs rust/cnc_const_td/src/generated.rs
mkdir -p rust/cnc_const_td/generated
cp cpp/extracted/const_td/const.raw.rs rust/cnc_const_td/generated/const.raw.rs
rm -f cpp/extracted/const_td/compile_commands.json cpp/extracted/const_td/const.raw.rs const.o
echo "done"
