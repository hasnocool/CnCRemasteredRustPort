#!/usr/bin/env bash
# Re-translate cpp/extracted/jshell (JSHELL, Red Alert).
#
# `tools/prepare_jshell.py` runs first and asserts the extraction is still
# prepared: `function.h`/`wwfile.h` routed at `jshell.h`, the Win32 `long`
# pinned to 32 bits, both translation units compiling with 0 errors, every
# function present, and a probe over the shipped arithmetic, the 32-bit layouts
# and the file/table seams.
#
# `tools/patch_jshell_output.py` is the second post-step. It asserts the eleven
# functions, every shipped value and the layouts, then publishes the closure
# state and the behavioural seams (WindowList, RunningAsDLL, the mounted-file
# globals, the recorders, Uncompress_Data and Build_Fading_Table), rewrites the
# variadic Fatal body and the SEEK_* spellings, and asserts balanced braces.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_jshell.py" cpp/extracted/jshell

cd cpp/extracted/jshell
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/jshell", "file": "jshell.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","jshell.cpp","-o","jshell.o"]}]
JSON
rm -f jshell.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o jshell.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/jshell/jshell.raw.rs /tmp/cnc_jshell.1.rs --hierarchy cpp/extracted/jshell/hierarchy.json
python3 tools/patch_jshell_output.py /tmp/cnc_jshell.1.rs /tmp/cnc_jshell.2.rs
cp /tmp/cnc_jshell.2.rs rust/cnc_jshell/src/generated.rs
mkdir -p rust/cnc_jshell/generated
cp cpp/extracted/jshell/jshell.raw.rs rust/cnc_jshell/generated/jshell.raw.rs
rm -f cpp/extracted/jshell/compile_commands.json cpp/extracted/jshell/jshell.raw.rs cpp/extracted/jshell/jshell.o
echo "done"
