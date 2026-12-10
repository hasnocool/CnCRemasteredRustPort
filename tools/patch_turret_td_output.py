#!/usr/bin/env python3
"""Post-cpp2rust fixes for the Tiberian Dawn ``TurretClass`` translation.

Asserts the generated shape, then:
1. restores the shipped base initialiser `DriveClass(classid, house)` and the
   `SecondaryFacing` default construction in `construct_1`, and adds the
   shipped default constructor (empty body over the zeroing Drive default);
2. adds the flattened `DriveClass`/`FacingClass` default constructors the
   normaliser drops;
3. routes the stub hooks (unit-type pointer, drive-construct record,
   As_Coord, Target_Legal, Frame, Weapons, BulletTypeClass::As_Reference)
   and the DriveClass recorder methods onto `crate::rec_*` / `crate::weapon_ptr`
   etc., exactly where `turretstub.cpp` records them;
4. publishes the TurretClass methods for the wrapper.

Usage: patch_turret_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

TURRET_CONSTRUCT_OLD = """unsafe fn construct_1(this: *mut Self, mut classid: UnitType, mut house: HousesType) {
        TCountDownTimerClass::construct(&raw mut (*this).Reload, 0_i64);
        
        (unsafe { TCountDownTimerClass::operator_assign_3(&raw mut (*this).Reload, 0_i64) });
    }"""

TURRET_CONSTRUCT_NEW = """pub unsafe fn construct_1(this: *mut Self, mut classid: UnitType, mut house: HousesType) {
        // `TurretClass::TurretClass(UnitType, HousesType) :
        // DriveClass(classid, house)` + body `Reload = 0;` (TURRET.CPP).
        DriveClass::construct_1(this as *mut DriveClass, classid, house);
        FacingClass::construct(&raw mut (*this).SecondaryFacing);
        TCountDownTimerClass::construct(&raw mut (*this).Reload, 0_i64);
        (unsafe { TCountDownTimerClass::operator_assign_3(&raw mut (*this).Reload, 0_i64) });
    }
    pub unsafe fn construct(this: *mut Self) {
        // The shipped `TurretClass(void)` is empty and implicitly
        // default-constructs the base and both members.
        DriveClass::construct(this as *mut DriveClass);
        FacingClass::construct(&raw mut (*this).SecondaryFacing);
        TCountDownTimerClass::construct(&raw mut (*this).Reload, 0_i64);
    }"""

FACING_DEFAULT = """    // `FACING.CPP`'s default constructor: both facings DIR_N. The normaliser
    // drops the cpp2rust default-constructor impl; restored here.
    pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).CurrentFacing).write(DirType_DIR_N);
        (&raw mut (*this).DesiredFacing).write(DirType_DIR_N);
    }
"""

DRIVE_DEFAULT = """    // `turretstub.h`'s zeroing default constructor (Class null, facings
    // DIR_N, targets none, flags clear); restored here.
    pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Coord).write(0_u32);
        FacingClass::construct(&raw mut (*this).PrimaryFacing);
        (&raw mut (*this).TarCom).write(0_u16);
        (&raw mut (*this).NavCom).write(0_u16);
        (&raw mut (*this).IsRotating).write(0_u32);
        (&raw mut (*this).IsFiring).write(0_u32);
        (&raw mut (*this).IsSecondShot).write(0_u32);
        (&raw mut (*this).IsTurretLockedDown).write(0_u32);
    }
