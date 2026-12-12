#!/usr/bin/env bash
# Re-translate READLINE.CPP (`cnc_readline`). Closure: readline.cpp, the
# FileStraw half of xstraw.cpp, and straw.cpp for the base vtable/destructor.
#
# `prepare_readline.py` runs first and asserts the two portability trims:
# the umbrella `function.h` include is gone, and the file overload hands a
# named `FileStraw` local to the stream overload instead of binding the
# temporary to a non-constant reference.
#
# Post-steps, each asserted by the patch script:
#   1. normalize_cpp2rust.py -- generic cpp2rust fixes
#   2. patch_readline_output.py -- drop the unused `Straw` impl and the
#      non-dyn-compatible conversion helper, make FileStraw lifetime-generic,
#      re-spell the destructor cpp2rust does not emit, and route the stream
#      overload through `crate::GetSource`.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_readline.py" cpp/extracted/readline
find "$root/cpp/extracted/readline" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/readline
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/readline", "file": "readline.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","readline.cpp","-o","readline.o"]},
 {"directory": "$root/cpp/extracted/readline", "file": "xstraw.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","xstraw.cpp","-o","xstraw.o"]}]
JSON
rm -f readline.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o readline.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/readline/readline.raw.rs /tmp/cnc_readline.1.rs --hierarchy cpp/extracted/readline/hierarchy.json
python3 tools/patch_readline_output.py /tmp/cnc_readline.1.rs /tmp/cnc_readline.2.rs
cp /tmp/cnc_readline.2.rs rust/cnc_readline/src/generated.rs
cp cpp/extracted/readline/readline.raw.rs rust/cnc_readline/generated/readline.raw.rs
rm -f cpp/extracted/readline/compile_commands.json cpp/extracted/readline/readline.raw.rs cpp/extracted/readline/readline.o cpp/extracted/readline/xstraw.o
echo "done"
