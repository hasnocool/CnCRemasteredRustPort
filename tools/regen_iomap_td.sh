#!/usr/bin/env bash
# Re-translate cpp/extracted/iomap_td (IOMAP.CPP save/load pointer coding).
#
# `TIBERIANDAWN/IOMAP.CPP` is 296 own live lines: CellClass
# Should_Save/Load/Save/Code_Pointers/Decode_Pointers,
# MouseClass Load/Save (theater-first stream format over the cell
# array), and the Display/Map pointer-coding chains down from
# GScreenClass through Radar/Power/Sidebar/Tab/Help/Scroll.
#
#   1. `function.h` is routed at `iomap.h`, which includes
#      `iomapstub.h`. The stub de-virtualises the reached surface as
#      recorders (cell occupier/overlapper/triggers, As_Object/
#      As_Trigger target tables, theater Init calls,
#      Alloc/Free/Init_Cells with the shipped MAP.CPP bodies over the
#      stub vector, the FileClass byte store behind
#      Read_Object/Write_Object). `iomapstub.cpp` is the harness TU
#      and is not translated -- lib.rs mirrors the recorders.
#   2. `tools/patch_iomap_td_output.py` flattens the class chain,
#      rewrites the LazyCell globals to stable accessors, and casts
#      the implicit upcasts.
#
# `tools/prepare_iomap_td.py` runs first and asserts the extraction is
# byte-identical to the vendor file modulo the routing, that both TUs
# compile under the harness flags, and that every member survived.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_iomap_td.py" cpp/extracted/iomap_td
find "$root/cpp/extracted/iomap_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/iomap_td
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/iomap_td", "file": "iomap.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-isystem","$root/cpp/win32shim","-c","iomap.cpp","-o","iomap.o"]}]
JSON
rm -f iomap.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o iomap.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/iomap_td/iomap.raw.rs /tmp/cnc_iomap_td.1.rs
python3 tools/patch_iomap_td_output.py /tmp/cnc_iomap_td.1.rs /tmp/cnc_iomap_td.2.rs
cp /tmp/cnc_iomap_td.2.rs rust/cnc_iomap_td/src/generated.rs
mkdir -p rust/cnc_iomap_td/generated
cp cpp/extracted/iomap_td/iomap.raw.rs rust/cnc_iomap_td/generated/iomap.raw.rs
rm -f cpp/extracted/iomap_td/compile_commands.json cpp/extracted/iomap_td/iomap.raw.rs cpp/extracted/iomap_td/iomap.o
echo "done"
