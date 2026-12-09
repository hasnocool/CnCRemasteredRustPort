#!/usr/bin/env bash
# Re-translate cpp/extracted/combat (`Modify_Damage`, `Explosion_Damage`,
# `Combat_Anim`, `Wide_Area_Damage`, Red Alert).
# Closure: combat.cpp, its combat.h, and combatstub.h -- the de-virtualised
# ObjectClass/TechnoClass/CellClass/MapClass/OverlayTypeClass/WarheadTypeClass/
# SmudgeClass plus the five global inputs. `combatstub.cpp` is the harness's
# second TU and is not translated.
#
# `tools/prepare_combat.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, the extraction compiles to 0
# errors under the compile_commands flags, every closure name is still
# reached, and the closed-form asserts pin the shipped values
# (`WARHEAD_MECHANICAL` 8, `WARHEAD_COUNT` 9, `RTTI_AIRCRAFT` 1,
# `RTTI_BUILDING` 5, `OVERLAY_COUNT` 25, `ANIM_ATOM_BLAST` 60, `ANIM_FLAK` 69,
# `TEMPLATE_BRIDGE1` 131, `TEMPLATE_BRIDGE2H` 379, `MAP_CELL_TOTAL` 16384,
# `ICON_LEPTON_W` 256, `PIXEL_LEPTON_W` 10, `Bound`, `Coord_Cell`, `Distance`,
# `fixed`).
#
# `tools/patch_combat_output.py` is the second post-step: it supplies the six
# extern globals (`Warheads` in the WARHEAD.CPP constructor state, the overlay
# table, `Rule`'s RULES.CPP defaults, `Special`, the 128x128 map and the call
# recorders), the smudge slot the `new` expression names, the copy semantics
# `fixed` needs, and casts the one mixed pointer comparison.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_combat.py" cpp/extracted/combat

cd cpp/extracted/combat
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/combat", "file": "combat.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","combat.cpp","-o","combat.o"]}]
JSON2
rm -f combat.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o combat.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/combat/combat.raw.rs /tmp/cnc_combat.1.rs
python3 tools/patch_combat_output.py /tmp/cnc_combat.1.rs /tmp/cnc_combat.2.rs
cp /tmp/cnc_combat.2.rs rust/cnc_combat/src/generated.rs
cp cpp/extracted/combat/combat.raw.rs rust/cnc_combat/generated/combat.raw.rs
rm -f cpp/extracted/combat/compile_commands.json cpp/extracted/combat/combat.raw.rs cpp/extracted/combat/combat.o
echo "done"
