#!/usr/bin/env bash
# Re-translate cpp/extracted/template_td (`TemplateClass`, Tiberian Dawn).
#
# `TIBERIANDAWN/TEMPLATE.CPP` is 127 own live lines -- Init, Mark, Read_INI,
# Write_INI, As_Target, the two constructors and the pool new/delete -- over
# the shipped template pool. The unit includes `function.h`, the whole object
# model; measured, its live lines reach `Templates`, `TemplateTypeRecords`,
# `TemplateTypeClass`, `ObjectClass`, `CellClass`, `Map`, `Get_Icon_Set_Map`,
# the coordinate helpers and the two game globals.
#
#   1. `function.h` is routed at `template.h`, which includes `templatestub.h`
#      after its guard. The stub flattens the reached base members, supplies
#      the concrete pool heap and the icon-map read, and pins the widths.
#   2. `templatestub.cpp` is the harness's second TU; both halves compile it,
#      so it is translated as well: it defines the four globals, the pool
#      storage and the `delete this` hook.
#   3. `tools/prepare_template_td.py` runs first and asserts the extraction is
#      still prepared: umbrella routed, stub after the guard, both TUs at 0
#      errors, the closure present, and the pinned probe values.
#   4. `tools/patch_template_td_output.py` restores the ObjectTypeClass
#      prefix, the base padding, the base constructor and dispatch, the pool
#      `new` in `Read_INI`, the `Init` body, the `delete this` hook and the
#      `CrtArg::Str` arguments.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_template_td.py" cpp/extracted/template_td
find "$root/cpp/extracted/template_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/template_td
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/template_td", "file": "template.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","template.cpp","-o","template.o"]},
 {"directory": "$root/cpp/extracted/template_td", "file": "templatestub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","templatestub.cpp","-o","templatestub.o"]}]
JSON
rm -f template.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o template.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/template_td/template.raw.rs /tmp/cnc_template_td.1.rs
python3 tools/patch_template_td_output.py /tmp/cnc_template_td.1.rs /tmp/cnc_template_td.2.rs
mkdir -p rust/cnc_template_td/generated
cp /tmp/cnc_template_td.2.rs rust/cnc_template_td/src/generated.rs
cp cpp/extracted/template_td/template.raw.rs rust/cnc_template_td/generated/template_td.raw.rs
rm -f cpp/extracted/template_td/compile_commands.json cpp/extracted/template_td/template.raw.rs cpp/extracted/template_td/template.o cpp/extracted/template_td/templatestub.o
echo "done"
