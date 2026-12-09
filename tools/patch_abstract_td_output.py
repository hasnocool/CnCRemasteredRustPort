#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``AbstractClass``
translation needs.

``TIBERIANDAWN/ABSTRACT.CPP`` is measured at **27 own live lines**. Its bodies
are ``AbstractClass::Distance(TARGET)``, the ``AbstractTypeClass`` constructor,
four one-line virtuals and ``AbstractClass::Delete_This``. Everything else the
translation carries is the de-virtualised closure in ``abstractstub.h`` /
``abstractstub.cpp``.

**The constants and the restore are the whole risk.** ``RTTI_ABSTRACTTYPE`` is
the eleventh ``RTTIType`` enumerator, so **10**; the building radius multiplier
is ``0x100/4`` = **64**; the nine ``BSIZE_COUNT`` building sizes are the shipped
tables; ``Distance`` is the shipped ``#ifdef NEVER`` fallback with the packed
byte accessors. ``Delete_This`` must leave the object's first word unchanged --
that is the entire point of the shipped hack -- and the harness pins it on both
sides. ``patch_abstract_td_output.py`` asserts each one.

What the translation still needs:

1. **The de-virtualised virtuals.** cpp2rust does not emit bodies for virtual
   inline members of the module's own class; it emits ``(*this).Center_Coord()``
   calls with no method to answer them. The five shipped bodies are appended:
   ``Center_Coord``/``Target_Coord`` return ``Coord``, ``Owner`` returns
   ``HOUSE_NONE``, ``Can_Enter_Cell`` returns ``MOVE_OK``, ``AI`` is empty.
2. **The private one-line virtuals.** ``What_Am_I``, ``Coord_Fixup``,
   ``Full_Name`` and ``Get_Ownable`` are translated private; they are published
   so the crate wrapper and parity tests can drive them.
3. **Stable fixture names.** The lowered fixture register and hooks carry
   cpp2rust's per-TU names. Stable helpers are appended so the crate wrapper
   does not depend on those numbers.

Usage: patch_abstract_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

ABSTRACT_FIELDS = ("Coord", "IsActive", "IsRecentlyCreated", "SaveLoadPadding")
TYPE_FIELDS = ("IniName", "Name")
BUILDING_FIELDS = ("IsActive", "Class")

VIRTUAL_METHODS = (
    "unsafe fn What_Am_I(&self) -> RTTIType {",
    "unsafe fn Coord_Fixup(&self, mut coord: u32) -> u32 {",
    "unsafe fn Full_Name(&self) -> i32 {",
    "unsafe fn Get_Ownable(&self) -> u16 {",
)

