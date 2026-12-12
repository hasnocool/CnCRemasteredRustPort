#!/usr/bin/env bash
# Re-translate cpp/extracted/map (MapClass, Red Alert).
#
# `REDALERT/MAP.CPP` is 980 own live lines: cell array allocation, the
# sight/shroud/jam radius scans over RadiusOffset, object place/pick-up,
# tiberium Logic, zone flood-fill, nearby-location search, bridge
# destruction, binary template I/O and validation.
#
#   1. `function.h` is routed at `map.h`, which includes `mapstub.h`
#      after its guard. The stub de-virtualises the reached object model
#      as recorders (CellClass, the Object/Techno/Aircraft chain,
#      HouseClass, CrateClass, the type tables, Session/Rule/Scen/
#      Special, the Display cell recorders); `mapstub.cpp` is the
#      harness TU and is not translated -- lib.rs mirrors the recorders.
#   2. `tools/patch_map_output.py` flattens the base classes cpp2rust
#      drops (Techno/Aircraft, Display, Mouse), runs the CellClass
#      ctor at the placement-new sites, rewrites the LazyCell globals
#      to stable accessors, and casts the implicit upcasts.
#
# `tools/prepare_map.py` runs first and asserts the extraction is
# byte-identical to the vendor files modulo the documented transforms,
# that both TUs compile, and that every member survived.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_map.py" cpp/extracted/map
find "$root/cpp/extracted/map" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/map
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/map", "file": "map.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-isystem","$root/cpp/win32shim","-c","map.cpp","-o","map.o"]}]
JSON
rm -f map.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o map.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/map/map.raw.rs /tmp/cnc_map.1.rs
python3 tools/patch_map_output.py /tmp/cnc_map.1.rs /tmp/cnc_map.2.rs
cp /tmp/cnc_map.2.rs rust/cnc_map/src/generated.rs
mkdir -p rust/cnc_map/generated
cp cpp/extracted/map/map.raw.rs rust/cnc_map/generated/map.raw.rs
rm -f cpp/extracted/map/compile_commands.json cpp/extracted/map/map.raw.rs cpp/extracted/map/map.o
echo "done"
