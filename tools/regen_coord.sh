#!/usr/bin/env bash
# Re-translate cpp/extracted/coord (the coordinate system).
#
# Two things this unit was recorded against, and both are solved here:
#
#   1. **MSVC inline assembly**, which turned out to be a pure integer
#      expression. `calcx` and `calcy` are the shipped instruction sequence
#      (`movzx`, `mov`, `imul bx`, `shl ax,1`, `rcl dx,1`, `mov al,ah`,
#      `mov ah,dl`, `cwd`, and for `calcy` `neg eax`) — every step a 16-bit
#      integer operation with a 16-bit truncation. The pre-pass re-spells them
#      statement for statement, with the shipped instructions kept above each,
#      and the harness proves the re-spelling against the real instructions over
#      67,708,864 parameter pairs.
#   2. **The whole object model**, which the umbrella `function.h` pulls in and
#      which this unit's live code never reaches — measured, the names it uses
#      are the composite unions, the inline accessors that read them, `Rect`,
#      `TargetClass` and the facing. So the umbrella is routed at `coordstub.h`.
#
# `tools/prepare_coord.py` runs first and asserts the extraction is still
# prepared: the umbrella routed at the module's own header, the two `__asm`
# blocks re-spelled, the compile-time `#pragma aux` block dropped, and all nine
# of the unit's functions still present.
#
# `tools/patch_coord_output.py` is the second post-step, and its assertions are
# the unit's shape: the packed widths (a coordinate is four bytes and a cell
# two, both asserted in the translation itself), and the base's fields flattened
# where the flattening dropped a read. The cell's 7-bit bitfields are lowered
# by the normalize pass from the manifest `prepare_coord.py` scans out of the
# stub headers (`--bitfields`, `cpp/extracted/coord/bitfields.json`).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_coord.py" cpp/extracted/coord
find "$root/cpp/extracted/coord" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/coord
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/coord", "file": "coord.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","coord.cpp","-o","coord.o"]}]
JSON2
rm -f coord.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o coord.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/coord/coord.raw.rs /tmp/cnc_coord.1.rs --bitfields cpp/extracted/coord/bitfields.json
python3 tools/patch_coord_output.py /tmp/cnc_coord.1.rs /tmp/cnc_coord.2.rs
cp /tmp/cnc_coord.2.rs rust/cnc_coord/src/generated.rs
cp cpp/extracted/coord/coord.raw.rs rust/cnc_coord/generated/coord.raw.rs
rm -f cpp/extracted/coord/compile_commands.json cpp/extracted/coord/coord.raw.rs coord.o
echo "done"