#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``AbstractClass`` translation
needs.

``REDALERT/ABSTRACT.CPP`` is measured at **30 own live lines**. Its bodies are
``AbstractClass::Distance(TARGET)``, the ``AbstractTypeClass`` constructor,
``Coord_Fixup``, ``Full_Name`` and ``Get_Ownable`` (plus ``Debug_Dump`` under
``CHEAT_KEYS``, which is not shipped). Everything else the translation carries
is the de-virtualised closure in ``abstractstub.h`` / ``abstractstub.cpp``.

**The constants and the distance are the whole risk.** Red Alert has no
``RTTI_ABSTRACTTYPE``; ``What_Am_I`` answers the stored ``RTTI``. ``Get_Ownable``
is the union of the shipped house flags, which is every house bit 0..19, so
**0xFFFFF**. The building radius multiplier is ``0x100/4`` = **64**. The nine
``BSIZE_COUNT`` building sizes are the shipped tables, and ``Height`` takes the
shipped ``bib=false`` default. ``Distance`` is ``COORD.CPP:121-133``: signed
16-bit lepton differences, then ``max + min/2`` with unsigned halving.

What the translation still needs:

1. **The de-virtualised virtuals.** cpp2rust does not emit bodies for virtual
   inline members of the module's own class; it emits ``(*this).Center_Coord()``
   calls with no method to answer them. The shipped bodies are appended:
   ``Center_Coord``/``Target_Coord`` return ``Coord``, ``Owner`` returns
   ``HOUSE_NONE``, ``Name`` returns the empty string, ``Can_Enter_Cell``
   returns ``MOVE_OK``, ``AI`` is empty.
2. **The private one-line virtuals.** ``Coord_Fixup``, ``Full_Name`` and
   ``Get_Ownable`` are translated private; they are published so the crate
   wrapper and parity tests can drive them.
3. **Stable closure names.** The lowered fixture register and hooks carry
   cpp2rust's per-TU names. Stable helpers are appended so the crate wrapper
   does not depend on those numbers.

Usage: patch_abstract_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

ABSTRACT_FIELDS = ("RTTI", "ID", "Coord", "Height", "IsActive", "IsRecentlyCreated")
TYPE_FIELDS = ("RTTI", "ID", "IniName", "FullName")
BUILDING_FIELDS = ("IsActive", "Class")

VIRTUAL_METHODS = (
    "unsafe fn Coord_Fixup(&self, coord: u32) -> u32 {",
    "unsafe fn Full_Name(&self) -> i32 {",
    "unsafe fn Get_Ownable(&self) -> i32 {",
)

APPENDIX = """
// ---------------------------------------------------------------------------
// The module's own virtual members, de-virtualised as their shipped bodies.
// cpp2rust leaves a virtual inline member of the module's own class as a
// method call with no body; these are `ABSTRACT.H:96-139`'s bodies.
// ---------------------------------------------------------------------------

impl AbstractClass {
    /// `ABSTRACT.H:96`: the virtual name is the empty string.
    pub unsafe fn Name(&self) -> *const c_char {
        b"\\0".as_ptr() as *const c_char
    }

    /// `ABSTRACT.H:97`: the base owner is `HOUSE_NONE`.
    pub unsafe fn Owner(&self) -> HousesType {
        HousesType_HOUSE_NONE
    }

    /// `ABSTRACT.H:111`: the virtual centre coordinate is the object's `Coord`.
    pub unsafe fn Center_Coord(&self) -> u32 {
        self.Coord
    }

    /// `ABSTRACT.H:112`: the virtual target coordinate is the same point.
    pub unsafe fn Target_Coord(&self) -> u32 {
        self.Coord
    }

    /// `ABSTRACT.H:129`: the base refuses nothing.
    pub unsafe fn Can_Enter_Cell(&self, _cell: i16, _facing: FacingType) -> MoveType {
        MoveType_MOVE_OK
    }

    /// `ABSTRACT.H:134`: the base has no AI.
    pub unsafe fn AI(&mut self) {}
}

// ---------------------------------------------------------------------------
// Stable names for the lowered closure. cpp2rust numbers functions per
// translation unit, and the crate wrapper must not depend on those numbers.
// ---------------------------------------------------------------------------

pub unsafe fn cnc_world_reset() {
    CNC_AbstractCpp_World_Reset_18()
}

pub unsafe fn cnc_set_coord_target(slot: i32, target: i32, coord: u32) {
    CNC_AbstractCpp_Set_Coord_Target_19(slot, target, coord)
}

pub unsafe fn cnc_set_building_target(
    slot: i32,
    target: i32,
    active: i32,
    size: i32,
    coord: u32,
) {
    CNC_AbstractCpp_Set_Building_Target_20(slot, target, active, size, coord)
}

pub unsafe fn cnc_distance_target(this: *const AbstractClass, target: i32) -> i32 {
    AbstractClass::Distance_14(this, target)
}
"""


def struct_fields(text: str, name: str) -> list:
    start = text.index("pub struct %s {" % name)
    end = text.index("\n}\n", start)
    body = text[start:end]
    return re.findall(r"\n\s*pub (\w+)\s*:", body)


