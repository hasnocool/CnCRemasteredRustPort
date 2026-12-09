#!/usr/bin/env bash
# Re-translate cpp/extracted/weapon (`WeaponTypeClass`, Red Alert).
#
# Closure: weapon.cpp, its weapon.h, and weaponstub.h -- the unit's ten bodies
# plus the flattened enumerators, `fixed`, the bounded `WeaponHeap`
# (`TFixedIHeapClass<WeaponTypeClass>` de-virtualised), the reached
# `WarheadTypeClass`/`BulletTypeClass` members with their two static lookups,
# and the `CCINIClass` readers `Read_INI` reaches. One TU; no second
# translation unit is touched.
#
# `tools/prepare_weapon.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `weapon.h`, the stub inserted, the enum
# increment spelled explicitly, the extraction compiling to 0 errors, and a
# probe over every pinned enumerator, boundary, `fixed` spelling, heap
# operation and typed INI reader.
#
# `tools/patch_weapon_output.py` is the second post-step and asserts the shape
# and every shipped constant, then packs the four one-bit flags into four
# bytes (cpp2rust spells each as `u32`, which grows the struct), restores the
# dropped destructor and heap default constructor, and removes the residual
# `libcc2rs::register_static_destructor`.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_weapon.py" cpp/extracted/weapon

cd cpp/extracted/weapon
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/weapon", "file": "weapon.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","weapon.cpp","-o","weapon.o"]}]
JSON
rm -f weapon.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o weapon.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/weapon/weapon.raw.rs /tmp/cnc_weapon.1.rs
python3 tools/patch_weapon_output.py /tmp/cnc_weapon.1.rs /tmp/cnc_weapon.2.rs
cp /tmp/cnc_weapon.2.rs rust/cnc_weapon/src/generated.rs
cp cpp/extracted/weapon/weapon.raw.rs rust/cnc_weapon/generated/weapon.raw.rs
rm -f cpp/extracted/weapon/compile_commands.json cpp/extracted/weapon/weapon.raw.rs cpp/extracted/weapon/weapon.o
echo "done"
