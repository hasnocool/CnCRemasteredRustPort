#!/usr/bin/env bash
# Re-translate cpp/extracted/monoc_td (MonoClass from TIBERIANDAWN/MONOC.CPP).
#
# `MONOC.CPP` includes `function.h`, the umbrella over the whole game
# (284 own live lines, reaching only `MonoClass`). The pre-pass routes
# the umbrella at `monocstub.h` -- the 16-page monochrome RAM backing
# store the shipped `MonoSegment` points at physical 0xB0000 -- and
# the post-step restores the constructor, destructor and
# copy-assignment the normaliser drops, reroutes the RAM input to
# the crate's table, and restores `memmove` in the copy-assignment.
#
# Stages, verbatim:
#   prepare -> compile_commands.json -> rm raw -> cpp2rust -> normalize -> patch
#   -> copy both files -> cleanup
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_monoc_td.py" cpp/extracted/monoc_td
find "$root/cpp/extracted/monoc_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/monoc_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/monoc_td", "file": "monoc.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-isystem","$root/cpp/win32shim","-c","monoc.cpp","-o","monoc.o"]}]
JSON2
rm -f monoc.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o monoc.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/monoc_td/monoc.raw.rs /tmp/cnc_monoc_td.1.rs
python3 tools/patch_monoc_td_output.py /tmp/cnc_monoc_td.1.rs /tmp/cnc_monoc_td.2.rs
mkdir -p rust/cnc_monoc_td/generated
cp /tmp/cnc_monoc_td.2.rs rust/cnc_monoc_td/src/generated.rs
cp cpp/extracted/monoc_td/monoc.raw.rs rust/cnc_monoc_td/generated/monoc.raw.rs
rm -f cpp/extracted/monoc_td/compile_commands.json cpp/extracted/monoc_td/monoc.raw.rs cpp/extracted/monoc_td/monoc.o
echo "done"