"""


def fields_of(text, name):
    start = text.index("pub struct %s {" % name)
    end = text.index("\n}\n", start)
    return re.findall(r"\n\s*pub (\w+)\s*:", text[start:end])


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # --- shape assertions -------------------------------------------------
    if text.count("pub struct TurretClass {") != 1:
        raise SystemExit("patch_turret_td: TurretClass struct missing/duplicated")
    drive_fields = fields_of(text, "DriveClass")
    turret_fields = fields_of(text, "TurretClass")
    want_drive = ["Class", "Coord", "PrimaryFacing", "TarCom", "NavCom",
                  "IsRotating", "IsFiring", "IsSecondShot", "IsTurretLockedDown"]
    if drive_fields != want_drive:
        raise SystemExit("patch_turret_td: DriveClass fields %r" % (drive_fields,))
    if turret_fields != want_drive + ["Reload", "SecondaryFacing"]:
        raise SystemExit("patch_turret_td: TurretClass fields %r" % (turret_fields,))
    if TURRET_CONSTRUCT_OLD not in text:
        raise SystemExit("patch_turret_td: TurretClass construct_1 shape changed")
    for needle in ("UnitType_UNIT_MSAM: UnitType = 12",
                   "BulletType_BULLET_FLAME: BulletType = 8",
                   "FireErrorType_FIRE_ROTATING: FireErrorType = 4",
                   "DirType_DIR_E: DirType = 64"):
        if needle not in text:
            raise SystemExit("patch_turret_td: enum pin missing: %s" % needle)

    # --- 1+2. constructors -------------------------------------------------
    text = text.replace(TURRET_CONSTRUCT_OLD, TURRET_CONSTRUCT_NEW, 1)
    # Insert FacingClass default right after its impl opens (before construct_1).
    anchor = "impl FacingClass {\n    pub unsafe fn construct_1"
    if anchor not in text:
        raise SystemExit("patch_turret_td: FacingClass impl anchor missing")
    text = text.replace(anchor, "impl FacingClass {\n%s    pub unsafe fn construct_1" % FACING_DEFAULT, 1)
    # Insert DriveClass default after DriveClass impl opens.
    anchor = "impl DriveClass {\n    pub unsafe fn construct_1"
    if anchor not in text:
        raise SystemExit("patch_turret_td: DriveClass impl anchor missing")
    text = text.replace(anchor, "impl DriveClass {\n%s    pub unsafe fn construct_1" % DRIVE_DEFAULT, 1)

    # --- 3. hook routing ----------------------------------------------------
    routes = (
        ("CNC_TurretTd_UnitType_Ptr_21", "crate::rec_unit_type_ptr"),
        ("CNC_TurretTd_Drive_Construct_22", "crate::rec_drive_construct"),
        ("As_Coord_23", "crate::rec_as_coord"),
        ("Target_Legal_24", "crate::rec_target_legal"),
    )
    for old, new in routes:
        if old not in text:
            raise SystemExit("patch_turret_td: hook `%s` missing" % old)
        text = text.replace(old, new)

    frame_old = "(*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_4))"
    if frame_old not in text:
        raise SystemExit("patch_turret_td: Frame read missing")
    text = text.replace(frame_old, "(crate::rec_frame())")

    # Weapons table reads: (&(LazyCell Weapons_19) [idx] as *const WeaponTypeClass)
    weapons_pat = re.compile(
        r"\(&\s*\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut Weapons_19\)\)\s*"
        r"\[([^\]]+)\]\s*as \*const WeaponTypeClass\)", re.S)
    text, n = weapons_pat.subn(r"(crate::weapon_ptr(\1))", text)
    if n != 4:
        raise SystemExit("patch_turret_td: expected 4 Weapons reads, got %d" % n)

    if "BulletTypeClass::As_Reference" not in text:
        raise SystemExit("patch_turret_td: As_Reference missing")
    text = text.replace("BulletTypeClass::As_Reference", "crate::bullet_type_ptr")

    drive_routes = (
        (r"DriveClass::AI\(\(self as \*mut TurretClass\)\)", "crate::rec_drive_ai()"),
        (r"DriveClass::Fire_At\(this, target, which\)", "crate::rec_drive_fire_at(target, which)"),
        (r"DriveClass::Can_Fire\(\(self as \*const TurretClass\)\.cast_const\(\), target, which\)",
         "crate::rec_drive_can_fire(target, which)"),
        (r"DriveClass::Unlimbo\(\(self as \*mut TurretClass\), coord, dir\)",
         "crate::rec_drive_unlimbo(coord, dir)"),
        (r"DriveClass::Mark\(\(self as \*mut TurretClass\), MarkType_MARK_CHANGE\)",
         "crate::rec_drive_mark(MarkType_MARK_CHANGE)"),
    )
    for pat, repl in drive_routes:
        text, n = re.subn(pat, repl, text)
        if n == 0:
            raise SystemExit("patch_turret_td: Drive route missing: %s" % pat)

    # --- 4. publish TurretClass methods --------------------------------------
    for name in ("Ok_To_Move", "AI", "Fire_At", "Can_Fire", "Fire_Data",
                 "Fire_Coord", "Unlimbo", "Fire_Direction"):
        old = "\nunsafe fn %s(" % name
        if old not in text:
            raise SystemExit("patch_turret_td: method `%s` missing" % name)
        text = text.replace(old, "\npub unsafe fn %s(" % name, 1)

    # DriveClass methods reached through the flattened TurretClass pointer.
    casts = (
        ("DriveClass::Direction((self as *mut TurretClass), _target)",
         "DriveClass::Direction(((self as *mut TurretClass) as *const DriveClass), _target)"),
        ("DriveClass::Direction((self as *const TurretClass), target)",
         "DriveClass::Direction(((self as *const TurretClass) as *const DriveClass), target)"),
        ("DriveClass::Center_Coord((self as *const TurretClass))",
         "DriveClass::Center_Coord(((self as *const TurretClass) as *const DriveClass))"),
        ("DriveClass::to_UnitType(&raw const (*this))",
         "DriveClass::to_UnitType((&raw const (*this)) as *const DriveClass)"),
        ("DriveClass::to_UnitType(&raw const (*(self as *const TurretClass)))",
         "DriveClass::to_UnitType((&raw const (*(self as *const TurretClass))) as *const DriveClass)"),
    )
    for old, new in casts:
        if old not in text:
            raise SystemExit("patch_turret_td: cast site missing: %s" % old)
        text = text.replace(old, new)

    dst.write_text(text)
    print("patch_turret_td: ok")


if __name__ == "__main__":
    main()
