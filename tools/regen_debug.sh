#!/usr/bin/env bash
# Re-translate cpp/extracted/debug (Red Alert's debug unit).
#
# DEBUG.CPP sits whole under `#ifdef CHEAT_KEYS` (DEBUG.CPP:44-557), and
# DEFINES.H:153-155 defines CHEAT_KEYS only under INTERNAL_VERSION or
# PLAYTEST_VERSION -- neither in the shipped build -- so the measured live
# unit is 0 own live lines with an empty class set: no function, no global,
# no type. The translation is only the init marker.
#
# tools/prepare_debug.py runs first and asserts the extraction is still
# prepared: function.h routed at debugstub.h, the single CHEAT_KEYS guard,
# the empty closure, no dead names in the preprocessed output, and 0
# compile errors.
#
# tools/patch_debug_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_debug.py" cpp/extracted/debug

cd cpp/extracted/debug
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/debug", "file": "debug.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","debug.cpp","-o","debug.o"]}]
JSON2
rm -f debug.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o debug.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/debug/debug.raw.rs /tmp/cnc_debug.1.rs
python3 tools/patch_debug_output.py /tmp/cnc_debug.1.rs /tmp/cnc_debug.2.rs
cp /tmp/cnc_debug.2.rs rust/cnc_debug/src/generated.rs
mkdir -p rust/cnc_debug/generated
cp cpp/extracted/debug/debug.raw.rs rust/cnc_debug/generated/debug.raw.rs
rm -f cpp/extracted/debug/compile_commands.json cpp/extracted/debug/debug.raw.rs cpp/extracted/debug/debug.o
echo "done"
