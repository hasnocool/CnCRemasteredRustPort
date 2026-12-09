#!/usr/bin/env bash
# Re-translate cpp/extracted/base_td (`BaseClass`, Tiberian Dawn).
#
# `TIBERIANDAWN/BASE.CPP` is the pre-built base list: the node comparison
# operators, the INI reader/writer, the saved-game load/save pair and the four
# base queries. The unit includes `function.h`, the whole object model;
# measured, its live lines reach only the map cell list, the building/house
# type tables, the INI runtime, the file stream and `sprintf`/`strtok`/`atol`.
#
#   1. `function.h` is routed at `base.h`, which includes `basestub.h` after
#      its guard. The stub de-virtualises the object/building/cell/map classes,
#      narrows the node vector to its reached surface, and pins the enums and
#      `Coord_Cell`'s shipped shift pair.
#   2. `basestub.cpp` is the harness's second TU and is not translated: it
#      defines `Map`, the two type tables and `stricmp`.
#   3. The four `WW*PrivateProfile*` calls are linked from
#      `cpp/extracted/profile_td/profile.cpp`; the Rust side routes them at
#      `cnc_profile_td`, so both sides run the shipped INI parser.
#
# `tools/prepare_base_td.py` runs first and asserts the extraction is still
# prepared: the umbrella routed, the stub after the guard, both TUs at 0
# errors, every member present, the closure reached, and the pinned constants.
#
# `tools/patch_base_td_output.py` is the second post-step. It asserts the
# shipped shape -- the INI formats, the load/save order, the lookup tests, the
# operators -- before it restores the dropped `ObjectClass` prefix on
# `BuildingClass`, defines the map and type tables, and routes the CRT/INI
# calls.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_base_td.py" cpp/extracted/base_td

cd cpp/extracted/base_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/base_td", "file": "base.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","base.cpp","-o","base.o"]}]
JSON2
rm -f base_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o base_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/base_td/base_td.raw.rs /tmp/cnc_base_td.1.rs
python3 tools/patch_base_td_output.py /tmp/cnc_base_td.1.rs /tmp/cnc_base_td.2.rs
cp /tmp/cnc_base_td.2.rs rust/cnc_base_td/src/generated.rs
cp cpp/extracted/base_td/base_td.raw.rs rust/cnc_base_td/generated/base_td.raw.rs
rm -f cpp/extracted/base_td/compile_commands.json cpp/extracted/base_td/base_td.raw.rs cpp/extracted/base_td/base.o
echo "done"