def assert_shape(text: str) -> None:
    for name, fields in (
            ("AbstractClass", ABSTRACT_FIELDS),
            ("AbstractTypeClass", TYPE_FIELDS),
            ("BuildingClass", BUILDING_FIELDS)):
        if text.count("pub struct %s {" % name) != 1:
            raise SystemExit(
                "patch_abstract_output: the %s struct is missing or duplicated"
                % name)
        got = struct_fields(text, name)
        if got != list(fields):
            raise SystemExit(
                "patch_abstract_output: %s carries %r, expected %r"
                % (name, got, list(fields)))

    for needle, why in (
            ("pub const RTTIType_RTTI_UNITTYPE: RTTIType = 29;",
             "RTTI_UNITTYPE is not the shipped 29"),
            ("pub const MoveType_MOVE_OK: MoveType = 0;",
             "MOVE_OK is not the shipped 0"),
            ("pub const DirType_DIR_MAX: DirType = 255;",
             "DIR_MAX is not the Red Alert 255"),
            ("pub const BSizeType_BSIZE_COUNT: BSizeType = 9;",
             "BSIZE_COUNT is not the shipped 9"),
            ("pub const HousesType_HOUSE_MULTI8: HousesType = 19;",
             "HOUSE_MULTI8 is not the shipped 19"),
            ("[1, 2, 1, 2, 2, 3, 3, 4, 5]",
             "the width table is not the shipped BDATA.CPP one"),
            ("[1, 1, 2, 2, 3, 2, 3, 2, 5]",
             "the height table is not the shipped BDATA.CPP one"),
            ("(((kind as i32) << (24)) as u32) | (((value as i32) as u32) & (16777215_u32))",
             "Build_Target is not the shipped exponent/mantissa split"),
            ("wrapping_div(2_u32)",
             "Distance no longer halves with unsigned division"),
            ("As_Building_11(target, true)",
             "Distance no longer asks the closure for the active building"),
            ("As_Coord_9(target)",
             "Distance no longer asks the closure for the target coordinate"),
            ("BuildingTypeClass::Height(&raw const (*(*obj).Class), false)",
             "Distance no longer uses Height's shipped bib=false default"),
            ("* ((256) / (4))",
             "the building-radius arithmetic changed")):
        if needle not in text:
            raise SystemExit("patch_abstract_output: " + why)

    if text.count("(((kind as i32) << (24)) as u32)") != 1:
        raise SystemExit(
            "patch_abstract_output: Build_Target appears more than once")
    if text.count("return ((*this).RTTI);") != 2:
        raise SystemExit(
            "patch_abstract_output: What_Am_I does not answer the stored RTTI")
    if text.count("cnc_strncpy(") != 2:
        raise SystemExit(
            "patch_abstract_output: the constructor's two strncpy sites changed")
    if re.search(r"(?<![_\w])strncpy\(", text):
        raise SystemExit(
            "patch_abstract_output: an unmapped strncpy survived")
    # Every house bit 0..19 is set: HOUSEF_ALLIES | HOUSEF_SOVIET | HOUSEF_OTHERS.
    for house in ("ENGLAND", "SPAIN", "GREECE", "GERMANY", "FRANCE", "TURKEY",
                  "GOOD", "USSR", "UKRAINE", "BAD", "NEUTRAL", "JP",
                  "MULTI1", "MULTI2", "MULTI3", "MULTI4", "MULTI5", "MULTI6",
                  "MULTI7", "MULTI8"):
        if ("HousesType_HOUSE_%s" % house) not in text:
            raise SystemExit(
                "patch_abstract_output: Get_Ownable lost HOUSE_%s" % house)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    for old in VIRTUAL_METHODS:
        if text.count(old) != 1:
            raise SystemExit(
                "patch_abstract_output: the private method `%s` changed" % old)
        text = text.replace(old, old.replace("unsafe fn ", "pub unsafe fn ", 1))

    # The virtual methods the header declares but cpp2rust does not emit.
    for marker in ("pub unsafe fn Center_Coord(", "pub unsafe fn Target_Coord(",
                   "pub unsafe fn Owner(", "pub unsafe fn Can_Enter_Cell(",
                   "pub unsafe fn AI(", "pub unsafe fn Name(&self) -> *const c_char"):
        if marker in text:
            raise SystemExit(
                "patch_abstract_output: `%s` already exists" % marker)

    init = "pub unsafe fn __cpp2rust_init_globals() {"
    if text.count(init) != 1:
        raise SystemExit(
            "patch_abstract_output: the global initialiser is missing")
    start = text.index(init)
    end = text.index("\n}\n", start) + len("\n}\n")
    text = text[:end] + "\n" + APPENDIX + text[end:]

    for needle, why in (
            ("pub unsafe fn cnc_world_reset()",
             "the stable world reset is missing"),
            ("pub unsafe fn cnc_distance_target(",
             "the stable target distance is missing")):
        if needle not in text:
            raise SystemExit("patch_abstract_output: " + why)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_abstract_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_abstract_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
