#!/usr/bin/env bash
# Re-translate cpp/extracted/combat_td (`Modify_Damage` / `Explosion_Damage`,
# Tiberian Dawn).
# Closure: combat.cpp, its combat.h, and combatstub.h -- the de-virtualised
# ObjectClass/TechnoClass/CellClass/MapClass/OverlayTypeClass/WarheadTypeClass
# plus the four global inputs. `combatstub.cpp` is the harness's second TU and
# is not translated.
#
# `tools/prepare_combat_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, the extraction compiles to 0
# errors under the compile_commands flags, every closure name is still
# reached, and the closed-form asserts pin the shipped values (`WARHEAD_HE` 1,
# `RTTI_BUILDING` 7, `ARMOR_COUNT` 5, `MAP_CELL_TOTAL` 4096,
# `ICON_LEPTON_W` 256, `Fixed_To_Cardinal`, `Bound`, `Coord_Cell`, `Distance`).
#
# `tools/patch_combat_td_output.py` is the second post-step: it supplies the
# four extern globals (the shipped `CONST.CPP:111` warhead table, the overlay
# table, `Special`, and the 64x64 map), restores the two constructor defaults
# normalization drops, and casts the one mixed pointer comparison.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_combat_td.py" cpp/extracted/combat_td

cd cpp/extracted/combat_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/combat_td", "file": "combat.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","combat.cpp","-o","combat.o"]}]
JSON2
rm -f combat.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o combat.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/combat_td/combat.raw.rs /tmp/cnc_combat_td.1.rs
python3 tools/patch_combat_td_output.py /tmp/cnc_combat_td.1.rs /tmp/cnc_combat_td.2.rs
cp /tmp/cnc_combat_td.2.rs rust/cnc_combat_td/src/generated.rs
cp cpp/extracted/combat_td/combat.raw.rs rust/cnc_combat_td/generated/combat.raw.rs
rm -f cpp/extracted/combat_td/compile_commands.json cpp/extracted/combat_td/combat.raw.rs cpp/extracted/combat_td/combat.o
echo "done"
