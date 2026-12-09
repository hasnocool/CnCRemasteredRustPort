#!/usr/bin/env python3
"""Patch the ``combat`` translation for its closure.

``REDALERT/COMBAT.CPP`` is 176 own live lines: ``Modify_Damage``,
``Explosion_Damage``, ``Combat_Anim`` and ``Wide_Area_Damage``. The translation
itself is clean; this post-pass supplies what cpp2rust cannot see because the
six globals are ``extern`` in ``combatstub.h`` and defined in the harness's
``combatstub.cpp``:

1. ``Warheads`` -- the rules-loaded warhead heap. The shipped defaults are the
   ``WARHEAD.CPP`` constructor: spread factor 1, no destroyer flags, every
   armor modifier 1, explosion set 0. The harness configures the rows.
2. ``OverlayTypes`` -- the rules-loaded overlay table, no wall until configured.
3. ``Rule`` -- the ``RULES.CPP:222-263`` defaults: ``MinDamage`` 1,
   ``MaxDamage`` 1000, ``BridgeStrength`` 1000.
4. ``Special`` -- ``IsInert`` false.
5. ``Map`` -- 128x128 cells in the shipped ``CellClass`` constructor state.
6. ``CombatCount`` -- the narrowed side-effect recorders.
7. ``SmudgeClass::Storage`` -- the static slot ``operator new`` names; the
   translator boxes the one ``new`` expression, so the slot is unreferenced at
   run time but must exist for the module to compile.

It also casts the one pointer comparison cpp2rust leaves with mixed pointer
types: ``object != source`` compares ``ObjectClass *`` with ``TechnoClass *``
in C++, which the shipped ``TechnoClass : public ObjectClass`` makes a
base-pointer comparison.

Usage: patch_combat_output.py IN.rs OUT.rs
"""
import re
import sys

WARHEAD_COUNT = 9
OVERLAY_COUNT = 25
SMUDGE_SLOTS = 64

GLOBALS = '''

// ---------------------------------------------------------------------------
// The closure globals, defined here because `combatstub.h` only declares them.
// The C++ harness defines the same six in `combatstub.cpp`.
// ---------------------------------------------------------------------------

/// The rules-loaded warhead heap, in the `WARHEAD.CPP` constructor state.
pub static mut Warheads_22: std::cell::LazyCell<[WarheadTypeClass; 9]> =
    std::cell::LazyCell::new(|| [
%s
    ]);

/// The rules-loaded overlay table; no wall is configured until the harness
/// does so.
pub static mut OverlayTypes_23: std::cell::LazyCell<[OverlayTypeClass; 25]> =
    std::cell::LazyCell::new(|| [OverlayTypeClass::default(); 25]);

/// `RULES.CPP:222-263`'s defaults.
pub static mut Rule_24: std::cell::LazyCell<RuleClass> =
    std::cell::LazyCell::new(|| RuleClass { MinDamage: 1, MaxDamage: 1000, BridgeStrength: 1000 });

/// `Special.IsInert`, false.
pub static mut Special_25: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| SpecialClass { IsInert: 0 });

/// `EXTERNS.H`'s map, every cell in the shipped constructor state.
pub static mut Map_26: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| MapClass::default());

/// The narrowed side-effect recorders.
pub static mut CombatCount_20: std::cell::LazyCell<CombatCounters> =
    std::cell::LazyCell::new(|| CombatCounters::default());

/// The static slot `SmudgeClass::operator new` names. The translator boxes
/// the one `new` expression, so nothing calls this at run time.
pub static mut Storage_27: std::cell::LazyCell<[SmudgeClass; 64]> =
    std::cell::LazyCell::new(|| [SmudgeClass::default(); 64]);

/// The warhead heap, read only.
pub unsafe fn combat_warheads() -> &'static [WarheadTypeClass; 9] {
    std::cell::LazyCell::force_mut(&mut *&raw mut Warheads_22)
}

/// The warhead heap, configured by the harness.
pub unsafe fn combat_warheads_mut() -> &'static mut [WarheadTypeClass; 9] {
    std::cell::LazyCell::force_mut(&mut *&raw mut Warheads_22)
}

/// The overlay table, configured by the harness.
pub unsafe fn combat_overlays_mut() -> &'static mut [OverlayTypeClass; 25] {
    std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_23)
}

/// `Rule`.
pub unsafe fn combat_rule_mut() -> &'static mut RuleClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut Rule_24)
}

/// `Special.IsInert`.
pub unsafe fn combat_special_mut() -> &'static mut SpecialClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut Special_25)
}

/// The cell map.
pub unsafe fn combat_map_mut() -> &'static mut MapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)
}

/// The side-effect recorders.
pub unsafe fn combat_counts_mut() -> &'static mut CombatCounters {
    std::cell::LazyCell::force_mut(&mut *&raw mut CombatCount_20)
}

/// The side-effect recorders, read only.
pub unsafe fn combat_counts() -> &'static CombatCounters {
    std::cell::LazyCell::force_mut(&mut *&raw mut CombatCount_20)
}
'''


