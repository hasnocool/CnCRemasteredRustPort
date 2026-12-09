#!/usr/bin/env python3
"""Patch the ``combat_td`` translation for its closure.

``TIBERIANDAWN/COMBAT.CPP`` is 76 own live lines: ``Modify_Damage`` and
``Explosion_Damage``. The translation itself is clean; this post-pass supplies
what cpp2rust cannot see because the four globals are ``extern`` in
``combatstub.h`` and defined in the harness's ``combatstub.cpp``:

1. ``Warheads_10`` -- the shipped ``CONST.CPP:111`` table, value for value.
   All twelve warheads, their spread factors, wall/wood/tiberium flags and
   their ``{none, wood, aluminum, steel, concrete}`` modifiers.
2. ``OverlayTypes_11`` -- the rules-loaded overlay table. It is all zero (no
   wall) until the harness or a test configures it.
3. ``Special_12`` -- ``IsInert`` false.
4. ``Map_13`` -- 64x64 cells, each in the shipped ``CellClass`` constructor
   state: ``OVERLAY_NONE``, no occupier, ``HOUSE_NONE``, ``LAND_CLEAR``.

It also restores the two constructor effects ``normalize_cpp2rust.py`` drops
from ``Default`` (the ``CellClass`` overlay/house defaults and the
``ObjectClass`` RTTI/last-warhead defaults) and casts the one pointer
comparison cpp2rust leaves with mixed pointer types:
``object != source`` compares ``ObjectClass *`` with ``TechnoClass *`` in C++,
which the shipped ``TechnoClass : public ObjectClass`` makes a base-pointer
comparison.

Usage: patch_combat_td_output.py IN.rs OUT.rs
"""
import re
import sys

WARHEADS = (
    (2, False, False, False, (0x100, 0x80, 0x90, 0x40, 0x40)),
    (6, True, True, True, (0xE0, 0xC0, 0x90, 0x40, 0x100)),
    (6, True, True, False, (0x40, 0xC0, 0xC0, 0x100, 0x80)),
    (8, False, True, True, (0xE0, 0x100, 0xB0, 0x40, 0x80)),
    (4, False, False, False, (0x100, 0x100, 0x100, 0x100, 0x100)),
    (7, True, True, True, (0x100, 0x100, 0xC0, 0xC0, 0xC0)),
    (4, False, False, False, (0x100, 0x20, 0x20, 0x10, 0x10)),
    (4, False, False, False, (0x100, 0x20, 0x20, 0x10, 0x10)),
    (4, False, False, False, (0x100, 0x08, 0x08, 0x08, 0x08)),
    (255, False, False, False, (0x100, 0x01, 0x01, 0x01, 0x01)),
    (1, True, True, False, (0x100, 0xC0, 0x80, 0x20, 0x08)),
    (1, True, True, False, (0x100, 0xC0, 0x80, 0x20, 0x08)),
)

GLOBALS = '''

// ---------------------------------------------------------------------------
// The closure globals, defined here because `combatstub.h` only declares them.
// The C++ harness defines the same four in `combatstub.cpp`.
// ---------------------------------------------------------------------------

/// `CONST.CPP:111`'s warhead table, value for value.
pub static mut Warheads_10: std::cell::LazyCell<[WarheadTypeClass; 12]> =
    std::cell::LazyCell::new(|| [
%s
    ]);

/// The rules-loaded overlay table; no wall is configured until the harness
/// does so.
pub static mut OverlayTypes_11: std::cell::LazyCell<[OverlayTypeClass; 30]> =
    std::cell::LazyCell::new(|| [OverlayTypeClass::default(); 30]);

/// `EXTERNS.H:135`'s special flags, `IsInert` false.
pub static mut Special_12: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| SpecialClass { IsInert: 0 });

/// `EXTERNS.H`'s map, every cell in the shipped constructor state.
pub static mut Map_13: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| MapClass::default());

/// The warhead table, read only.
pub unsafe fn combat_warheads() -> &'static [WarheadTypeClass; 12] {
    std::cell::LazyCell::force_mut(&mut *&raw mut Warheads_10)
}

/// The overlay table, configured by the harness.
pub unsafe fn combat_overlays_mut() -> &'static mut [OverlayTypeClass; 30] {
    std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_11)
}

/// `Special.IsInert`.
pub unsafe fn combat_special_mut() -> &'static mut SpecialClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut Special_12)
}

/// The cell map.
pub unsafe fn combat_map_mut() -> &'static mut MapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut Map_13)
}
'''


