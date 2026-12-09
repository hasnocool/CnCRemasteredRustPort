#!/usr/bin/env bash
# Re-translate cpp/extracted/jshell_td (JSHELL, Tiberian Dawn).
#
# `tools/prepare_jshell_td.py` runs first and asserts the extraction is still
# prepared: `function.h`/`wwfile.h` routed at `jshell.h`, the Win32 `long`
# pinned to 32 bits, both translation units compiling with 0 errors, every
# function present, and the stub carrying this closure.
#
# `tools/patch_jshell_td_output.py` is the second post-step. It asserts the
# eight functions, the three struct layouts, every enum value and the shipped
# literal arithmetic, then publishes the closure state and the four behavioural
# seams (WindowList, RunningAsDLL, the recorders, Uncompress_Data and the two
# fading-table builders), rewrites the variadic Fatal body and the SEEK_*
# spellings, and asserts balanced braces.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_jshell_td.py" cpp/extracted/jshell_td

cd cpp/extracted/jshell_td
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/jshell_td", "file": "jshell.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","jshell.cpp","-o","jshell.o"]}]
JSON
rm -f jshell.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o jshell.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/jshell_td/jshell.raw.rs /tmp/cnc_jshell_td.1.rs
python3 tools/patch_jshell_td_output.py /tmp/cnc_jshell_td.1.rs /tmp/cnc_jshell_td.2.rs
cp /tmp/cnc_jshell_td.2.rs rust/cnc_jshell_td/src/generated.rs
cp cpp/extracted/jshell_td/jshell.raw.rs rust/cnc_jshell_td/generated/jshell.raw.rs
rm -f cpp/extracted/jshell_td/compile_commands.json cpp/extracted/jshell_td/jshell.raw.rs cpp/extracted/jshell_td/jshell.o
echo "done"
