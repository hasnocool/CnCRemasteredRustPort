#!/usr/bin/env bash
# Re-translate cpp/extracted/crate (`CrateClass`).
#
# `REDALERT/CRATE.CPP` is four out-of-line members -- Remove_It, Create_Crate,
# Put_Crate, Get_Crate -- over a countdown timer and one cell. The unit includes
# `function.h`, the whole object model; measured, its live lines reach `Map`,
# `CellClass`, `OverlayClass`, `Rule`'s two crate fields, `ScenarioInit`,
# `Frame` and the two random helpers.
#
#   1. `function.h` is routed at `crate.h`, which includes `cratestub.h` after
#      its guard. The stub flattens `MapClass`, `CellClass` and `OverlayClass`
#      to the reached members, supplies the half of `FTIMER.H` the crate uses,
#      and pins the Win32 widths (`CELL` 16 bits, the timer counters 32).
#   2. The two stub policies are declared in the header: the clearance
#      predicates reduce to a per-cell terrain flag, and the random generator
#      is a deterministic stand-in for `Scen.RandomNumber`.
#   3. The five foreign globals are defined by the patch script in Rust and by
#      `cratestub.cpp` in C++; the stub TU is the harness's second TU and is not
#      translated.
#
# `tools/prepare_crate.py` runs first and asserts the extraction is still
# prepared: the umbrella routed, the stub after the guard, both TUs at 0
# errors, every member present, the stub carrying exactly the closure, and the
# pinned constants (overlay 21/22/24, SPEED_TRACK 1, SPEED_FLOAT 4,
# TICKS_PER_SECOND 15, the 128 by 128 map, the 16-bit CELL).
#
# `tools/patch_crate_output.py` is the second post-step. It asserts the shipped
# shape -- the overlay numbering, the locomotion numbering, both macro products
# in the regen interval, the map bound, the four-byte timer and the four
# members -- before it publishes the fields the wrapper reads and defines the
# five globals with the shipped defaults.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_crate.py" cpp/extracted/crate
find "$root/cpp/extracted/crate" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/crate
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/crate", "file": "crate.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","crate.cpp","-o","crate.o"]}]
JSON2
rm -f crate.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o crate.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/crate/crate.raw.rs /tmp/cnc_crate.1.rs
python3 tools/patch_crate_output.py /tmp/cnc_crate.1.rs /tmp/cnc_crate.2.rs
mkdir -p rust/cnc_crate/generated
cp /tmp/cnc_crate.2.rs rust/cnc_crate/src/generated.rs
cp cpp/extracted/crate/crate.raw.rs rust/cnc_crate/generated/crate.raw.rs
rm -f cpp/extracted/crate/compile_commands.json cpp/extracted/crate/crate.raw.rs cpp/extracted/crate/crate.o
echo "done"
