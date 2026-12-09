#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``TurretClass`` translation
needs.

``REDALERT/TURRET.CPP`` is 10 own live lines: an empty destructor, an empty
default constructor, and the normal constructor whose whole body is
``DriveClass(classid, house)``. The measured class set is
``['DriveClass', 'TurretClass']``. ``DriveClass`` is supplied by
``turretstub.h``: the reached two-argument constructor, its constructor-body
field initialisation (``REDALERT/DRIVE.CPP:462-471``), the shipped
``UnitType``/``HousesType``/``CELL`` widths, and the recorder that observes the
forwarded pair.

What the translation still needs:

1. **The base initialiser.** cpp2rust emits the derived ``construct_1`` empty;
   the shipped ``DriveClass(classid, house)`` base call is restored over the
   identical flattened layout.
2. **The default constructor.** the normaliser drops the cpp2rust
   ``default_constructor`` trait impl; it is restored over the same zeroing
   body the stub spells, because the shipped ``TurretClass(void)`` is empty and
   implicitly default-constructs the base.
3. **The recorder.** the raw call to ``TurretBase_Construct`` is routed onto
   the crate's recorder; the shipped argument expression stays verbatim.
4. **Visibility.** the two constructors become ``pub`` for the wrapper.

Everything asserted before rewriting: both struct shapes and their nine
flattened fields, ``UNIT_NONE`` -1 and ``HOUSE_NONE`` -1, the base body's
``TrackNumber`` -1 / ``TrackIndex`` 0, and the one recorded forward.

Usage: patch_turret_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

FIELDS = (
    "IsHarvesting", "IsMoebius", "MoebiusCountDown", "MoebiusCell",
    "IsTurretLockedDown", "IsOnShortTrack",
    "SpeedAccum", "TrackNumber", "TrackIndex",
)

TURRET_CONSTRUCT_OLD = (
    "impl TurretClass {\n"
    "    unsafe fn construct_1(this: *mut Self, mut classid: UnitType, "
    "mut house: HousesType) {}\n"
    "}"
)

TURRET_CONSTRUCT_NEW = """impl TurretClass {
    // `TurretClass::TurretClass(UnitType classid, HousesType house) :
    // DriveClass(classid, house)` from `TURRET.CPP:105-108`; the flattened
    // layout is identical.
    pub unsafe fn construct_1(this: *mut Self, mut classid: UnitType, mut house: HousesType) {
        DriveClass::construct_1(this as *mut DriveClass, classid, house);
    }

    // The shipped `TurretClass(void)` is empty and implicitly default-
    // constructs the base; the stub's zeroing default is the closure.
    pub unsafe fn construct(this: *mut Self) {
        DriveClass::default_constructor(this as *mut DriveClass);
    }
}"""

DRIVE_DEFAULT = """
impl DriveClass {
    // `turretstub.h`'s zeroing default constructor; the normaliser drops the
    // cpp2rust default-constructor impl along with its runtime trait.
    pub unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsHarvesting).write(0_u32);
        (&raw mut (*this).IsMoebius).write(0_u32);
        (&raw mut (*this).MoebiusCountDown).write(0_i32);
        (&raw mut (*this).MoebiusCell).write(0_i16);
        (&raw mut (*this).IsTurretLockedDown).write(0_u32);
        (&raw mut (*this).IsOnShortTrack).write(0_u32);
        (&raw mut (*this).SpeedAccum).write(0_i32);
        (&raw mut (*this).TrackNumber).write(0_i32);
        (&raw mut (*this).TrackIndex).write(0_i32);
    }
}
"""

CALL_OLD = "(unsafe { TurretBase_Construct_0(classid, house) })"
CALL_NEW = "(unsafe { crate::rec_base_construct(classid, house) })"


def fields_of(text: str, name: str) -> list:
    start = text.index("pub struct %s {" % name)
    end = text.index("\n}\n", start)
    return re.findall(r"\n\s*pub (\w+)\s*:", text[start:end])


def assert_shape(text: str) -> None:
    if text.count("pub struct DriveClass {") != 1:
        raise SystemExit("patch_turret_output: the DriveClass struct is missing or duplicated")
    if text.count("pub struct TurretClass {") != 1:
        raise SystemExit("patch_turret_output: the TurretClass struct is missing or duplicated")

    if tuple(fields_of(text, "DriveClass")) != FIELDS:
        raise SystemExit("patch_turret_output: DriveClass does not carry the nine flattened fields")
    if tuple(fields_of(text, "TurretClass")) != FIELDS:
        raise SystemExit("patch_turret_output: TurretClass does not carry the nine flattened fields")

    for needle, why in (
            ("pub const UnitType_UNIT_NONE: UnitType = -1;", "UNIT_NONE is not -1"),
            ("pub const HousesType_HOUSE_NONE: HousesType = -1;", "HOUSE_NONE is not -1"),
            ("(*this).TrackNumber = -1_i32;", "the base does not start TrackNumber at -1"),
            ("(*this).TrackIndex = 0;", "the base does not start TrackIndex at 0"),
            ("(*this).IsMoebius = 0_u32;", "the Moebius flag is not cleared"),
            ("(*this).IsHarvesting = 0_u32;", "the harvesting flag is not cleared"),
            ("(*this).IsTurretLockedDown = 0_u32;", "the turret-lock flag is not cleared"),
            ("(*this).IsOnShortTrack = 0_u32;", "the short-track flag is not cleared"),
            ("(*this).SpeedAccum = 0;", "the speed accumulator is not cleared"),
            ("(*this).MoebiusCountDown = 0;", "the Moebius timer is not cleared"),
            ("(*this).MoebiusCell = 0_i16;", "the Moebius cell is not cleared"),
    ):
        if needle not in text:
            raise SystemExit("patch_turret_output: " + why)

    if text.count(CALL_OLD) != 1:
        raise SystemExit("patch_turret_output: the recorded base forward is missing or duplicated")
    if text.count(TURRET_CONSTRUCT_OLD) != 1:
        raise SystemExit("patch_turret_output: the TurretClass constructor shape changed")
    if text.count("pub unsafe fn construct(") != 0 or text.count("default_constructor") != 0:
        raise SystemExit("patch_turret_output: the constructors were already restored")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    text = text.replace(CALL_OLD, CALL_NEW)
    text = text.replace(TURRET_CONSTRUCT_OLD, TURRET_CONSTRUCT_NEW)

    # The restored base default constructor goes beside the generated impl.
    marker = "\n#[repr(C)]\n#[derive(Clone)]\npub struct TurretClass {"
    if marker not in text:
        raise SystemExit("patch_turret_output: the TurretClass struct marker changed")
    text = text.replace(marker, DRIVE_DEFAULT + marker, 1)

    # Post-state assertions: the shipped shape plus the restored initialisers.
    for needle, why in (
            ("DriveClass::construct_1(this as *mut DriveClass, classid, house);",
             "the qualified base call is missing"),
            ("DriveClass::default_constructor(this as *mut DriveClass);",
             "the default base construction is missing"),
            ("crate::rec_base_construct(classid, house)",
             "the recorder forward is missing"),
            ("pub unsafe fn default_constructor(this: *mut Self) {",
             "the base default constructor is missing"),
            ("pub unsafe fn construct(this: *mut Self) {",
             "the restored default TurretClass constructor is missing"),
    ):
        if needle not in text:
            raise SystemExit("patch_turret_output: " + why)

    if "TurretBase_Construct_0" in text:
        raise SystemExit("patch_turret_output: the external recorder symbol survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_turret_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_turret_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
