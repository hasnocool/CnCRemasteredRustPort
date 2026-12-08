#!/usr/bin/env bash
# Re-translate cpp/extracted/bmp8 (`BMP8`). Closure: bmp8.cpp plus bmp8.h, which
# reaches the Windows surface through bmp8stub.h.
#
# `tools/prepare_bmp8.py` runs first and asserts the extraction is still
# prepared: the Windows headers routed at the stub, `FUNCTION.H` dropped, the
# one shipped defect corrected (`~BMP8` spells `hBitmap`, the class declares
# `hBMP`, so the file as shipped does not compile), and `drawBmp` cut -- it is
# GDI end to end, and with the GDI surface recorded there is nothing left of it
# to compare.
#
# Two post-steps, each asserted:
#   1. normalize_cpp2rust.py  -- generic cpp2rust fixes
#   2. patch_bmp8_output.py  -- the object's state published, the two recorder
#                              globals cpp2rust dropped emitted on the
#                              established `OnceLock` + accessor shape (and the
#                              sites rewired to them), the palette's `delete[]`
#                              given its allocation length, and the `libc`
#                              spellings moved onto `cnc_support::libcshim`.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_bmp8.py" cpp/extracted/bmp8

cd cpp/extracted/bmp8
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/bmp8", "file": "bmp8.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","bmp8.cpp","-o","bmp8.o"]},{"directory": "$root/cpp/extracted/bmp8", "file": "bmp8stub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","bmp8stub.cpp","-o","bmp8stub.o"]}]
JSON2
rm -f bmp8.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o bmp8.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/bmp8/bmp8.raw.rs /tmp/cnc_bmp8.1.rs
python3 tools/patch_bmp8_output.py /tmp/cnc_bmp8.1.rs /tmp/cnc_bmp8.2.rs
cp /tmp/cnc_bmp8.2.rs rust/cnc_bmp8/src/generated.rs
cp cpp/extracted/bmp8/bmp8.raw.rs rust/cnc_bmp8/generated/bmp8.raw.rs
rm -f cpp/extracted/bmp8/compile_commands.json cpp/extracted/bmp8/bmp8.raw.rs
echo "done"