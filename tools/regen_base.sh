#!/usr/bin/env bash
# Re-translate cpp/extracted/base (`BaseClass`, Red Alert).
#
# `REDALERT/BASE.CPP` is the pre-built base list: the three `BaseNodeClass`
# comparisons, `BaseClass::Load`/`Save`, `Is_Built`, `Get_Building`, `Is_Node`,
# the two `Get_Node` overloads, `Next_Buildable` and `Read_INI`/`Write_INI`.
# The unit includes `function.h`, the whole object model; measured, its live
# lines reach only the module's own classes, the building type's `Type`/
# `IniName` and its two name lookups, the `ObjectClass` coordinate/rtti pair,
# the six `CCINIClass` readers/writers, the map cell and its overlapper list,
# `PlayerPtr` and `Mono_Clear_Screen`.
#
#   1. `function.h` is routed at `base.h`, which includes `basestub.h` after
#      its guard. The stub de-virtualises the building type and the object
#      pair, and supplies the map, the player and the INI fixture.
#   2. `basestub.cpp` is the harness's second TU and is not translated: it
#      defines the map, the player, the mono recorder, the two type tables and
#      the INI database.
#
# `tools/prepare_base.py` runs first and asserts the extraction is still
# prepared: the umbrella routed, the stub after the guard, both TUs at 0
# errors, every member present, the closure reached, and the pinned constants
# (RTTI, structure, house, cell and coordinate widths).
#
# `tools/patch_base_output.py` is the second post-step. It asserts the shipped
# shape -- the enumerations, the layouts, `Load`/`Save`'s word order,
# `Get_Building`'s filter and the INI calls -- before it defines the map, the
# local player, the mono recorder and the `strtok` route.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_base.py" cpp/extracted/base

cd cpp/extracted/base
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/base", "file": "base.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","base.cpp","-o","base.o"]}]
JSON2
rm -f base.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o base.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/base/base.raw.rs /tmp/cnc_base.1.rs
python3 tools/patch_base_output.py /tmp/cnc_base.1.rs /tmp/cnc_base.2.rs
cp /tmp/cnc_base.2.rs rust/cnc_base/src/generated.rs
cp cpp/extracted/base/base.raw.rs rust/cnc_base/generated/base.raw.rs
rm -f cpp/extracted/base/compile_commands.json cpp/extracted/base/base.raw.rs cpp/extracted/base/base.o
echo "done"
