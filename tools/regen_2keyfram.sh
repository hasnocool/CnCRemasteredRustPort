#!/usr/bin/env bash
# Re-translate cpp/extracted/2keyfram (keyframe interpolation and shape decompression).
#
# The live code uses: LCW_Uncompress (from lcwuncmp), Apply_XOR_Delta (assembly),
# Add_Long_To_Pointer, Mem_Copy, Alloc, Resize_Alloc, and global buffer state.
# The umbrella function.h is routed at 2keyframstub.h.
#
# tools/prepare_2keyfram.py runs first and asserts the extraction is still
# prepared: the umbrella routed at the module's own header, 0 compile errors,
# and every member/global/closure name survives.
#
# tools/patch_2keyfram_output.py is the second post-step, asserting shape and
# pinning the Win32 widths (unsigned long = 32-bit, long = 32-bit, etc.).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_2keyfram.py" cpp/extracted/2keyfram

cd cpp/extracted/2keyfram
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/2keyfram", "file": "2keyfram.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","2keyfram.cpp","-o","2keyfram.o"]}]
JSON2
rm -f 2keyfram.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o 2keyfram.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/2keyfram/2keyfram.raw.rs /tmp/cnc_2keyfram.1.rs
python3 tools/patch_2keyfram_output.py /tmp/cnc_2keyfram.1.rs /tmp/cnc_2keyfram.2.rs
cp /tmp/cnc_2keyfram.2.rs rust/cnc_2keyfram/src/generated.rs
cp cpp/extracted/2keyfram/2keyfram.raw.rs rust/cnc_2keyfram/generated/2keyfram.raw.rs
rm -f cpp/extracted/2keyfram/compile_commands.json cpp/extracted/2keyfram/2keyfram.raw.rs 2keyfram.o
echo "done"