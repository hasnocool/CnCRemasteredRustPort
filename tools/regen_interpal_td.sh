#!/usr/bin/env bash
# Re-translate cpp/extracted/interpal_td (`Read_Interpolation_Palette`,
# `Write_Interpolation_Palette`, `Create_Palette_Interpolation_Table`,
# `Increase_Palette_Luminance` and the compiled-out `Interpolate_2X_Scale`,
# the Tiberian Dawn interpolation-palette unit).
#
# The unit is 70 own live lines and one TU; the closure is the de-virtualised
# `CCFileClass` over stdio, the dead `GraphicBufferClass`/`GraphicViewPortClass`
# parameter types, `MIN`, and the Win32 `BOOL`/`READ`/`WRITE` spellings:
#
#   1. `function.h` is routed at `interpal.h`, which includes `interpalstub.h`
#      before the shipped `INTERPAL.CPP` section of `FUNCTION.H`. The stub
#      carries the six reached `CCFileClass` members inline over stdio (the
#      palette-table file is a real file, so the differential reads the same
#      bytes back on both sides), the two empty surface classes, and the
#      upper-case `MIN` template.
#   2. `tools/prepare_interpal_td.py` runs first and asserts the extraction is
#      still prepared: umbrella routed, the shipped bodies present, the stub
#      carrying exactly the closure, 0 compile errors (1 TU).
#   3. `tools/patch_interpal_td_output.py` is the post-step. It asserts the
#      shipped values (`SIZE_OF_PALETTE` 256, the `256*256` transfers, the
#      100-divisor percentages, `READ` 1 / `WRITE` 2, the flag cleared by the
#      read and create paths), publishes the file handle, routes the stdio
#      onto `cnc_support`'s shim, and emits the stable entry aliases.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_interpal_td.py" cpp/extracted/interpal_td

cd cpp/extracted/interpal_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/interpal_td", "file": "interpal.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","interpal.cpp","-o","interpal.o"]}]
JSON2
rm -f interpal.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o interpal.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/interpal_td/interpal.raw.rs /tmp/cnc_interpal_td.1.rs
python3 tools/patch_interpal_td_output.py /tmp/cnc_interpal_td.1.rs /tmp/cnc_interpal_td.2.rs
cp /tmp/cnc_interpal_td.2.rs rust/cnc_interpal_td/src/generated.rs
mkdir -p rust/cnc_interpal_td/generated
cp cpp/extracted/interpal_td/interpal.raw.rs rust/cnc_interpal_td/generated/interpal_td.raw.rs
rm -f cpp/extracted/interpal_td/compile_commands.json cpp/extracted/interpal_td/interpal.raw.rs cpp/extracted/interpal_td/interpal.o
echo "done"
