#!/usr/bin/env bash
# Re-translate cpp/extracted/monoc (MonoClass from REDALERT/MONOC.CPP).
#
# `MONOC.CPP` includes `function.h`, the umbrella over the whole game
# (423 own live lines, reaching only `MonoClass`). The pre-pass routes
# the umbrella at `monocstub.h` -- the `Text_String` table and the
# 16-page monochrome RAM backing store the shipped `Raw_Ptr` points
# at physical 0xB0000 -- and the post-step restores the constructor,
# destructor and copy-assignment the normaliser drops, reroutes the
# two harness inputs to the crate's tables, and restores `memmove`
# in the copy-assignment.
#
# Stages, verbatim:
#   prepare -> compile_commands.json -> rm raw -> cpp2rust -> normalize -> patch
#   -> copy both files -> cleanup
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_monoc.py" cpp/extracted/monoc

cd cpp/extracted/monoc
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/monoc", "file": "monoc.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-isystem","$root/cpp/win32shim","-c","monoc.cpp","-o","monoc.o"]}]
JSON2
rm -f monoc.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o monoc.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/monoc/monoc.raw.rs /tmp/cnc_monoc.1.rs
python3 tools/patch_monoc_output.py /tmp/cnc_monoc.1.rs /tmp/cnc_monoc.2.rs
mkdir -p rust/cnc_monoc/generated
cp /tmp/cnc_monoc.2.rs rust/cnc_monoc/src/generated.rs
cp cpp/extracted/monoc/monoc.raw.rs rust/cnc_monoc/generated/monoc.raw.rs
rm -f cpp/extracted/monoc/compile_commands.json cpp/extracted/monoc/monoc.raw.rs cpp/extracted/monoc/monoc.o
echo "done"
