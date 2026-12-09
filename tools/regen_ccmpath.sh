#!/usr/bin/env bash
# Re-translate cpp/extracted/ccmpath (`Init_MPATH`, `Shutdown_MPATH`,
# `Connect_MPATH`, `Destroy_MPATH_Connection`, the Red Alert multiplayer
# connection-control unit).
#
# The unit is 16 own live lines and one TU. `MPATH` is 0 in the shipped build
# (`REDALERT/DEFINES.H:179`), so the whole unit compiles down to the four
# `#else` fallback bodies, and the closure is nearly nothing: the stub pins
# `MPATH 0` and carries the four declarations (`FUNCTION.H:783-786`). No
# vtable, no asm, no foreign object model.
#
#   1. `function.h` is routed at `ccmpath.h`, whose guard includes
#      `ccmpathstub.h` right after it.
#   2. `tools/prepare_ccmpath.py` runs first and asserts the extraction is
#      still prepared: umbrella routed, the four fallback bodies intact, the
#      `MPATH 0` pin in place, 0 compile errors (1 TU).
#   3. `tools/patch_ccmpath_output.py` is the post-step. It asserts the exact
#      shipped shape (all four translated fallbacks with their bodies, nothing
#      beyond `__cpp2rust_init_globals`) before writing `generated.rs`.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_ccmpath.py" cpp/extracted/ccmpath

cd cpp/extracted/ccmpath
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/ccmpath", "file": "ccmpath.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","ccmpath.cpp","-o","ccmpath.o"]}]
JSON2
rm -f ccmpath.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ccmpath.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ccmpath/ccmpath.raw.rs /tmp/cnc_ccmpath.1.rs
python3 tools/patch_ccmpath_output.py /tmp/cnc_ccmpath.1.rs /tmp/cnc_ccmpath.2.rs
cp /tmp/cnc_ccmpath.2.rs rust/cnc_ccmpath/src/generated.rs
mkdir -p rust/cnc_ccmpath/generated
cp cpp/extracted/ccmpath/ccmpath.raw.rs rust/cnc_ccmpath/generated/ccmpath.raw.rs
rm -f cpp/extracted/ccmpath/compile_commands.json cpp/extracted/ccmpath/ccmpath.raw.rs cpp/extracted/ccmpath/ccmpath.o
echo "done"