def warhead_rows():
    rows = []
    for spread, walls, wood, tib, mods in WARHEADS:
        rows.append(
            "        WarheadTypeClass { SpreadFactor: %d, IsWallDestroyer: %s, "
            "IsWoodDestroyer: %s, IsTiberiumDestroyer: %s, Modifier: [%s] },"
            % (spread, str(walls).lower(), str(wood).lower(), str(tib).lower(),
               ", ".join("0x%X" % v for v in mods)))
    return "\n".join(rows)


def replace_default(text, name, body):
    pattern = re.compile(
        r"impl Default for %s \{\n    fn default\(\) -> Self \{\n"
        r"        unsafe \{\n            \{\n"
        r"                let mut __v: %s = std::mem::zeroed\(\);\n"
        r"                \n"
        r"                __v\n"
        r"            \}\n        \}\n    \}\n\}" % (name, name))
    matches = pattern.findall(text)
    if len(matches) != 1:
        raise SystemExit(
            "patch_combat_td_output: the %s Default body is not the expected "
            "template (%d matches)" % (name, len(matches)))
    return pattern.sub(body, text, count=1)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_combat_td_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    text = open(sys.argv[1], encoding="utf-8").read()

    for needle, why in (
            ("pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 5;", "RTTI_AIRCRAFT is not 5"),
            ("pub const RTTIType_RTTI_BUILDING: RTTIType = 7;", "RTTI_BUILDING is not 7"),
            ("pub const ArmorType_ARMOR_COUNT: ArmorType = 5;", "ARMOR_COUNT is not 5"),
            ("pub const WarheadType_WARHEAD_HE: WarheadType = 1;", "WARHEAD_HE is not 1"),
            ("pub const WarheadType_WARHEAD_COUNT: WarheadType = 12;", "WARHEAD_COUNT is not 12"),
            ("pub const LandType_LAND_TIBERIUM: LandType = 5;", "LAND_TIBERIUM is not 5"),
            ("pub const FacingType_FACING_COUNT: FacingType = 8;", "FACING_COUNT is not 8"),
            ("pub const OverlayType_OVERLAY_NONE: OverlayType = -1;", "OVERLAY_NONE is not -1"),
            ("(256) + ((256) >> (1))", "the explosion radius is not ICON_LEPTON_W + half"),
            ("pub static mut Warheads_10", "Warheads_10 is absent"),
            ("pub static mut OverlayTypes_11", "OverlayTypes_11 is absent"),
            ("pub static mut Special_12", "Special_12 is absent"),
            ("pub static mut Map_13", "Map_13 is absent")):
        # The global statics are not in the pre-patch text; their names are
        # checked through the generated references below.
        if needle.startswith("pub static mut "):
            name = needle.rsplit(" ", 1)[1]
            if name + ")" not in text and name + "," not in text:
                raise SystemExit(
                    "patch_combat_td_output: the generated code does not reference %s"
                    % name)
            continue
        if needle not in text:
            raise SystemExit("patch_combat_td_output: " + why)

    # `object != source` compares `ObjectClass *` against `TechnoClass *`.
    old = "((object) != (source))"
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_combat_td_output: the source comparison occurs %d times, "
            "expected once" % count)
    text = text.replace(old, "((object as *mut TechnoClass) != (source))")

    # Restore the two constructor effects normalization drops.
    cell_default = '''impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = std::mem::zeroed();
                __v.OccupierPtr = std::ptr::null_mut();
                __v.Overlay = OverlayType_OVERLAY_NONE;
                __v.OverlayData = 0;
                __v.Owner = HousesType_HOUSE_NONE;
                __v.Land = LandType_LAND_CLEAR;
                __v.RecalcCalls = 0;
                __v.RedrawCalls = 0;
                __v.WallUpdates = 0;
                __v
            }
        }
    }
}'''
    text = replace_default(text, "CellClass", cell_default)

    object_default = '''impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = std::mem::zeroed();
                __v.RTTI = RTTIType_RTTI_NONE;
                __v.LastWarhead = WarheadType_WARHEAD_NONE;
                __v
            }
        }
    }
}'''
    text = replace_default(text, "ObjectClass", object_default)

    marker = "pub unsafe fn __cpp2rust_init_globals() {"
    if marker not in text:
        raise SystemExit("patch_combat_td_output: __cpp2rust_init_globals is absent")
    text = text.replace(marker, (GLOBALS % warhead_rows()) + "\n" + marker, 1)

    open(sys.argv[2], "w", encoding="utf-8").write(text)
    print("patch_combat_td_output: 4 globals, 12 warheads, 2 constructor defaults, "
          "1 pointer cast")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
