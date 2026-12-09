#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``TarComClass``
translation needs.

``TIBERIANDAWN/TARCOM.CPP`` is 65 own live lines: the destructor and the AI
body (the ``Debug_Dump`` is behind ``CHEAT_KEYS``). The four ``*Class`` names it
reaches are ``TarComClass``, ``TurretClass``, ``UnitClass`` and
``WeaponTypeClass``. ``tarcomstub.h`` de-virtualises the two bases and supplies
the recorder surface; this post-pass fixes what cpp2rust leaves behind:

1. **The flattened base prefix.** cpp2rust emits ``TurretClass`` and
   ``TarComClass`` with only their own ``SecondaryFacing``; the ``DriveClass``
   members the AI body reads (``Class``, ``IsFiring``, ``IsRotating``,
   ``IsDriving``, ``NavCom``, ``TarCom``, ``PrimaryFacing``, ``Coord``) are
   prepended to both, in the shipped declaration order.
2. **The base constructors.** ``TurretClass::construct_1`` is emitted empty and
   ``TarComClass::construct_1`` likewise; they are restored to the shipped
   ``TurretClass(classid, house) : DriveClass(classid, house) {}`` and to the
   harness default construction. The default ``DriveClass`` body zeroes the
   prefix exactly as ``tarcomstub.h`` spells it.
3. **The up-cast pointer types.** the flattened bases are separate Rust
   structs, so the calls into ``DriveClass``/``TurretClass`` receive a
   ``*mut TarComClass``; they are rebound with the identity offset cast.
4. **The recorder and the globals.** the external ``CNC_TarCom_*`` recorder
   calls are routed onto the crate's recorders, and the two extern globals
   (``CNC_UnitType``, ``Weapons``) onto the crate's descriptor and weapon
   table. Every shipped argument expression stays verbatim.

Everything asserted before rewriting: both derived struct shapes, the nine
``DriveClass`` fields, the shipped enumerators (``UNIT_FTANK`` 4,
``UNIT_BIKE`` 17, ...), the AI branch markers (``FIRE_FACING``,
``FIRE_CLOAKED``, ``UNIT_FTANK``, ``SPEED_TRACK``, ``Difference``), and the
one call of each recorded service.

Usage: patch_tarcom_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

DRIVE_FIELDS = """    pub Class: *const UnitTypeClass,
    pub IsFiring: u32,
    pub IsRotating: u32,
    pub IsDriving: u32,
    pub NavCom: u16,
    pub TarCom: u16,
    pub PrimaryFacing: FacingClass,
    pub Coord: u32,
    pub SecondaryFacing: FacingClass,"""

DRIVE_FIELD_NAMES = (
    "Class", "IsFiring", "IsRotating", "IsDriving", "NavCom", "TarCom",
    "PrimaryFacing", "Coord",
)

TURRET_STRUCT_OLD = """pub struct TurretClass {
    pub SecondaryFacing: FacingClass,
}"""

TURRET_STRUCT_NEW = "pub struct TurretClass {\n" + DRIVE_FIELDS + "\n}"

TARCOM_STRUCT_OLD = """pub struct TarComClass {
    pub SecondaryFacing: FacingClass,
}"""

TARCOM_STRUCT_NEW = "pub struct TarComClass {\n" + DRIVE_FIELDS + "\n}"

TURRET_CONSTRUCT_OLD = """impl TurretClass {
pub unsafe fn construct_1(this: *mut Self, mut classid: UnitType, mut house: HousesType) {
        
    }"""

TURRET_CONSTRUCT_NEW = """impl TurretClass {
pub unsafe fn construct_1(this: *mut Self, mut classid: UnitType, mut house: HousesType) {
        // `TurretClass(UnitType classid, HousesType house) :
        // DriveClass(classid, house)` from `TURRET.CPP:105-108`.
        DriveClass::construct_1(
            this as *mut TurretClass as *mut DriveClass,
            classid,
            house,
        );
    }"""

TARCOM_CONSTRUCT_OLD = """pub unsafe fn construct_1(this: *mut Self, mut classid: UnitType, mut house: HousesType) {}"""

TARCOM_CONSTRUCT_NEW = """pub unsafe fn construct_1(this: *mut Self, mut classid: UnitType, mut house: HousesType) {
        // `TarComClass(UnitType classid, HousesType house) :
        // TurretClass(classid, house) {}` from `TARCOM.H:46`.
        TurretClass::construct_1(
            this as *mut TarComClass as *mut TurretClass,
            classid,
            house,
        );
    }"""

