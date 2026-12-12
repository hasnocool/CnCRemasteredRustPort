#!/usr/bin/env bash
# Re-translate cpp/extracted/overlay (`OverlayClass`).
#
# `REDALERT/OVERLAY.CPP` is seven out-of-line members -- Init, Mark, the pool
# `new`/`delete`, the constructor, Read_INI and Write_INI -- over the shipped
# overlay pool. The unit includes `function.h`, the whole object model;
# measured, its live lines reach `Overlays`, `OverlayTypes`, `OverlayTypeClass`,
# `ObjectClass`, `CellClass`, `Map`, `Buildings`/`BuildingClass`, `Distance`,
# the INI class, the two straws, the two pipes and the game globals.
#
#   1. `function.h` is routed at `overlay.h`, which includes `overlaystub.h`
#      after its guard. The stub flattens the reached base members, supplies
#      the concrete pool heap, the INI operations, the pass-through straws and
#      pipes, and pins the Win32 widths.
#   2. `overlaystub.cpp` is the harness's second TU and is not translated; it
#      defines the globals, the pool storage and the `delete this` hook.
#   3. `tools/prepare_overlay.py` runs first and asserts the extraction is
#      still prepared: umbrella routed, stub after the guard, both TUs at 0
#      errors, every member present, the stub carrying exactly the closure, and
#      the pinned constants.
#   4. `tools/patch_overlay_output.py` asserts the shipped shape -- RTTI 15/16,
#      overlay 21/22/24, SPEED_TRACK 1, SPEED_FLOAT 4, LAND_TIBERIUM 5,
#      HOUSE_NONE -1, MZONE 0/1, the 128 by 128 map -- then restores the base
#      constructor, de-virtualises the base dispatch, spells the two
#      `delete this` sites with the hook, replaces the lowered `Box::leak` with
#      the pool `operator new`, and publishes the nine globals.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_overlay.py" cpp/extracted/overlay
find "$root/cpp/extracted/overlay" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/overlay
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/overlay", "file": "overlay.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DNDEBUG","-I.","-isystem","$root/cpp/win32shim","-c","overlay.cpp","-o","overlay.o"]}]
JSON2
rm -f overlay.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o overlay.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/overlay/overlay.raw.rs /tmp/cnc_overlay.1.rs
python3 tools/patch_overlay_output.py /tmp/cnc_overlay.1.rs /tmp/cnc_overlay.2.rs
mkdir -p rust/cnc_overlay/generated
cp /tmp/cnc_overlay.2.rs rust/cnc_overlay/src/generated.rs
cp cpp/extracted/overlay/overlay.raw.rs rust/cnc_overlay/generated/overlay.raw.rs
rm -f cpp/extracted/overlay/compile_commands.json cpp/extracted/overlay/overlay.raw.rs cpp/extracted/overlay/overlay.o
echo "done"
