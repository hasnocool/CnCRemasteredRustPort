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

1. **The de-virtualised virtuals.** ``prepare_abstract.py`` moves the six
   inline virtual bodies (``Name``/``Owner``/``Center_Coord``/
   ``Target_Coord``/``Can_Enter_Cell``/``AI``) out-of-line into
   ``abstract.cpp`` (``tools/inline_virtuals.py``), so cpp2rust emits them
   itself; this patch asserts all six are present on ``AbstractClass``.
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

STABLE_APPENDIX = """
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


def struct_field_types(text: str, name: str) -> list:
    start = text.index("pub struct %s {" % name)
    end = text.index("\n}\n", start)
    body = text[start:end]
    return re.findall(r"\n\s*pub (\w+):\s*([^,\n]+),", body)


# The de-virtualised layout is deliberate (docs/testing/TEST_WAIVERS.md): the
# shipped classes are polymorphic, but nothing in this closure dispatches
# through the vtable and every consumer crosses as an extern "C" call on an
# opaque pointer. These are the repr(C) offsets the translation keeps; a regen
# that changes the shape fails here instead of silently moving memory.
FIELD_WIDTHS = {
    "RTTIType": 1,
    "c_char": 1,
    "i32": 4,
    "u32": 4,
}

ABSTRACT_LAYOUT = (
    ("RTTI", "RTTIType", 0),
    ("ID", "i32", 4),
    ("Coord", "u32", 8),
    ("Height", "i32", 12),
    ("IsActive", "u32", 16),
    ("IsRecentlyCreated", "u32", 20),
)

TYPE_LAYOUT = (
    ("RTTI", "RTTIType", 0),
    ("ID", "i32", 4),
    ("IniName", "[c_char; 24]", 8),
    ("FullName", "i32", 32),
)


def assert_layout(text: str, name: str, layout, size: int) -> None:
    got = struct_field_types(text, name)
    want = [(field, kind) for field, kind, _ in layout]
    if got != want:
        raise SystemExit(
            "patch_abstract_output: %s carries %r, expected the shipped %r"
            % (name, got, want))
    offset = 0
    for field, kind, want_offset in layout:
        if kind.startswith("["):
            inner = kind[1:kind.index("]")]
            elem = FIELD_WIDTHS[inner.split(";")[0].strip()]
            width = elem * int(inner.split(";")[1].strip())
        else:
            elem = FIELD_WIDTHS[kind.strip()]
            width = elem
        offset = (offset + elem - 1) // elem * elem
        if offset != want_offset:
            raise SystemExit(
                "patch_abstract_output: %s.%s sits at offset %d, the shipped %d"
                % (name, field, offset, want_offset))
        offset += width
    offset = (offset + 3) // 4 * 4
    if offset != size:
        raise SystemExit(
            "patch_abstract_output: %s is %d bytes, the shipped %d"
            % (name, offset, size))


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

    # The de-virtualised repr(C) offsets and sizes, byte for byte.
    assert_layout(text, "AbstractClass", ABSTRACT_LAYOUT, 24)
    assert_layout(text, "AbstractTypeClass", TYPE_LAYOUT, 36)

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

    # The six virtuals prepare moved out-of-line: cpp2rust must now emit
    # each exactly once on AbstractClass (Name also lives on
    # AbstractTypeClass, hence the count of two).
    for marker in ("fn Center_Coord(", "fn Target_Coord(", "fn Owner(",
                   "fn Can_Enter_Cell(", "fn AI("):
        if text.count(marker) != 1:
            raise SystemExit(
                "patch_abstract_output: `%s` is not emitted exactly once"
                % marker)
    if text.count("fn Name(") != 2:
        raise SystemExit(
            "patch_abstract_output: `fn Name(` is not emitted on both classes")

    # cpp2rust emits them private; publish like VIRTUAL_METHODS above so
    # the crate wrapper can drive them.
    for name in ("Name", "Owner", "Center_Coord", "Target_Coord",
                 "Can_Enter_Cell", "AI"):
        pattern = re.compile(r"(?m)^([ \t]*)unsafe fn %s\(" % name)
        if len(pattern.findall(text)) != 1:
            raise SystemExit(
                "patch_abstract_output: the private method `%s` changed" % name)
        text = pattern.sub(r"\1pub unsafe fn %s(" % name, text, count=1)

    init = "pub unsafe fn __cpp2rust_init_globals() {"
    if text.count(init) != 1:
        raise SystemExit(
            "patch_abstract_output: the global initialiser is missing")
    start = text.index(init)
    end = text.index("\n}\n", start) + len("\n}\n")
    text = text[:end] + "\n" + STABLE_APPENDIX + text[end:]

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