APPENDIX = """
// ---------------------------------------------------------------------------
// The de-virtualised base constructors the normaliser leaves as empty bodies.
// The bodies are `tarcomstub.h`'s, transcribed over the flattened prefix.
// ---------------------------------------------------------------------------

impl DriveClass {
    pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).Class).write(crate::unit_type_ptr());
        (&raw mut (*this).IsFiring).write(0_u32);
        (&raw mut (*this).IsRotating).write(0_u32);
        (&raw mut (*this).IsDriving).write(0_u32);
        (&raw mut (*this).NavCom).write(0_u16);
        (&raw mut (*this).TarCom).write(0_u16);
        FacingClass::Set_Current(&raw mut (*this).PrimaryFacing, DirType_DIR_N);
        FacingClass::Set_Desired(&raw mut (*this).PrimaryFacing, DirType_DIR_N);
        (&raw mut (*this).Coord).write(0_u32);
    }
}

impl TurretClass {
    pub unsafe fn construct(this: *mut Self) {
        DriveClass::construct(this as *mut TurretClass as *mut DriveClass);
        FacingClass::Set_Current(&raw mut (*this).SecondaryFacing, DirType_DIR_N);
        FacingClass::Set_Desired(&raw mut (*this).SecondaryFacing, DirType_DIR_N);
    }
}

impl TarComClass {
    pub unsafe fn construct(this: *mut Self) {
        TurretClass::construct(this as *mut TarComClass as *mut TurretClass);
    }
}
"""

# The recorded services. cpp2rust's suffix numbering is not part of the
# contract, so the rewrite matches the name and any suffix.
ROUTES = (
    ("CNC_TarCom_Base_Construct", "crate::rec_base_construct"),
    ("CNC_TarCom_Base_AI", "crate::rec_base_ai"),
    ("CNC_TarCom_What_Am_I", "crate::rec_what_am_i"),
    ("CNC_TarCom_Direction", "crate::rec_direction"),
    ("CNC_TarCom_Do_Uncloak", "crate::rec_do_uncloak"),
    ("CNC_TarCom_Can_Fire", "crate::rec_can_fire"),
    ("CNC_TarCom_Fire_At", "crate::rec_fire_at"),
    ("CNC_TarCom_Target_Legal", "crate::rec_target_legal"),
    ("CNC_TarCom_Sound_Effect", "crate::rec_sound_effect"),
)


def route(text: str, name: str, replacement: str) -> str:
    pattern = re.compile(r"\b" + re.escape(name) + r"_\d+\(")
    if len(pattern.findall(text)) != 1:
        raise SystemExit(
            "patch_tarcom_td_output: `%s` is missing or duplicated" % name)
    return pattern.sub(replacement + "(", text)


def fields_of(text: str, name: str) -> list:
    start = text.index("pub struct %s {" % name)
    end = text.index("\n}\n", start)
    return re.findall(r"\n\s*(?:pub )?(\w+)\s*:", text[start:end])


