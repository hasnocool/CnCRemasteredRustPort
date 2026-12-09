#!/usr/bin/env bash
# Re-translate cpp/extracted/const (the game constant tables).
#
# `REDALERT/CONST.CPP` includes `function.h`, the umbrella that pulls in the
# whole object model. Measured: 586 own live lines with an empty class set. The
# unit is data only -- 38 initialised globals, no functions. The closure is the
# enumerator counts, palette indices, text resource ids, the Win32 widths and
# the two structs; `conststub.h` carries exactly those, transcribed from
# `DEFINES.H`, `CONQUER.H` and `WIN32LIB/wwstd.h`.
#
# `tools/prepare_const.py` runs first and asserts the extraction is still
# prepared: the umbrella routed at `const.h`, all 38 globals present, the stub
# carrying the closure, and the extraction compiling to 0 errors.
#
# `tools/patch_const_output.py` is the second post-step, and its assertions are
# the tables' shape: every total size, every boundary sentinel, the remap
# interior holes, the Win32 widths, and the struct layouts.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_const.py" cpp/extracted/const

cd cpp/extracted/const
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/const", "file": "const.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","const.cpp","-o","const.o"]}]
JSON2
rm -f const.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o const.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/const/const.raw.rs /tmp/cnc_const.1.rs
python3 tools/patch_const_output.py /tmp/cnc_const.1.rs /tmp/cnc_const.2.rs
cp /tmp/cnc_const.2.rs rust/cnc_const/src/generated.rs
cp cpp/extracted/const/const.raw.rs rust/cnc_const/generated/const.raw.rs
rm -f cpp/extracted/const/compile_commands.json cpp/extracted/const/const.raw.rs const.o
echo "done"
