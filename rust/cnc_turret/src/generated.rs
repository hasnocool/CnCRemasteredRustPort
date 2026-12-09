use std::ffi::{c_char};
pub type UnitType = c_char;
pub const UnitType_UNIT_NONE: UnitType = -1;
pub const UnitType_UNIT_HTANK: UnitType = 0;
pub const UnitType_UNIT_MTANK: UnitType = 1;
pub const UnitType_UNIT_MTANK2: UnitType = 2;
pub const UnitType_UNIT_LTANK: UnitType = 3;
pub const UnitType_UNIT_APC: UnitType = 4;
pub const UnitType_UNIT_MINELAYER: UnitType = 5;
pub const UnitType_UNIT_JEEP: UnitType = 6;
pub const UnitType_UNIT_HARVESTER: UnitType = 7;
pub const UnitType_UNIT_ARTY: UnitType = 8;
pub const UnitType_UNIT_MRJ: UnitType = 9;
pub const UnitType_UNIT_MGG: UnitType = 10;
pub const UnitType_UNIT_MCV: UnitType = 11;
pub const UnitType_UNIT_V2_LAUNCHER: UnitType = 12;
pub const UnitType_UNIT_TRUCK: UnitType = 13;
pub const UnitType_UNIT_ANT1: UnitType = 14;
pub const UnitType_UNIT_ANT2: UnitType = 15;
pub const UnitType_UNIT_ANT3: UnitType = 16;
pub const UnitType_UNIT_CHRONOTANK: UnitType = 17;
pub const UnitType_UNIT_TESLATANK: UnitType = 18;
pub const UnitType_UNIT_MAD: UnitType = 19;
pub const UnitType_UNIT_DEMOTRUCK: UnitType = 20;
pub const UnitType_UNIT_PHASE: UnitType = 21;
pub const UnitType_UNIT_COUNT: UnitType = 22;
pub const UnitType_UNIT_FIRST: UnitType = 0;
pub const UnitType_UNIT_RA_COUNT: UnitType = 17;
pub type HousesType = c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_SPAIN: HousesType = 0;
pub const HousesType_HOUSE_GREECE: HousesType = 1;
pub const HousesType_HOUSE_USSR: HousesType = 2;
pub const HousesType_HOUSE_ENGLAND: HousesType = 3;
pub const HousesType_HOUSE_UKRAINE: HousesType = 4;
pub const HousesType_HOUSE_GERMANY: HousesType = 5;
pub const HousesType_HOUSE_FRANCE: HousesType = 6;
pub const HousesType_HOUSE_TURKEY: HousesType = 7;
pub const HousesType_HOUSE_GOOD: HousesType = 8;
pub const HousesType_HOUSE_BAD: HousesType = 9;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 10;
pub const HousesType_HOUSE_JP: HousesType = 11;
pub const HousesType_HOUSE_MULTI1: HousesType = 12;
pub const HousesType_HOUSE_MULTI2: HousesType = 13;
pub const HousesType_HOUSE_MULTI3: HousesType = 14;
pub const HousesType_HOUSE_MULTI4: HousesType = 15;
pub const HousesType_HOUSE_MULTI5: HousesType = 16;
pub const HousesType_HOUSE_MULTI6: HousesType = 17;
pub const HousesType_HOUSE_MULTI7: HousesType = 18;
pub const HousesType_HOUSE_MULTI8: HousesType = 19;
pub const HousesType_HOUSE_COUNT: HousesType = 20;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
#[repr(C)]
#[derive(Clone)]
pub struct DriveClass {
    pub IsHarvesting: u32,
    pub IsMoebius: u32,
    pub MoebiusCountDown: i32,
    pub MoebiusCell: i16,
    pub IsTurretLockedDown: u32,
    pub IsOnShortTrack: u32,
    pub SpeedAccum: i32,
    pub TrackNumber: i32,
    pub TrackIndex: i32,
}
impl DriveClass {
    pub unsafe fn construct_1(this: *mut Self, mut classid: UnitType, mut house: HousesType) {
        (&raw mut (*this).IsHarvesting).write(0_u32);
        (&raw mut (*this).IsMoebius).write(0_u32);
        (&raw mut (*this).MoebiusCountDown).write(0_i32);
        (&raw mut (*this).MoebiusCell).write(0_i16);
        (&raw mut (*this).IsTurretLockedDown).write(0_u32);
        (&raw mut (*this).IsOnShortTrack).write(0_u32);
        (&raw mut (*this).SpeedAccum).write(0_i32);
        (&raw mut (*this).TrackNumber).write(0_i32);
        (&raw mut (*this).TrackIndex).write(0_i32);
        (*this).IsMoebius = 0_u32;
        (*this).IsHarvesting = 0_u32;
        (*this).IsTurretLockedDown = 0_u32;
        (*this).IsOnShortTrack = 0_u32;
        (*this).SpeedAccum = 0;
        (*this).MoebiusCountDown = 0;
        (*this).MoebiusCell = 0_i16;
        (*this).TrackNumber = -1_i32;
        (*this).TrackIndex = 0;
        (unsafe { crate::rec_base_construct(classid, house) });
    }
}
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

#[repr(C)]
#[derive(Clone)]
pub struct TurretClass {
    pub IsHarvesting: u32,
    pub IsMoebius: u32,
    pub MoebiusCountDown: i32,
    pub MoebiusCell: i16,
    pub IsTurretLockedDown: u32,
    pub IsOnShortTrack: u32,
    pub SpeedAccum: i32,
    pub TrackNumber: i32,
    pub TrackIndex: i32,
}
impl TurretClass {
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
}
pub unsafe fn __cpp2rust_init_globals() {}