def assert_shape(text: str) -> None:
    if text.count("pub struct DriveClass {") != 1:
        raise SystemExit(
            "patch_tarcom_td_output: the DriveClass struct is missing or duplicated")
    if text.count(TURRET_STRUCT_OLD) != 1:
        raise SystemExit(
            "patch_tarcom_td_output: the TurretClass struct shape changed")
    if text.count(TARCOM_STRUCT_OLD) != 1:
        raise SystemExit(
            "patch_tarcom_td_output: the TarComClass struct shape changed")
    if tuple(fields_of(text, "DriveClass")) != DRIVE_FIELD_NAMES:
        raise SystemExit(
            "patch_tarcom_td_output: DriveClass does not carry the eight flattened fields")

    for needle, why in (
            ("pub const UnitType_UNIT_NONE: UnitType = -1;", "UNIT_NONE is not -1"),
            ("pub const UnitType_UNIT_FTANK: UnitType = 4;", "UNIT_FTANK is not 4"),
            ("pub const UnitType_UNIT_BIKE: UnitType = 17;", "UNIT_BIKE is not 17"),
            ("pub const UnitType_UNIT_COUNT: UnitType = 22;", "UNIT_COUNT is not 22"),
            ("pub const HousesType_HOUSE_NONE: HousesType = -1;",
             "HOUSE_NONE is not -1"),
            ("pub const HousesType_HOUSE_COUNT: HousesType = 10;",
             "HOUSE_COUNT is not 10"),
            ("pub const FireErrorType_FIRE_OK: FireErrorType = 0;",
             "FIRE_OK is not 0"),
            ("pub const FireErrorType_FIRE_FACING: FireErrorType = 2;",
             "FIRE_FACING is not 2"),
            ("pub const FireErrorType_FIRE_CLOAKED: FireErrorType = 9;",
             "FIRE_CLOAKED is not 9"),
            ("pub const RTTIType_RTTI_UNIT: RTTIType = 3;", "RTTI_UNIT is not 3"),
            ("pub const WeaponType_WEAPON_NONE: WeaponType = -1;",
             "WEAPON_NONE is not -1"),
            ("pub const SpeedType_SPEED_TRACK: SpeedType = 1;",
             "SPEED_TRACK is not 1"),
            ("pub const DirType_DIR_N: DirType = 0;", "DIR_N is not 0"),
            ("pub const DirType_DIR_NE: DirType = 32;", "DIR_NE is not 32"),
            ("pub const DirType_DIR_E: DirType = 64;", "DIR_E is not 64"),
            ("unsafe fn AI(&mut self) {", "the AI body is missing"),
            ("FireErrorType_FIRE_FACING as i32", "the FIRE_FACING branch is missing"),
            ("FireErrorType_FIRE_CLOAKED as i32", "the FIRE_CLOAKED branch is missing"),
            ("UnitType_UNIT_FTANK as i32", "the flame-tank branch is missing"),
            ("UnitType_UNIT_BIKE as i32", "the bike branch is missing"),
            ("SpeedType_SPEED_TRACK as i32", "the track branch is missing"),
            ("FacingClass::Difference(&raw const self.PrimaryFacing, dir)",
             "the primary facing difference is missing"),
            ("FacingClass::Set_Desired(&raw mut self.SecondaryFacing",
             "the secondary facing write is missing"),
            ("FacingClass::Set_Desired(&raw mut self.PrimaryFacing",
             "the primary facing write is missing"),
            ("Dir_Facing_0", "the Dir_Facing helper call is missing"),
            ("Facing_Dir_1", "the Facing_Dir helper call is missing"),
            ("(*self.Class).Primary", "the primary weapon read is missing"),
            ("(*self.Class).Secondary", "the secondary weapon read is missing"),
            (".IsFireAnim", "the fire-animation read is missing"),
            ("(*(*((self as *mut TarComClass) as *mut TarComClass)).Class)",
             "the UnitClass up-cast read is missing"),
            ("(*self.Class).IsLockTurret", "the lock-turret read is missing"),
            ("(*self.Class).IsTurretEquipped", "the turret-equipped read is missing"),
            ("(*self.Class).Speed", "the speed read is missing"),
            ("(*weapon).Sound", "the weapon sound read is missing"),
            ("self.Coord", "the coordinate read is missing")):
        if needle not in text:
            raise SystemExit("patch_tarcom_td_output: " + why)

    for name in ("TurretClass::AI", "TurretClass::Can_Fire",
                 "TurretClass::Fire_At", "DriveClass::What_Am_I",
                 "DriveClass::Direction", "DriveClass::Do_Uncloak",
                 "DriveClass::to_UnitType"):
        if name + "(" not in text:
            raise SystemExit(
                "patch_tarcom_td_output: the `%s` call is missing" % name)

    for old, why in ((TURRET_CONSTRUCT_OLD, "the TurretClass constructor shape changed"),
                     (TARCOM_CONSTRUCT_OLD, "the TarComClass constructor shape changed")):
        if text.count(old) != 1:
            raise SystemExit("patch_tarcom_td_output: " + why)

    if text.count("LazyCell::force_mut(&mut *&raw mut CNC_UnitType_2)") != 1:
        raise SystemExit(
            "patch_tarcom_td_output: the unit-descriptor global is missing or duplicated")
    if text.count("LazyCell::force_mut(&mut *&raw mut Weapons_3)") != 2:
        raise SystemExit(
            "patch_tarcom_td_output: the weapon table access is missing or duplicated")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    # 1. The flattened prefix in both derived structs.
    text = text.replace(TURRET_STRUCT_OLD, TURRET_STRUCT_NEW)
    text = text.replace(TARCOM_STRUCT_OLD, TARCOM_STRUCT_NEW)

    # 2. The constructors.
    text = text.replace(TURRET_CONSTRUCT_OLD, TURRET_CONSTRUCT_NEW)
    text = text.replace(TARCOM_CONSTRUCT_OLD, TARCOM_CONSTRUCT_NEW)

    # 3. The `((UnitClass *)this)->Class` down-cast reads the same `Class` the
    #    object already carries; the identity up-cast spells it `self.Class`.
    upcast = "(*(*((self as *mut TarComClass) as *mut TarComClass)).Class)"
    text = text.replace(upcast, "(*self.Class)")

    # 4. The base-call pointer casts: TurretClass first, then the remaining
    #    DriveClass calls share the identity up-cast.
    for name in ("TurretClass::AI", "TurretClass::Can_Fire",
                 "TurretClass::Fire_At"):
        text = text.replace(
            name + "((self as *mut TarComClass)",
            name + "((self as *mut TarComClass as *mut TurretClass)")
    text = text.replace(
        "(self as *mut TarComClass)",
        "(self as *mut TarComClass as *mut DriveClass)")

    # 5. Publish the shipped translation unit's own entry point.
    text = text.replace(
        "unsafe fn AI(&mut self) {", "pub unsafe fn AI(&mut self) {", 1)

    # 6. The external globals, then the recorded services.
    text = text.replace(
        "std::cell::LazyCell::force_mut(&mut *&raw mut CNC_UnitType_2)",
        "crate::unit_type_ptr()")
    text = text.replace(
        "std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_3)",
        "crate::weapons_ptr()")
    for name, replacement in ROUTES:
        text = route(text, name, replacement)

    # 7. The restored base default constructors.
    marker = "\npub unsafe fn __cpp2rust_init_globals() {}"
    if marker not in text:
        raise SystemExit(
            "patch_tarcom_td_output: the globals marker changed")
    text = text.replace(marker, APPENDIX + marker, 1)

    # Post-state assertions: the shipped shape plus the restored bodies.
    for needle, why in (
            ("DriveClass::construct_1(\n            this as *mut TurretClass as *mut DriveClass,",
             "the DriveClass base initialiser is missing"),
            ("TurretClass::construct_1(\n            this as *mut TarComClass as *mut TurretClass,",
             "the TurretClass base initialiser is missing"),
            ("TurretClass::AI((self as *mut TarComClass as *mut TurretClass))",
             "the base AI cast is missing"),
            ("TurretClass::Can_Fire((self as *mut TarComClass as *mut TurretClass),",
             "the base Can_Fire cast is missing"),
            ("TurretClass::Fire_At((self as *mut TarComClass as *mut TurretClass),",
             "the base Fire_At cast is missing"),
            ("DriveClass::What_Am_I((self as *mut TarComClass as *mut DriveClass))",
             "the What_Am_I cast is missing"),
            ("DriveClass::Direction((self as *mut TarComClass as *mut DriveClass),",
             "the Direction cast is missing"),
            ("DriveClass::Do_Uncloak((self as *mut TarComClass as *mut DriveClass))",
             "the Do_Uncloak cast is missing"),
            ("DriveClass::to_UnitType(&raw const (*(self as *mut TarComClass as *mut DriveClass)))",
             "the UnitType cast is missing"),
            ("crate::rec_base_ai()", "the base AI recorder is missing"),
            ("crate::rec_fire_at((target as i32), which)",
             "the Fire_At recorder is missing"),
            ("crate::rec_can_fire((target as i32), which)",
             "the Can_Fire recorder is missing"),
            ("crate::rec_target_legal((target as i32))",
             "the Target_Legal recorder is missing"),
            ("crate::rec_sound_effect((voc as i32), (coord as u32), variation)",
             "the Sound_Effect recorder is missing"),
            ("(*crate::unit_type_ptr())", "the descriptor global route is missing"),
            ("(*crate::weapons_ptr())", "the weapon table route is missing"),
            ("pub unsafe fn construct(this: *mut Self) {",
             "the restored default constructor is missing"),
            ("pub unsafe fn AI(&mut self) {",
             "the AI entry point is not published")):
        if needle not in text:
            raise SystemExit("patch_tarcom_td_output: " + why)

    if re.search(r"CNC_TarCom_\w+_\d+\(", text):
        raise SystemExit(
            "patch_tarcom_td_output: an external recorder call survived the rewrite")
    for stale in ("LazyCell", "Weapons_3", "CNC_UnitType_2"):
        if stale in text:
            raise SystemExit(
                "patch_tarcom_td_output: `%s` survived the rewrite" % stale)
    if text.count("pub struct CNC_TarCom_Config {") != 1:
        raise SystemExit(
            "patch_tarcom_td_output: the shared config struct is missing")
    if text.count("pub struct CNC_TarCom_Record {") != 1:
        raise SystemExit(
            "patch_tarcom_td_output: the shared record struct is missing")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit(
            "patch_tarcom_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_tarcom_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