APPENDIX = """
// ---------------------------------------------------------------------------
// The module's own virtual members, de-virtualised as their shipped bodies.
// cpp2rust leaves a virtual inline member of the module's own class as a
// method call with no body; these are `ABSTRACT.H:86-104`'s bodies.
// ---------------------------------------------------------------------------

impl AbstractClass {
    /// `ABSTRACT.H:93`: the virtual centre coordinate is the object's `Coord`.
    pub unsafe fn Center_Coord(&self) -> u32 {
        self.Coord
    }

    /// `ABSTRACT.H:94`: the virtual target coordinate is the same point.
    pub unsafe fn Target_Coord(&self) -> u32 {
        self.Coord
    }

    /// `ABSTRACT.H:86`: the base owner is `HOUSE_NONE`.
    pub unsafe fn Owner(&self) -> HousesType {
        HousesType_HOUSE_NONE
    }

    /// `ABSTRACT.H:110`: the base refuses nothing.
    pub unsafe fn Can_Enter_Cell(&self, _cell: i16, _facing: FacingType) -> MoveType {
        MoveType_MOVE_OK
    }

    /// `ABSTRACT.H:115`: the base has no AI.
    pub unsafe fn AI(&mut self) {}
}

// ---------------------------------------------------------------------------
// Stable names for the lowered closure. cpp2rust numbers functions per
// translation unit, and the crate wrapper must not depend on those numbers.
// ---------------------------------------------------------------------------

pub unsafe fn cnc_world_reset() {
    CNC_AbstractCpp_World_Reset_20()
}

pub unsafe fn cnc_set_coord_target(slot: i32, target: u16, coord: u32) {
    CNC_AbstractCpp_Set_Coord_Target_21(slot, target, coord)
}

pub unsafe fn cnc_set_building_target(
    slot: i32,
    target: u16,
    active: i32,
    size: i32,
    coord: u32,
) {
    CNC_AbstractCpp_Set_Building_Target_22(slot, target, active, size, coord)
}

pub unsafe fn cnc_destruct_calls() -> i32 {
    CNC_AbstractCpp_Destruct_Calls_23()
}

pub unsafe fn cnc_destruct_reset() {
    CNC_AbstractCpp_Destruct_Reset_24()
}

pub unsafe fn cnc_distance_target(this: *const AbstractClass, target: u16) -> i32 {
    AbstractClass::Distance_10(this, target)
}

pub unsafe fn cnc_destroy_this(this: *mut AbstractClass) {
    AbstractClass::Delete_This(this)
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
                "patch_abstract_td_output: the %s struct is missing or duplicated"
                % name)
        got = struct_fields(text, name)
        if got != list(fields):
            raise SystemExit(
                "patch_abstract_td_output: %s carries %r, expected %r"
                % (name, got, list(fields)))

    for needle, why in (
            ("pub const RTTIType_RTTI_ABSTRACTTYPE: RTTIType = 10;",
             "RTTI_ABSTRACTTYPE is not the shipped 10"),
            ("pub const MoveType_MOVE_OK: MoveType = 0;",
             "MOVE_OK is not the shipped 0"),
            ("pub const DirType_DIR_MAX: DirType = 254;",
             "DIR_MAX is not the Tiberian Dawn 254"),
            ("pub const BSizeType_BSIZE_COUNT: BSizeType = 9;",
             "BSIZE_COUNT is not the shipped 9"),
            ("[1, 2, 1, 2, 2, 3, 3, 4, 5]",
             "the width table is not the shipped BDATA.CPP one"),
            ("[1, 1, 2, 2, 3, 2, 3, 2, 5]",
             "the height table is not the shipped BDATA.CPP one"),
            ("dist -= (((unsafe { BuildingTypeClass::Width(&raw const (*(*obj).Class)) })\n"
             "                + (unsafe { BuildingTypeClass::Height(&raw const (*(*obj).Class)) }))\n"
             "                * ((256) / (4)));",
             "the building-radius arithmetic changed"),
            ("As_Building_11(target, true)",
             "Distance no longer asks the closure for the active building"),
            ("As_Coord_9(target)",
             "Distance no longer asks the closure for the target coordinate"),
            ("AbstractClass::Distance_11(this, (unsafe { As_Coord_9(target) }))",
             "the member coord overload is not the one called"),
            ("CNC_Abstract_Destruct_12((this as *mut c_void))",
             "Delete_This no longer calls the closure destructor"),
            ("(*this_ptr) = vtable_ptr;",
             "Delete_This no longer restores the first word")):
        if needle not in text:
            raise SystemExit("patch_abstract_td_output: " + why)

    if text.count("return RTTIType_RTTI_ABSTRACTTYPE;") != 1:
        raise SystemExit(
            "patch_abstract_td_output: What_Am_I no longer answers RTTI_ABSTRACTTYPE")
    if text.count("return 65535_u16;") != 1:
        raise SystemExit(
            "patch_abstract_td_output: Get_Ownable is not the shipped 0xffff")
    if re.search(r"(?<![_\w])strncpy\(", text):
        raise SystemExit(
            "patch_abstract_td_output: an unmapped strncpy survived")
    if text.count("cnc_strncpy(") != 2:
        raise SystemExit(
            "patch_abstract_td_output: the constructor's two strncpy sites changed")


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
                "patch_abstract_td_output: the private method `%s` changed" % old)
        text = text.replace(old, old.replace("unsafe fn ", "pub unsafe fn ", 1))

    # The virtual methods the header declares but cpp2rust does not emit.
    for marker in ("pub unsafe fn Center_Coord(", "pub unsafe fn Target_Coord("):
        if marker in text:
            raise SystemExit(
                "patch_abstract_td_output: `%s` already exists" % marker)

    init = "pub unsafe fn __cpp2rust_init_globals() {"
    if text.count(init) != 1:
        raise SystemExit(
            "patch_abstract_td_output: the global initialiser is missing")
    start = text.index(init)
    end = text.index("\n}\n", start) + len("\n}\n")
    text = text[:end] + "\n" + APPENDIX + text[end:]

    for needle, why in (
            ("pub unsafe fn cnc_world_reset()",
             "the stable world reset is missing"),
            ("pub unsafe fn cnc_distance_target(",
             "the stable target distance is missing"),
            ("pub unsafe fn cnc_destroy_this(",
             "the stable shutdown call is missing")):
        if needle not in text:
            raise SystemExit("patch_abstract_td_output: " + why)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_abstract_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_abstract_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