def warhead_rows():
    rows = []
    for index in range(WARHEAD_COUNT):
        rows.append(
            "        WarheadTypeClass { SpreadFactor: 1, IsWallDestroyer: false, "
            "IsWoodDestroyer: false, IsTiberiumDestroyer: false, "
            "Modifier: [fixed { Raw: 0x10000 }; 5], ExplosionSet: 0 }, // %d"
            % index)
    return "\n".join(rows)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_combat_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    text = open(sys.argv[1], encoding="utf-8").read()

    for needle, why in (
            ("pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 1;", "RTTI_AIRCRAFT is not 1"),
            ("pub const RTTIType_RTTI_BUILDING: RTTIType = 5;", "RTTI_BUILDING is not 5"),
            ("pub const ArmorType_ARMOR_COUNT: ArmorType = 5;", "ARMOR_COUNT is not 5"),
            ("pub const WarheadType_WARHEAD_MECHANICAL: WarheadType = 8;",
             "WARHEAD_MECHANICAL is not 8"),
            ("pub const WarheadType_WARHEAD_COUNT: WarheadType = 9;", "WARHEAD_COUNT is not 9"),
            ("pub const LandType_LAND_NONE: LandType = -1;", "LAND_NONE is not -1"),
            ("pub const OverlayType_OVERLAY_COUNT: OverlayType = 25;", "OVERLAY_COUNT is not 25"),
            ("pub const SmudgeType_SMUDGE_SCORCH1: SmudgeType = 6;", "SMUDGE_SCORCH1 is not 6"),
            ("pub const AnimType_ANIM_ATOM_BLAST: AnimType = 60;", "ANIM_ATOM_BLAST is not 60"),
            ("pub const AnimType_ANIM_FLAK: AnimType = 69;", "ANIM_FLAK is not 69"),
            ("pub const TemplateType_TEMPLATE_BRIDGE1: TemplateType = 131;",
             "TEMPLATE_BRIDGE1 is not 131"),
            ("pub const TemplateType_TEMPLATE_BRIDGE2H: TemplateType = 379;",
             "TEMPLATE_BRIDGE2H is not 379"),
            ("((256) + ((256) >> (1)))", "the explosion radius is not ICON_LEPTON_W + half")):
        if needle not in text:
            raise SystemExit("patch_combat_output: " + why)

    # `fixed` is the shipped 32-bit value type; normalization drops the
    # copy semantics the translator's operator helpers rely on, and the
    # warhead row holds five of them by value.
    fixed_struct = re.search(r"#\[repr\(C\)\]\n\n?pub struct fixed \{", text)
    if fixed_struct is None:
        raise SystemExit("patch_combat_output: the fixed struct is not where expected")
    text = (text[:fixed_struct.start()]
            + "#[repr(C)]\n#[derive(Copy, Clone)]\npub struct fixed {"
            + text[fixed_struct.end():])
    warhead_struct = "#[derive(Default)]\npub struct WarheadTypeClass {"
    if warhead_struct not in text:
        raise SystemExit("patch_combat_output: WarheadTypeClass's derive is not where expected")
    text = text.replace(
        warhead_struct, "#[derive(Copy, Clone, Default)]\npub struct WarheadTypeClass {", 1)

    # Normalization drops the `CellClass` constructor's two non-zero defaults.
    cell_default = re.compile(
        r"impl Default for CellClass \{\n    fn default\(\) -> Self \{\n"
        r"        unsafe \{\n            \{\n"
        r"                let mut __v: CellClass = std::mem::zeroed\(\);\n"
        r"                \n"
        r"                __v\n            \}\n        \}\n    \}\n\}")
    matches = cell_default.findall(text)
    if len(matches) != 1:
        raise SystemExit(
            "patch_combat_output: the CellClass Default body is not the expected "
            "template (%d matches)" % len(matches))
    text = cell_default.sub('''impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = std::mem::zeroed();
                __v.Overlay = OverlayType_OVERLAY_NONE;
                __v.Owner = HousesType_HOUSE_NONE;
                __v
            }
        }
    }
}''', text, count=1)

    # `object != source` compares `ObjectClass *` against `TechnoClass *`.
    old = "((object) != (source))"
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_combat_output: the source comparison occurs %d times, "
            "expected once" % count)
    text = text.replace(old, "((object as *mut TechnoClass) != (source))")

    marker = "pub unsafe fn __cpp2rust_init_globals() {"
    if marker not in text:
        raise SystemExit("patch_combat_output: __cpp2rust_init_globals is absent")
    text = text.replace(marker, (GLOBALS % warhead_rows()) + "\n" + marker, 1)

    open(sys.argv[2], "w", encoding="utf-8").write(text)
    print("patch_combat_output: 6 globals, 9 warheads, 1 smudge slot, "
          "1 pointer cast")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
