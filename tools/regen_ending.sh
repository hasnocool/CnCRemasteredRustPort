#!/usr/bin/env bash
# Re-translate cpp/extracted/ending (Red Alert's ending-movie entry points).
#
# ENDING.CPP defines GDI_Ending and Nod_Ending, and both bodies are inside
# `#ifdef NEVER`. The live closure is empty: the umbrella function.h is routed
# at endingstub.h and the translation is two empty functions.
#
# tools/prepare_ending.py runs first and asserts the extraction is still
# prepared: the umbrella routed, both members present, the stub still empty,
# and 0 compile errors.
#
# tools/patch_ending_output.py is the post-step, asserting that the translation
# is exactly the two empty functions plus the init marker.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_ending.py" cpp/extracted/ending

cd cpp/extracted/ending
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/ending", "file": "ending.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","ending.cpp","-o","ending.o"]}]
JSON2
rm -f ending.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ending.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ending/ending.raw.rs /tmp/cnc_ending.1.rs
python3 tools/patch_ending_output.py /tmp/cnc_ending.1.rs /tmp/cnc_ending.2.rs
cp /tmp/cnc_ending.2.rs rust/cnc_ending/src/generated.rs
cp cpp/extracted/ending/ending.raw.rs rust/cnc_ending/generated/ending.raw.rs
rm -f cpp/extracted/ending/compile_commands.json cpp/extracted/ending/ending.raw.rs cpp/extracted/ending/ending.o
echo "done"
