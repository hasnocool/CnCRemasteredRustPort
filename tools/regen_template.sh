#!/usr/bin/env bash
# Re-translate cpp/extracted/template (`TemplateClass`).
#
# `REDALERT/TEMPLATE.CPP` is five out-of-line members -- Init, Mark, the pool
# `new`/`delete`, and the constructor -- over the shipped template pool. The
# unit includes `function.h`, the whole object model; measured, its live lines
# reach `Templates`, `TemplateTypes`, `TemplateTypeClass`, `ObjectClass`,
# `CellClass`, `Map`, `Get_Icon_Set_Map`, the coordinate helpers and the two
# game globals.
#
#   1. `function.h` is routed at `template.h`, which includes `templatestub.h`
#      after its guard. The stub flattens the reached base members, supplies
#      the concrete pool heap and the icon-map read, and pins the Win32 widths.
#   2. `templatestub.cpp` is the harness's second TU and is not translated; it
#      defines the four globals, the pool storage and the `delete this` hook.
#   3. `tools/prepare_template.py` runs first and asserts the extraction is
#      still prepared: umbrella routed, stub after the guard, both TUs at 0
#      errors, every member present, the stub carrying exactly the closure.
#   4. `tools/patch_template_output.py` asserts the shipped shape -- RTTI 22,
#      CLEAR1 0, NONE 65535, MARK 0/1, the 128 by 128 map, the 16-bit CELL, the
#      five members and the reached heap arithmetic -- then restores the base
#      constructors, de-virtualises the single-derivative base dispatch, and
#      publishes the six globals.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_template.py" cpp/extracted/template

cd cpp/extracted/template
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/template", "file": "template.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-isystem","$root/cpp/win32shim","-c","template.cpp","-o","template.o"]}]
JSON2
rm -f template.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o template.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/template/template.raw.rs /tmp/cnc_template.1.rs
python3 tools/patch_template_output.py /tmp/cnc_template.1.rs /tmp/cnc_template.2.rs
mkdir -p rust/cnc_template/generated
cp /tmp/cnc_template.2.rs rust/cnc_template/src/generated.rs
cp cpp/extracted/template/template.raw.rs rust/cnc_template/generated/template.raw.rs
rm -f cpp/extracted/template/compile_commands.json cpp/extracted/template/template.raw.rs cpp/extracted/template/template.o
echo "done"
