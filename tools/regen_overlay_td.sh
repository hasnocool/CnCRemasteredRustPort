#!/usr/bin/env bash
# Re-translate cpp/extracted/overlay_td (`OverlayClass`, Tiberian Dawn).
#
# `TIBERIANDAWN/OVERLAY.CPP` is 152 own live lines -- Init, Mark, Read_INI,
# Write_INI, the two constructors and the pool new/delete -- over the shipped
# transitory overlay pool (`OVERLAY_MAX` 1). The unit includes `function.h`,
# the whole object model; measured, its live lines reach `Overlays`,
# `OverlayTypeClass`, `ObjectClass`, `CellClass`, `Map`, `Ground[].Build`,
# `Special.IsGross`, `CrateCount`, `GameToPlay`, the coordinate helpers and
# the two game globals.
#
#   1. `function.h` is routed at `overlay.h`, which includes `overlaystub.h`
#      after its guard. The stub flattens the reached base members, supplies
#      the concrete pool heap, the ground table and the overlay type records.
#   2. `overlaystub.cpp` is the harness's second TU; both halves compile it,
#      so it is translated as well: it defines the globals, the shipped
#      `PROFILE.CPP` scanner, the type table and the `delete this` hook.
#   3. `tools/prepare_overlay_td.py` runs first and asserts the extraction is
#      still prepared: umbrella routed, stub after the guard, both TUs at 0
#      errors, the closure present, and the pinned probe values.
#   4. `tools/patch_overlay_td_output.py` restores the ObjectClass prefix and
#      padding, the base constructor and dispatch, the pool `new` in
#      `Read_INI`/`Create_And_Place`, the `Init` body, the `delete this` hook
#      and the `CrtArg::Str` arguments.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_overlay_td.py" cpp/extracted/overlay_td
find "$root/cpp/extracted/overlay_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/overlay_td
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/overlay_td", "file": "overlay.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","overlay.cpp","-o","overlay.o"]},
 {"directory": "$root/cpp/extracted/overlay_td", "file": "overlaystub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-c","overlaystub.cpp","-o","overlaystub.o"]}]
JSON
rm -f overlay.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o overlay.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/overlay_td/overlay.raw.rs /tmp/cnc_overlay_td.1.rs
python3 tools/patch_overlay_td_output.py /tmp/cnc_overlay_td.1.rs /tmp/cnc_overlay_td.2.rs
mkdir -p rust/cnc_overlay_td/generated
cp /tmp/cnc_overlay_td.2.rs rust/cnc_overlay_td/src/generated.rs
cp cpp/extracted/overlay_td/overlay.raw.rs rust/cnc_overlay_td/generated/overlay_td.raw.rs
rm -f cpp/extracted/overlay_td/compile_commands.json cpp/extracted/overlay_td/overlay.raw.rs cpp/extracted/overlay_td/overlay.o cpp/extracted/overlay_td/overlaystub.o
echo "done"
