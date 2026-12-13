use std::ffi::{c_char, c_void};

// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
// Defined here so the shipped bodies keep their spelling; `lib.rs` drives
// them through the accessors, and the C++ harness drives its own
// definitions from `cpp/extracted/foot/footstub.cpp`.
// ---------------------------------------------------------------------------

macro_rules! switch {
    ($e:expr) => {
        {
            'switch: loop {
                $e;
                break 'switch;
            }
        }
    };
}

pub static mut AllowVoice_51: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Frame_53: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OutList_72: std::cell::LazyCell<FootOutList> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Map_74: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Ground_210: std::cell::LazyCell<[GroundType; 9]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
impl fixed {
    pub unsafe fn construct_4(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        if denominator == 0 {
            (*this).Data.Raw = 0;
        } else {
            (*this).Data.Raw = (((numerator as i64) * ((*PRECISION_16_get_mut()) as i64)) / (denominator as i64)) as u32;
        }
    }
}
impl FootClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32, mut house: HousesType) {
        TechnoClass::construct_2(this as *mut TechnoClass, rtti, id, house);
        (*this).Speed = 0;
        fixed::construct_1(&raw mut (*this).SpeedBias, 1);
        (*this).XFormOffset = 0x80000000u32 as i32;
        (*this).YFormOffset = 0x80000000u32 as i32;
        (*this).NavCom = 0;
        (*this).SuspendedNavCom = 0;
        (*this).Group = 255;
        (*this).PathThreshhold = MoveType_MOVE_CLOAK;
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).PathDelay, 0);
        (*this).TryTryAgain = 10;
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).BaseAttackTimer, 0);
        (*this).FormationSpeed = SpeedType_SPEED_FOOT;
        (*this).FormationMaxSpeed = MPHType_MPH_IMMOBILE;
        (*this).HeadToCoord = 0;
        (*this).Path[0] = FacingType_FACING_NONE;
        for _i in 0..10 {
            (*this).NavQueue[_i] = 0;
        }
    }
    pub unsafe fn Optimize_Moves(_this: *mut Self, _path: *mut PathType, _threshhold: MoveType) -> i32 {
        0
    }
}
impl DriveClass {
    pub unsafe fn destroy(_this: *mut Self) {}
}
impl FacingClass {
    pub unsafe fn Rotation_Adjust(_this: *mut Self, _rate: i32) -> i32 {
        0
    }
}
impl TechnoClass {
    pub unsafe fn Is_In_Same_Zone(_this: *const Self, _cell: i16) -> bool {
        false
    }
}

pub static mut PlayerPtr_83: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut MissionControl_96: std::cell::LazyCell<[MissionControlEntry; 64]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Rule_132: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Session_88: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut SpecialFlag_92: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut ScenarioInit_93: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MapTriggerID_104: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub struct DynamicVectorClass<T> {
    pub Items: [T; 1024],
    pub ActiveCount: i32,
}
pub type DynamicVectorClass_TriggerClass_ptr_ = DynamicVectorClass<*mut TriggerClass>;
pub static mut MapTriggers_105: std::cell::LazyCell<DynamicVectorClass_TriggerClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTypes_179: std::cell::LazyCell<[HouseTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_180: std::cell::LazyCell<[BuildingTypeClass; 87]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_181: std::cell::LazyCell<[UnitTypeClass; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_182: std::cell::LazyCell<[InfantryTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_183: std::cell::LazyCell<[AircraftTypeClass; 5]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_185: std::cell::LazyCell<[OverlayTypeClass; 30]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type KindType = u8;
pub const KindType_KIND_NONE: KindType = 0;
pub const KindType_KIND_CELL: KindType = 1;
pub const KindType_KIND_UNIT: KindType = 2;
pub const KindType_KIND_INFANTRY: KindType = 3;
pub const KindType_KIND_BUILDING: KindType = 4;
pub const KindType_KIND_TERRAIN: KindType = 5;
pub const KindType_KIND_AIRCRAFT: KindType = 6;
pub const KindType_KIND_TEMPLATE: KindType = 7;
pub const KindType_KIND_BULLET: KindType = 8;
pub const KindType_KIND_ANIMATION: KindType = 9;
pub const KindType_KIND_TRIGGER: KindType = 10;
pub const KindType_KIND_TEAM: KindType = 11;
pub const KindType_KIND_TEAMTYPE: KindType = 12;
pub unsafe fn Target_Kind_0(mut a: u16) -> KindType {
    return (((a as u32) >> (12)) as KindType);
}
pub unsafe fn Build_Target_1(mut kind: KindType, mut value: i32) -> u16 {
    return ((((kind as u32) << (12)) | (value as u32)) as u16);
}
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 1;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 2;
pub const RTTIType_RTTI_ANIM: RTTIType = 3;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 4;
pub const RTTIType_RTTI_BUILDING: RTTIType = 5;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BULLET: RTTIType = 7;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 8;
pub const RTTIType_RTTI_CELL: RTTIType = 9;
pub const RTTIType_RTTI_FACTORY: RTTIType = 10;
pub const RTTIType_RTTI_HOUSE: RTTIType = 11;
pub const RTTIType_RTTI_HOUSETYPE: RTTIType = 12;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 13;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 14;
pub const RTTIType_RTTI_OVERLAY: RTTIType = 15;
pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 16;
pub const RTTIType_RTTI_SMUDGE: RTTIType = 17;
pub const RTTIType_RTTI_SMUDGETYPE: RTTIType = 18;
pub const RTTIType_RTTI_SPECIAL: RTTIType = 19;
pub const RTTIType_RTTI_TEAM: RTTIType = 20;
pub const RTTIType_RTTI_TEAMTYPE: RTTIType = 21;
pub const RTTIType_RTTI_TEMPLATE: RTTIType = 22;
pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 23;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 24;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 25;
pub const RTTIType_RTTI_TRIGGER: RTTIType = 26;
pub const RTTIType_RTTI_TRIGGERTYPE: RTTIType = 27;
pub const RTTIType_RTTI_UNIT: RTTIType = 28;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 29;
pub const RTTIType_RTTI_VESSEL: RTTIType = 30;
pub const RTTIType_RTTI_VESSELTYPE: RTTIType = 31;
pub const RTTIType_RTTI_COUNT: RTTIType = 32;
pub type DiffType = u8;
pub const DiffType_DIFF_EASY: DiffType = 0;
pub const DiffType_DIFF_NORMAL: DiffType = 1;
pub const DiffType_DIFF_HARD: DiffType = 2;
pub const DiffType_DIFF_COUNT: DiffType = 3;
pub const DiffType_DIFF_FIRST: DiffType = 0;
pub type ProdFailType = u8;
pub const ProdFailType_PROD_OK: ProdFailType = 0;
pub const ProdFailType_PROD_LIMIT: ProdFailType = 1;
pub const ProdFailType_PROD_ILLEGAL: ProdFailType = 2;
pub const ProdFailType_PROD_CANT: ProdFailType = 3;
pub type SpecialWeaponType = u8;
pub const SpecialWeaponType_SPC_NONE: SpecialWeaponType = 0;
pub const SpecialWeaponType_SPC_ION_CANNON: SpecialWeaponType = 1;
pub const SpecialWeaponType_SPC_NUCLEAR_BOMB: SpecialWeaponType = 2;
pub const SpecialWeaponType_SPC_AIR_STRIKE: SpecialWeaponType = 3;
pub type MissionType = c_char;
pub const MissionType_MISSION_NONE: MissionType = -1;
pub const MissionType_MISSION_SLEEP: MissionType = 0;
pub const MissionType_MISSION_ATTACK: MissionType = 1;
pub const MissionType_MISSION_MOVE: MissionType = 2;
pub const MissionType_MISSION_QMOVE: MissionType = 3;
pub const MissionType_MISSION_RETREAT: MissionType = 4;
pub const MissionType_MISSION_GUARD: MissionType = 5;
pub const MissionType_MISSION_STICKY: MissionType = 6;
pub const MissionType_MISSION_ENTER: MissionType = 7;
pub const MissionType_MISSION_CAPTURE: MissionType = 8;
pub const MissionType_MISSION_HARVEST: MissionType = 9;
pub const MissionType_MISSION_GUARD_AREA: MissionType = 10;
pub const MissionType_MISSION_RETURN: MissionType = 11;
pub const MissionType_MISSION_STOP: MissionType = 12;
pub const MissionType_MISSION_AMBUSH: MissionType = 13;
pub const MissionType_MISSION_HUNT: MissionType = 14;
pub const MissionType_MISSION_UNLOAD: MissionType = 15;
pub const MissionType_MISSION_SABOTAGE: MissionType = 16;
pub const MissionType_MISSION_CONSTRUCTION: MissionType = 17;
pub const MissionType_MISSION_DECONSTRUCTION: MissionType = 18;
pub const MissionType_MISSION_REPAIR: MissionType = 19;
pub const MissionType_MISSION_RESCUE: MissionType = 20;
pub const MissionType_MISSION_MISSILE: MissionType = 21;
pub const MissionType_MISSION_HARMLESS: MissionType = 22;
pub const MissionType_MISSION_COUNT: MissionType = 23;
pub const MissionType_MISSION_FIRST: MissionType = 0;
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
pub type PlayerColorType = c_char;
pub const PlayerColorType_PCOLOR_NONE: PlayerColorType = -1;
pub const PlayerColorType_PCOLOR_GOLD: PlayerColorType = 0;
pub const PlayerColorType_PCOLOR_LTBLUE: PlayerColorType = 1;
pub const PlayerColorType_PCOLOR_RED: PlayerColorType = 2;
pub const PlayerColorType_PCOLOR_GREEN: PlayerColorType = 3;
pub const PlayerColorType_PCOLOR_ORANGE: PlayerColorType = 4;
pub const PlayerColorType_PCOLOR_BLUE: PlayerColorType = 5;
pub const PlayerColorType_PCOLOR_GREY: PlayerColorType = 6;
pub const PlayerColorType_PCOLOR_BROWN: PlayerColorType = 7;
pub const PlayerColorType_PCOLOR_TYPE: PlayerColorType = 8;
pub const PlayerColorType_PCOLOR_REALLY_BLUE: PlayerColorType = 9;
pub const PlayerColorType_PCOLOR_DIALOG_BLUE: PlayerColorType = 10;
pub const PlayerColorType_PCOLOR_COUNT: PlayerColorType = 11;
pub const PlayerColorType_PCOLOR_FIRST: PlayerColorType = 0;
pub const PlayerColorType_PCOLOR_LAST: PlayerColorType = 10;
pub type StructType = c_char;
pub const StructType_STRUCT_NONE: StructType = -1;
pub const StructType_STRUCT_ADVANCED_TECH: StructType = 0;
pub const StructType_STRUCT_IRON_CURTAIN: StructType = 1;
pub const StructType_STRUCT_WEAP: StructType = 2;
pub const StructType_STRUCT_CHRONOSPHERE: StructType = 3;
pub const StructType_STRUCT_PILLBOX: StructType = 4;
pub const StructType_STRUCT_CAMOPILLBOX: StructType = 5;
pub const StructType_STRUCT_RADAR: StructType = 6;
pub const StructType_STRUCT_GAP: StructType = 7;
pub const StructType_STRUCT_TURRET: StructType = 8;
pub const StructType_STRUCT_AAGUN: StructType = 9;
pub const StructType_STRUCT_FLAME_TURRET: StructType = 10;
pub const StructType_STRUCT_CONST: StructType = 11;
pub const StructType_STRUCT_REFINERY: StructType = 12;
pub const StructType_STRUCT_STORAGE: StructType = 13;
pub const StructType_STRUCT_HELIPAD: StructType = 14;
pub const StructType_STRUCT_SAM: StructType = 15;
pub const StructType_STRUCT_AIRSTRIP: StructType = 16;
pub const StructType_STRUCT_POWER: StructType = 17;
pub const StructType_STRUCT_ADVANCED_POWER: StructType = 18;
pub const StructType_STRUCT_SOVIET_TECH: StructType = 19;
pub const StructType_STRUCT_HOSPITAL: StructType = 20;
pub const StructType_STRUCT_BARRACKS: StructType = 21;
pub const StructType_STRUCT_TENT: StructType = 22;
pub const StructType_STRUCT_KENNEL: StructType = 23;
pub const StructType_STRUCT_REPAIR: StructType = 24;
pub const StructType_STRUCT_BIO_LAB: StructType = 25;
pub const StructType_STRUCT_MISSION: StructType = 26;
pub const StructType_STRUCT_SHIP_YARD: StructType = 27;
pub const StructType_STRUCT_SUB_PEN: StructType = 28;
pub const StructType_STRUCT_MSLO: StructType = 29;
pub const StructType_STRUCT_FORWARD_COM: StructType = 30;
pub const StructType_STRUCT_TESLA: StructType = 31;
pub const StructType_STRUCT_FAKEWEAP: StructType = 32;
pub const StructType_STRUCT_FAKECONST: StructType = 33;
pub const StructType_STRUCT_FAKE_YARD: StructType = 34;
pub const StructType_STRUCT_FAKE_PEN: StructType = 35;
pub const StructType_STRUCT_FAKE_RADAR: StructType = 36;
pub const StructType_STRUCT_SANDBAG_WALL: StructType = 37;
pub const StructType_STRUCT_CYCLONE_WALL: StructType = 38;
pub const StructType_STRUCT_BRICK_WALL: StructType = 39;
pub const StructType_STRUCT_BARBWIRE_WALL: StructType = 40;
pub const StructType_STRUCT_WOOD_WALL: StructType = 41;
pub const StructType_STRUCT_FENCE: StructType = 42;
pub const StructType_STRUCT_AVMINE: StructType = 43;
pub const StructType_STRUCT_APMINE: StructType = 44;
pub const StructType_STRUCT_V01: StructType = 45;
pub const StructType_STRUCT_V02: StructType = 46;
pub const StructType_STRUCT_V03: StructType = 47;
pub const StructType_STRUCT_V04: StructType = 48;
pub const StructType_STRUCT_V05: StructType = 49;
pub const StructType_STRUCT_V06: StructType = 50;
pub const StructType_STRUCT_V07: StructType = 51;
pub const StructType_STRUCT_V08: StructType = 52;
pub const StructType_STRUCT_V09: StructType = 53;
pub const StructType_STRUCT_V10: StructType = 54;
pub const StructType_STRUCT_V11: StructType = 55;
pub const StructType_STRUCT_V12: StructType = 56;
pub const StructType_STRUCT_V13: StructType = 57;
pub const StructType_STRUCT_V14: StructType = 58;
pub const StructType_STRUCT_V15: StructType = 59;
pub const StructType_STRUCT_V16: StructType = 60;
pub const StructType_STRUCT_V17: StructType = 61;
pub const StructType_STRUCT_V18: StructType = 62;
pub const StructType_STRUCT_PUMP: StructType = 63;
pub const StructType_STRUCT_V20: StructType = 64;
pub const StructType_STRUCT_V21: StructType = 65;
pub const StructType_STRUCT_V22: StructType = 66;
pub const StructType_STRUCT_V23: StructType = 67;
pub const StructType_STRUCT_V24: StructType = 68;
pub const StructType_STRUCT_V25: StructType = 69;
pub const StructType_STRUCT_V26: StructType = 70;
pub const StructType_STRUCT_V27: StructType = 71;
pub const StructType_STRUCT_V28: StructType = 72;
pub const StructType_STRUCT_V29: StructType = 73;
pub const StructType_STRUCT_V30: StructType = 74;
pub const StructType_STRUCT_V31: StructType = 75;
pub const StructType_STRUCT_V32: StructType = 76;
pub const StructType_STRUCT_V33: StructType = 77;
pub const StructType_STRUCT_V34: StructType = 78;
pub const StructType_STRUCT_V35: StructType = 79;
pub const StructType_STRUCT_V36: StructType = 80;
pub const StructType_STRUCT_V37: StructType = 81;
pub const StructType_STRUCT_BARREL: StructType = 82;
pub const StructType_STRUCT_BARREL3: StructType = 83;
pub const StructType_STRUCT_QUEEN: StructType = 84;
pub const StructType_STRUCT_LARVA1: StructType = 85;
pub const StructType_STRUCT_LARVA2: StructType = 86;
pub const StructType_STRUCT_COUNT: StructType = 87;
pub const StructType_STRUCT_FIRST: StructType = 0;
pub type OverlayType = c_char;
pub const OverlayType_OVERLAY_NONE: OverlayType = -1;
pub const OverlayType_OVERLAY_SANDBAG_WALL: OverlayType = 0;
pub const OverlayType_OVERLAY_CYCLONE_WALL: OverlayType = 1;
pub const OverlayType_OVERLAY_BRICK_WALL: OverlayType = 2;
pub const OverlayType_OVERLAY_BARBWIRE_WALL: OverlayType = 3;
pub const OverlayType_OVERLAY_WOOD_WALL: OverlayType = 4;
pub const OverlayType_OVERLAY_GOLD1: OverlayType = 5;
pub const OverlayType_OVERLAY_GOLD2: OverlayType = 6;
pub const OverlayType_OVERLAY_GOLD3: OverlayType = 7;
pub const OverlayType_OVERLAY_GOLD4: OverlayType = 8;
pub const OverlayType_OVERLAY_GEMS1: OverlayType = 9;
pub const OverlayType_OVERLAY_GEMS2: OverlayType = 10;
pub const OverlayType_OVERLAY_GEMS3: OverlayType = 11;
pub const OverlayType_OVERLAY_GEMS4: OverlayType = 12;
pub const OverlayType_OVERLAY_V12: OverlayType = 13;
pub const OverlayType_OVERLAY_V13: OverlayType = 14;
pub const OverlayType_OVERLAY_V14: OverlayType = 15;
pub const OverlayType_OVERLAY_V15: OverlayType = 16;
pub const OverlayType_OVERLAY_V16: OverlayType = 17;
pub const OverlayType_OVERLAY_V17: OverlayType = 18;
pub const OverlayType_OVERLAY_V18: OverlayType = 19;
pub const OverlayType_OVERLAY_FLAG_SPOT: OverlayType = 20;
pub const OverlayType_OVERLAY_WOOD_CRATE: OverlayType = 21;
pub const OverlayType_OVERLAY_STEEL_CRATE: OverlayType = 22;
pub const OverlayType_OVERLAY_FENCE: OverlayType = 23;
pub const OverlayType_OVERLAY_WATER_CRATE: OverlayType = 24;
pub const OverlayType_OVERLAY_COUNT: OverlayType = 25;
pub const OverlayType_OVERLAY_FIRST: OverlayType = 0;
pub type InfantryType = c_char;
pub const InfantryType_INFANTRY_NONE: InfantryType = -1;
pub const InfantryType_INFANTRY_E1: InfantryType = 0;
pub const InfantryType_INFANTRY_E2: InfantryType = 1;
pub const InfantryType_INFANTRY_E3: InfantryType = 2;
pub const InfantryType_INFANTRY_E4: InfantryType = 3;
pub const InfantryType_INFANTRY_RENOVATOR: InfantryType = 4;
pub const InfantryType_INFANTRY_TANYA: InfantryType = 5;
pub const InfantryType_INFANTRY_SPY: InfantryType = 6;
pub const InfantryType_INFANTRY_THIEF: InfantryType = 7;
pub const InfantryType_INFANTRY_MEDIC: InfantryType = 8;
pub const InfantryType_INFANTRY_GENERAL: InfantryType = 9;
pub const InfantryType_INFANTRY_DOG: InfantryType = 10;
pub const InfantryType_INFANTRY_C1: InfantryType = 11;
pub const InfantryType_INFANTRY_C2: InfantryType = 12;
pub const InfantryType_INFANTRY_C3: InfantryType = 13;
pub const InfantryType_INFANTRY_C4: InfantryType = 14;
pub const InfantryType_INFANTRY_C5: InfantryType = 15;
pub const InfantryType_INFANTRY_C6: InfantryType = 16;
pub const InfantryType_INFANTRY_C7: InfantryType = 17;
pub const InfantryType_INFANTRY_C8: InfantryType = 18;
pub const InfantryType_INFANTRY_C9: InfantryType = 19;
pub const InfantryType_INFANTRY_C10: InfantryType = 20;
pub const InfantryType_INFANTRY_EINSTEIN: InfantryType = 21;
pub const InfantryType_INFANTRY_DELPHI: InfantryType = 22;
pub const InfantryType_INFANTRY_CHAN: InfantryType = 23;
pub const InfantryType_INFANTRY_SHOCK: InfantryType = 24;
pub const InfantryType_INFANTRY_MECHANIC: InfantryType = 25;
pub const InfantryType_INFANTRY_COUNT: InfantryType = 26;
pub const InfantryType_INFANTRY_FIRST: InfantryType = 0;
pub const InfantryType_INFANTRY_RA_COUNT: InfantryType = 24;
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
pub const UnitType_UNIT_COUNT: UnitType = 21;
pub const UnitType_UNIT_FIRST: UnitType = 0;
pub const UnitType_UNIT_RA_COUNT: UnitType = 17;
pub type VesselType = c_char;
pub const VesselType_VESSEL_NONE: VesselType = -1;
pub const VesselType_VESSEL_SS: VesselType = 0;
pub const VesselType_VESSEL_DD: VesselType = 1;
pub const VesselType_VESSEL_CA: VesselType = 2;
pub const VesselType_VESSEL_TRANSPORT: VesselType = 3;
pub const VesselType_VESSEL_PT: VesselType = 4;
pub const VesselType_VESSEL_MISSILESUB: VesselType = 5;
pub const VesselType_VESSEL_COUNT: VesselType = 6;
pub const VesselType_VESSEL_FIRST: VesselType = 0;
pub const VesselType_VESSEL_RA_COUNT: VesselType = 5;
pub type AircraftType = c_char;
pub const AircraftType_AIRCRAFT_TRANSPORT: AircraftType = 0;
pub const AircraftType_AIRCRAFT_BADGER: AircraftType = 1;
pub const AircraftType_AIRCRAFT_U2: AircraftType = 2;
pub const AircraftType_AIRCRAFT_MIG: AircraftType = 3;
pub const AircraftType_AIRCRAFT_YAK: AircraftType = 4;
pub const AircraftType_AIRCRAFT_LONGBOW: AircraftType = 5;
pub const AircraftType_AIRCRAFT_HIND: AircraftType = 6;
pub const AircraftType_AIRCRAFT_COUNT: AircraftType = 7;
pub const AircraftType_AIRCRAFT_NONE: AircraftType = -1;
pub const AircraftType_AIRCRAFT_FIRST: AircraftType = 0;
pub type RadarEnum = u8;
pub const RadarEnum_RADAR_NONE: RadarEnum = 0;
pub const RadarEnum_RADAR_OFF: RadarEnum = 1;
pub const RadarEnum_RADAR_ON: RadarEnum = 2;
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub type VoxType = c_char;
pub const VoxType_VOX_NONE: VoxType = -1;
pub const VoxType_VOX_ACCOMPLISHED: VoxType = 0;
pub const VoxType_VOX_FAIL: VoxType = 1;
pub const VoxType_VOX_NO_FACTORY: VoxType = 2;
pub const VoxType_VOX_CONSTRUCTION: VoxType = 3;
pub const VoxType_VOX_UNIT_READY: VoxType = 4;
pub const VoxType_VOX_NEW_CONSTRUCT: VoxType = 5;
pub const VoxType_VOX_DEPLOY: VoxType = 6;
pub const VoxType_VOX_DEAD_GDI: VoxType = 7;
pub const VoxType_VOX_DEAD_NOD: VoxType = 8;
pub const VoxType_VOX_DEAD_CIV: VoxType = 9;
pub const VoxType_VOX_NO_CASH: VoxType = 10;
pub const VoxType_VOX_CONTROL_EXIT: VoxType = 11;
pub const VoxType_VOX_REINFORCEMENTS: VoxType = 12;
pub const VoxType_VOX_CANCELED: VoxType = 13;
pub const VoxType_VOX_BUILDING: VoxType = 14;
pub const VoxType_VOX_LOW_POWER: VoxType = 15;
pub const VoxType_VOX_NO_POWER: VoxType = 16;
pub const VoxType_VOX_NEED_MO_MONEY: VoxType = 17;
pub const VoxType_VOX_BASE_UNDER_ATTACK: VoxType = 18;
pub const VoxType_VOX_INCOMING_MISSILE: VoxType = 19;
pub const VoxType_VOX_ENEMY_PLANES: VoxType = 20;
pub const VoxType_VOX_INCOMING_NUKE: VoxType = 21;
pub const VoxType_VOX_UNABLE_TO_BUILD: VoxType = 22;
pub const VoxType_VOX_PRIMARY_SELECTED: VoxType = 23;
pub const VoxType_VOX_NOD_CAPTURED: VoxType = 24;
pub const VoxType_VOX_GDI_CAPTURED: VoxType = 25;
pub const VoxType_VOX_ION_CHARGING: VoxType = 26;
pub const VoxType_VOX_ION_READY: VoxType = 27;
pub const VoxType_VOX_NUKE_AVAILABLE: VoxType = 28;
pub const VoxType_VOX_NUKE_LAUNCHED: VoxType = 29;
pub const VoxType_VOX_UNIT_LOST: VoxType = 30;
pub const VoxType_VOX_STRUCTURE_LOST: VoxType = 31;
pub const VoxType_VOX_NEED_HARVESTER: VoxType = 32;
pub const VoxType_VOX_SELECT_TARGET: VoxType = 33;
pub const VoxType_VOX_AIRSTRIKE_READY: VoxType = 34;
pub const VoxType_VOX_NOT_READY: VoxType = 35;
pub const VoxType_VOX_TRANSPORT_SIGHTED: VoxType = 36;
pub const VoxType_VOX_TRANSPORT_LOADED: VoxType = 37;
pub const VoxType_VOX_PREPARE: VoxType = 38;
pub const VoxType_VOX_NEED_MO_CAPACITY: VoxType = 39;
pub const VoxType_VOX_SUSPENDED: VoxType = 40;
pub const VoxType_VOX_REPAIRING: VoxType = 41;
pub const VoxType_VOX_ENEMY_STRUCTURE: VoxType = 42;
pub const VoxType_VOX_GDI_STRUCTURE: VoxType = 43;
pub const VoxType_VOX_NOD_STRUCTURE: VoxType = 44;
pub const VoxType_VOX_ENEMY_UNIT: VoxType = 45;
pub const VoxType_VOX_SHIP_LOST: VoxType = 46;
pub const VoxType_VOX_UNIT_SOLD: VoxType = 47;
pub const VoxType_VOX_COUNT: VoxType = 48;
pub const VoxType_VOX_FIRST: VoxType = 0;
pub type SourceType = c_char;
pub const SourceType_SOURCE_NONE: SourceType = -1;
pub const SourceType_SOURCE_FIRST: SourceType = 0;
pub const SourceType_SOURCE_NORTH: SourceType = 0;
pub const SourceType_SOURCE_EAST: SourceType = 1;
pub const SourceType_SOURCE_SOUTH: SourceType = 2;
pub const SourceType_SOURCE_WEST: SourceType = 3;
pub const SourceType_SOURCE_SHIPPING: SourceType = 4;
pub const SourceType_SOURCE_BEACH: SourceType = 5;
pub const SourceType_SOURCE_AIR: SourceType = 6;
pub const SourceType_SOURCE_VISIBLE: SourceType = 7;
pub const SourceType_SOURCE_ENEMYBASE: SourceType = 8;
pub const SourceType_SOURCE_HOMEBASE: SourceType = 9;
pub const SourceType_SOURCE_OCEAN: SourceType = 10;
pub const SourceType_SOURCE_COUNT: SourceType = 11;
pub type ZoneType = c_char;
pub const ZoneType_ZONE_CORE: ZoneType = 0;
pub const ZoneType_ZONE_NORTH: ZoneType = 1;
pub const ZoneType_ZONE_EAST: ZoneType = 2;
pub const ZoneType_ZONE_SOUTH: ZoneType = 3;
pub const ZoneType_ZONE_WEST: ZoneType = 4;
pub const ZoneType_ZONE_COUNT: ZoneType = 5;
pub const ZoneType_ZONE_FIRST: ZoneType = 0;
pub const ZoneType_ZONE_NONE: ZoneType = -1;
pub type StateType = u8;
pub const StateType_STATE_BUILDUP: StateType = 0;
pub const StateType_STATE_BROKE: StateType = 1;
pub const StateType_STATE_THREATENED: StateType = 2;
pub const StateType_STATE_ATTACKED: StateType = 3;
pub const StateType_STATE_ENDGAME: StateType = 4;
pub type UrgencyType = u8;
pub const UrgencyType_URGENCY_NONE: UrgencyType = 0;
pub const UrgencyType_URGENCY_LOW: UrgencyType = 1;
pub const UrgencyType_URGENCY_MEDIUM: UrgencyType = 2;
pub const UrgencyType_URGENCY_HIGH: UrgencyType = 3;
pub const UrgencyType_URGENCY_CRITICAL: UrgencyType = 4;
pub const UrgencyType_URGENCY_COUNT: UrgencyType = 5;
pub const UrgencyType_URGENCY_FIRST: UrgencyType = 4;
pub type FireErrorType = u8;
pub const FireErrorType_FIRE_OK: FireErrorType = 0;
pub const FireErrorType_FIRE_AMMO: FireErrorType = 1;
pub const FireErrorType_FIRE_FACING: FireErrorType = 2;
pub const FireErrorType_FIRE_REARM: FireErrorType = 3;
pub const FireErrorType_FIRE_ROTATING: FireErrorType = 4;
pub const FireErrorType_FIRE_ILLEGAL: FireErrorType = 5;
pub const FireErrorType_FIRE_CANT: FireErrorType = 6;
pub const FireErrorType_FIRE_MOVING: FireErrorType = 7;
pub const FireErrorType_FIRE_RANGE: FireErrorType = 8;
pub const FireErrorType_FIRE_CLOAKED: FireErrorType = 9;
pub const FireErrorType_FIRE_BUSY: FireErrorType = 10;
pub type MoveType = u8;
pub const MoveType_MOVE_OK: MoveType = 0;
pub const MoveType_MOVE_CLOAK: MoveType = 1;
pub const MoveType_MOVE_MOVING_BLOCK: MoveType = 2;
pub const MoveType_MOVE_DESTROYABLE: MoveType = 3;
pub const MoveType_MOVE_TEMP: MoveType = 4;
pub const MoveType_MOVE_NO: MoveType = 5;
pub const MoveType_MOVE_COUNT: MoveType = 6;
pub type LandType = c_char;
pub const LandType_LAND_NONE: LandType = -1;
pub const LandType_LAND_CLEAR: LandType = 0;
pub const LandType_LAND_ROAD: LandType = 1;
pub const LandType_LAND_WATER: LandType = 2;
pub const LandType_LAND_ROCK: LandType = 3;
pub const LandType_LAND_WALL: LandType = 4;
pub const LandType_LAND_TIBERIUM: LandType = 5;
pub const LandType_LAND_BEACH: LandType = 6;
pub const LandType_LAND_ROUGH: LandType = 7;
pub const LandType_LAND_RIVER: LandType = 8;
pub const LandType_LAND_COUNT: LandType = 9;
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_COUNT: TheaterType = 4;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type BSizeType = c_char;
pub const BSizeType_BSIZE_NONE: BSizeType = -1;
pub const BSizeType_BSIZE_11: BSizeType = 0;
pub const BSizeType_BSIZE_21: BSizeType = 1;
pub const BSizeType_BSIZE_12: BSizeType = 2;
pub const BSizeType_BSIZE_22: BSizeType = 3;
pub const BSizeType_BSIZE_23: BSizeType = 4;
pub const BSizeType_BSIZE_32: BSizeType = 5;
pub const BSizeType_BSIZE_33: BSizeType = 6;
pub const BSizeType_BSIZE_42: BSizeType = 7;
pub const BSizeType_BSIZE_55: BSizeType = 8;
pub const BSizeType_BSIZE_COUNT: BSizeType = 9;
pub type MarkType = u8;
pub const MarkType_MARK_UP: MarkType = 0;
pub const MarkType_MARK_DOWN: MarkType = 1;
pub const MarkType_MARK_CHANGE: MarkType = 2;
pub const MarkType_MARK_CHANGE_REDRAW: MarkType = 3;
pub const MarkType_MARK_OVERLAP_DOWN: MarkType = 4;
pub const MarkType_MARK_OVERLAP_UP: MarkType = 5;
pub type FacingType = c_char;
pub const FacingType_FACING_NONE: FacingType = -1;
pub const FacingType_FACING_N: FacingType = 0;
pub const FacingType_FACING_NE: FacingType = 1;
pub const FacingType_FACING_E: FacingType = 2;
pub const FacingType_FACING_SE: FacingType = 3;
pub const FacingType_FACING_S: FacingType = 4;
pub const FacingType_FACING_SW: FacingType = 5;
pub const FacingType_FACING_W: FacingType = 6;
pub const FacingType_FACING_NW: FacingType = 7;
pub const FacingType_FACING_COUNT: FacingType = 8;
pub const FacingType_FACING_FIRST: FacingType = 0;
pub type SpeedType = c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_HARVESTER: SpeedType = 2;
pub const SpeedType_SPEED_WHEEL: SpeedType = 3;
pub const SpeedType_SPEED_WINGED: SpeedType = 4;
pub const SpeedType_SPEED_HOVER: SpeedType = 5;
pub const SpeedType_SPEED_FLOAT: SpeedType = 6;
pub const SpeedType_SPEED_COUNT: SpeedType = 7;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
pub type AnimType = c_char;
pub const AnimType_ANIM_NONE: AnimType = -1;
pub const AnimType_ANIM_FBALL1: AnimType = 0;
pub const AnimType_ANIM_FBALL_FADE: AnimType = 1;
pub const AnimType_ANIM_FRAG1: AnimType = 2;
pub const AnimType_ANIM_VEH_HIT1: AnimType = 3;
pub const AnimType_ANIM_VEH_HIT2: AnimType = 4;
pub const AnimType_ANIM_VEH_HIT3: AnimType = 5;
pub const AnimType_ANIM_ART_EXP1: AnimType = 6;
pub const AnimType_ANIM_NAPALM1: AnimType = 7;
pub const AnimType_ANIM_NAPALM2: AnimType = 8;
pub const AnimType_ANIM_NAPALM3: AnimType = 9;
pub const AnimType_ANIM_SMOKE_PUFF: AnimType = 10;
pub const AnimType_ANIM_PIFF: AnimType = 11;
pub const AnimType_ANIM_PIFFPIFF: AnimType = 12;
pub const AnimType_ANIM_FIRE_SMALL: AnimType = 13;
pub const AnimType_ANIM_FIRE_MED: AnimType = 14;
pub const AnimType_ANIM_FIRE_MED2: AnimType = 15;
pub const AnimType_ANIM_FIRE_TINY: AnimType = 16;
pub const AnimType_ANIM_MUZZLE_FLASH: AnimType = 17;
pub const AnimType_ANIM_SMOKE_M: AnimType = 18;
pub const AnimType_ANIM_BURN_SMALL: AnimType = 19;
pub const AnimType_ANIM_BURN_MED: AnimType = 20;
pub const AnimType_ANIM_BURN_BIG: AnimType = 21;
pub const AnimType_ANIM_ON_FIRE_SMALL: AnimType = 22;
pub const AnimType_ANIM_ON_FIRE_MED: AnimType = 23;
pub const AnimType_ANIM_ON_FIRE_BIG: AnimType = 24;
pub const AnimType_ANIM_SAM_N: AnimType = 25;
pub const AnimType_ANIM_SAM_NE: AnimType = 26;
pub const AnimType_ANIM_SAM_E: AnimType = 27;
pub const AnimType_ANIM_SAM_SE: AnimType = 28;
pub const AnimType_ANIM_SAM_S: AnimType = 29;
pub const AnimType_ANIM_SAM_SW: AnimType = 30;
pub const AnimType_ANIM_SAM_W: AnimType = 31;
pub const AnimType_ANIM_SAM_NW: AnimType = 32;
pub const AnimType_ANIM_GUN_N: AnimType = 33;
pub const AnimType_ANIM_GUN_NE: AnimType = 34;
pub const AnimType_ANIM_GUN_E: AnimType = 35;
pub const AnimType_ANIM_GUN_SE: AnimType = 36;
pub const AnimType_ANIM_GUN_S: AnimType = 37;
pub const AnimType_ANIM_GUN_SW: AnimType = 38;
pub const AnimType_ANIM_GUN_W: AnimType = 39;
pub const AnimType_ANIM_GUN_NW: AnimType = 40;
pub const AnimType_ANIM_LZ_SMOKE: AnimType = 41;
pub const AnimType_ANIM_CRATE_DEVIATOR: AnimType = 42;
pub const AnimType_ANIM_CRATE_DOLLAR: AnimType = 43;
pub const AnimType_ANIM_CRATE_EARTH: AnimType = 44;
pub const AnimType_ANIM_CRATE_EMPULSE: AnimType = 45;
pub const AnimType_ANIM_CRATE_INVUN: AnimType = 46;
pub const AnimType_ANIM_CRATE_MINE: AnimType = 47;
pub const AnimType_ANIM_CRATE_RAPID: AnimType = 48;
pub const AnimType_ANIM_CRATE_STEALTH: AnimType = 49;
pub const AnimType_ANIM_CRATE_MISSILE: AnimType = 50;
pub const AnimType_ANIM_MOVE_FLASH: AnimType = 51;
pub const AnimType_ANIM_OILFIELD_BURN: AnimType = 52;
pub const AnimType_ANIM_ELECT_DIE: AnimType = 53;
pub const AnimType_ANIM_PARACHUTE: AnimType = 54;
pub const AnimType_ANIM_DOG_ELECT_DIE: AnimType = 55;
pub const AnimType_ANIM_CORPSE1: AnimType = 56;
pub const AnimType_ANIM_CORPSE2: AnimType = 57;
pub const AnimType_ANIM_CORPSE3: AnimType = 58;
pub const AnimType_ANIM_SPUTDOOR: AnimType = 59;
pub const AnimType_ANIM_ATOM_BLAST: AnimType = 60;
pub const AnimType_ANIM_CHRONO_BOX: AnimType = 61;
pub const AnimType_ANIM_GPS_BOX: AnimType = 62;
pub const AnimType_ANIM_INVUL_BOX: AnimType = 63;
pub const AnimType_ANIM_PARA_BOX: AnimType = 64;
pub const AnimType_ANIM_SONAR_BOX: AnimType = 65;
pub const AnimType_ANIM_TWINKLE1: AnimType = 66;
pub const AnimType_ANIM_TWINKLE2: AnimType = 67;
pub const AnimType_ANIM_TWINKLE3: AnimType = 68;
pub const AnimType_ANIM_FLAK: AnimType = 69;
pub const AnimType_ANIM_WATER_EXP1: AnimType = 70;
pub const AnimType_ANIM_WATER_EXP2: AnimType = 71;
pub const AnimType_ANIM_WATER_EXP3: AnimType = 72;
pub const AnimType_ANIM_CRATE_ARMOR: AnimType = 73;
pub const AnimType_ANIM_CRATE_SPEED: AnimType = 74;
pub const AnimType_ANIM_CRATE_FPOWER: AnimType = 75;
pub const AnimType_ANIM_CRATE_TQUAKE: AnimType = 76;
pub const AnimType_ANIM_PARA_BOMB: AnimType = 77;
pub const AnimType_ANIM_MINE_EXP1: AnimType = 78;
pub const AnimType_ANIM_FLAG: AnimType = 79;
pub const AnimType_ANIM_BEACON: AnimType = 80;
pub const AnimType_ANIM_ANT1_DEATH: AnimType = 81;
pub const AnimType_ANIM_ANT2_DEATH: AnimType = 82;
pub const AnimType_ANIM_ANT3_DEATH: AnimType = 83;
pub const AnimType_ANIM_FIRE_SMALL_VIRTUAL: AnimType = 84;
pub const AnimType_ANIM_FIRE_MED_VIRTUAL: AnimType = 85;
pub const AnimType_ANIM_FIRE_MED2_VIRTUAL: AnimType = 86;
pub const AnimType_ANIM_FIRE_TINY_VIRTUAL: AnimType = 87;
pub const AnimType_ANIM_BEACON_VIRTUAL: AnimType = 88;
pub const AnimType_ANIM_COUNT: AnimType = 89;
pub const AnimType_ANIM_FIRST: AnimType = 0;
pub type BulletType = c_char;
pub const BulletType_BULLET_NONE: BulletType = -1;
pub const BulletType_BULLET_INVISIBLE: BulletType = 0;
pub const BulletType_BULLET_CANNON: BulletType = 1;
pub const BulletType_BULLET_ACK: BulletType = 2;
pub const BulletType_BULLET_TORPEDO: BulletType = 3;
pub const BulletType_BULLET_FROG: BulletType = 4;
pub const BulletType_BULLET_HEAT_SEEKER: BulletType = 5;
pub const BulletType_BULLET_LASER_GUIDED: BulletType = 6;
pub const BulletType_BULLET_LOBBED: BulletType = 7;
pub const BulletType_BULLET_BOMBLET: BulletType = 8;
pub const BulletType_BULLET_BALLISTIC: BulletType = 9;
pub const BulletType_BULLET_PARACHUTE: BulletType = 10;
pub const BulletType_BULLET_FIREBALL: BulletType = 11;
pub const BulletType_BULLET_DOG: BulletType = 12;
pub const BulletType_BULLET_CATAPULT: BulletType = 13;
pub const BulletType_BULLET_AAMISSILE: BulletType = 14;
pub const BulletType_BULLET_GPS_SATELLITE: BulletType = 15;
pub const BulletType_BULLET_NUKE_UP: BulletType = 16;
pub const BulletType_BULLET_NUKE_DOWN: BulletType = 17;
pub const BulletType_BULLET_COUNT: BulletType = 18;
pub const BulletType_BULLET_FIRST: BulletType = 0;
pub type TerrainType = c_char;
pub const TerrainType_TERRAIN_NONE: TerrainType = -1;
pub const TerrainType_TERRAIN_TREE1: TerrainType = 0;
pub const TerrainType_TERRAIN_TREE2: TerrainType = 1;
pub const TerrainType_TERRAIN_TREE3: TerrainType = 2;
pub const TerrainType_TERRAIN_TREE4: TerrainType = 3;
pub const TerrainType_TERRAIN_TREE5: TerrainType = 4;
pub const TerrainType_TERRAIN_TREE6: TerrainType = 5;
pub const TerrainType_TERRAIN_TREE7: TerrainType = 6;
pub const TerrainType_TERRAIN_TREE8: TerrainType = 7;
pub const TerrainType_TERRAIN_TREE9: TerrainType = 8;
pub const TerrainType_TERRAIN_TREE10: TerrainType = 9;
pub const TerrainType_TERRAIN_TREE11: TerrainType = 10;
pub const TerrainType_TERRAIN_TREE12: TerrainType = 11;
pub const TerrainType_TERRAIN_TREE13: TerrainType = 12;
pub const TerrainType_TERRAIN_TREE14: TerrainType = 13;
pub const TerrainType_TERRAIN_TREE15: TerrainType = 14;
pub const TerrainType_TERRAIN_TREE16: TerrainType = 15;
pub const TerrainType_TERRAIN_TREE17: TerrainType = 16;
pub const TerrainType_TERRAIN_TREE18: TerrainType = 17;
pub const TerrainType_TERRAIN_BLOSSOMTREE1: TerrainType = 18;
pub const TerrainType_TERRAIN_BLOSSOMTREE2: TerrainType = 19;
pub const TerrainType_TERRAIN_CLUMP1: TerrainType = 20;
pub const TerrainType_TERRAIN_CLUMP2: TerrainType = 21;
pub const TerrainType_TERRAIN_CLUMP3: TerrainType = 22;
pub const TerrainType_TERRAIN_CLUMP4: TerrainType = 23;
pub const TerrainType_TERRAIN_CLUMP5: TerrainType = 24;
pub const TerrainType_TERRAIN_ROCK1: TerrainType = 25;
pub const TerrainType_TERRAIN_ROCK2: TerrainType = 26;
pub const TerrainType_TERRAIN_ROCK3: TerrainType = 27;
pub const TerrainType_TERRAIN_ROCK4: TerrainType = 28;
pub const TerrainType_TERRAIN_ROCK5: TerrainType = 29;
pub const TerrainType_TERRAIN_ROCK6: TerrainType = 30;
pub const TerrainType_TERRAIN_ROCK7: TerrainType = 31;
pub const TerrainType_TERRAIN_COUNT: TerrainType = 32;
pub const TerrainType_TERRAIN_FIRST: TerrainType = 0;
pub type SmudgeType = c_char;
pub const SmudgeType_SMUDGE_NONE: SmudgeType = -1;
pub const SmudgeType_SMUDGE_CRATER1: SmudgeType = 0;
pub const SmudgeType_SMUDGE_CRATER2: SmudgeType = 1;
pub const SmudgeType_SMUDGE_CRATER3: SmudgeType = 2;
pub const SmudgeType_SMUDGE_CRATER4: SmudgeType = 3;
pub const SmudgeType_SMUDGE_CRATER5: SmudgeType = 4;
pub const SmudgeType_SMUDGE_CRATER6: SmudgeType = 5;
pub const SmudgeType_SMUDGE_SCORCH1: SmudgeType = 6;
pub const SmudgeType_SMUDGE_SCORCH2: SmudgeType = 7;
pub const SmudgeType_SMUDGE_SCORCH3: SmudgeType = 8;
pub const SmudgeType_SMUDGE_SCORCH4: SmudgeType = 9;
pub const SmudgeType_SMUDGE_SCORCH5: SmudgeType = 10;
pub const SmudgeType_SMUDGE_SCORCH6: SmudgeType = 11;
pub const SmudgeType_SMUDGE_BIB1: SmudgeType = 12;
pub const SmudgeType_SMUDGE_BIB2: SmudgeType = 13;
pub const SmudgeType_SMUDGE_BIB3: SmudgeType = 14;
pub const SmudgeType_SMUDGE_COUNT: SmudgeType = 15;
pub const SmudgeType_SMUDGE_FIRST: SmudgeType = 0;
pub type TemplateType = u8;
pub const TemplateType_TEMPLATE_CLEAR1: TemplateType = 0;
pub const TemplateType_TEMPLATE_WATER: TemplateType = 1;
pub const TemplateType_TEMPLATE_WATER2: TemplateType = 2;
pub const TemplateType_TEMPLATE_SHORE1: TemplateType = 3;
pub const TemplateType_TEMPLATE_SHORE2: TemplateType = 4;
pub const TemplateType_TEMPLATE_SHORE3: TemplateType = 5;
pub const TemplateType_TEMPLATE_SHORE4: TemplateType = 6;
pub const TemplateType_TEMPLATE_SHORE5: TemplateType = 7;
pub const TemplateType_TEMPLATE_SHORE11: TemplateType = 8;
pub const TemplateType_TEMPLATE_SHORE12: TemplateType = 9;
pub const TemplateType_TEMPLATE_SHORE13: TemplateType = 10;
pub const TemplateType_TEMPLATE_SHORE14: TemplateType = 11;
pub const TemplateType_TEMPLATE_SHORE15: TemplateType = 12;
pub const TemplateType_TEMPLATE_SLOPE1: TemplateType = 13;
pub const TemplateType_TEMPLATE_SLOPE2: TemplateType = 14;
pub const TemplateType_TEMPLATE_SLOPE3: TemplateType = 15;
pub const TemplateType_TEMPLATE_SLOPE4: TemplateType = 16;
pub const TemplateType_TEMPLATE_SLOPE5: TemplateType = 17;
pub const TemplateType_TEMPLATE_SLOPE6: TemplateType = 18;
pub const TemplateType_TEMPLATE_SLOPE7: TemplateType = 19;
pub const TemplateType_TEMPLATE_SLOPE8: TemplateType = 20;
pub const TemplateType_TEMPLATE_SLOPE9: TemplateType = 21;
pub const TemplateType_TEMPLATE_SLOPE10: TemplateType = 22;
pub const TemplateType_TEMPLATE_SLOPE11: TemplateType = 23;
pub const TemplateType_TEMPLATE_SLOPE12: TemplateType = 24;
pub const TemplateType_TEMPLATE_SLOPE13: TemplateType = 25;
pub const TemplateType_TEMPLATE_SLOPE14: TemplateType = 26;
pub const TemplateType_TEMPLATE_SLOPE15: TemplateType = 27;
pub const TemplateType_TEMPLATE_SLOPE16: TemplateType = 28;
pub const TemplateType_TEMPLATE_SLOPE17: TemplateType = 29;
pub const TemplateType_TEMPLATE_SLOPE18: TemplateType = 30;
pub const TemplateType_TEMPLATE_SLOPE19: TemplateType = 31;
pub const TemplateType_TEMPLATE_SLOPE20: TemplateType = 32;
pub const TemplateType_TEMPLATE_SLOPE21: TemplateType = 33;
pub const TemplateType_TEMPLATE_SLOPE22: TemplateType = 34;
pub const TemplateType_TEMPLATE_SLOPE23: TemplateType = 35;
pub const TemplateType_TEMPLATE_SLOPE24: TemplateType = 36;
pub const TemplateType_TEMPLATE_SLOPE25: TemplateType = 37;
pub const TemplateType_TEMPLATE_SLOPE26: TemplateType = 38;
pub const TemplateType_TEMPLATE_SLOPE27: TemplateType = 39;
pub const TemplateType_TEMPLATE_SLOPE28: TemplateType = 40;
pub const TemplateType_TEMPLATE_SLOPE29: TemplateType = 41;
pub const TemplateType_TEMPLATE_SLOPE30: TemplateType = 42;
pub const TemplateType_TEMPLATE_SLOPE31: TemplateType = 43;
pub const TemplateType_TEMPLATE_SLOPE32: TemplateType = 44;
pub const TemplateType_TEMPLATE_SLOPE33: TemplateType = 45;
pub const TemplateType_TEMPLATE_SLOPE34: TemplateType = 46;
pub const TemplateType_TEMPLATE_SLOPE35: TemplateType = 47;
pub const TemplateType_TEMPLATE_SLOPE36: TemplateType = 48;
pub const TemplateType_TEMPLATE_SLOPE37: TemplateType = 49;
pub const TemplateType_TEMPLATE_SLOPE38: TemplateType = 50;
pub const TemplateType_TEMPLATE_SHORE32: TemplateType = 51;
pub const TemplateType_TEMPLATE_SHORE33: TemplateType = 52;
pub const TemplateType_TEMPLATE_SHORE20: TemplateType = 53;
pub const TemplateType_TEMPLATE_SHORE21: TemplateType = 54;
pub const TemplateType_TEMPLATE_SHORE22: TemplateType = 55;
pub const TemplateType_TEMPLATE_SHORE23: TemplateType = 56;
pub const TemplateType_TEMPLATE_BRUSH1: TemplateType = 57;
pub const TemplateType_TEMPLATE_BRUSH2: TemplateType = 58;
pub const TemplateType_TEMPLATE_BRUSH3: TemplateType = 59;
pub const TemplateType_TEMPLATE_BRUSH4: TemplateType = 60;
pub const TemplateType_TEMPLATE_BRUSH5: TemplateType = 61;
pub const TemplateType_TEMPLATE_BRUSH6: TemplateType = 62;
pub const TemplateType_TEMPLATE_BRUSH7: TemplateType = 63;
pub const TemplateType_TEMPLATE_BRUSH8: TemplateType = 64;
pub const TemplateType_TEMPLATE_BRUSH9: TemplateType = 65;
pub const TemplateType_TEMPLATE_BRUSH10: TemplateType = 66;
pub const TemplateType_TEMPLATE_PATCH1: TemplateType = 67;
pub const TemplateType_TEMPLATE_PATCH2: TemplateType = 68;
pub const TemplateType_TEMPLATE_PATCH3: TemplateType = 69;
pub const TemplateType_TEMPLATE_PATCH4: TemplateType = 70;
pub const TemplateType_TEMPLATE_PATCH5: TemplateType = 71;
pub const TemplateType_TEMPLATE_PATCH6: TemplateType = 72;
pub const TemplateType_TEMPLATE_PATCH7: TemplateType = 73;
pub const TemplateType_TEMPLATE_PATCH8: TemplateType = 74;
pub const TemplateType_TEMPLATE_SHORE16: TemplateType = 75;
pub const TemplateType_TEMPLATE_SHORE17: TemplateType = 76;
pub const TemplateType_TEMPLATE_SHORE18: TemplateType = 77;
pub const TemplateType_TEMPLATE_SHORE19: TemplateType = 78;
pub const TemplateType_TEMPLATE_PATCH13: TemplateType = 79;
pub const TemplateType_TEMPLATE_PATCH14: TemplateType = 80;
pub const TemplateType_TEMPLATE_PATCH15: TemplateType = 81;
pub const TemplateType_TEMPLATE_BOULDER1: TemplateType = 82;
pub const TemplateType_TEMPLATE_BOULDER2: TemplateType = 83;
pub const TemplateType_TEMPLATE_BOULDER3: TemplateType = 84;
pub const TemplateType_TEMPLATE_BOULDER4: TemplateType = 85;
pub const TemplateType_TEMPLATE_BOULDER5: TemplateType = 86;
pub const TemplateType_TEMPLATE_BOULDER6: TemplateType = 87;
pub const TemplateType_TEMPLATE_SHORE6: TemplateType = 88;
pub const TemplateType_TEMPLATE_SHORE7: TemplateType = 89;
pub const TemplateType_TEMPLATE_SHORE8: TemplateType = 90;
pub const TemplateType_TEMPLATE_SHORE9: TemplateType = 91;
pub const TemplateType_TEMPLATE_SHORE10: TemplateType = 92;
pub const TemplateType_TEMPLATE_ROAD1: TemplateType = 93;
pub const TemplateType_TEMPLATE_ROAD2: TemplateType = 94;
pub const TemplateType_TEMPLATE_ROAD3: TemplateType = 95;
pub const TemplateType_TEMPLATE_ROAD4: TemplateType = 96;
pub const TemplateType_TEMPLATE_ROAD5: TemplateType = 97;
pub const TemplateType_TEMPLATE_ROAD6: TemplateType = 98;
pub const TemplateType_TEMPLATE_ROAD7: TemplateType = 99;
pub const TemplateType_TEMPLATE_ROAD8: TemplateType = 100;
pub const TemplateType_TEMPLATE_ROAD9: TemplateType = 101;
pub const TemplateType_TEMPLATE_ROAD10: TemplateType = 102;
pub const TemplateType_TEMPLATE_ROAD11: TemplateType = 103;
pub const TemplateType_TEMPLATE_ROAD12: TemplateType = 104;
pub const TemplateType_TEMPLATE_ROAD13: TemplateType = 105;
pub const TemplateType_TEMPLATE_ROAD14: TemplateType = 106;
pub const TemplateType_TEMPLATE_ROAD15: TemplateType = 107;
pub const TemplateType_TEMPLATE_ROAD16: TemplateType = 108;
pub const TemplateType_TEMPLATE_ROAD17: TemplateType = 109;
pub const TemplateType_TEMPLATE_ROAD18: TemplateType = 110;
pub const TemplateType_TEMPLATE_ROAD19: TemplateType = 111;
pub const TemplateType_TEMPLATE_ROAD20: TemplateType = 112;
pub const TemplateType_TEMPLATE_ROAD21: TemplateType = 113;
pub const TemplateType_TEMPLATE_ROAD22: TemplateType = 114;
pub const TemplateType_TEMPLATE_ROAD23: TemplateType = 115;
pub const TemplateType_TEMPLATE_ROAD24: TemplateType = 116;
pub const TemplateType_TEMPLATE_ROAD25: TemplateType = 117;
pub const TemplateType_TEMPLATE_ROAD26: TemplateType = 118;
pub const TemplateType_TEMPLATE_ROAD27: TemplateType = 119;
pub const TemplateType_TEMPLATE_ROAD28: TemplateType = 120;
pub const TemplateType_TEMPLATE_ROAD29: TemplateType = 121;
pub const TemplateType_TEMPLATE_ROAD30: TemplateType = 122;
pub const TemplateType_TEMPLATE_ROAD31: TemplateType = 123;
pub const TemplateType_TEMPLATE_ROAD32: TemplateType = 124;
pub const TemplateType_TEMPLATE_ROAD33: TemplateType = 125;
pub const TemplateType_TEMPLATE_ROAD34: TemplateType = 126;
pub const TemplateType_TEMPLATE_ROAD35: TemplateType = 127;
pub const TemplateType_TEMPLATE_ROAD36: TemplateType = 128;
pub const TemplateType_TEMPLATE_ROAD37: TemplateType = 129;
pub const TemplateType_TEMPLATE_ROAD38: TemplateType = 130;
pub const TemplateType_TEMPLATE_ROAD39: TemplateType = 131;
pub const TemplateType_TEMPLATE_ROAD40: TemplateType = 132;
pub const TemplateType_TEMPLATE_ROAD41: TemplateType = 133;
pub const TemplateType_TEMPLATE_ROAD42: TemplateType = 134;
pub const TemplateType_TEMPLATE_ROAD43: TemplateType = 135;
pub const TemplateType_TEMPLATE_RIVER1: TemplateType = 136;
pub const TemplateType_TEMPLATE_RIVER2: TemplateType = 137;
pub const TemplateType_TEMPLATE_RIVER3: TemplateType = 138;
pub const TemplateType_TEMPLATE_RIVER4: TemplateType = 139;
pub const TemplateType_TEMPLATE_RIVER5: TemplateType = 140;
pub const TemplateType_TEMPLATE_RIVER6: TemplateType = 141;
pub const TemplateType_TEMPLATE_RIVER7: TemplateType = 142;
pub const TemplateType_TEMPLATE_RIVER8: TemplateType = 143;
pub const TemplateType_TEMPLATE_RIVER9: TemplateType = 144;
pub const TemplateType_TEMPLATE_RIVER10: TemplateType = 145;
pub const TemplateType_TEMPLATE_RIVER11: TemplateType = 146;
pub const TemplateType_TEMPLATE_RIVER12: TemplateType = 147;
pub const TemplateType_TEMPLATE_RIVER13: TemplateType = 148;
pub const TemplateType_TEMPLATE_RIVER14: TemplateType = 149;
pub const TemplateType_TEMPLATE_RIVER15: TemplateType = 150;
pub const TemplateType_TEMPLATE_RIVER16: TemplateType = 151;
pub const TemplateType_TEMPLATE_RIVER17: TemplateType = 152;
pub const TemplateType_TEMPLATE_RIVER18: TemplateType = 153;
pub const TemplateType_TEMPLATE_RIVER19: TemplateType = 154;
pub const TemplateType_TEMPLATE_RIVER20: TemplateType = 155;
pub const TemplateType_TEMPLATE_RIVER21: TemplateType = 156;
pub const TemplateType_TEMPLATE_RIVER22: TemplateType = 157;
pub const TemplateType_TEMPLATE_RIVER23: TemplateType = 158;
pub const TemplateType_TEMPLATE_RIVER24: TemplateType = 159;
pub const TemplateType_TEMPLATE_RIVER25: TemplateType = 160;
pub const TemplateType_TEMPLATE_FORD1: TemplateType = 161;
pub const TemplateType_TEMPLATE_FORD2: TemplateType = 162;
pub const TemplateType_TEMPLATE_FALLS1: TemplateType = 163;
pub const TemplateType_TEMPLATE_FALLS2: TemplateType = 164;
pub const TemplateType_TEMPLATE_BRIDGE1: TemplateType = 165;
pub const TemplateType_TEMPLATE_BRIDGE1D: TemplateType = 166;
pub const TemplateType_TEMPLATE_BRIDGE2: TemplateType = 167;
pub const TemplateType_TEMPLATE_BRIDGE2D: TemplateType = 168;
pub const TemplateType_TEMPLATE_BRIDGE3: TemplateType = 169;
pub const TemplateType_TEMPLATE_BRIDGE3D: TemplateType = 170;
pub const TemplateType_TEMPLATE_BRIDGE4: TemplateType = 171;
pub const TemplateType_TEMPLATE_BRIDGE4D: TemplateType = 172;
pub const TemplateType_TEMPLATE_BRIDGE_1A: TemplateType = 173;
pub const TemplateType_TEMPLATE_BRIDGE_1B: TemplateType = 174;
pub const TemplateType_TEMPLATE_BRIDGE_1C: TemplateType = 175;
pub const TemplateType_TEMPLATE_BRIDGE_2A: TemplateType = 176;
pub const TemplateType_TEMPLATE_BRIDGE_2B: TemplateType = 177;
pub const TemplateType_TEMPLATE_BRIDGE_2C: TemplateType = 178;
pub const TemplateType_TEMPLATE_BRIDGE_3A: TemplateType = 179;
pub const TemplateType_TEMPLATE_BRIDGE_3B: TemplateType = 180;
pub const TemplateType_TEMPLATE_BRIDGE_3C: TemplateType = 181;
pub const TemplateType_TEMPLATE_BRIDGE_3D: TemplateType = 182;
pub const TemplateType_TEMPLATE_BRIDGE_3E: TemplateType = 183;
pub const TemplateType_TEMPLATE_BRIDGE_3F: TemplateType = 184;
pub const TemplateType_TEMPLATE_SHORE24: TemplateType = 185;
pub const TemplateType_TEMPLATE_SHORE25: TemplateType = 186;
pub const TemplateType_TEMPLATE_SHORE26: TemplateType = 187;
pub const TemplateType_TEMPLATE_SHORE27: TemplateType = 188;
pub const TemplateType_TEMPLATE_SHORE28: TemplateType = 189;
pub const TemplateType_TEMPLATE_SHORE29: TemplateType = 190;
pub const TemplateType_TEMPLATE_SHORE30: TemplateType = 191;
pub const TemplateType_TEMPLATE_SHORE31: TemplateType = 192;
pub const TemplateType_TEMPLATE_PATCH16: TemplateType = 193;
pub const TemplateType_TEMPLATE_PATCH17: TemplateType = 194;
pub const TemplateType_TEMPLATE_PATCH18: TemplateType = 195;
pub const TemplateType_TEMPLATE_PATCH19: TemplateType = 196;
pub const TemplateType_TEMPLATE_PATCH20: TemplateType = 197;
pub const TemplateType_TEMPLATE_SHORE34: TemplateType = 198;
pub const TemplateType_TEMPLATE_SHORE35: TemplateType = 199;
pub const TemplateType_TEMPLATE_SHORE36: TemplateType = 200;
pub const TemplateType_TEMPLATE_SHORE37: TemplateType = 201;
pub const TemplateType_TEMPLATE_SHORE38: TemplateType = 202;
pub const TemplateType_TEMPLATE_SHORE39: TemplateType = 203;
pub const TemplateType_TEMPLATE_SHORE40: TemplateType = 204;
pub const TemplateType_TEMPLATE_SHORE41: TemplateType = 205;
pub const TemplateType_TEMPLATE_SHORE42: TemplateType = 206;
pub const TemplateType_TEMPLATE_SHORE43: TemplateType = 207;
pub const TemplateType_TEMPLATE_SHORE44: TemplateType = 208;
pub const TemplateType_TEMPLATE_SHORE45: TemplateType = 209;
pub const TemplateType_TEMPLATE_SHORE46: TemplateType = 210;
pub const TemplateType_TEMPLATE_SHORE47: TemplateType = 211;
pub const TemplateType_TEMPLATE_SHORE48: TemplateType = 212;
pub const TemplateType_TEMPLATE_SHORE49: TemplateType = 213;
pub const TemplateType_TEMPLATE_SHORE50: TemplateType = 214;
pub const TemplateType_TEMPLATE_SHORE51: TemplateType = 215;
pub const TemplateType_TEMPLATE_SHORE52: TemplateType = 216;
pub const TemplateType_TEMPLATE_SHORE53: TemplateType = 217;
pub const TemplateType_TEMPLATE_SHORE54: TemplateType = 218;
pub const TemplateType_TEMPLATE_SHORE55: TemplateType = 219;
pub const TemplateType_TEMPLATE_SHORE56: TemplateType = 220;
pub const TemplateType_TEMPLATE_SHORE57: TemplateType = 221;
pub const TemplateType_TEMPLATE_SHORE58: TemplateType = 222;
pub const TemplateType_TEMPLATE_SHORE59: TemplateType = 223;
pub const TemplateType_TEMPLATE_SHORE60: TemplateType = 224;
pub const TemplateType_TEMPLATE_SHORE61: TemplateType = 225;
pub const TemplateType_TEMPLATE_SHORE62: TemplateType = 226;
pub const TemplateType_TEMPLATE_SHORE63: TemplateType = 227;
pub const TemplateType_TEMPLATE_COUNT: TemplateType = 228;
pub const TemplateType_TEMPLATE_NONE: TemplateType = 255;
pub const TemplateType_TEMPLATE_FIRST: TemplateType = 0;
pub type WarheadType = c_char;
pub const WarheadType_WARHEAD_NONE: WarheadType = -1;
pub const WarheadType_WARHEAD_SA: WarheadType = 0;
pub const WarheadType_WARHEAD_HE: WarheadType = 1;
pub const WarheadType_WARHEAD_AP: WarheadType = 2;
pub const WarheadType_WARHEAD_FIRE: WarheadType = 3;
pub const WarheadType_WARHEAD_HOLLOW_POINT: WarheadType = 4;
pub const WarheadType_WARHEAD_TESLA: WarheadType = 5;
pub const WarheadType_WARHEAD_DOG: WarheadType = 6;
pub const WarheadType_WARHEAD_NUKE: WarheadType = 7;
pub const WarheadType_WARHEAD_MECHANICAL: WarheadType = 8;
pub const WarheadType_WARHEAD_COUNT: WarheadType = 9;
pub const WarheadType_WARHEAD_FIRST: WarheadType = 0;
pub type WeaponType = c_char;
pub const WeaponType_WEAPON_NONE: WeaponType = -1;
pub const WeaponType_WEAPON_COLT45: WeaponType = 0;
pub const WeaponType_WEAPON_ACK_ACK: WeaponType = 1;
pub const WeaponType_WEAPON_VULCAN: WeaponType = 2;
pub const WeaponType_WEAPON_MAVERICK: WeaponType = 3;
pub const WeaponType_WEAPON_CAMERA: WeaponType = 4;
pub const WeaponType_WEAPON_FIREBALL: WeaponType = 5;
pub const WeaponType_WEAPON_RIFLE: WeaponType = 6;
pub const WeaponType_WEAPON_CHAIN_GUN: WeaponType = 7;
pub const WeaponType_WEAPON_PISTOL: WeaponType = 8;
pub const WeaponType_WEAPON_M16: WeaponType = 9;
pub const WeaponType_WEAPON_DRAGON: WeaponType = 10;
pub const WeaponType_WEAPON_HELLFIRE: WeaponType = 11;
pub const WeaponType_WEAPON_GRENADE: WeaponType = 12;
pub const WeaponType_WEAPON_75MM: WeaponType = 13;
pub const WeaponType_WEAPON_90MM: WeaponType = 14;
pub const WeaponType_WEAPON_105MM: WeaponType = 15;
pub const WeaponType_WEAPON_120MM: WeaponType = 16;
pub const WeaponType_WEAPON_TURRET_GUN: WeaponType = 17;
pub const WeaponType_WEAPON_MAMMOTH_TUSK: WeaponType = 18;
pub const WeaponType_WEAPON_155MM: WeaponType = 19;
pub const WeaponType_WEAPON_M60MG: WeaponType = 20;
pub const WeaponType_WEAPON_NAPALM: WeaponType = 21;
pub const WeaponType_WEAPON_TESLA_ZAP: WeaponType = 22;
pub const WeaponType_WEAPON_NIKE: WeaponType = 23;
pub const WeaponType_WEAPON_8INCH: WeaponType = 24;
pub const WeaponType_WEAPON_STINGER: WeaponType = 25;
pub const WeaponType_WEAPON_TORPEDO: WeaponType = 26;
pub const WeaponType_WEAPON_2INCH: WeaponType = 27;
pub const WeaponType_WEAPON_DEPTH_CHARGE: WeaponType = 28;
pub const WeaponType_WEAPON_PARA_BOMB: WeaponType = 29;
pub const WeaponType_WEAPON_DOGJAW: WeaponType = 30;
pub const WeaponType_WEAPON_HEAL: WeaponType = 31;
pub const WeaponType_WEAPON_SCUD: WeaponType = 32;
pub const WeaponType_WEAPON_FLAMER: WeaponType = 33;
pub const WeaponType_WEAPON_REDEYE: WeaponType = 34;
pub const WeaponType_WEAPON_MANDIBLE: WeaponType = 35;
pub const WeaponType_WEAPON_PORTATESLA: WeaponType = 36;
pub const WeaponType_WEAPON_GOODWRENCH: WeaponType = 37;
pub const WeaponType_WEAPON_SUBSCUD: WeaponType = 38;
pub const WeaponType_WEAPON_TTANKZAP: WeaponType = 39;
pub const WeaponType_WEAPON_APTUSK: WeaponType = 40;
pub const WeaponType_WEAPON_DEMOCHARGE: WeaponType = 41;
pub const WeaponType_WEAPON_COUNT: WeaponType = 42;
pub const WeaponType_WEAPON_FIRST: WeaponType = 0;
pub type VisualType = u8;
pub const VisualType_VISUAL_NORMAL: VisualType = 0;
pub const VisualType_VISUAL_INDISTINCT: VisualType = 1;
pub const VisualType_VISUAL_DARKEN: VisualType = 2;
pub const VisualType_VISUAL_SHADOWY: VisualType = 3;
pub const VisualType_VISUAL_RIPPLE: VisualType = 4;
pub const VisualType_VISUAL_HIDDEN: VisualType = 5;
pub type CloakType = u8;
pub const CloakType_UNCLOAKED: CloakType = 0;
pub const CloakType_CLOAKING: CloakType = 1;
pub const CloakType_CLOAKED: CloakType = 2;
pub const CloakType_UNCLOAKING: CloakType = 3;
pub type DirType = u8;
pub const DirType_DIR_MIN: DirType = 0;
pub const DirType_DIR_N: DirType = 0;
pub const DirType_DIR_NE: DirType = 32;
pub const DirType_DIR_E: DirType = 64;
pub const DirType_DIR_SE: DirType = 96;
pub const DirType_DIR_S: DirType = 128;
pub const DirType_DIR_SW: DirType = 160;
pub const DirType_DIR_SW_X1: DirType = 152;
pub const DirType_DIR_SW_X2: DirType = 144;
pub const DirType_DIR_W: DirType = 192;
pub const DirType_DIR_NW: DirType = 224;
pub const DirType_DIR_MAX: DirType = 254;
pub type MPHType = u8;
pub const MPHType_MPH_IMMOBILE: MPHType = 0;
pub const MPHType_MPH_VERY_SLOW: MPHType = 5;
pub const MPHType_MPH_KINDA_SLOW: MPHType = 6;
pub const MPHType_MPH_SLOW: MPHType = 8;
pub const MPHType_MPH_SLOW_ISH: MPHType = 10;
pub const MPHType_MPH_MEDIUM_SLOW: MPHType = 12;
pub const MPHType_MPH_MEDIUM: MPHType = 18;
pub const MPHType_MPH_MEDIUM_FAST: MPHType = 30;
pub const MPHType_MPH_MEDIUM_FASTER: MPHType = 35;
pub const MPHType_MPH_FAST: MPHType = 40;
pub const MPHType_MPH_ROCKET: MPHType = 60;
pub const MPHType_MPH_VERY_FAST: MPHType = 100;
pub const MPHType_MPH_LIGHT_SPEED: MPHType = 255;
pub type MZoneType = u8;
pub const MZoneType_MZONE_NORMAL: MZoneType = 0;
pub const MZoneType_MZONE_CRUSHER: MZoneType = 1;
pub const MZoneType_MZONE_DESTROYER: MZoneType = 2;
pub const MZoneType_MZONE_WATER: MZoneType = 3;
pub const MZoneType_MZONE_COUNT: MZoneType = 4;
pub const MZoneType_MZONE_FIRST: MZoneType = 0;
pub type RemapType = u8;
pub const RemapType_REMAP_NONE: RemapType = 0;
pub const RemapType_REMAP_NORMAL: RemapType = 1;
pub const RemapType_REMAP_ALTERNATE: RemapType = 2;
pub type ActionType = u8;
pub const ActionType_ACTION_NONE: ActionType = 0;
pub const ActionType_ACTION_MOVE: ActionType = 1;
pub const ActionType_ACTION_NOMOVE: ActionType = 2;
pub const ActionType_ACTION_ENTER: ActionType = 3;
pub const ActionType_ACTION_SELF: ActionType = 4;
pub const ActionType_ACTION_ATTACK: ActionType = 5;
pub const ActionType_ACTION_HARVEST: ActionType = 6;
pub const ActionType_ACTION_SELECT: ActionType = 7;
pub const ActionType_ACTION_TOGGLE_SELECT: ActionType = 8;
pub const ActionType_ACTION_CAPTURE: ActionType = 9;
pub const ActionType_ACTION_REPAIR: ActionType = 10;
pub const ActionType_ACTION_SELL: ActionType = 11;
pub const ActionType_ACTION_SELL_UNIT: ActionType = 12;
pub const ActionType_ACTION_NO_SELL: ActionType = 13;
pub const ActionType_ACTION_NO_REPAIR: ActionType = 14;
pub const ActionType_ACTION_SABOTAGE: ActionType = 15;
pub const ActionType_ACTION_PARA_BOMB: ActionType = 16;
pub const ActionType_ACTION_PARA_INFANTRY: ActionType = 17;
pub const ActionType_ACTION_PARA_SABOTEUR: ActionType = 18;
pub const ActionType_ACTION_NUKE_BOMB: ActionType = 19;
pub const ActionType_ACTION_AIR_STRIKE: ActionType = 20;
pub const ActionType_ACTION_CHRONOSPHERE: ActionType = 21;
pub const ActionType_ACTION_CHRONO2: ActionType = 22;
pub const ActionType_ACTION_IRON_CURTAIN: ActionType = 23;
pub const ActionType_ACTION_SPY_MISSION: ActionType = 24;
pub const ActionType_ACTION_GUARD_AREA: ActionType = 25;
pub const ActionType_ACTION_HEAL: ActionType = 26;
pub const ActionType_ACTION_DAMAGE: ActionType = 27;
pub const ActionType_ACTION_GREPAIR: ActionType = 28;
pub const ActionType_ACTION_NO_DEPLOY: ActionType = 29;
pub const ActionType_ACTION_NO_ENTER: ActionType = 30;
pub const ActionType_ACTION_NO_GREPAIR: ActionType = 31;
pub const ActionType_ACTION_TOGGLE_PRIMARY: ActionType = 32;
pub const ActionType_ACTION_COUNT: ActionType = 33;
pub type ThreatType = u16;
pub const ThreatType_THREAT_NORMAL: ThreatType = 0;
pub const ThreatType_THREAT_RANGE: ThreatType = 1;
pub const ThreatType_THREAT_AREA: ThreatType = 2;
pub const ThreatType_THREAT_AIR: ThreatType = 4;
pub const ThreatType_THREAT_INFANTRY: ThreatType = 8;
pub const ThreatType_THREAT_VEHICLES: ThreatType = 16;
pub const ThreatType_THREAT_BUILDINGS: ThreatType = 32;
pub const ThreatType_THREAT_TIBERIUM: ThreatType = 64;
pub const ThreatType_THREAT_BOATS: ThreatType = 128;
pub const ThreatType_THREAT_CIVILIANS: ThreatType = 256;
pub const ThreatType_THREAT_CAPTURE: ThreatType = 512;
pub const ThreatType_THREAT_FAKES: ThreatType = 1024;
pub const ThreatType_THREAT_POWER: ThreatType = 2048;
pub const ThreatType_THREAT_FACTORIES: ThreatType = 4096;
pub const ThreatType_THREAT_BASE_DEFENSE: ThreatType = 8192;
pub unsafe fn operator_bitor_2(mut a: ThreatType, mut b: ThreatType) -> ThreatType {
    return (((a as i32) | (b as i32)) as ThreatType);
}
pub unsafe fn operator_bitand_3(mut a: ThreatType, mut b: ThreatType) -> ThreatType {
    return (((a as i32) & (b as i32)) as ThreatType);
}
pub type ResultType = u8;
pub const ResultType_RESULT_NONE: ResultType = 0;
pub const ResultType_RESULT_LIGHT: ResultType = 1;
pub const ResultType_RESULT_HALF: ResultType = 2;
pub const ResultType_RESULT_MAJOR: ResultType = 3;
pub const ResultType_RESULT_DESTROYED: ResultType = 4;
pub type PCPType = u8;
pub const PCPType_PCP_ROTATION: PCPType = 0;
pub const PCPType_PCP_DURING: PCPType = 1;
pub const PCPType_PCP_END: PCPType = 2;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_ERROR: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 2;
pub const WindowNumberType_WINDOW_MENU: WindowNumberType = 3;
pub const WindowNumberType_WINDOW_SIDEBAR: WindowNumberType = 4;
pub const WindowNumberType_WINDOW_EDITOR: WindowNumberType = 5;
pub const WindowNumberType_WINDOW_PARTIAL: WindowNumberType = 6;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 7;
pub const WindowNumberType_WINDOW_VIRTUAL: WindowNumberType = 8;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FireDataType {
    pub Center: u32,
    pub Distance: i32,
}
pub type TEventType = c_char;
pub const TEventType_TEVENT_NONE: TEventType = -1;
pub const TEventType_TEVENT_DISCOVERED: TEventType = 0;
pub const TEventType_TEVENT_ATTACKED: TEventType = 1;
pub const TEventType_TEVENT_DESTROYED: TEventType = 2;
pub const TEventType_TEVENT_PLAYER_ENTERED: TEventType = 3;
pub const TEventType_TEVENT_ENTERS_ZONE: TEventType = 4;
pub const TEventType_TEVENT_CROSS_HORIZONTAL: TEventType = 5;
pub const TEventType_TEVENT_CROSS_VERTICAL: TEventType = 6;
pub const TEventType_TEVENT_COUNT: TEventType = 7;
pub type RadioMessageType = u8;
pub const RadioMessageType_RADIO_STATIC: RadioMessageType = 0;
pub const RadioMessageType_RADIO_ROGER: RadioMessageType = 1;
pub const RadioMessageType_RADIO_HELLO: RadioMessageType = 2;
pub const RadioMessageType_RADIO_OVER_OUT: RadioMessageType = 3;
pub const RadioMessageType_RADIO_PICK_UP: RadioMessageType = 4;
pub const RadioMessageType_RADIO_ATTACH: RadioMessageType = 5;
pub const RadioMessageType_RADIO_DELIVERY: RadioMessageType = 6;
pub const RadioMessageType_RADIO_HOLD_STILL: RadioMessageType = 7;
pub const RadioMessageType_RADIO_UNLOADED: RadioMessageType = 8;
pub const RadioMessageType_RADIO_UNLOAD: RadioMessageType = 9;
pub const RadioMessageType_RADIO_NEGATIVE: RadioMessageType = 10;
pub const RadioMessageType_RADIO_BUILDING: RadioMessageType = 11;
pub const RadioMessageType_RADIO_COMPLETE: RadioMessageType = 12;
pub const RadioMessageType_RADIO_REDRAW: RadioMessageType = 13;
pub const RadioMessageType_RADIO_DOCKING: RadioMessageType = 14;
pub const RadioMessageType_RADIO_CAN_LOAD: RadioMessageType = 15;
pub const RadioMessageType_RADIO_ARE_REFINERY: RadioMessageType = 16;
pub const RadioMessageType_RADIO_TRYING_TO_LOAD: RadioMessageType = 17;
pub const RadioMessageType_RADIO_MOVE_HERE: RadioMessageType = 18;
pub const RadioMessageType_RADIO_NEED_TO_MOVE: RadioMessageType = 19;
pub const RadioMessageType_RADIO_YEA_NOW_WHAT: RadioMessageType = 20;
pub const RadioMessageType_RADIO_IM_IN: RadioMessageType = 21;
pub const RadioMessageType_RADIO_BACKUP_NOW: RadioMessageType = 22;
pub const RadioMessageType_RADIO_RUN_AWAY: RadioMessageType = 23;
pub const RadioMessageType_RADIO_TETHER: RadioMessageType = 24;
pub const RadioMessageType_RADIO_UNTETHER: RadioMessageType = 25;
pub const RadioMessageType_RADIO_REPAIR: RadioMessageType = 26;
pub const RadioMessageType_RADIO_PREPARED: RadioMessageType = 27;
pub const RadioMessageType_RADIO_ATTACK_THIS: RadioMessageType = 28;
pub const RadioMessageType_RADIO_RELOAD: RadioMessageType = 29;
pub const RadioMessageType_RADIO_CANT: RadioMessageType = 30;
pub const RadioMessageType_RADIO_ALL_DONE: RadioMessageType = 31;
pub const RadioMessageType_RADIO_NEED_REPAIR: RadioMessageType = 32;
pub const RadioMessageType_RADIO_ON_DEPOT: RadioMessageType = 33;
pub const RadioMessageType_RADIO_COUNT: RadioMessageType = 34;
pub type DoType = c_char;
pub const DoType_DO_NOTHING: DoType = -1;
pub const DoType_DO_STAND_READY: DoType = 0;
pub const DoType_DO_STAND_GUARD: DoType = 1;
pub const DoType_DO_PRONE: DoType = 2;
pub const DoType_DO_WALK: DoType = 3;
pub const DoType_DO_FIRE_WEAPON: DoType = 4;
pub const DoType_DO_LIE_DOWN: DoType = 5;
pub const DoType_DO_CRAWL: DoType = 6;
pub const DoType_DO_GET_UP: DoType = 7;
pub const DoType_DO_FIRE_PRONE: DoType = 8;
pub const DoType_DO_IDLE1: DoType = 9;
pub const DoType_DO_IDLE2: DoType = 10;
pub const DoType_DO_ON_GUARD: DoType = 11;
pub const DoType_DO_FIGHT_READY: DoType = 12;
pub const DoType_DO_PUNCH: DoType = 13;
pub const DoType_DO_KICK: DoType = 14;
pub const DoType_DO_PUNCH_HIT1: DoType = 15;
pub const DoType_DO_PUNCH_HIT2: DoType = 16;
pub const DoType_DO_PUNCH_DEATH: DoType = 17;
pub const DoType_DO_KICK_HIT1: DoType = 18;
pub const DoType_DO_KICK_HIT2: DoType = 19;
pub const DoType_DO_KICK_DEATH: DoType = 20;
pub const DoType_DO_READY_WEAPON: DoType = 21;
pub const DoType_DO_GUN_DEATH: DoType = 22;
pub const DoType_DO_EXPLOSION_DEATH: DoType = 23;
pub const DoType_DO_EXPLOSION2_DEATH: DoType = 24;
pub const DoType_DO_GRENADE_DEATH: DoType = 25;
pub const DoType_DO_FIRE_DEATH: DoType = 26;
pub const DoType_DO_GESTURE1: DoType = 27;
pub const DoType_DO_SALUTE1: DoType = 28;
pub const DoType_DO_GESTURE2: DoType = 29;
pub const DoType_DO_SALUTE2: DoType = 30;
pub const DoType_DO_PULL_GUN: DoType = 31;
pub const DoType_DO_PLEAD: DoType = 32;
pub const DoType_DO_PLEAD_DEATH: DoType = 33;
pub const DoType_DO_COUNT: DoType = 34;
pub const DoType_DO_FIRST: DoType = 0;
pub type BStateType = c_char;
pub const BStateType_BSTATE_NONE: BStateType = -1;
pub const BStateType_BSTATE_CONSTRUCTION: BStateType = 0;
pub const BStateType_BSTATE_IDLE: BStateType = 1;
pub const BStateType_BSTATE_ACTIVE: BStateType = 2;
pub const BStateType_BSTATE_FULL: BStateType = 3;
pub const BStateType_BSTATE_AUX1: BStateType = 4;
pub const BStateType_BSTATE_AUX2: BStateType = 5;
pub const BStateType_BSTATE_COUNT: BStateType = 6;
pub type GameEnum = u8;
pub const GameEnum_GAME_NORMAL: GameEnum = 0;
pub const GameEnum_GAME_MODEM: GameEnum = 1;
pub const GameEnum_GAME_NULL_MODEM: GameEnum = 2;
pub const GameEnum_GAME_IPX: GameEnum = 3;
pub const GameEnum_GAME_INTERNET: GameEnum = 4;
pub const GameEnum_GAME_GLYPHX_MULTIPLAYER: GameEnum = 5;
pub type VocType = c_char;
pub const VocType_VOC_NONE: VocType = -1;
pub const VocType_VOC_RAMBO_PRESENT: VocType = 0;
pub const VocType_VOC_RAMBO_CMON: VocType = 1;
pub const VocType_VOC_RAMBO_UGOTIT: VocType = 2;
pub const VocType_VOC_RAMBO_COMIN: VocType = 3;
pub const VocType_VOC_RAMBO_LAUGH: VocType = 4;
pub const VocType_VOC_RAMBO_LEFTY: VocType = 5;
pub const VocType_VOC_RAMBO_NOPROB: VocType = 6;
pub const VocType_VOC_RAMBO_ONIT: VocType = 7;
pub const VocType_VOC_RAMBO_YELL: VocType = 8;
pub const VocType_VOC_RAMBO_ROCK: VocType = 9;
pub const VocType_VOC_RAMBO_TUFF: VocType = 10;
pub const VocType_VOC_RAMBO_YEA: VocType = 11;
pub const VocType_VOC_RAMBO_YES: VocType = 12;
pub const VocType_VOC_RAMBO_YO: VocType = 13;
pub const VocType_VOC_GIRL_OKAY: VocType = 14;
pub const VocType_VOC_GIRL_YEAH: VocType = 15;
pub const VocType_VOC_GUY_OKAY: VocType = 16;
pub const VocType_VOC_GUY_YEAH: VocType = 17;
pub const VocType_VOC_2DANGER: VocType = 18;
pub const VocType_VOC_ACKNOWL: VocType = 19;
pub const VocType_VOC_AFFIRM: VocType = 20;
pub const VocType_VOC_AWAIT: VocType = 21;
pub const VocType_VOC_MOVEOUT: VocType = 22;
pub const VocType_VOC_NEGATIVE: VocType = 23;
pub const VocType_VOC_NO_PROB: VocType = 24;
pub const VocType_VOC_READY: VocType = 25;
pub const VocType_VOC_REPORT: VocType = 26;
pub const VocType_VOC_RIGHT_AWAY: VocType = 27;
pub const VocType_VOC_ROGER: VocType = 28;
pub const VocType_VOC_UGOTIT: VocType = 29;
pub const VocType_VOC_UNIT: VocType = 30;
pub const VocType_VOC_VEHIC: VocType = 31;
pub const VocType_VOC_YESSIR: VocType = 32;
pub const VocType_VOC_BAZOOKA: VocType = 33;
pub const VocType_VOC_BLEEP: VocType = 34;
pub const VocType_VOC_BOMB1: VocType = 35;
pub const VocType_VOC_BUTTON: VocType = 36;
pub const VocType_VOC_RADAR_ON: VocType = 37;
pub const VocType_VOC_CONSTRUCTION: VocType = 38;
pub const VocType_VOC_CRUMBLE: VocType = 39;
pub const VocType_VOC_FLAMER1: VocType = 40;
pub const VocType_VOC_RIFLE: VocType = 41;
pub const VocType_VOC_M60: VocType = 42;
pub const VocType_VOC_GUN20: VocType = 43;
pub const VocType_VOC_M60A: VocType = 44;
pub const VocType_VOC_MINI: VocType = 45;
pub const VocType_VOC_RELOAD: VocType = 46;
pub const VocType_VOC_SLAM: VocType = 47;
pub const VocType_VOC_HVYGUN10: VocType = 48;
pub const VocType_VOC_ION_CANNON: VocType = 49;
pub const VocType_VOC_MGUN11: VocType = 50;
pub const VocType_VOC_MGUN2: VocType = 51;
pub const VocType_VOC_NUKE_FIRE: VocType = 52;
pub const VocType_VOC_NUKE_EXPLODE: VocType = 53;
pub const VocType_VOC_LASER: VocType = 54;
pub const VocType_VOC_LASER_POWER: VocType = 55;
pub const VocType_VOC_RADAR_OFF: VocType = 56;
pub const VocType_VOC_SNIPER: VocType = 57;
pub const VocType_VOC_ROCKET1: VocType = 58;
pub const VocType_VOC_ROCKET2: VocType = 59;
pub const VocType_VOC_MOTOR: VocType = 60;
pub const VocType_VOC_SCOLD: VocType = 61;
pub const VocType_VOC_SIDEBAR_OPEN: VocType = 62;
pub const VocType_VOC_SIDEBAR_CLOSE: VocType = 63;
pub const VocType_VOC_SQUISH2: VocType = 64;
pub const VocType_VOC_TANK1: VocType = 65;
pub const VocType_VOC_TANK2: VocType = 66;
pub const VocType_VOC_TANK3: VocType = 67;
pub const VocType_VOC_TANK4: VocType = 68;
pub const VocType_VOC_UP: VocType = 69;
pub const VocType_VOC_DOWN: VocType = 70;
pub const VocType_VOC_TARGET: VocType = 71;
pub const VocType_VOC_SONAR: VocType = 72;
pub const VocType_VOC_TOSS: VocType = 73;
pub const VocType_VOC_CLOAK: VocType = 74;
pub const VocType_VOC_BURN: VocType = 75;
pub const VocType_VOC_TURRET: VocType = 76;
pub const VocType_VOC_XPLOBIG4: VocType = 77;
pub const VocType_VOC_XPLOBIG6: VocType = 78;
pub const VocType_VOC_XPLOBIG7: VocType = 79;
pub const VocType_VOC_XPLODE: VocType = 80;
pub const VocType_VOC_XPLOS: VocType = 81;
pub const VocType_VOC_XPLOSML2: VocType = 82;
pub const VocType_VOC_SCREAM1: VocType = 83;
pub const VocType_VOC_SCREAM3: VocType = 84;
pub const VocType_VOC_SCREAM4: VocType = 85;
pub const VocType_VOC_SCREAM5: VocType = 86;
pub const VocType_VOC_SCREAM6: VocType = 87;
pub const VocType_VOC_SCREAM7: VocType = 88;
pub const VocType_VOC_SCREAM10: VocType = 89;
pub const VocType_VOC_SCREAM11: VocType = 90;
pub const VocType_VOC_SCREAM12: VocType = 91;
pub const VocType_VOC_YELL1: VocType = 92;
pub const VocType_VOC_YES: VocType = 93;
pub const VocType_VOC_COMMANDER: VocType = 94;
pub const VocType_VOC_HELLO: VocType = 95;
pub const VocType_VOC_HMMM: VocType = 96;
pub const VocType_VOC_EXCELLENT3: VocType = 97;
pub const VocType_VOC_OF_COURSE: VocType = 98;
pub const VocType_VOC_YESYES: VocType = 99;
pub const VocType_VOC_QUIP1: VocType = 100;
pub const VocType_VOC_THANKS: VocType = 101;
pub const VocType_VOC_CASHTURN: VocType = 102;
pub const VocType_VOC_BLEEPY3: VocType = 103;
pub const VocType_VOC_DINOMOUT: VocType = 104;
pub const VocType_VOC_DINOYES: VocType = 105;
pub const VocType_VOC_DINOATK1: VocType = 106;
pub const VocType_VOC_DINODIE1: VocType = 107;
pub const VocType_VOC_BEACON: VocType = 108;
pub const VocType_VOC_COUNT: VocType = 109;
pub const VocType_VOC_BUILD_SELECT: VocType = 71;
pub const VocType_VOC_FIRST: VocType = 0;
pub type TextPrintType = u16;
pub const TextPrintType_TPF_LASTPOINT: TextPrintType = 0;
pub const TextPrintType_TPF_6POINT: TextPrintType = 1;
pub const TextPrintType_TPF_8POINT: TextPrintType = 2;
pub const TextPrintType_TPF_3POINT: TextPrintType = 3;
pub const TextPrintType_TPF_LED: TextPrintType = 4;
pub const TextPrintType_TPF_VCR: TextPrintType = 5;
pub const TextPrintType_TPF_6PT_GRAD: TextPrintType = 6;
pub const TextPrintType_TPF_MAP: TextPrintType = 7;
pub const TextPrintType_TPF_GREEN12: TextPrintType = 8;
pub const TextPrintType_TPF_GREEN12_GRAD: TextPrintType = 9;
pub const TextPrintType_TPF_LASTSHADOW: TextPrintType = 0;
pub const TextPrintType_TPF_NOSHADOW: TextPrintType = 16;
pub const TextPrintType_TPF_DROPSHADOW: TextPrintType = 32;
pub const TextPrintType_TPF_FULLSHADOW: TextPrintType = 64;
pub const TextPrintType_TPF_LIGHTSHADOW: TextPrintType = 128;
pub const TextPrintType_TPF_CENTER: TextPrintType = 256;
pub const TextPrintType_TPF_RIGHT: TextPrintType = 512;
pub const TextPrintType_TPF_MEDIUM_COLOR: TextPrintType = 4096;
pub const TextPrintType_TPF_BRIGHT_COLOR: TextPrintType = 8192;
pub const TextPrintType_TPF_USE_GRAD_PAL: TextPrintType = 16384;
pub type StrategyType = u8;
pub const StrategyType_STRATEGY_BUILD_POWER: StrategyType = 0;
pub const StrategyType_STRATEGY_BUILD_DEFENSE: StrategyType = 1;
pub const StrategyType_STRATEGY_BUILD_INCOME: StrategyType = 2;
pub const StrategyType_STRATEGY_FIRE_SALE: StrategyType = 3;
pub const StrategyType_STRATEGY_BUILD_ENGINEER: StrategyType = 4;
pub const StrategyType_STRATEGY_BUILD_OFFENSE: StrategyType = 5;
pub const StrategyType_STRATEGY_RAISE_MONEY: StrategyType = 6;
pub const StrategyType_STRATEGY_RAISE_POWER: StrategyType = 7;
pub const StrategyType_STRATEGY_LOWER_POWER: StrategyType = 8;
pub const StrategyType_STRATEGY_ATTACK: StrategyType = 9;
pub const StrategyType_STRATEGY_COUNT: StrategyType = 10;
pub const StrategyType_STRATEGY_FIRST: StrategyType = 0;
pub type EventType = c_char;
pub const EventType_EVENT_NONE: EventType = -1;
pub const EventType_EVENT_PLAYER_ENTERED: EventType = 0;
pub const EventType_EVENT_CELLFIRST: EventType = 0;
pub const EventType_EVENT_DISCOVERED: EventType = 1;
pub const EventType_EVENT_OBJECTFIRST: EventType = 1;
pub const EventType_EVENT_ATTACKED: EventType = 2;
pub const EventType_EVENT_DESTROYED: EventType = 3;
pub const EventType_EVENT_ANY: EventType = 4;
pub const EventType_EVENT_HOUSE_DISCOVERED: EventType = 5;
pub const EventType_EVENT_HOUSEFIRST: EventType = 5;
pub const EventType_EVENT_UNITS_DESTROYED: EventType = 6;
pub const EventType_EVENT_BUILDINGS_DESTROYED: EventType = 7;
pub const EventType_EVENT_ALL_DESTROYED: EventType = 8;
pub const EventType_EVENT_CREDITS: EventType = 9;
pub const EventType_EVENT_TIME: EventType = 10;
pub const EventType_EVENT_NBUILDINGS_DESTROYED: EventType = 11;
pub const EventType_EVENT_NUNITS_DESTROYED: EventType = 12;
pub const EventType_EVENT_NOFACTORIES: EventType = 13;
pub const EventType_EVENT_EVAC_CIVILIAN: EventType = 14;
pub const EventType_EVENT_BUILD: EventType = 15;
pub const EventType_EVENT_COUNT: EventType = 16;
pub const EventType_EVENT_FIRST: EventType = 0;
pub unsafe fn operator_post_inc_4(mut value: *mut HousesType, mut _a1: i32) -> *mut HousesType {
    (*value) = ((((*value) as i32) + (1)) as HousesType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_5(mut value: *mut StructType, mut _a1: i32) -> *mut StructType {
    (*value) = ((((*value) as i32) + (1)) as StructType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_6(mut value: *mut UnitType, mut _a1: i32) -> *mut UnitType {
    (*value) = ((((*value) as i32) + (1)) as UnitType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_7(mut value: *mut InfantryType, mut _a1: i32) -> *mut InfantryType {
    (*value) = ((((*value) as i32) + (1)) as InfantryType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_8(mut value: *mut AircraftType, mut _a1: i32) -> *mut AircraftType {
    (*value) = ((((*value) as i32) + (1)) as AircraftType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_9(mut value: *mut ZoneType, mut _a1: i32) -> *mut ZoneType {
    (*value) = ((((*value) as i32) + (1)) as ZoneType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_10(mut value: *mut UrgencyType, mut _a1: i32) -> *mut UrgencyType {
    (*value) = ((((*value) as i32) + (1)) as UrgencyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_11(mut value: *mut FacingType, mut _a1: i32) -> *mut FacingType {
    (*value) = ((((*value) as i32) + (1)) as FacingType);
    return &mut (*value);
}
pub unsafe fn operator_post_dec_12(mut value: *mut FacingType, mut _a1: i32) -> *mut FacingType {
    (*value) = ((((*value) as i32) - (1)) as FacingType);
    return &mut (*value);
}
pub unsafe fn operator_post_dec_13(mut value: *mut UrgencyType, mut _a1: i32) -> *mut UrgencyType {
    (*value) = ((((*value) as i32) - (1)) as UrgencyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_14(mut value: *mut StrategyType, mut _a1: i32) -> *mut StrategyType {
    (*value) = ((((*value) as i32) + (1)) as StrategyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_15(mut value: *mut DiffType, mut _a1: i32) -> *mut DiffType {
    (*value) = ((((*value) as i32) + (1)) as DiffType);
    return &mut (*value);
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PRECISION_16_SyncCell<T>(T);
impl<T> std::ops::Deref for PRECISION_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PRECISION_16_SyncCell<T> {}
unsafe impl<T> Send for PRECISION_16_SyncCell<T> {}

unsafe fn __static_init_PRECISION_16() -> PRECISION_16_SyncCell<u32> {
    PRECISION_16_SyncCell(unsafe {  (((1) << (16)) as u32)
    })
}

/// The static, initialised exactly once.
pub static PRECISION_16: std::sync::OnceLock<PRECISION_16_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_16_get() -> &'static u32 {
    &PRECISION_16.get_or_init(|| unsafe { __static_init_PRECISION_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_16_get_mut() -> &'static mut u32 {
    let cell = PRECISION_16.get_or_init(|| unsafe { __static_init_PRECISION_16() });
    &mut (*(cell as *const PRECISION_16_SyncCell<u32> as *mut PRECISION_16_SyncCell<u32>)).0
}
pub unsafe fn operator_mul_17(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_1: fixed = std::mem::zeroed();
        let mut __tmp_0: fixed = std::mem::zeroed();
        ((unsafe {
            fixed::to_u32(
                &(*{
                    (unsafe {
                        fixed::operator_mul_15(
                            &(*{
                                fixed::construct_1(&raw mut __tmp_1, lvalue);
                                &mut __tmp_1
                            }),
                            &raw mut __tmp_0,
                            rvalue,
                        )
                    });
                    &mut __tmp_0
                }),
            )
        }) as i32)
    };
}
pub unsafe fn operator_div_18(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_3: fixed = std::mem::zeroed();
        let mut __tmp_2: fixed = std::mem::zeroed();
        ((unsafe {
            fixed::to_u32(
                &(*{
                    (unsafe {
                        fixed::operator_div_17(
                            &(*{
                                fixed::construct_1(&raw mut __tmp_3, lvalue);
                                &mut __tmp_3
                            }),
                            &raw mut __tmp_2,
                            rvalue,
                        )
                    });
                    &mut __tmp_2
                }),
            )
        }) as i32)
    };
}
pub unsafe fn operator_add_19(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_5: fixed = std::mem::zeroed();
        let mut __tmp_4: fixed = std::mem::zeroed();
        ((unsafe {
            fixed::to_u32(
                &(*{
                    (unsafe {
                        fixed::operator_add_19(
                            &(*{
                                fixed::construct_1(&raw mut __tmp_5, lvalue);
                                &mut __tmp_5
                            }),
                            &raw mut __tmp_4,
                            rvalue,
                        )
                    });
                    &mut __tmp_4
                }),
            )
        }) as i32)
    };
}
pub unsafe fn operator_sub_20(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_7: fixed = std::mem::zeroed();
        let mut __tmp_6: fixed = std::mem::zeroed();
        ((unsafe {
            fixed::to_u32(
                &(*{
                    (unsafe {
                        fixed::operator_sub_21(
                            &(*{
                                fixed::construct_1(&raw mut __tmp_7, lvalue);
                                &mut __tmp_7
                            }),
                            &raw mut __tmp_6,
                            rvalue,
                        )
                    });
                    &mut __tmp_6
                }),
            )
        }) as i32)
    };
}
pub unsafe fn operator_lt_21(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_8: fixed = std::mem::zeroed();
        (unsafe {
            ((*{
                    fixed::construct_2(&raw mut __tmp_8, lvalue);
                    &mut __tmp_8
                })) < ((*(rvalue)))
        })
    };
}
pub unsafe fn operator_gt_22(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_9: fixed = std::mem::zeroed();
        (unsafe {
            ((*{
                    fixed::construct_2(&raw mut __tmp_9, lvalue);
                    &mut __tmp_9
                })) > ((*(rvalue)))
        })
    };
}
pub unsafe fn operator_le_23(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_10: fixed = std::mem::zeroed();
        (unsafe {
            ((*{
                    fixed::construct_2(&raw mut __tmp_10, lvalue);
                    &mut __tmp_10
                })) <= ((*(rvalue)))
        })
    };
}
pub unsafe fn operator_ge_24(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_11: fixed = std::mem::zeroed();
        (unsafe {
            ((*{
                    fixed::construct_2(&raw mut __tmp_11, lvalue);
                    &mut __tmp_11
                })) >= ((*(rvalue)))
        })
    };
}
pub unsafe fn operator_eq_25(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_12: fixed = std::mem::zeroed();
        (unsafe {
            ((*{
                    fixed::construct_2(&raw mut __tmp_12, lvalue);
                    &mut __tmp_12
                })) == ((*(rvalue)))
        })
    };
}
pub unsafe fn operator_ne_26(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_13: fixed = std::mem::zeroed();
        (unsafe {
            ((*{
                    fixed::construct_2(&raw mut __tmp_13, lvalue);
                    &mut __tmp_13
                })) != ((*(rvalue)))
        })
    };
}
pub unsafe fn operator_mul_assign_27(lvalue: *mut i32, rvalue: *const fixed) -> i32 {
    (*lvalue) = (unsafe {
        let _lvalue: i32 = (*lvalue);
        operator_mul_17(_lvalue, rvalue)
    });
    return (*lvalue);
}
pub unsafe fn operator_div_assign_28(lvalue: *mut i32, rvalue: *const fixed) -> i32 {
    (*lvalue) = (unsafe {
        let _lvalue: i32 = (*lvalue);
        operator_div_18(_lvalue, rvalue)
    });
    return (*lvalue);
}
pub unsafe fn operator_add_assign_29(lvalue: *mut i32, rvalue: *const fixed) -> i32 {
    (*lvalue) = (unsafe {
        let _lvalue: i32 = (*lvalue);
        operator_add_19(_lvalue, rvalue)
    });
    return (*lvalue);
}
pub unsafe fn operator_sub_assign_30(lvalue: *mut i32, rvalue: *const fixed) -> i32 {
    (*lvalue) = (unsafe {
        let _lvalue: i32 = (*lvalue);
        operator_sub_20(_lvalue, rvalue)
    });
    return (*lvalue);
}
pub unsafe fn Round_Up_31(__return: *mut fixed, mut value: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Round_Up(&raw mut temp) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Round_Down_32(__return: *mut fixed, mut value: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Round_Down(&raw mut temp) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Round_33(__return: *mut fixed, mut value: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Round(&raw mut temp) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Saturate_34(__return: *mut fixed, mut value: *const fixed, mut capvalue: u32) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Saturate_43(&raw mut temp, capvalue) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Saturate_35(__return: *mut fixed, mut value: *const fixed, capvalue: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Saturate_44(&raw mut temp, capvalue) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Sub_Saturate_36(__return: *mut fixed, mut value: *const fixed, mut capvalue: u32) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Sub_Saturate_45(&raw mut temp, capvalue) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Sub_Saturate_37(__return: *mut fixed, mut value: *const fixed, capvalue: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Sub_Saturate_46(&raw mut temp, capvalue) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Inverse_38(__return: *mut fixed, mut value: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Inverse(&raw mut temp) });
    std::ptr::write(__return, temp);;
    return;
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_45 {
    pub Whole: u16,
    pub Fraction: u16,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union anon_44 {
    pub Composite: anon_45,
    pub Raw: u32,
}
impl Default for anon_44 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fixed {
    Data: anon_44,
}
impl fixed {
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Data).write(<anon_44>::default());
        (*this).Data.Composite.Fraction = 0_u16;
        (*this).Data.Composite.Whole = (value as u16);
    }
    pub unsafe fn construct_2(this: *mut Self, mut value: u32) {
        (&raw mut (*this).Data).write(<anon_44>::default());
        (*this).Data.Composite.Fraction = 0_u16;
        (*this).Data.Composite.Whole = (value as u16);
    }
    pub unsafe fn construct_3(this: *mut Self, mut value: f32) {
        (&raw mut (*this).Data).write(<anon_44>::default());
        value += ((1_f32)
            / (((*PRECISION_16_get_mut()) << (1)) as f32));
        (*this).Data.Composite.Fraction = ((((value) - (((value as u16) as i32) as f32))
            * ((*PRECISION_16_get_mut()) as f32))
            as u16);
        (*this).Data.Composite.Whole = (value as u16);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Data.Raw as u64).wrapping_add(
            (((*PRECISION_16_get_mut()) >> (1)) as u64),
        ))
        .wrapping_div(((*PRECISION_16_get_mut()) as u64)))
            as u32);
    }
    pub unsafe fn operator_mul_assign_9(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Data.Raw = (((((*this).Data.Raw as u64).wrapping_mul(((*rvalue).Data.Raw as u64)))
            .wrapping_div(((*PRECISION_16_get_mut()) as u64)))
            as u32);
        return &mut (*this);
    }
    pub unsafe fn operator_mul_assign_10(this: *mut Self, mut rvalue: i32) -> *mut fixed {
        (*this).Data.Raw = ((*this).Data.Raw).wrapping_mul((rvalue as u32));
        return &mut (*this);
    }
    pub unsafe fn operator_div_assign_11(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        if (((*rvalue).Data.Raw) != (0_u32))
            && (((*rvalue).Data.Raw)
                != (*PRECISION_16_get_mut()))
        {
            (*this).Data.Raw = ((((((*this).Data.Raw as u64).wrapping_mul(
                ((*PRECISION_16_get_mut()) as u64),
            ))
            .wrapping_add(
                (((*PRECISION_16_get_mut()) >> (1)) as u64),
            ))
            .wrapping_div(((*rvalue).Data.Raw as u64))) as u32);
        }
        return &mut (*this);
    }
    pub unsafe fn operator_div_assign_12(this: *mut Self, mut rvalue: i32) -> *mut fixed {
        if (rvalue != 0) {
            (*this).Data.Raw = ((*this).Data.Raw).wrapping_div((rvalue as u32));
        }
        return &mut (*this);
    }
    pub unsafe fn operator_add_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Data.Raw = ((*this).Data.Raw).wrapping_add((*rvalue).Data.Raw);
        return &mut (*this);
    }
    pub unsafe fn operator_sub_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Data.Raw = ((*this).Data.Raw).wrapping_sub((*rvalue).Data.Raw);
        return &mut (*this);
    }
    pub unsafe fn operator_mul_15(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        {
            let mut __tmp_14: fixed = std::mem::zeroed();
            std::ptr::write(__return, *(unsafe {
                    fixed::operator_mul_assign_9(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_14, 1);;
                            &mut __tmp_14
                        }),
                        rvalue,
                    )
                }));
        };
        return;
    }
    pub unsafe fn operator_mul_16(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_15: fixed = std::mem::zeroed();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        fixed::operator_mul_assign_10(
                            &mut (*{
                                std::ptr::copy(this, &raw mut __tmp_15, 1);;
                                &mut __tmp_15
                            }),
                            rvalue,
                        )
                    })),
                )
            }) as i32)
        };
    }
    pub unsafe fn operator_div_17(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        {
            let mut __tmp_16: fixed = std::mem::zeroed();
            std::ptr::write(__return, *(unsafe {
                    fixed::operator_div_assign_11(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_16, 1);;
                            &mut __tmp_16
                        }),
                        rvalue,
                    )
                }));
        };
        return;
    }
    pub unsafe fn operator_div_18(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_17: fixed = std::mem::zeroed();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        fixed::operator_div_assign_12(
                            &mut (*{
                                std::ptr::copy(this, &raw mut __tmp_17, 1);;
                                &mut __tmp_17
                            }),
                            rvalue,
                        )
                    })),
                )
            }) as i32)
        };
    }
    pub unsafe fn operator_add_19(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        {
            let mut __tmp_18: fixed = std::mem::zeroed();
            std::ptr::write(__return, *(unsafe {
                    fixed::operator_add_assign(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_18, 1);;
                            &mut __tmp_18
                        }),
                        rvalue,
                    )
                }));
        };
        return;
    }
    pub unsafe fn operator_add_20(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_19: fixed = std::mem::zeroed();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        let mut _rvalue: fixed = std::mem::zeroed();
                        fixed::construct_1(&raw mut _rvalue, rvalue);
                        fixed::operator_add_assign(
                            &mut (*{
                                std::ptr::copy(this, &raw mut __tmp_19, 1);;
                                &mut __tmp_19
                            }),
                            &mut _rvalue,
                        )
                    })),
                )
            }) as i32)
        };
    }
    pub unsafe fn operator_sub_21(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        {
            let mut __tmp_20: fixed = std::mem::zeroed();
            std::ptr::write(__return, *(unsafe {
                    fixed::operator_sub_assign(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_20, 1);;
                            &mut __tmp_20
                        }),
                        rvalue,
                    )
                }));
        };
        return;
    }
    pub unsafe fn operator_sub_22(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_21: fixed = std::mem::zeroed();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        let mut _rvalue: fixed = std::mem::zeroed();
                        fixed::construct_1(&raw mut _rvalue, rvalue);
                        fixed::operator_sub_assign(
                            &mut (*{
                                std::ptr::copy(this, &raw mut __tmp_21, 1);;
                                &mut __tmp_21
                            }),
                            &mut _rvalue,
                        )
                    })),
                )
            }) as i32)
        };
    }
    pub unsafe fn operator_shr_assign(this: *mut Self, mut rvalue: u32) -> *mut fixed {
        (*this).Data.Raw >>= rvalue;
        return &mut (*this);
    }
    pub unsafe fn operator_shl_assign(this: *mut Self, mut rvalue: u32) -> *mut fixed {
        (*this).Data.Raw <<= rvalue;
        return &mut (*this);
    }
    pub unsafe fn operator_shr(this: *const Self, __return: *mut fixed, mut rvalue: u32) {
        {
            let mut __tmp_22: fixed = std::mem::zeroed();
            std::ptr::write(__return, *(unsafe {
                    fixed::operator_shr_assign(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_22, 1);;
                            &mut __tmp_22
                        }),
                        rvalue,
                    )
                }));
        };
        return;
    }
    pub unsafe fn operator_shl(this: *const Self, __return: *mut fixed, mut rvalue: u32) {
        {
            let mut __tmp_23: fixed = std::mem::zeroed();
            std::ptr::write(__return, *(unsafe {
                    fixed::operator_shl_assign(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_23, 1);;
                            &mut __tmp_23
                        }),
                        rvalue,
                    )
                }));
        };
        return;
    }
    pub unsafe fn operator_not(this: *const Self) -> bool {
        return (((*this).Data.Raw) == (0_u32));
    }
    pub unsafe fn operator_lt_34(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            < ((rvalue as u32)
                .wrapping_mul((*PRECISION_16_get_mut()))));
    }
    pub unsafe fn operator_gt_35(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            > ((rvalue as u32)
                .wrapping_mul((*PRECISION_16_get_mut()))));
    }
    pub unsafe fn operator_le_36(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            <= ((rvalue as u32)
                .wrapping_mul((*PRECISION_16_get_mut()))));
    }
    pub unsafe fn operator_ge_37(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            >= ((rvalue as u32)
                .wrapping_mul((*PRECISION_16_get_mut()))));
    }
    pub unsafe fn operator_eq_38(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            == ((rvalue as u32)
                .wrapping_mul((*PRECISION_16_get_mut()))));
    }
    pub unsafe fn operator_ne_39(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            != ((rvalue as u32)
                .wrapping_mul((*PRECISION_16_get_mut()))));
    }
    pub unsafe fn Round_Up(this: *mut Self) {
        (*this).Data.Raw = ((*this).Data.Raw).wrapping_add(
            (((*PRECISION_16_get_mut())
                .wrapping_sub((1_u32 as u32))) as u32),
        );
        (*this).Data.Composite.Fraction = 0_u16;
    }
    pub unsafe fn Round_Down(this: *mut Self) {
        (*this).Data.Composite.Fraction = 0_u16;
    }
    pub unsafe fn Round(this: *mut Self) {
        if (((*this).Data.Composite.Fraction as u32)
            >= ((*PRECISION_16_get_mut()) >> (1)))
        {
            (unsafe { fixed::Round_Up(this) });
        }
        (unsafe { fixed::Round_Down(this) });
    }
    pub unsafe fn Saturate_43(this: *mut Self, mut capvalue: u32) {
        if (((*this).Data.Raw)
            > ((capvalue)
                .wrapping_mul((*PRECISION_16_get_mut()))))
        {
            (*this).Data.Raw = (capvalue)
                .wrapping_mul((*PRECISION_16_get_mut()));
        }
    }
    pub unsafe fn Saturate_44(this: *mut Self, capvalue: *const fixed) {
        if (unsafe { ((*this)) > ((*(capvalue))) }) {
            (*this) = (*capvalue);
        }
    }
    pub unsafe fn Sub_Saturate_45(this: *mut Self, mut capvalue: u32) {
        if (((*this).Data.Raw)
            >= ((capvalue)
                .wrapping_mul((*PRECISION_16_get_mut()))))
        {
            (*this).Data.Raw = ((capvalue)
                .wrapping_mul((*PRECISION_16_get_mut())))
            .wrapping_sub((1_u32 as u32));
        }
    }
    pub unsafe fn Sub_Saturate_46(this: *mut Self, capvalue: *const fixed) {
        if (unsafe { ((*this)) >= ((*(capvalue))) }) {
            (*this).Data.Raw = ((*capvalue).Data.Raw).wrapping_sub((1_u32 as u32));
        }
    }
    pub unsafe fn Inverse(this: *mut Self) {
        {
            let mut __tmp_24: fixed = std::mem::zeroed();
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    fixed::operator_div_17(
                        &(*{
                            fixed::construct_1(&raw mut __tmp_24, 1);
                            &mut __tmp_24
                        }),
                        &raw mut _arg0,
                        &(*this),
                    )
                });
                (*this) = _arg0;
            })
        };
    }
}
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = std::mem::zeroed();

                __v
            }
        }
    }
}
pub unsafe fn Coord_Move_46(mut coord: u32, mut dir: DirType, mut distance: i32) -> u32 {
    return (coord);
}
pub unsafe fn Lepton_To_Cell_47(mut lepton: i32) -> i32 {
    return ((lepton) >> (8));
}
pub unsafe fn Distance_48(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) -> i32 {
    let mut dx: i32 = ((x1) - (x2));
    let mut dy: i32 = ((y1) - (y2));
    return (((dx) * (dx)) + ((dy) * (dy)));
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TCountDownTimerClass {
    pub Started: i32,
    pub DelayTime: i32,
}
impl TCountDownTimerClass {
    pub unsafe fn construct(this: *mut Self, mut set: i32) {
        (&raw mut (*this).Started).write(0_i32);
        (&raw mut (*this).DelayTime).write(0_i32);
        (unsafe { TCountDownTimerClass::Set(this as *mut TCountDownTimerClass, set) });
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (unsafe { TCountDownTimerClass::Time(this as *mut TCountDownTimerClass) });
    }
    pub unsafe fn Set(this: *mut Self, mut set: i32) {
        (*this).Started = (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53))) as i32);
        (*this).DelayTime = set;
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).Started = -1_i32;
        (*this).DelayTime = 0;
    }
    pub unsafe fn Get_Start(this: *const Self) -> i32 {
        return ((*this).Started);
    }
    pub unsafe fn Get_Delay(this: *const Self) -> i32 {
        return ((*this).DelayTime);
    }
    pub unsafe fn Active(this: *const Self) -> bool {
        return (((*this).Started) != (-1_i32));
    }
    pub unsafe fn Expired(this: *const Self) -> i32 {
        return (((unsafe { TCountDownTimerClass::Time(this as *mut TCountDownTimerClass) }) == (0)) as i32);
    }
    pub unsafe fn Time(this: *const Self) -> i32 {
        let mut remain: i32 = (((*this).DelayTime)
            - ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53))) as i32) - ((*this).Started)));
        if ((remain) < (0)) {
            remain = 0;
        }
        return (remain);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FrameTimerClass {}
impl FrameTimerClass {
    pub unsafe fn operator_call(this: *const Self) -> u32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53)) as u32);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53)) as u32);
    }
}
impl Default for FrameTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FrameTimerClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CDTimerClass_FrameTimerClass_ {
    pub DelayTime: u32,
    pub Started: u32,
    pub WasStarted: bool,
}
impl CDTimerClass_FrameTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        (&raw mut (*this).DelayTime).write(set);
        (&raw mut (*this).Started)
            .write(((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53)) as u32));
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn construct_2(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).DelayTime).write(0_u32);
        (&raw mut (*this).Started).write(0_u32);
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn Value(this: *const Self) -> u32 {
        let mut remain: u32 = (*this).DelayTime;
        if (((*this).Started) != (4294967295_u32)) {
            let mut value: u32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53))
                as u32)
                .wrapping_sub((*this).Started);
            if ((value) < (remain)) {
                return ((remain).wrapping_sub(value));
            }
            return ((0) as u32);
        }
        return (remain);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (unsafe { CDTimerClass_FrameTimerClass_::Value(this) });
    }
    pub unsafe fn operator_assign_6(
        this: *mut Self,
        mut set: u32,
    ) -> *mut CDTimerClass_FrameTimerClass_ {
        (*this).DelayTime = set;
        (*this).Started = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53)) as u32);
        (*this).WasStarted = true;
        return &mut (*this);
    }
}
impl Default for CDTimerClass_FrameTimerClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CDTimerClass_FrameTimerClass_ =
                    std::mem::zeroed();
                CDTimerClass_FrameTimerClass_::construct_1(&raw mut __v, 0_u32);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_TriggerClass_ {
    pub Ptr: *mut TriggerClass,
}
impl CCPtr_TriggerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut ptr: *mut TriggerClass) {
        (&raw mut (*this).Ptr).write(ptr);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_HouseClass_ {
    pub Ptr: *mut HouseClass,
}
impl CCPtr_HouseClass_ {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Ptr).write(std::ptr::null_mut());
    }
    pub unsafe fn operator_arrow(this: *const Self) -> *mut HouseClass {
        return ((*this).Ptr);
    }
    pub unsafe fn operator_assign_12(
        this: *mut Self,
        mut ptr: *mut HouseClass,
    ) -> *mut CCPtr_HouseClass_ {
        (*this).Ptr = ptr;
        return &mut (*this);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_TeamClass_ {
    pub Ptr: *mut TeamClass,
}
impl CCPtr_TeamClass_ {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Ptr).write(std::ptr::null_mut());
    }
    pub unsafe fn to_pmutTeamClass(this: *const Self) -> *mut TeamClass {
        return ((*this).Ptr);
    }
    pub unsafe fn operator_arrow(this: *const Self) -> *mut TeamClass {
        return ((*this).Ptr);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (!(((*this).Ptr).is_null()));
    }
}
pub type anon_54 = u32;
pub const anon_54_ANIMATION_STAGES: anon_54 = 102;
#[repr(C)]
#[derive(Clone)]
pub struct SuperClass {
    /// Packed bitfields: IsPresent bits 0..1, IsOneTime bits 1..2, IsReady bits 2..3, IsSuspended bits 3..4.
    pub Bits_IsPresent: u32,
    pub Control: TCountDownTimerClass,
    pub OldStage: i32,
    pub SuspendTime: i32,
    pub VoxRecharge: VoxType,
    pub VoxCharging: VoxType,
    pub VoxImpatient: VoxType,
    pub VoxSuspend: VoxType,
    pub RechargeTime: i32,
}
impl SuperClass {
    #[inline]
    pub fn get_IsPresent(&self) -> u32 {
        (((self.Bits_IsPresent >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPresent(&mut self, value: u32) {
        self.Bits_IsPresent = (self.Bits_IsPresent & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsOneTime(&self) -> u32 {
        (((self.Bits_IsPresent >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOneTime(&mut self, value: u32) {
        self.Bits_IsPresent = (self.Bits_IsPresent & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsReady(&self) -> u32 {
        (((self.Bits_IsPresent >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsReady(&mut self, value: u32) {
        self.Bits_IsPresent = (self.Bits_IsPresent & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsSuspended(&self) -> u32 {
        (((self.Bits_IsPresent >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSuspended(&mut self, value: u32) {
        self.Bits_IsPresent = (self.Bits_IsPresent & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

}

impl SuperClass {
    pub unsafe fn Is_Ready(this: *const Self) -> bool {
        return (((*this).get_IsReady()) != 0);
    }
    pub unsafe fn Is_Present(this: *const Self) -> bool {
        return (((*this).get_IsPresent()) != 0);
    }
    pub unsafe fn Is_One_Time(this: *const Self) -> bool {
        return (((*this).get_IsOneTime() != 0) && ((*this).get_IsPresent() != 0));
    }
    pub unsafe fn Get_Recharge_Time(this: *const Self) -> i32 {
        return ((*this).RechargeTime);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CreditClass {
    pub Credits: i32,
    pub Current: i32,
    /// Packed bitfields: IsToRedraw bits 0..1, IsUp bits 1..2, IsAudible bits 2..3.
    pub Bits_IsToRedraw: u32,
    Countdown: i32,
}
impl CreditClass {
    #[inline]
    pub fn get_IsToRedraw(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRedraw(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsUp(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUp(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsAudible(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAudible(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct RegionClass {
    pub Threat: i32,
}
impl RegionClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*this).Threat = 0;
    }
}
impl Default for RegionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RegionClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FileClass {
    pub Data: *mut u8,
    pub DataSize: i32,
    pub Length: i32,
    pub Position: i32,
}
impl FileClass {
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i32) -> i32 {
        let mut avail: i32 = (((*this).Length) - ((*this).Position));
        if ((avail) < (0)) {
            avail = 0;
        }
        if ((size) > (avail)) {
            size = avail;
        }
        if ((size) > (0)) && (!((*this).Data).is_null()) {
            {
                let mut __tmp_25 =
                    { ((*this).Data.offset(((*this).Position) as isize) as *const c_void) };
                let mut __tmp_26 = { (size as usize) };
                if __tmp_26 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_25, buffer, __tmp_26)
                }
                buffer
            };
        }
        (*this).Position += size;
        return (size);
    }
    pub unsafe fn Write(this: *mut Self, mut buffer: *const c_void, mut size: i32) -> i32 {
        if ((!(!((*this).Data).is_null())) || ((size) < (0))) || (((*this).Position) < (0)) {
            return (0);
        }
        if ((((*this).Position) + (size)) > ((*this).DataSize)) {
            return (0);
        }
        if ((size) > (0)) {
            {
                let mut __tmp_27 =
                    { ((*this).Data.offset(((*this).Position) as isize) as *mut c_void) };
                let mut __tmp_28 = { (size as usize) };
                if __tmp_28 != 0 {
                    ::std::ptr::copy_nonoverlapping(buffer, __tmp_27, __tmp_28)
                }
                __tmp_27
            };
        }
        (*this).Position += size;
        if (((*this).Position) > ((*this).Length)) {
            (*this).Length = (*this).Position;
        }
        return (size);
    }
}
impl Default for FileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FileClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCINIClass {}
pub type MonoClass_MonoAttribs = u32;
pub const MonoClass_MonoAttribs_NORMAL: MonoClass_MonoAttribs = 0;
pub const MonoClass_MonoAttribs_INVERSE: MonoClass_MonoAttribs = 1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MonoClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FacingClass {
    pub CurrentFacing: DirType,
    pub DesiredFacing: DirType,
}
impl FacingClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).CurrentFacing).write(((0) as DirType));
        (&raw mut (*this).DesiredFacing).write(((0) as DirType));
    }
    pub unsafe fn construct_2(this: *mut Self, mut dir: DirType) {
        (&raw mut (*this).CurrentFacing).write(0_u8);
        (&raw mut (*this).DesiredFacing).write(0_u8);
        (*this).CurrentFacing = {
            (*this).DesiredFacing = dir;
            (*this).DesiredFacing
        };
    }
    pub unsafe fn to_DirType(this: *const Self) -> DirType {
        return (*this).CurrentFacing;
    }
    pub unsafe fn Current(this: *const Self) -> DirType {
        return (*this).CurrentFacing;
    }
    pub unsafe fn Desired(this: *const Self) -> DirType {
        return (*this).DesiredFacing;
    }
    pub unsafe fn Set_Desired(this: *mut Self, mut facing: DirType) -> i32 {
        (*this).DesiredFacing = facing;
        return (0);
    }
    pub unsafe fn Set_Current(this: *mut Self, mut facing: DirType) -> i32 {
        (*this).CurrentFacing = facing;
        return (0);
    }
    pub unsafe fn Set(this: *mut Self, mut facing: DirType) {
        (unsafe { FacingClass::Set_Current(this as *mut FacingClass, facing) });
        (unsafe { FacingClass::Set_Desired(this as *mut FacingClass, facing) });
    }
    pub unsafe fn Get(this: *const Self) -> DirType {
        return (*this).CurrentFacing;
    }
    pub unsafe fn Is_Rotating(this: *const Self) -> i32 {
        return ((((*this).DesiredFacing as i32) != ((*this).CurrentFacing as i32)) as i32);
    }
    pub unsafe fn Difference_12(this: *const Self) -> i32 {
        return (((((*((&(*this).DesiredFacing as *const DirType) as *mut u8)) as i32)
            - ((*((&(*this).CurrentFacing as *const DirType) as *mut u8)) as i32))
            as i8) as i32);
    }
    pub unsafe fn Difference_13(this: *const Self, mut facing: DirType) -> i32 {
        return (((((*((&mut facing as *mut DirType) as *mut i8)) as i32)
            - ((*((&(*this).CurrentFacing as *const DirType) as *mut i8)) as i32))
            as i8) as i32);
    }
}
impl Default for FacingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FacingClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CrewClass {
    pub Kills: u16,
}
impl CrewClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Kills).write(0_u16);
    }
    pub unsafe fn Made_A_Kill(this: *mut Self) -> i32 {
        (*this).Kills.postfix_inc();
        return (((*this).Kills) as i32);
    }
}
impl Default for CrewClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CrewClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DoInfoStruct {
    pub Field: [i32; 4],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DoStruct {
    pub Field: [i32; 4],
}
pub type AnimControlType = c_char;
pub const AnimControlType_ANIMCONTROL_NONE: AnimControlType = -1;
pub const AnimControlType_ANIMCONTROL_FIRST: AnimControlType = 0;
pub const AnimControlType_ANIMCONTROL_COUNT: AnimControlType = 1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TeamMissionStruct {
    pub Mission: MissionType,
    pub Param1: i32,
    pub Param2: i32,
    pub Param3: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AbstractClass {
    pub Coord: u32,
    /// Packed bitfields: IsActive bits 0..1, IsRecentlyCreated bits 1..2.
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
}
impl AbstractClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl AbstractClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).Coord).write(0_u32);
        (*this).set_IsActive(0_u32);
        (*this).set_IsRecentlyCreated(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        (&raw mut (*this).RTTI).write(rtti);
        (&raw mut (*this).Id).write(id);
    }
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Coord).write(0_u32);
        (*this).set_IsActive(0_u32);
        (*this).set_IsRecentlyCreated(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).Id).write(0);
    }
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).RTTI);
    }
}
impl Default for AbstractClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AbstractClass = std::mem::zeroed();

                __v
            }
        }
    }
}
pub type LayerType = u8;
pub const LayerType_LAYER_GROUND: LayerType = 0;
pub const LayerType_LAYER_AIR: LayerType = 1;
pub const LayerType_LAYER_COUNT: LayerType = 2;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub StoredType: *const ObjectTypeClass,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u32,
    pub Bits_IsFalling: u32,
    pub Riser: i32,
    pub Height: i32,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
}
impl ObjectClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl ObjectClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFalling(&self) -> u32 {
        (((self.Bits_IsFalling >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFalling(&mut self, value: u32) {
        self.Bits_IsFalling = (self.Bits_IsFalling & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl ObjectClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).StoredType).write(std::ptr::null());
        (*this).set_IsDown(0_u32);
        (*this).set_IsToDamage(0_u32);
        (*this).set_IsToDisplay(0_u32);
        (*this).set_IsInLimbo(0_u32);
        (*this).set_IsSelected(0_u32);
        (&raw mut (*this).IsSelectedMask).write(0_u32);
        (*this).set_IsFalling(0_u32);
        (&raw mut (*this).Riser).write(0);
        (&raw mut (*this).Height).write(0);
        (*this).set_IsAnimAttached(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        CCPtr_TriggerClass_::construct_1(&raw mut (*this).Trigger, std::ptr::null_mut());
        (&raw mut (*this).Strength).write(0_i16);
        (&raw mut (*this).SaveLoadPadding_ObjectClass).write([0_u8; 16]);
    }
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        TechnoClass::construct_1(this as *mut TechnoClass, x);
        (&raw mut (*this).StoredType).write(std::ptr::null());
        (*this).set_IsDown(0_u32);
        (*this).set_IsToDamage(0_u32);
        (*this).set_IsToDisplay(0_u32);
        (*this).set_IsInLimbo(0_u32);
        (*this).set_IsSelected(0_u32);
        (&raw mut (*this).IsSelectedMask).write(0_u32);
        (*this).set_IsFalling(0_u32);
        (&raw mut (*this).Riser).write(0);
        (&raw mut (*this).Height).write(0);
        (*this).set_IsAnimAttached(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        CCPtr_TriggerClass_::construct_1(&raw mut (*this).Trigger, std::ptr::null_mut());
        (&raw mut (*this).Strength).write(0_i16);
        (&raw mut (*this).SaveLoadPadding_ObjectClass).write([0_u8; 16]);
    }
    pub unsafe fn Is_Infantry(this: *const Self) -> bool {
        return (((*this).RTTI as i32) == (RTTIType_RTTI_INFANTRY as i32));
    }
    pub unsafe fn Is_Foot(this: *const Self) -> bool {
        return ((((((*this).RTTI as i32) == (RTTIType_RTTI_INFANTRY as i32))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_UNIT as i32)))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_VESSEL as i32)))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_AIRCRAFT as i32)));
    }
    pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return (((((((*this).RTTI as i32) == (RTTIType_RTTI_BUILDING as i32))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_UNIT as i32)))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_INFANTRY as i32)))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_VESSEL as i32)))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_AIRCRAFT as i32)));
    }
    pub unsafe fn IsInLimboFlag(this: *const Self) -> bool {
        return (((*this).get_IsInLimbo()) != 0);
    }
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct StageClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub StoredType: *const ObjectTypeClass,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u32,
    pub Bits_IsFalling: u32,
    pub Riser: i32,
    pub Height: i32,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Stage: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
    pub Rate: i32,
}
impl StageClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl StageClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFalling(&self) -> u32 {
        (((self.Bits_IsFalling >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFalling(&mut self, value: u32) {
        self.Bits_IsFalling = (self.Bits_IsFalling & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl StageClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        (&raw mut (*this).Stage).write(0_u32);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).Timer, x);
        (&raw mut (*this).Rate).write(0_i32);
    }
    pub unsafe fn Fetch_Stage(this: *const Self) -> i32 {
        return ((*this).Stage as i32);
    }
    pub unsafe fn Fetch_Rate(this: *const Self) -> i32 {
        return ((*this).Rate);
    }
    pub unsafe fn Set_Stage(this: *mut Self, mut stage: i32) {
        (*this).Stage = (stage as u32);
    }
    pub unsafe fn Set_Rate(this: *mut Self, mut rate: i32) {
        (unsafe {
            CDTimerClass_FrameTimerClass_::operator_assign_6(&raw mut (*this).Timer, (rate as u32))
        });
        (*this).Rate = rate;
    }
    pub unsafe fn AI(this: *mut Self) {}
    pub unsafe fn About_To_Change(this: *const Self) -> bool {
        return (((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).Timer) })
            == (0_u32))
            && (((*this).Rate) != (0)));
    }
    pub unsafe fn Graphic_Logic(this: *mut Self) -> bool {
        if (unsafe { StageClass::About_To_Change((this).cast_const() as *const StageClass) }) {
            (*this).Stage.postfix_inc();
            (unsafe {
                let _set: u32 = ((*this).Rate as u32);
                CDTimerClass_FrameTimerClass_::operator_assign_6(&raw mut (*this).Timer, _set)
            });
            return (true);
        }
        return (false);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return ((*this).Stage as u32);
    }
}
impl Default for StageClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: StageClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MissionClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub StoredType: *const ObjectTypeClass,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u32,
    pub Bits_IsFalling: u32,
    pub Riser: i32,
    pub Height: i32,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Stage: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
    pub Rate: i32,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer_MissionClass: CDTimerClass_FrameTimerClass_,
}
impl MissionClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl MissionClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFalling(&self) -> u32 {
        (((self.Bits_IsFalling >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFalling(&mut self, value: u32) {
        self.Bits_IsFalling = (self.Bits_IsFalling & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl MissionClass {
pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).Mission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).SuspendedMission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).MissionQueue).write(MissionType_MISSION_NONE);
        (&raw mut (*this).Status).write((0 as c_char));
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Timer, 0_u32);
    }
pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        (&raw mut (*this).Mission).write((0 as c_char));
        (&raw mut (*this).SuspendedMission).write((0 as c_char));
        (&raw mut (*this).MissionQueue).write((0 as c_char));
        (&raw mut (*this).Status).write((0 as c_char));
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Timer, 0_u32);
    }
pub unsafe fn Shorten_Mission_Timer(this: *mut Self) {
        (unsafe {
            CDTimerClass_FrameTimerClass_::operator_assign_6(&raw mut (*this).Timer, 0_u32)
        });
    }
pub unsafe fn Override_Mission(
        this: *mut Self,
        mut mission: MissionType,
        mut _a1: u16,
        mut _a2: u16,
    ) {
        assert!(((*this).get_IsActive() != 0));
        if (((*this).MissionQueue as i32) != (MissionType_MISSION_NONE as i32)) {
            (*this).SuspendedMission = (*this).MissionQueue;
        } else {
            (*this).SuspendedMission = (*this).Mission;
        }
        (unsafe { MissionClass::Assign_Mission(this as *mut MissionClass, mission) });
    }
}
impl Default for MissionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MissionClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CargoClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub StoredType: *const ObjectTypeClass,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u32,
    pub Bits_IsFalling: u32,
    pub Riser: i32,
    pub Height: i32,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Stage: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
    pub Rate: i32,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer_MissionClass: CDTimerClass_FrameTimerClass_,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
}
impl CargoClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl CargoClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFalling(&self) -> u32 {
        (((self.Bits_IsFalling >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFalling(&mut self, value: u32) {
        self.Bits_IsFalling = (self.Bits_IsFalling & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl CargoClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        (&raw mut (*this).Quantity).write(0_u8);
        (&raw mut (*this).CargoHold).write(std::ptr::null_mut());
    }
    pub unsafe fn AI(this: *mut Self) {}
    pub unsafe fn How_Many(this: *const Self) -> i32 {
        return ((*this).Quantity as i32);
    }
    pub unsafe fn Is_Something_Attached(this: *const Self) -> bool {
        return (!(((*this).CargoHold).is_null()));
    }
}
impl Default for CargoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CargoClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FlasherClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub StoredType: *const ObjectTypeClass,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u32,
    pub Bits_IsFalling: u32,
    pub Riser: i32,
    pub Height: i32,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Stage: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
    pub Rate: i32,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer_MissionClass: CDTimerClass_FrameTimerClass_,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 20],
}
impl FlasherClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl FlasherClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFalling(&self) -> u32 {
        (((self.Bits_IsFalling >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFalling(&mut self, value: u32) {
        self.Bits_IsFalling = (self.Bits_IsFalling & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl FlasherClass {
    #[inline]
    pub fn get_FlashCount(&self) -> u32 {
        (((self.Bits_FlashCount >> 0) & 0x7fu32) as u32)
    }

    #[inline]
    pub fn set_FlashCount(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x7fu32) << 0)) | ((((value & 0x7fu32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsBlushing(&self) -> u32 {
        (((self.Bits_FlashCount >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlushing(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

}

impl FlasherClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        (*this).set_FlashCount(0_u32);
        (*this).set_IsBlushing(0_u32);
        (&raw mut (*this).FlashCountPerPlayer).write([0_u32; 20]);
    }
}
impl Default for FlasherClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FlasherClass = std::mem::zeroed();

                __v
            }
        }
    }
}
pub type anon_55 = u32;
pub const anon_55_IS_CLOSED: anon_55 = 0;
pub const anon_55_IS_OPENING: anon_55 = 1;
pub const anon_55_IS_OPEN: anon_55 = 2;
pub const anon_55_IS_CLOSING: anon_55 = 3;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DoorClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub StoredType: *const ObjectTypeClass,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u32,
    pub Bits_IsFalling: u32,
    pub Riser: i32,
    pub Height: i32,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Stage: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
    pub Rate: i32,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer_MissionClass: CDTimerClass_FrameTimerClass_,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 20],
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_55,
    pub Bits_IsToRedraw: u32,
}
impl DoorClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl DoorClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFalling(&self) -> u32 {
        (((self.Bits_IsFalling >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFalling(&mut self, value: u32) {
        self.Bits_IsFalling = (self.Bits_IsFalling & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl DoorClass {
    #[inline]
    pub fn get_FlashCount(&self) -> u32 {
        (((self.Bits_FlashCount >> 0) & 0x7fu32) as u32)
    }

    #[inline]
    pub fn set_FlashCount(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x7fu32) << 0)) | ((((value & 0x7fu32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsBlushing(&self) -> u32 {
        (((self.Bits_FlashCount >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlushing(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

}

impl DoorClass {
    #[inline]
    pub fn get_IsToRedraw(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRedraw(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl DoorClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        StageClass::construct_1(&raw mut (*this).Control, x);
        (&raw mut (*this).Stages).write(0_u8);
        (&raw mut (*this).State).write(0_u32);
        (*this).set_IsToRedraw(0_u32);
    }
    pub unsafe fn Time_To_Redraw(this: *mut Self) -> bool {
        return (((*this).get_IsToRedraw() as i32) != (0));
    }
    pub unsafe fn Clear_Redraw_Flag(this: *mut Self) {
        (*this).set_IsToRedraw( 0_u32);
    }
    pub unsafe fn Is_Door_Open(this: *const Self) -> bool {
        return (((*this).State as i32) == (anon_55_IS_OPEN as i32));
    }
    pub unsafe fn Is_Door_Closed(this: *const Self) -> bool {
        return (((*this).State as i32) == (anon_55_IS_CLOSED as i32));
    }
    pub unsafe fn Is_Door_Opening(this: *const Self) -> bool {
        return (((*this).State as i32) == (anon_55_IS_OPENING as i32));
    }
    pub unsafe fn Is_Door_Closing(this: *const Self) -> bool {
        return (((*this).State as i32) == (anon_55_IS_CLOSING as i32));
    }
}
impl Default for DoorClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DoorClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RadioClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub StoredType: *const ObjectTypeClass,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u32,
    pub Bits_IsFalling: u32,
    pub Riser: i32,
    pub Height: i32,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Stage: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
    pub Rate: i32,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer_MissionClass: CDTimerClass_FrameTimerClass_,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 20],
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_55,
    pub Bits_IsToRedraw: u32,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
}
impl RadioClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl RadioClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFalling(&self) -> u32 {
        (((self.Bits_IsFalling >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFalling(&mut self, value: u32) {
        self.Bits_IsFalling = (self.Bits_IsFalling & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl RadioClass {
    #[inline]
    pub fn get_FlashCount(&self) -> u32 {
        (((self.Bits_FlashCount >> 0) & 0x7fu32) as u32)
    }

    #[inline]
    pub fn set_FlashCount(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x7fu32) << 0)) | ((((value & 0x7fu32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsBlushing(&self) -> u32 {
        (((self.Bits_FlashCount >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlushing(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

}

impl RadioClass {
    #[inline]
    pub fn get_IsToRedraw(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRedraw(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl RadioClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).LastMessage).write(((0) as RadioMessageType));
        (&raw mut (*this).Radio).write(std::ptr::null_mut());
    }
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        (&raw mut (*this).LastMessage).write(0_u8);
        (&raw mut (*this).Radio).write(std::ptr::null_mut());
    }
    pub unsafe fn In_Radio_Contact(this: *const Self) -> bool {
        return (!(((*this).Radio).is_null()));
    }
    pub unsafe fn Radio_Off(this: *mut Self) {
        (*this).Radio = std::ptr::null_mut();
    }
    pub unsafe fn Contact_With_Whom(this: *const Self) -> *mut TechnoClass {
        return ((*this).Radio as *mut TechnoClass);
    }
}
impl Default for RadioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RadioClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AbstractTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).ID).write(0);
        (&raw mut (*this).IniName).write([(0 as c_char); 24]);
        (&raw mut (*this).FullName).write(0);
    }
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).RTTI);
    }
    pub unsafe fn Name(this: *const Self) -> *const c_char {
        return ((*this).IniName).as_ptr();
    }
    pub unsafe fn Set_Name(this: *const Self, mut buf: *const c_char) {
        (unsafe {
            let ___dest: *mut c_char = ((*this).IniName.as_ptr() as *mut c_char);
            let ___n: usize = ::std::mem::size_of::<[c_char; 24]>();
            cnc_strncpy(___dest, buf, ___n)
        });
        (*(&raw const (*this).IniName
            [((::std::mem::size_of::<[c_char; 24]>() as usize).wrapping_sub(1_usize))])
            .cast_mut()) = ('\0' as c_char);
    }
}
impl Default for AbstractTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AbstractTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub RTTI_ObjectTypeClass: RTTIType,
    pub ID_ObjectTypeClass: i32,
    pub IniName_ObjectTypeClass: [c_char; 24],
    pub FullName_ObjectTypeClass: i32,
    pub Bits_IsCrushable: u32,
    pub GraphicName: [c_char; 16],
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub DimensionData: *mut c_void,
    pub RadarIcon: *const c_void,
}
impl ObjectTypeClass {
    #[inline]
    pub fn get_IsCrushable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrushable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsStealthy(&self) -> u32 {
        (((self.Bits_IsCrushable >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStealthy(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsSelectable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelectable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLegalTarget(&self) -> u32 {
        (((self.Bits_IsCrushable >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLegalTarget(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsInsignificant(&self) -> u32 {
        (((self.Bits_IsCrushable >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInsignificant(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsImmune(&self) -> u32 {
        (((self.Bits_IsCrushable >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsImmune(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsFlammable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlammable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsSentient(&self) -> u32 {
        (((self.Bits_IsCrushable >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSentient(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsFootprint(&self) -> u32 {
        (((self.Bits_IsCrushable >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFootprint(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

}

impl ObjectTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        (*this).set_IsCrushable(0_u32);
        (*this).set_IsStealthy(0_u32);
        (*this).set_IsSelectable(0_u32);
        (*this).set_IsLegalTarget(0_u32);
        (*this).set_IsInsignificant(0_u32);
        (*this).set_IsImmune(0_u32);
        (*this).set_IsFlammable(0_u32);
        (*this).set_IsSentient(0_u32);
        (*this).set_IsFootprint(0_u32);
        (&raw mut (*this).GraphicName).write([(0 as c_char); 16]);
        (&raw mut (*this).Armor).write(0_u8);
        (&raw mut (*this).MaxStrength).write(0_u16);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).DimensionData).write(std::ptr::null_mut());
        (&raw mut (*this).RadarIcon).write(std::ptr::null());
    }
    pub unsafe fn Is_Foot(this: *const Self) -> bool {
        return ((((((*this).RTTI as i32) == (RTTIType_RTTI_INFANTRYTYPE as i32))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_UNITTYPE as i32)))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_VESSELTYPE as i32)))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_AIRCRAFTTYPE as i32)));
    }
    pub unsafe fn Graphic_Name(this: *const Self) -> *const c_char {
        if (((*this).GraphicName[(0) as usize] as i32) != (('\0' as c_char) as i32)) {
            return ((*this).GraphicName).as_ptr();
        }
        return (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub RTTI_ObjectTypeClass: RTTIType,
    pub ID_ObjectTypeClass: i32,
    pub IniName_ObjectTypeClass: [c_char; 24],
    pub FullName_ObjectTypeClass: i32,
    pub Bits_IsCrushable: u32,
    pub GraphicName: [c_char; 16],
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub DimensionData: *mut c_void,
    pub RadarIcon: *const c_void,
    pub Remap: RemapType,
    pub Bits_IsDoubleOwned: u32,
    pub MZone: MZoneType,
    pub ThreatRange: u16,
    pub MaxPassengers: i32,
    pub SightRange: i32,
    pub Cost: i32,
    pub Level: u32,
    pub Prerequisite: i32,
    pub Risk: i32,
    pub Reward: i32,
    pub MaxSpeed: MPHType,
    pub Speed: SpeedType,
    pub MaxAmmo: i32,
    pub Ownable: i32,
    pub CameoData: *const c_void,
    pub Rotation: i32,
    pub ROT: i32,
    pub PrimaryWeapon: *const WeaponTypeClass,
    pub SecondaryWeapon: *const WeaponTypeClass,
    pub HorizontalOffset: i32,
    pub VerticalOffset: i32,
    pub PrimaryOffset: i32,
    pub PrimaryLateral: i32,
    pub SecondaryOffset: i32,
    pub SecondaryLateral: i32,
    pub Points: i32,
    pub Scenario: u8,
}
impl TechnoTypeClass {
    #[inline]
    pub fn get_IsCrushable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrushable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsStealthy(&self) -> u32 {
        (((self.Bits_IsCrushable >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStealthy(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsSelectable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelectable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLegalTarget(&self) -> u32 {
        (((self.Bits_IsCrushable >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLegalTarget(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsInsignificant(&self) -> u32 {
        (((self.Bits_IsCrushable >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInsignificant(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsImmune(&self) -> u32 {
        (((self.Bits_IsCrushable >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsImmune(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsFlammable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlammable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsSentient(&self) -> u32 {
        (((self.Bits_IsCrushable >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSentient(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsFootprint(&self) -> u32 {
        (((self.Bits_IsCrushable >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFootprint(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

}

impl TechnoTypeClass {
    #[inline]
    pub fn get_IsDoubleOwned(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDoubleOwned(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsInvisible(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInvisible(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsScanner(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScanner(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsNominal(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNominal(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsTheater(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTheater(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTurretEquipped(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretEquipped(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsRepairable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsCrew(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrew(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsRemappable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRemappable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsSelfHealing(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelfHealing(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsExploding(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsExploding(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

    #[inline]
    pub fn get_IsTwoShooter(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 13) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTwoShooter(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 13)) | ((((value & 0x1u32) as u32)) << 13);
    }

    #[inline]
    pub fn get_IsBuildable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 14) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBuildable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 14)) | ((((value & 0x1u32) as u32)) << 14);
    }

    #[inline]
    pub fn get_IsTransporter(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 15) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTransporter(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 15)) | ((((value & 0x1u32) as u32)) << 15);
    }

}

impl TechnoTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        (&raw mut (*this).Remap).write(0_u8);
        (*this).set_IsDoubleOwned(0_u32);
        (*this).set_IsInvisible(0_u32);
        (*this).set_IsLeader(0_u32);
        (*this).set_IsScanner(0_u32);
        (*this).set_IsNominal(0_u32);
        (*this).set_IsTheater(0_u32);
        (*this).set_IsTurretEquipped(0_u32);
        (*this).set_IsRepairable(0_u32);
        (*this).set_IsCrew(0_u32);
        (*this).set_IsRemappable(0_u32);
        (*this).set_IsCloakable(0_u32);
        (*this).set_IsSelfHealing(0_u32);
        (*this).set_IsExploding(0_u32);
        (*this).set_IsTwoShooter(0_u32);
        (*this).set_IsBuildable(0_u32);
        (*this).set_IsTransporter(0_u32);
        (&raw mut (*this).MZone).write(0_u8);
        (&raw mut (*this).ThreatRange).write(0_u16);
        (&raw mut (*this).MaxPassengers).write(0_i32);
        (&raw mut (*this).SightRange).write(0_i32);
        (&raw mut (*this).Cost).write(0_i32);
        (&raw mut (*this).Level).write(0_u32);
        (&raw mut (*this).Prerequisite).write(0_i32);
        (&raw mut (*this).Risk).write(0_i32);
        (&raw mut (*this).Reward).write(0_i32);
        (&raw mut (*this).MaxSpeed).write(0_u8);
        (&raw mut (*this).Speed).write((0 as c_char));
        (&raw mut (*this).MaxAmmo).write(0_i32);
        (&raw mut (*this).Ownable).write(0_i32);
        (&raw mut (*this).CameoData).write(std::ptr::null());
        (&raw mut (*this).Rotation).write(0_i32);
        (&raw mut (*this).ROT).write(0_i32);
        (&raw mut (*this).PrimaryWeapon).write(std::ptr::null());
        (&raw mut (*this).SecondaryWeapon).write(std::ptr::null());
        (&raw mut (*this).HorizontalOffset).write(0_i32);
        (&raw mut (*this).VerticalOffset).write(0_i32);
        (&raw mut (*this).PrimaryOffset).write(0_i32);
        (&raw mut (*this).PrimaryLateral).write(0_i32);
        (&raw mut (*this).SecondaryOffset).write(0_i32);
        (&raw mut (*this).SecondaryLateral).write(0_i32);
        (&raw mut (*this).Points).write(0_i32);
        (&raw mut (*this).Scenario).write(0_u8);
    }
    pub unsafe fn Max_Passengers(this: *const Self) -> i32 {
        return ((*this).MaxPassengers);
    }
}
impl Default for TechnoTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub RTTI_ObjectTypeClass: RTTIType,
    pub ID_ObjectTypeClass: i32,
    pub IniName_ObjectTypeClass: [c_char; 24],
    pub FullName_ObjectTypeClass: i32,
    pub Bits_IsCrushable: u32,
    pub GraphicName: [c_char; 16],
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub DimensionData: *mut c_void,
    pub RadarIcon: *const c_void,
    pub Remap: RemapType,
    pub Bits_IsDoubleOwned: u32,
    pub MZone: MZoneType,
    pub ThreatRange: u16,
    pub MaxPassengers: i32,
    pub SightRange: i32,
    pub Cost: i32,
    pub Level: u32,
    pub Prerequisite: i32,
    pub Risk: i32,
    pub Reward: i32,
    pub MaxSpeed: MPHType,
    pub Speed: SpeedType,
    pub MaxAmmo: i32,
    pub Ownable: i32,
    pub CameoData: *const c_void,
    pub Rotation: i32,
    pub ROT: i32,
    pub PrimaryWeapon: *const WeaponTypeClass,
    pub SecondaryWeapon: *const WeaponTypeClass,
    pub HorizontalOffset: i32,
    pub VerticalOffset: i32,
    pub PrimaryOffset: i32,
    pub PrimaryLateral: i32,
    pub SecondaryOffset: i32,
    pub SecondaryLateral: i32,
    pub Points: i32,
    pub Scenario: u8,
    pub Bits_IsBibbed: u32,
    pub ToBuild: RTTIType,
    pub ExitPoint: u32,
    pub ExitList: *const i16,
    pub Type: StructType,
    pub CanEnter: u32,
    pub StartFace: DirType,
    pub Capacity: u32,
    pub Power: i32,
    pub Drain: i32,
    pub Size: BSizeType,
    pub Anims: [AnimControlType; 6],
    pub OccupyList: *const i16,
    pub OverlapList: *const i16,
    pub BuildupData: *const c_void,
}
impl BuildingTypeClass {
    #[inline]
    pub fn get_IsCrushable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrushable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsStealthy(&self) -> u32 {
        (((self.Bits_IsCrushable >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStealthy(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsSelectable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelectable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLegalTarget(&self) -> u32 {
        (((self.Bits_IsCrushable >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLegalTarget(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsInsignificant(&self) -> u32 {
        (((self.Bits_IsCrushable >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInsignificant(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsImmune(&self) -> u32 {
        (((self.Bits_IsCrushable >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsImmune(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsFlammable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlammable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsSentient(&self) -> u32 {
        (((self.Bits_IsCrushable >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSentient(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsFootprint(&self) -> u32 {
        (((self.Bits_IsCrushable >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFootprint(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

}

impl BuildingTypeClass {
    #[inline]
    pub fn get_IsDoubleOwned(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDoubleOwned(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsInvisible(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInvisible(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsScanner(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScanner(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsNominal(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNominal(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsTheater(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTheater(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTurretEquipped(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretEquipped(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsRepairable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsCrew(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrew(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsRemappable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRemappable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsSelfHealing(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelfHealing(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsExploding(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsExploding(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

    #[inline]
    pub fn get_IsTwoShooter(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 13) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTwoShooter(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 13)) | ((((value & 0x1u32) as u32)) << 13);
    }

    #[inline]
    pub fn get_IsBuildable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 14) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBuildable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 14)) | ((((value & 0x1u32) as u32)) << 14);
    }

    #[inline]
    pub fn get_IsTransporter(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 15) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTransporter(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 15)) | ((((value & 0x1u32) as u32)) << 15);
    }

}

impl BuildingTypeClass {
    #[inline]
    pub fn get_IsBibbed(&self) -> u32 {
        (((self.Bits_IsBibbed >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBibbed(&mut self, value: u32) {
        self.Bits_IsBibbed = (self.Bits_IsBibbed & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsFake(&self) -> u32 {
        (((self.Bits_IsBibbed >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFake(&mut self, value: u32) {
        self.Bits_IsBibbed = (self.Bits_IsBibbed & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsWall(&self) -> u32 {
        (((self.Bits_IsBibbed >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsWall(&mut self, value: u32) {
        self.Bits_IsBibbed = (self.Bits_IsBibbed & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsFactory(&self) -> u32 {
        (((self.Bits_IsBibbed >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFactory(&mut self, value: u32) {
        self.Bits_IsBibbed = (self.Bits_IsBibbed & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSimpleDamage(&self) -> u32 {
        (((self.Bits_IsBibbed >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSimpleDamage(&mut self, value: u32) {
        self.Bits_IsBibbed = (self.Bits_IsBibbed & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsSturdy(&self) -> u32 {
        (((self.Bits_IsBibbed >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSturdy(&mut self, value: u32) {
        self.Bits_IsBibbed = (self.Bits_IsBibbed & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsCaptureable(&self) -> u32 {
        (((self.Bits_IsBibbed >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCaptureable(&mut self, value: u32) {
        self.Bits_IsBibbed = (self.Bits_IsBibbed & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsRegulated(&self) -> u32 {
        (((self.Bits_IsBibbed >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRegulated(&mut self, value: u32) {
        self.Bits_IsBibbed = (self.Bits_IsBibbed & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsUnsellable(&self) -> u32 {
        (((self.Bits_IsBibbed >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnsellable(&mut self, value: u32) {
        self.Bits_IsBibbed = (self.Bits_IsBibbed & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub RTTI_ObjectTypeClass: RTTIType,
    pub ID_ObjectTypeClass: i32,
    pub IniName_ObjectTypeClass: [c_char; 24],
    pub FullName_ObjectTypeClass: i32,
    pub Bits_IsCrushable: u32,
    pub GraphicName: [c_char; 16],
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub DimensionData: *mut c_void,
    pub RadarIcon: *const c_void,
    pub Remap: RemapType,
    pub Bits_IsDoubleOwned: u32,
    pub MZone: MZoneType,
    pub ThreatRange: u16,
    pub MaxPassengers: i32,
    pub SightRange: i32,
    pub Cost: i32,
    pub Level: u32,
    pub Prerequisite: i32,
    pub Risk: i32,
    pub Reward: i32,
    pub MaxSpeed: MPHType,
    pub Speed: SpeedType,
    pub MaxAmmo: i32,
    pub Ownable: i32,
    pub CameoData: *const c_void,
    pub Rotation: i32,
    pub ROT: i32,
    pub PrimaryWeapon: *const WeaponTypeClass,
    pub SecondaryWeapon: *const WeaponTypeClass,
    pub HorizontalOffset: i32,
    pub VerticalOffset: i32,
    pub PrimaryOffset: i32,
    pub PrimaryLateral: i32,
    pub SecondaryOffset: i32,
    pub SecondaryLateral: i32,
    pub Points: i32,
    pub Scenario: u8,
    pub Bits_IsCrateGoodie: u32,
    pub Type: UnitType,
    pub Speed_UnitTypeClass: SpeedType,
    pub ROT_UnitTypeClass: u8,
    pub TurretOffset: i8,
    pub Mission: MissionType,
    pub Explosion: AnimType,
    pub MaxSize: i32,
}
impl UnitTypeClass {
    #[inline]
    pub fn get_IsCrushable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrushable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsStealthy(&self) -> u32 {
        (((self.Bits_IsCrushable >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStealthy(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsSelectable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelectable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLegalTarget(&self) -> u32 {
        (((self.Bits_IsCrushable >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLegalTarget(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsInsignificant(&self) -> u32 {
        (((self.Bits_IsCrushable >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInsignificant(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsImmune(&self) -> u32 {
        (((self.Bits_IsCrushable >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsImmune(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsFlammable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlammable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsSentient(&self) -> u32 {
        (((self.Bits_IsCrushable >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSentient(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsFootprint(&self) -> u32 {
        (((self.Bits_IsCrushable >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFootprint(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

}

impl UnitTypeClass {
    #[inline]
    pub fn get_IsDoubleOwned(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDoubleOwned(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsInvisible(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInvisible(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsScanner(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScanner(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsNominal(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNominal(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsTheater(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTheater(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTurretEquipped(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretEquipped(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsRepairable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsCrew(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrew(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsRemappable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRemappable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }



    #[inline]
    pub fn get_IsSelfHealing(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelfHealing(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsExploding(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsExploding(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

    #[inline]
    pub fn get_IsTwoShooter(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 13) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTwoShooter(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 13)) | ((((value & 0x1u32) as u32)) << 13);
    }

    #[inline]
    pub fn get_IsBuildable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 14) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBuildable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 14)) | ((((value & 0x1u32) as u32)) << 14);
    }

    #[inline]
    pub fn get_IsTransporter(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 15) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTransporter(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 15)) | ((((value & 0x1u32) as u32)) << 15);
    }

}

impl UnitTypeClass {
    #[inline]
    pub fn get_IsCrateGoodie(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrateGoodie(&mut self, value: u32) {
        self.Bits_IsCrateGoodie = (self.Bits_IsCrateGoodie & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsPieceOfEight(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPieceOfEight(&mut self, value: u32) {
        self.Bits_IsCrateGoodie = (self.Bits_IsCrateGoodie & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsCrusher(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrusher(&mut self, value: u32) {
        self.Bits_IsCrateGoodie = (self.Bits_IsCrateGoodie & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsToHarvest(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToHarvest(&mut self, value: u32) {
        self.Bits_IsCrateGoodie = (self.Bits_IsCrateGoodie & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsChunkyShape(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsChunkyShape(&mut self, value: u32) {
        self.Bits_IsCrateGoodie = (self.Bits_IsCrateGoodie & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsRadarEquipped(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRadarEquipped(&mut self, value: u32) {
        self.Bits_IsCrateGoodie = (self.Bits_IsCrateGoodie & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsFireAnim(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFireAnim(&mut self, value: u32) {
        self.Bits_IsCrateGoodie = (self.Bits_IsCrateGoodie & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsLockTurret(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLockTurret(&mut self, value: u32) {
        self.Bits_IsCrateGoodie = (self.Bits_IsCrateGoodie & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsTracked(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTracked(&mut self, value: u32) {
        self.Bits_IsCrateGoodie = (self.Bits_IsCrateGoodie & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsGigundo(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsGigundo(&mut self, value: u32) {
        self.Bits_IsCrateGoodie = (self.Bits_IsCrateGoodie & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsCrateGoodie = (self.Bits_IsCrateGoodie & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsAnimating(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimating(&mut self, value: u32) {
        self.Bits_IsCrateGoodie = (self.Bits_IsCrateGoodie & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

}

pub type PipEnum = u8;
pub const PipEnum_PIP_EMPTY: PipEnum = 0;
pub const PipEnum_PIP_FULL: PipEnum = 1;
pub const PipEnum_PIP_COMMANDO: PipEnum = 2;
pub const PipEnum_PIP_ENGINEER: PipEnum = 3;
pub const PipEnum_PIP_MEDIC: PipEnum = 4;
pub const PipEnum_PIP_PRIMARY: PipEnum = 5;
pub const PipEnum_PIP_PRI: PipEnum = 6;
pub const PipEnum_PIP_NUMBERS: PipEnum = 7;
pub const PipEnum_PIP_LETTERF: PipEnum = 8;
pub const PipEnum_PIP_DECOY: PipEnum = 9;
pub const PipEnum_PIP_COUNT: PipEnum = 10;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct InfantryTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub RTTI_ObjectTypeClass: RTTIType,
    pub ID_ObjectTypeClass: i32,
    pub IniName_ObjectTypeClass: [c_char; 24],
    pub FullName_ObjectTypeClass: i32,
    pub Bits_IsCrushable: u32,
    pub GraphicName: [c_char; 16],
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub DimensionData: *mut c_void,
    pub RadarIcon: *const c_void,
    pub Remap: RemapType,
    pub Bits_IsDoubleOwned: u32,
    pub MZone: MZoneType,
    pub ThreatRange: u16,
    pub MaxPassengers: i32,
    pub SightRange: i32,
    pub Cost: i32,
    pub Level: u32,
    pub Prerequisite: i32,
    pub Risk: i32,
    pub Reward: i32,
    pub MaxSpeed: MPHType,
    pub Speed: SpeedType,
    pub MaxAmmo: i32,
    pub Ownable: i32,
    pub CameoData: *const c_void,
    pub Rotation: i32,
    pub ROT: i32,
    pub PrimaryWeapon: *const WeaponTypeClass,
    pub SecondaryWeapon: *const WeaponTypeClass,
    pub HorizontalOffset: i32,
    pub VerticalOffset: i32,
    pub PrimaryOffset: i32,
    pub PrimaryLateral: i32,
    pub SecondaryOffset: i32,
    pub SecondaryLateral: i32,
    pub Points: i32,
    pub Scenario: u8,
    pub Bits_IsFemale: u32,
    pub OverrideRemap: *const c_void,
    pub Pip: PipEnum,
    pub Bits_IsEngineer: u32,
    pub Type: InfantryType,
    pub DoControls: [DoInfoStruct; 34],
    pub FireLaunch: c_char,
    pub ProneLaunch: c_char,
}
impl InfantryTypeClass {
    #[inline]
    pub fn get_IsCrushable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrushable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsStealthy(&self) -> u32 {
        (((self.Bits_IsCrushable >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStealthy(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsSelectable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelectable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLegalTarget(&self) -> u32 {
        (((self.Bits_IsCrushable >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLegalTarget(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsInsignificant(&self) -> u32 {
        (((self.Bits_IsCrushable >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInsignificant(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsImmune(&self) -> u32 {
        (((self.Bits_IsCrushable >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsImmune(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsFlammable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlammable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsSentient(&self) -> u32 {
        (((self.Bits_IsCrushable >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSentient(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsFootprint(&self) -> u32 {
        (((self.Bits_IsCrushable >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFootprint(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

}

impl InfantryTypeClass {
    #[inline]
    pub fn get_IsDoubleOwned(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDoubleOwned(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsInvisible(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInvisible(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsScanner(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScanner(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsNominal(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNominal(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsTheater(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTheater(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTurretEquipped(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretEquipped(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsRepairable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsCrew(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrew(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsRemappable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRemappable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsSelfHealing(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelfHealing(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsExploding(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsExploding(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

    #[inline]
    pub fn get_IsTwoShooter(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 13) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTwoShooter(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 13)) | ((((value & 0x1u32) as u32)) << 13);
    }

    #[inline]
    pub fn get_IsBuildable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 14) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBuildable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 14)) | ((((value & 0x1u32) as u32)) << 14);
    }

    #[inline]
    pub fn get_IsTransporter(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 15) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTransporter(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 15)) | ((((value & 0x1u32) as u32)) << 15);
    }

}

impl InfantryTypeClass {
    #[inline]
    pub fn get_IsFemale(&self) -> u32 {
        (((self.Bits_IsFemale >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFemale(&mut self, value: u32) {
        self.Bits_IsFemale = (self.Bits_IsFemale & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsCrawling(&self) -> u32 {
        (((self.Bits_IsFemale >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrawling(&mut self, value: u32) {
        self.Bits_IsFemale = (self.Bits_IsFemale & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsCapture(&self) -> u32 {
        (((self.Bits_IsFemale >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCapture(&mut self, value: u32) {
        self.Bits_IsFemale = (self.Bits_IsFemale & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsFraidyCat(&self) -> u32 {
        (((self.Bits_IsFemale >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFraidyCat(&mut self, value: u32) {
        self.Bits_IsFemale = (self.Bits_IsFemale & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsCivilian(&self) -> u32 {
        (((self.Bits_IsFemale >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCivilian(&mut self, value: u32) {
        self.Bits_IsFemale = (self.Bits_IsFemale & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsAvoidingTiberium(&self) -> u32 {
        (((self.Bits_IsFemale >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAvoidingTiberium(&mut self, value: u32) {
        self.Bits_IsFemale = (self.Bits_IsFemale & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsDog(&self) -> u32 {
        (((self.Bits_IsFemale >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDog(&mut self, value: u32) {
        self.Bits_IsFemale = (self.Bits_IsFemale & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsBomber(&self) -> u32 {
        (((self.Bits_IsFemale >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBomber(&mut self, value: u32) {
        self.Bits_IsFemale = (self.Bits_IsFemale & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsRemapOverride(&self) -> u32 {
        (((self.Bits_IsFemale >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRemapOverride(&mut self, value: u32) {
        self.Bits_IsFemale = (self.Bits_IsFemale & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsEngineer(&self) -> u32 {
        (((self.Bits_IsEngineer >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsEngineer(&mut self, value: u32) {
        self.Bits_IsEngineer = (self.Bits_IsEngineer & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl Default for InfantryTypeClass {
    fn default() -> Self { unsafe { std::mem::zeroed() } }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub RTTI_ObjectTypeClass: RTTIType,
    pub ID_ObjectTypeClass: i32,
    pub IniName_ObjectTypeClass: [c_char; 24],
    pub FullName_ObjectTypeClass: i32,
    pub Bits_IsCrushable: u32,
    pub GraphicName: [c_char; 16],
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub DimensionData: *mut c_void,
    pub RadarIcon: *const c_void,
    pub Remap: RemapType,
    pub Bits_IsDoubleOwned: u32,
    pub MZone: MZoneType,
    pub ThreatRange: u16,
    pub MaxPassengers: i32,
    pub SightRange: i32,
    pub Cost: i32,
    pub Level: u32,
    pub Prerequisite: i32,
    pub Risk: i32,
    pub Reward: i32,
    pub MaxSpeed: MPHType,
    pub Speed: SpeedType,
    pub MaxAmmo: i32,
    pub Ownable: i32,
    pub CameoData: *const c_void,
    pub Rotation: i32,
    pub ROT: i32,
    pub PrimaryWeapon: *const WeaponTypeClass,
    pub SecondaryWeapon: *const WeaponTypeClass,
    pub HorizontalOffset: i32,
    pub VerticalOffset: i32,
    pub PrimaryOffset: i32,
    pub PrimaryLateral: i32,
    pub SecondaryOffset: i32,
    pub SecondaryLateral: i32,
    pub Points: i32,
    pub Scenario: u8,
    pub Bits_IsFixedWing: u32,
    pub Type: AircraftType,
    pub ROT_AircraftTypeClass: u8,
    pub Mission: MissionType,
}
impl AircraftTypeClass {
    #[inline]
    pub fn get_IsCrushable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrushable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsStealthy(&self) -> u32 {
        (((self.Bits_IsCrushable >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStealthy(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsSelectable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelectable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLegalTarget(&self) -> u32 {
        (((self.Bits_IsCrushable >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLegalTarget(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsInsignificant(&self) -> u32 {
        (((self.Bits_IsCrushable >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInsignificant(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsImmune(&self) -> u32 {
        (((self.Bits_IsCrushable >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsImmune(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsFlammable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlammable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsSentient(&self) -> u32 {
        (((self.Bits_IsCrushable >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSentient(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsFootprint(&self) -> u32 {
        (((self.Bits_IsCrushable >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFootprint(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

}

impl AircraftTypeClass {
    #[inline]
    pub fn get_IsDoubleOwned(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDoubleOwned(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsInvisible(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInvisible(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsScanner(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScanner(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsNominal(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNominal(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsTheater(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTheater(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTurretEquipped(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretEquipped(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsRepairable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsCrew(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrew(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsRemappable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRemappable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsSelfHealing(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelfHealing(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsExploding(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsExploding(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

    #[inline]
    pub fn get_IsTwoShooter(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 13) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTwoShooter(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 13)) | ((((value & 0x1u32) as u32)) << 13);
    }

    #[inline]
    pub fn get_IsBuildable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 14) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBuildable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 14)) | ((((value & 0x1u32) as u32)) << 14);
    }

    #[inline]
    pub fn get_IsTransporter(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 15) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTransporter(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 15)) | ((((value & 0x1u32) as u32)) << 15);
    }

}

impl AircraftTypeClass {
    #[inline]
    pub fn get_IsFixedWing(&self) -> u32 {
        (((self.Bits_IsFixedWing >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFixedWing(&mut self, value: u32) {
        self.Bits_IsFixedWing = (self.Bits_IsFixedWing & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsLandable(&self) -> u32 {
        (((self.Bits_IsFixedWing >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLandable(&mut self, value: u32) {
        self.Bits_IsFixedWing = (self.Bits_IsFixedWing & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsRotorEquipped(&self) -> u32 {
        (((self.Bits_IsFixedWing >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotorEquipped(&mut self, value: u32) {
        self.Bits_IsFixedWing = (self.Bits_IsFixedWing & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsRotorCustom(&self) -> u32 {
        (((self.Bits_IsFixedWing >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotorCustom(&mut self, value: u32) {
        self.Bits_IsFixedWing = (self.Bits_IsFixedWing & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct VesselTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub RTTI_ObjectTypeClass: RTTIType,
    pub ID_ObjectTypeClass: i32,
    pub IniName_ObjectTypeClass: [c_char; 24],
    pub FullName_ObjectTypeClass: i32,
    pub Bits_IsCrushable: u32,
    pub GraphicName: [c_char; 16],
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub DimensionData: *mut c_void,
    pub RadarIcon: *const c_void,
    pub Remap: RemapType,
    pub Bits_IsDoubleOwned: u32,
    pub MZone: MZoneType,
    pub ThreatRange: u16,
    pub MaxPassengers: i32,
    pub SightRange: i32,
    pub Cost: i32,
    pub Level: u32,
    pub Prerequisite: i32,
    pub Risk: i32,
    pub Reward: i32,
    pub MaxSpeed: MPHType,
    pub Speed: SpeedType,
    pub MaxAmmo: i32,
    pub Ownable: i32,
    pub CameoData: *const c_void,
    pub Rotation: i32,
    pub ROT: i32,
    pub PrimaryWeapon: *const WeaponTypeClass,
    pub SecondaryWeapon: *const WeaponTypeClass,
    pub HorizontalOffset: i32,
    pub VerticalOffset: i32,
    pub PrimaryOffset: i32,
    pub PrimaryLateral: i32,
    pub SecondaryOffset: i32,
    pub SecondaryLateral: i32,
    pub Points: i32,
    pub Scenario: u8,
    pub Type: VesselType,
    pub Bits_IsSub: u32,
}
impl VesselTypeClass {
    #[inline]
    pub fn get_IsCrushable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrushable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsStealthy(&self) -> u32 {
        (((self.Bits_IsCrushable >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStealthy(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsSelectable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelectable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLegalTarget(&self) -> u32 {
        (((self.Bits_IsCrushable >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLegalTarget(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsInsignificant(&self) -> u32 {
        (((self.Bits_IsCrushable >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInsignificant(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsImmune(&self) -> u32 {
        (((self.Bits_IsCrushable >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsImmune(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsFlammable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlammable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsSentient(&self) -> u32 {
        (((self.Bits_IsCrushable >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSentient(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsFootprint(&self) -> u32 {
        (((self.Bits_IsCrushable >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFootprint(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

}

impl VesselTypeClass {
    #[inline]
    pub fn get_IsDoubleOwned(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDoubleOwned(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsInvisible(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInvisible(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsScanner(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScanner(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsNominal(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNominal(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsTheater(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTheater(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTurretEquipped(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretEquipped(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsRepairable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsCrew(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrew(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsRemappable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRemappable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsSelfHealing(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelfHealing(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsExploding(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsExploding(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

    #[inline]
    pub fn get_IsTwoShooter(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 13) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTwoShooter(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 13)) | ((((value & 0x1u32) as u32)) << 13);
    }

    #[inline]
    pub fn get_IsBuildable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 14) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBuildable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 14)) | ((((value & 0x1u32) as u32)) << 14);
    }

    #[inline]
    pub fn get_IsTransporter(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 15) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTransporter(&mut self, value: u32) {
        self.Bits_IsDoubleOwned = (self.Bits_IsDoubleOwned & !((0x1u32) << 15)) | ((((value & 0x1u32) as u32)) << 15);
    }

}

impl VesselTypeClass {
    #[inline]
    pub fn get_IsSub(&self) -> u32 {
        (((self.Bits_IsSub >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSub(&mut self, value: u32) {
        self.Bits_IsSub = (self.Bits_IsSub & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

pub unsafe fn Mem_Copy_63(
    mut dst: *mut c_void,
    mut src: *const c_void,
    mut n: u32,
) {
    {
        let mut __tmp_29 = { (n as usize) };
        if __tmp_29 != 0 {
            ::std::ptr::copy_nonoverlapping(src, dst, __tmp_29)
        }
        dst
    };
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct PathType {
    pub Start: i16,
    pub Cost: i32,
    pub Length: i32,
    pub Command: *mut FacingType,
    pub Overlap: *mut u32,
    pub LastOverlap: i16,
    pub LastFixup: i16,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AdjacentCell_64_SyncCell<T>(T);
impl<T> std::ops::Deref for AdjacentCell_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AdjacentCell_64_SyncCell<T> {}
unsafe impl<T> Send for AdjacentCell_64_SyncCell<T> {}

unsafe fn __static_init_AdjacentCell_64() -> AdjacentCell_64_SyncCell<[i16; 8]> {
    AdjacentCell_64_SyncCell(unsafe {
        [
            (-((1) << (6)) as i16),
            (-(((1) << (6)) - (1)) as i16),
            1_i16,
            ((((1) << (6)) + (1)) as i16),
            (((1) << (6)) as i16),
            ((((1) << (6)) - (1)) as i16),
            (-1_i32 as i16),
            (-(((1) << (6)) + (1)) as i16),
        ]

    })
}

/// The static, initialised exactly once.
pub static AdjacentCell_64: std::sync::OnceLock<AdjacentCell_64_SyncCell<[i16; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCell_64_get() -> &'static [i16; 8] {
    &AdjacentCell_64.get_or_init(|| unsafe { __static_init_AdjacentCell_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCell_64_get_mut() -> &'static mut [i16; 8] {
    let cell = AdjacentCell_64.get_or_init(|| unsafe { __static_init_AdjacentCell_64() });
    &mut (*(cell as *const AdjacentCell_64_SyncCell<[i16; 8]> as *mut AdjacentCell_64_SyncCell<[i16; 8]>)).0
}
pub unsafe fn Coord_Add_65(mut coord1: u32, mut coord2: u32) -> u32 {
    let mut lo: u32 = (((((((coord1) & (65535_u32)) as i16) as i32)
        + ((((coord2) & (65535_u32)) as i16) as i32)) as u16) as u32);
    let mut hi: u32 = ((((((((coord1) >> (16)) & (65535_u32)) as i16) as i32)
        + (((((coord2) >> (16)) & (65535_u32)) as i16) as i32)) as u16)
        as u32);
    return ((((hi) << (16)) | (lo)) as u32);
}
pub unsafe fn Adjacent_Cell_66(mut cell: i16, mut dir: FacingType) -> i16 {
    return (((cell as i32)
        + ((*AdjacentCell_64_get_mut())[(dir) as usize]
            as i32)) as i16);
}
pub unsafe fn Desired_Facing256_67(
    mut srcx: i32,
    mut srcy: i32,
    mut dstx: i32,
    mut dsty: i32,
) -> DirType {
    let mut composite: i32 = 0;
    let mut xdiff: i32 = ((dstx) - (srcx));
    if ((xdiff) < (0)) {
        composite |= 192;
        xdiff = -xdiff;
    }
    let mut ydiff: i32 = ((srcy) - (dsty));
    if ((ydiff) < (0)) {
        composite ^= 64;
        ydiff = -ydiff;
    }
    if ((xdiff) == (0)) && ((ydiff) == (0)) {
        return ((255) as DirType);
    }
    let mut bigger: u32 = 0_u32;
    let mut smaller: u32 = 0_u32;
    if ((xdiff) < (ydiff)) {
        smaller = (xdiff as u32);
        bigger = (ydiff as u32);
    } else {
        smaller = (ydiff as u32);
        bigger = (xdiff as u32);
    }
    let mut frac: i32 = ((((smaller).wrapping_mul((32_u32 as u32))).wrapping_div(bigger)) as i32);
    let mut adder: i32 = ((composite) & (64));
    if ((xdiff) > (ydiff)) {
        adder ^= 64;
    }
    if (adder != 0) {
        frac = (((adder) - (frac)) - (1));
    }
    composite += frac;
    return (((composite) & (255)) as DirType);
}
pub unsafe fn Is_Target_Building_68(mut a: u16) -> bool {
    return (((unsafe { Target_Kind_0(a) }) as i32) == (KindType_KIND_BUILDING as i32));
}
pub unsafe fn Is_Target_Infantry_69(mut a: u16) -> bool {
    return (((unsafe { Target_Kind_0(a) }) as i32) == (KindType_KIND_INFANTRY as i32));
}
pub unsafe fn Is_Target_Unit_70(mut a: u16) -> bool {
    return (((unsafe { Target_Kind_0(a) }) as i32) == (KindType_KIND_UNIT as i32));
}
pub type MultiStyleType = u8;
pub const MultiStyleType_MULTI_ONLY: MultiStyleType = 0;
pub const MultiStyleType_MULTI_AND: MultiStyleType = 1;
pub const MultiStyleType_MULTI_OR: MultiStyleType = 2;
pub const MultiStyleType_MULTI_LINKED: MultiStyleType = 3;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TEventClass {
    pub Event: TEventType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TriggerTypeClass {
    pub Event1: TEventClass,
    pub Event2: TEventClass,
    pub EventControl: MultiStyleType,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EventClass {
    pub Type: AnimType,
    pub House: HousesType,
    pub Coord: u32,
    pub Data: i32,
}
impl EventClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut type_: AnimType,
        mut house: HousesType,
        mut coord: u32,
        mut data: i32,
    ) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).House).write(house);
        (&raw mut (*this).Coord).write(coord);
        (&raw mut (*this).Data).write(data);
    }
}
impl Default for EventClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FootOutList {}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
#[repr(C)]

pub struct TechnoClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub StoredType: *const ObjectTypeClass,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u32,
    pub Bits_IsFalling: u32,
    pub Riser: i32,
    pub Height: i32,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Stage: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
    pub Rate: i32,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer_MissionClass: CDTimerClass_FrameTimerClass_,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 20],
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_55,
    pub Bits_IsToRedraw: u32,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Crew: CrewClass,
    pub Bits_IsUseless: u32,
    pub ArmorBias: fixed,
    pub FirepowerBias: fixed,
    pub IdleTimer: CDTimerClass_FrameTimerClass_,
    pub IronCurtainCountDown: CDTimerClass_FrameTimerClass_,
    pub SpiedBy: u32,
    pub ArchiveTarget: u16,
    pub House: CCPtr_HouseClass_,
    pub Cloak: CloakType,
    pub CloakingDevice: StageClass,
    pub CloakDelay: CDTimerClass_FrameTimerClass_,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub PrimaryFacing: FacingClass,
    pub Arm: CDTimerClass_FrameTimerClass_,
    pub Ammo: i32,
    pub ElectricZapDelay: i32,
    pub ElectricZapTarget: u32,
    pub ElectricZapWhich: i32,
    pub PurchasePrice: i32,
    pub IsDiscoveredByPlayerMask: u32,
    pub SaveLoadPadding_TechnoClass: [u8; 16],
}
impl TechnoClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl TechnoClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFalling(&self) -> u32 {
        (((self.Bits_IsFalling >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFalling(&mut self, value: u32) {
        self.Bits_IsFalling = (self.Bits_IsFalling & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl TechnoClass {
    #[inline]
    pub fn get_FlashCount(&self) -> u32 {
        (((self.Bits_FlashCount >> 0) & 0x7fu32) as u32)
    }

    #[inline]
    pub fn set_FlashCount(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x7fu32) << 0)) | ((((value & 0x7fu32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsBlushing(&self) -> u32 {
        (((self.Bits_FlashCount >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlushing(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

}

impl TechnoClass {
    #[inline]
    pub fn get_IsToRedraw(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRedraw(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl TechnoClass {
    #[inline]
    pub fn get_IsUseless(&self) -> u32 {
        (((self.Bits_IsUseless >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsUseless >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsUseless >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsUseless >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsUseless >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsUseless >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsUseless >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsUseless >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsUseless >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsUseless >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsUseless >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsUseless >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsUseless >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl TechnoClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        CrewClass::construct_1(&raw mut (*this).Crew, x);
        (*this).set_IsUseless(0_u32);
        (*this).set_IsTickedOff(0_u32);
        (*this).set_IsCloakable(0_u32);
        (*this).set_IsLeader(0_u32);
        (*this).set_IsALoaner(0_u32);
        (*this).set_IsLocked(0_u32);
        (*this).set_IsInRecoilState(0_u32);
        (*this).set_IsTethered(0_u32);
        (*this).set_IsOwnedByPlayer(0_u32);
        (*this).set_IsDiscoveredByPlayer(0_u32);
        (*this).set_IsDiscoveredByComputer(0_u32);
        (*this).set_IsALemon(0_u32);
        (*this).set_IsSecondShot(0_u32);


        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).IdleTimer, 0_u32);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).IronCurtainCountDown, x);
        (&raw mut (*this).SpiedBy).write(0_u32);
        (&raw mut (*this).ArchiveTarget).write(0_u16);
        CCPtr_HouseClass_::construct_1(&raw mut (*this).House, x);
        (&raw mut (*this).Cloak).write(0_u8);

        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).CloakDelay, x);
        (&raw mut (*this).TarCom).write(0_u16);
        (&raw mut (*this).SuspendedTarCom).write(0_u16);
        FacingClass::construct_1(&raw mut (*this).PrimaryFacing, x);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).Arm, x);
        (&raw mut (*this).Ammo).write(0_i32);
        (&raw mut (*this).ElectricZapDelay).write(0_i32);
        (&raw mut (*this).ElectricZapTarget).write(0_u32);
        (&raw mut (*this).ElectricZapWhich).write(0_i32);
        (&raw mut (*this).PurchasePrice).write(0_i32);
        (&raw mut (*this).IsDiscoveredByPlayerMask).write(0_u32);
        (&raw mut (*this).SaveLoadPadding_TechnoClass).write([0_u8; 16]);
    }
    pub unsafe fn Turret_Facing(this: *const Self) -> DirType {
        return (unsafe { FacingClass::Current(&raw const (*this).PrimaryFacing) });
    }
    pub unsafe fn Techno_Type_Class(this: *const Self) -> *mut TechnoTypeClass {
        return ((unsafe { ObjectClass::Class_Of(this as *const ObjectClass) }) as *mut TechnoTypeClass);
    }
    pub unsafe fn Made_A_Kill(this: *mut Self) -> i32 {
        return (unsafe { CrewClass::Made_A_Kill(&raw mut (*this).Crew) });
    }
    pub unsafe fn Death_Announcement(this: *const Self, mut source: *const TechnoClass) {}
    pub unsafe fn Random_Animate(this: *mut Self) -> bool {
        return (false);
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type anon_73 = u32;
pub const anon_73_PATH_RETRY: anon_73 = 10;
#[repr(C)]
#[derive(Default)]
pub struct FootClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub StoredType: *const ObjectTypeClass,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u32,
    pub Bits_IsFalling: u32,
    pub Riser: i32,
    pub Height: i32,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Stage: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
    pub Rate: i32,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer_MissionClass: CDTimerClass_FrameTimerClass_,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 20],
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_55,
    pub Bits_IsToRedraw: u32,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Crew: CrewClass,
    pub Bits_IsUseless: u32,
    pub ArmorBias: fixed,
    pub FirepowerBias: fixed,
    pub IdleTimer: CDTimerClass_FrameTimerClass_,
    pub IronCurtainCountDown: CDTimerClass_FrameTimerClass_,
    pub SpiedBy: u32,
    pub ArchiveTarget: u16,
    pub House: CCPtr_HouseClass_,
    pub Cloak: CloakType,
    pub CloakingDevice: StageClass,
    pub CloakDelay: CDTimerClass_FrameTimerClass_,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub PrimaryFacing: FacingClass,
    pub Arm: CDTimerClass_FrameTimerClass_,
    pub Ammo: i32,
    pub ElectricZapDelay: i32,
    pub ElectricZapTarget: u32,
    pub ElectricZapWhich: i32,
    pub PurchasePrice: i32,
    pub IsDiscoveredByPlayerMask: u32,
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub LastMessage_FootClass: RadioMessageType,
    pub Radio_FootClass: *mut RadioClass,
    pub Crew_FootClass: CrewClass,
    pub ArmorBias_FootClass: fixed,
    pub FirepowerBias_FootClass: fixed,
    pub IdleTimer_FootClass: CDTimerClass_FrameTimerClass_,
    pub IronCurtainCountDown_FootClass: CDTimerClass_FrameTimerClass_,
    pub SpiedBy_FootClass: u32,
    pub ArchiveTarget_FootClass: u16,
    pub House_FootClass: CCPtr_HouseClass_,
    pub Cloak_FootClass: CloakType,
    pub CloakingDevice_FootClass: StageClass,
    pub CloakDelay_FootClass: CDTimerClass_FrameTimerClass_,
    pub TarCom_FootClass: u16,
    pub SuspendedTarCom_FootClass: u16,
    pub PrimaryFacing_FootClass: FacingClass,
    pub Arm_FootClass: CDTimerClass_FrameTimerClass_,
    pub Ammo_FootClass: i32,
    pub ElectricZapDelay_FootClass: i32,
    pub ElectricZapTarget_FootClass: u32,
    pub ElectricZapWhich_FootClass: i32,
    pub PurchasePrice_FootClass: i32,
    pub IsDiscoveredByPlayerMask_FootClass: u32,
    pub Bits_IsScanLimited: u32,
    pub Speed: i32,
    pub SpeedBias: fixed,
    pub XFormOffset: i32,
    pub YFormOffset: i32,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub NavQueue: [u16; 10],
    pub Team: CCPtr_TeamClass_,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    pub PathThreshhold: MoveType,
    pub PathDelay: CDTimerClass_FrameTimerClass_,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: CDTimerClass_FrameTimerClass_,
    pub FormationSpeed: SpeedType,
    pub FormationMaxSpeed: MPHType,
    pub HeadToCoord: u32,
    SaveLoadPadding_FootClass: [u8; 16],
}
impl FootClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl FootClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFalling(&self) -> u32 {
        (((self.Bits_IsFalling >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFalling(&mut self, value: u32) {
        self.Bits_IsFalling = (self.Bits_IsFalling & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl FootClass {
    #[inline]
    pub fn get_FlashCount(&self) -> u32 {
        (((self.Bits_FlashCount >> 0) & 0x7fu32) as u32)
    }

    #[inline]
    pub fn set_FlashCount(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x7fu32) << 0)) | ((((value & 0x7fu32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsBlushing(&self) -> u32 {
        (((self.Bits_FlashCount >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlushing(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

}

impl FootClass {
    #[inline]
    pub fn get_IsToRedraw(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRedraw(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl FootClass {
    #[inline]
    pub fn get_IsUseless(&self) -> u32 {
        (((self.Bits_IsUseless >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsUseless >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsUseless >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsUseless >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsUseless >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsUseless >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsUseless >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsUseless >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsUseless >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsUseless >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsUseless >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsUseless >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsUseless >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl FootClass {
    #[inline]
    pub fn get_IsScanLimited(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScanLimited(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsFormationMove(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFormationMove(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsNavQueueLoop(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNavQueueLoop(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsScattering(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScattering(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsMovingOntoBridge(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMovingOntoBridge(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl FootClass {
pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        (*this).set_IsScanLimited(0_u32);
        (*this).set_IsInitiated(0_u32);
        (*this).set_IsNewNavCom(0_u32);
        (*this).set_IsPlanningToLook(0_u32);
        (*this).set_IsDeploying(0_u32);
        (*this).set_IsFiring(0_u32);
        (*this).set_IsRotating(0_u32);
        (*this).set_IsDriving(0_u32);
        (*this).set_IsUnloading(0_u32);
        (*this).set_IsFormationMove(0_u32);
        (*this).set_IsNavQueueLoop(0_u32);
        (*this).set_IsScattering(0_u32);
        (*this).set_IsMovingOntoBridge(0_u32);
        (&raw mut (*this).Speed).write(0_i32);

        (&raw mut (*this).XFormOffset).write(0_i32);
        (&raw mut (*this).YFormOffset).write(0_i32);
        (&raw mut (*this).NavCom).write(0_u16);
        (&raw mut (*this).SuspendedNavCom).write(0_u16);
        (&raw mut (*this).NavQueue).write([0_u16; 10]);
        CCPtr_TeamClass_::construct_1(&raw mut (*this).Team, x);
        (&raw mut (*this).Group).write(0_u8);
        (&raw mut (*this).Member).write(std::ptr::null_mut());
        (&raw mut (*this).Path).write([(0 as c_char); 9]);
        (&raw mut (*this).PathThreshhold).write(0_u8);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).PathDelay, x);
        (&raw mut (*this).TryTryAgain).write(0_i32);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).BaseAttackTimer, x);
        (&raw mut (*this).FormationSpeed).write((0 as c_char));
        (&raw mut (*this).FormationMaxSpeed).write(0_u8);
        (&raw mut (*this).HeadToCoord).write(0_u32);
        (&raw mut (*this).SaveLoadPadding_FootClass).write([0_u8; 16]);
    }
pub unsafe fn Head_To_Coord(this: *const Self) -> u32 {
        return ((*this).HeadToCoord);
    }
pub unsafe fn Set_Speed(&mut self, mut speed: i32) {
        assert!((self.get_IsActive() != 0));
        self.Speed = ((speed) & (255));
    }
pub unsafe fn Stop_Driver(&mut self) -> bool {
        assert!((self.get_IsActive() != 0));
        if (self.HeadToCoord != 0) {
            self.HeadToCoord = (0_u32);
            (unsafe { FootClass::Set_Speed(&mut *((&raw mut *self) as *mut FootClass), 0) });
            self.set_IsDriving( (false as u32));
            self.set_IsMovingOntoBridge( (false as u32));
            return (true);
        }
        return (false);
    }
pub unsafe fn Start_Driver(&mut self, headto: *mut u32) -> bool {
        assert!((self.get_IsActive() != 0));
        (unsafe { self.Stop_Driver() });
        if ((*headto) != 0) {
            self.HeadToCoord = (*headto);
            self.set_IsDriving( (true as u32));
            let cellptr: *mut CellClass = (&mut (*(unsafe {
                MapClass::operator_index_5(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_74)),
                    (*headto),
                )
            })) as *mut CellClass);
            let ttype: TemplateType = (*cellptr).TType;
            self.set_IsMovingOntoBridge( (((((ttype as i32)
                >= (TemplateType_TEMPLATE_BRIDGE1 as i32))
                && ((ttype as i32) <= (TemplateType_TEMPLATE_BRIDGE2D as i32)))
                || (((ttype as i32) >= (TemplateType_TEMPLATE_BRIDGE_1A as i32))
                    && ((ttype as i32) <= (TemplateType_TEMPLATE_BRIDGE_3F as i32))))
                as u32));
            if (unsafe {
                CellClass::Goodie_Check(
                    &raw mut (*(unsafe {
                        MapClass::operator_index_5(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_74)),
                            (*headto),
                        )
                    })),
                    (self as *mut FootClass),
                    false,
                )
            }) {
                return (true);
            }
            if !(self.get_IsActive() != 0) {
                return (false);
            }
            self.HeadToCoord = (0_u32);
            self.set_IsDriving( (false as u32));
        }
        return (false);
    }
pub unsafe fn Can_Enter_Cell(&self, _a0: i16, _a1: FacingType) -> MoveType {
        assert!((self.get_IsActive() != 0));
        return MoveType_MOVE_OK;
    }
pub unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        return (unsafe { TechnoClass::Mark(((&raw mut (*(self as *mut FootClass))) as *mut TechnoClass), mark) });
    }
pub unsafe fn Basic_Path(this: *mut Self) -> bool {
        assert!(((*this).get_IsActive() != 0));
        return (false);
    }
pub unsafe fn Is_On_Priority_Mission(this: *const Self) -> bool {
        return (((*this).Mission as i32) == (MissionType_MISSION_ENTER as i32));
    }
pub unsafe fn Fixup_Path(&mut self, _a0: *mut PathType) {}
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type DriveClass_DriveClassEnum = u32;
pub const DriveClass_DriveClassEnum_BACKUP_INTO_REFINERY: DriveClass_DriveClassEnum = 64;
pub const DriveClass_DriveClassEnum_OUT_OF_REFINERY: DriveClass_DriveClassEnum = 65;
pub const DriveClass_DriveClassEnum_OUT_OF_WEAPON_FACTORY: DriveClass_DriveClassEnum = 66;
pub type DriveClass_TrackControlType = u8;
pub const DriveClass_TrackControlType_F_: DriveClass_TrackControlType = 0;
pub const DriveClass_TrackControlType_F_T: DriveClass_TrackControlType = 1;
pub const DriveClass_TrackControlType_F_X: DriveClass_TrackControlType = 2;
pub const DriveClass_TrackControlType_F_Y: DriveClass_TrackControlType = 4;
pub const DriveClass_TrackControlType_F_D: DriveClass_TrackControlType = 8;
#[repr(C)]
#[derive(Copy, Clone, Default)]
struct DriveClass_TurnTrackType {
    pub Track: c_char,
    pub StartTrack: c_char,
    pub Facing: DirType,
    pub Flag: DriveClass_TrackControlType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
struct DriveClass_TrackType {
    pub Offset: u32,
    pub Facing: DirType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
struct DriveClass_RawTrackType {
    pub Track: *const DriveClass_TrackType,
    pub Jump: i32,
    pub Entry: i32,
    pub Cell: i32,
}
#[repr(C)]

pub struct DriveClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub StoredType: *const ObjectTypeClass,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u32,
    pub Bits_IsFalling: u32,
    pub Riser: i32,
    pub Height: i32,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Stage: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
    pub Rate: i32,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer_MissionClass: CDTimerClass_FrameTimerClass_,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 20],
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_55,
    pub Bits_IsToRedraw: u32,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Crew: CrewClass,
    pub Bits_IsUseless: u32,
    pub ArmorBias: fixed,
    pub FirepowerBias: fixed,
    pub IdleTimer: CDTimerClass_FrameTimerClass_,
    pub IronCurtainCountDown: CDTimerClass_FrameTimerClass_,
    pub SpiedBy: u32,
    pub ArchiveTarget: u16,
    pub House: CCPtr_HouseClass_,
    pub Cloak: CloakType,
    pub CloakingDevice: StageClass,
    pub CloakDelay: CDTimerClass_FrameTimerClass_,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub PrimaryFacing: FacingClass,
    pub Arm: CDTimerClass_FrameTimerClass_,
    pub Ammo: i32,
    pub ElectricZapDelay: i32,
    pub ElectricZapTarget: u32,
    pub ElectricZapWhich: i32,
    pub PurchasePrice: i32,
    pub IsDiscoveredByPlayerMask: u32,
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub LastMessage_FootClass: RadioMessageType,
    pub Radio_FootClass: *mut RadioClass,
    pub Crew_FootClass: CrewClass,
    pub ArmorBias_FootClass: fixed,
    pub FirepowerBias_FootClass: fixed,
    pub IdleTimer_FootClass: CDTimerClass_FrameTimerClass_,
    pub IronCurtainCountDown_FootClass: CDTimerClass_FrameTimerClass_,
    pub SpiedBy_FootClass: u32,
    pub ArchiveTarget_FootClass: u16,
    pub House_FootClass: CCPtr_HouseClass_,
    pub Cloak_FootClass: CloakType,
    pub CloakingDevice_FootClass: StageClass,
    pub CloakDelay_FootClass: CDTimerClass_FrameTimerClass_,
    pub TarCom_FootClass: u16,
    pub SuspendedTarCom_FootClass: u16,
    pub PrimaryFacing_FootClass: FacingClass,
    pub Arm_FootClass: CDTimerClass_FrameTimerClass_,
    pub Ammo_FootClass: i32,
    pub ElectricZapDelay_FootClass: i32,
    pub ElectricZapTarget_FootClass: u32,
    pub ElectricZapWhich_FootClass: i32,
    pub PurchasePrice_FootClass: i32,
    pub IsDiscoveredByPlayerMask_FootClass: u32,
    pub Bits_IsScanLimited: u32,
    pub Speed: i32,
    pub SpeedBias: fixed,
    pub XFormOffset: i32,
    pub YFormOffset: i32,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub NavQueue: [u16; 10],
    pub Team: CCPtr_TeamClass_,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    pub PathThreshhold: MoveType,
    pub PathDelay: CDTimerClass_FrameTimerClass_,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: CDTimerClass_FrameTimerClass_,
    pub FormationSpeed: SpeedType,
    pub FormationMaxSpeed: MPHType,
    pub HeadToCoord: u32,
    SaveLoadPadding_FootClass: [u8; 16],
    pub LastMessage_DriveClass: RadioMessageType,
    pub Radio_DriveClass: *mut RadioClass,
    pub Crew_DriveClass: CrewClass,
    pub IsUseless_DriveClass: u32,
    pub IsTickedOff_DriveClass: u32,
    pub IsCloakable_DriveClass: u32,
    pub IsLeader_DriveClass: u32,
    pub IsALoaner_DriveClass: u32,
    pub IsLocked_DriveClass: u32,
    pub IsInRecoilState_DriveClass: u32,
    pub IsTethered_DriveClass: u32,
    pub IsOwnedByPlayer_DriveClass: u32,
    pub IsDiscoveredByPlayer_DriveClass: u32,
    pub IsDiscoveredByComputer_DriveClass: u32,
    pub IsALemon_DriveClass: u32,
    pub IsSecondShot_DriveClass: u32,
    pub ArmorBias_DriveClass: fixed,
    pub FirepowerBias_DriveClass: fixed,
    pub IdleTimer_DriveClass: CDTimerClass_FrameTimerClass_,
    pub IronCurtainCountDown_DriveClass: CDTimerClass_FrameTimerClass_,
    pub SpiedBy_DriveClass: u32,
    pub ArchiveTarget_DriveClass: u16,
    pub House_DriveClass: CCPtr_HouseClass_,
    pub Cloak_DriveClass: CloakType,
    pub CloakingDevice_DriveClass: StageClass,
    pub CloakDelay_DriveClass: CDTimerClass_FrameTimerClass_,
    pub TarCom_DriveClass: u16,
    pub SuspendedTarCom_DriveClass: u16,
    pub PrimaryFacing_DriveClass: FacingClass,
    pub Arm_DriveClass: CDTimerClass_FrameTimerClass_,
    pub Ammo_DriveClass: i32,
    pub ElectricZapDelay_DriveClass: i32,
    pub ElectricZapTarget_DriveClass: u32,
    pub ElectricZapWhich_DriveClass: i32,
    pub PurchasePrice_DriveClass: i32,
    pub IsDiscoveredByPlayerMask_DriveClass: u32,
    pub Speed_DriveClass: i32,
    pub SpeedBias_DriveClass: fixed,
    pub XFormOffset_DriveClass: i32,
    pub YFormOffset_DriveClass: i32,
    pub NavCom_DriveClass: u16,
    pub SuspendedNavCom_DriveClass: u16,
    pub NavQueue_DriveClass: [u16; 10],
    pub Team_DriveClass: CCPtr_TeamClass_,
    pub Group_DriveClass: u8,
    pub Member_DriveClass: *mut FootClass,
    pub Path_DriveClass: [FacingType; 9],
    pub PathThreshhold_DriveClass: MoveType,
    pub PathDelay_DriveClass: CDTimerClass_FrameTimerClass_,
    pub TryTryAgain_DriveClass: i32,
    pub BaseAttackTimer_DriveClass: CDTimerClass_FrameTimerClass_,
    pub FormationSpeed_DriveClass: SpeedType,
    pub FormationMaxSpeed_DriveClass: MPHType,
    HeadToCoord_DriveClass: u32,
    SaveLoadPadding_DriveClass: [u8; 16],
    pub Bits_IsHarvesting: u32,
    pub MoebiusCountDown: CDTimerClass_FrameTimerClass_,
    pub MoebiusCell: i16,
    pub Bits_IsTurretLockedDown: u32,
    pub SpeedAccum: i32,
    pub TrackNumber: i32,
    pub TrackIndex: i32,
}
impl DriveClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl DriveClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFalling(&self) -> u32 {
        (((self.Bits_IsFalling >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFalling(&mut self, value: u32) {
        self.Bits_IsFalling = (self.Bits_IsFalling & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl DriveClass {
    #[inline]
    pub fn get_FlashCount(&self) -> u32 {
        (((self.Bits_FlashCount >> 0) & 0x7fu32) as u32)
    }

    #[inline]
    pub fn set_FlashCount(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x7fu32) << 0)) | ((((value & 0x7fu32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsBlushing(&self) -> u32 {
        (((self.Bits_FlashCount >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlushing(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

}

impl DriveClass {
    #[inline]
    pub fn get_IsToRedraw(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRedraw(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl DriveClass {
    #[inline]
    pub fn get_IsUseless(&self) -> u32 {
        (((self.Bits_IsUseless >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsUseless >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsUseless >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsUseless >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsUseless >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsUseless >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsUseless >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsUseless >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsUseless >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsUseless >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsUseless >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsUseless >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsUseless >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl DriveClass {
    #[inline]
    pub fn get_IsScanLimited(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScanLimited(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsFormationMove(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFormationMove(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsNavQueueLoop(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNavQueueLoop(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsScattering(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScattering(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsMovingOntoBridge(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMovingOntoBridge(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl DriveClass {
    #[inline]
    pub fn get_IsHarvesting(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHarvesting(&mut self, value: u32) {
        self.Bits_IsHarvesting = (self.Bits_IsHarvesting & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsMoebius(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMoebius(&mut self, value: u32) {
        self.Bits_IsHarvesting = (self.Bits_IsHarvesting & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsTurretLockedDown(&self) -> u32 {
        (((self.Bits_IsTurretLockedDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretLockedDown(&mut self, value: u32) {
        self.Bits_IsTurretLockedDown = (self.Bits_IsTurretLockedDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsOnShortTrack(&self) -> u32 {
        (((self.Bits_IsTurretLockedDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOnShortTrack(&mut self, value: u32) {
        self.Bits_IsTurretLockedDown = (self.Bits_IsTurretLockedDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl DriveClass {
pub unsafe fn construct_2(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut house: HousesType,
    ) {
        FootClass::construct_2(this as *mut FootClass, rtti, id, house);
        TechnoClass::construct_2(this as *mut TechnoClass, rtti, id, house);
        (*this).set_IsHarvesting((false as u32));
        (*this).set_IsMoebius((false as u32));
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).MoebiusCountDown, 0_u32);
        (&raw mut (*this).MoebiusCell).write(0_i16);
        (*this).set_IsTurretLockedDown((false as u32));
        (*this).set_IsOnShortTrack((false as u32));
        (&raw mut (*this).SpeedAccum).write(0);
        (&raw mut (*this).TrackNumber).write(-1_i32);
        (&raw mut (*this).TrackIndex).write(0);
    }
pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        (*this).set_IsHarvesting(0_u32);
        (*this).set_IsMoebius(0_u32);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).MoebiusCountDown, x);
        (&raw mut (*this).MoebiusCell).write(0_i16);
        (*this).set_IsTurretLockedDown(0_u32);
        (*this).set_IsOnShortTrack(0_u32);
        (&raw mut (*this).SpeedAccum).write(0_i32);
        (&raw mut (*this).TrackNumber).write(0_i32);
        (&raw mut (*this).TrackIndex).write(0_i32);
    }
pub unsafe fn Response_Select(&mut self) {
        assert!((self.get_IsActive() != 0));
        let response: VocType = (*_response_91_get_mut())[(unsafe {
            crate::Sim_Random_Pick_92(
                0,
                (((((::std::mem::size_of::<[VocType; 6]>() as usize)
                    .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                    as usize)
                    .wrapping_sub(1_usize)) as i32),
            )
        })
            as usize];
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_51)) {
            {
                let mut __tmp_30: fixed = std::mem::zeroed();
                (unsafe {
                    crate::Sound_Effect_93(
                        (response as i32),
                        ((unsafe {
                            fixed::to_u32(
                                &(*{
                                    fixed::construct_1(&raw mut __tmp_30, 1);
                                    &mut __tmp_30
                                }),
                            )
                        }) as i32),
                        -((self.Id) + (1)),
                    )
                })
            };
        }
    }
pub unsafe fn Response_Move(&mut self) {
        assert!((self.get_IsActive() != 0));
        let response: VocType = (*_response_94_get_mut())[(unsafe {
            crate::Sim_Random_Pick_92(
                0,
                (((((::std::mem::size_of::<[VocType; 2]>() as usize)
                    .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                    as usize)
                    .wrapping_sub(1_usize)) as i32),
            )
        })
            as usize];
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_51)) {
            {
                let mut __tmp_31: fixed = std::mem::zeroed();
                (unsafe {
                    crate::Sound_Effect_93(
                        (response as i32),
                        ((unsafe {
                            fixed::to_u32(
                                &(*{
                                    fixed::construct_1(&raw mut __tmp_31, 1);
                                    &mut __tmp_31
                                }),
                            )
                        }) as i32),
                        -((self.Id) + (1)),
                    )
                })
            };
        }
    }
pub unsafe fn Response_Attack(&mut self) {
        assert!((self.get_IsActive() != 0));
        let response: VocType = (*_response_95_get_mut())[(unsafe {
            crate::Sim_Random_Pick_92(
                0,
                (((((::std::mem::size_of::<[VocType; 2]>() as usize)
                    .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                    as usize)
                    .wrapping_sub(1_usize)) as i32),
            )
        })
            as usize];
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_51)) {
            {
                let mut __tmp_32: fixed = std::mem::zeroed();
                (unsafe {
                    crate::Sound_Effect_93(
                        (response as i32),
                        ((unsafe {
                            fixed::to_u32(
                                &(*{
                                    fixed::construct_1(&raw mut __tmp_32, 1);
                                    &mut __tmp_32
                                }),
                            )
                        }) as i32),
                        -((self.Id) + (1)),
                    )
                })
            };
        }
    }
pub unsafe fn Scatter(&mut self, threat: u32, forced: bool, nokidding: bool) {
        assert!((self.get_IsActive() != 0));
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_96))
            [(self.Mission) as usize]
            .IsParalyzed
        {
            return;
        }
        if ((((unsafe { AbstractClass::What_Am_I(((self as *mut DriveClass) as *mut AbstractClass)) }) as i32)
            != (RTTIType_RTTI_UNIT as i32))
            || (!((*((self as *mut DriveClass) as *mut UnitClass)).get_IsDumping() != 0)))
            && ((!(unsafe { crate::Target_Legal_97(self.NavCom) }))
                || ((nokidding) && (!(self.get_IsRotating() != 0))))
        {
            if ((!(unsafe { crate::Target_Legal_97(self.TarCom) })) || (forced))
                || ((unsafe { Random_Pick_98(1, 4) }) == (1))
            {
                let mut toface: FacingType = (0 as c_char);
                let mut newface: FacingType = (0 as c_char);
                let mut newcell: i16 = 0_i16;
                if ((threat) != (0_u32)) {
                    toface =
                        (unsafe { crate::Dir_Facing_99((unsafe { Direction8_100(threat, self.Coord) })) });
                    toface = (unsafe {
                        let _f1: FacingType = toface;
                        operator_add_101(
                            _f1,
                            (((unsafe { Random_Pick_98(0, 2) }) - (1)) as FacingType),
                        )
                    });
                } else {
                    toface = (unsafe {
                        crate::Dir_Facing_99(
                            (unsafe { FacingClass::Current(&raw const self.PrimaryFacing) }),
                        )
                    });
                    toface = (unsafe {
                        let _f1: FacingType = toface;
                        operator_add_101(
                            _f1,
                            (((unsafe { Random_Pick_98(0, 2) }) - (1)) as FacingType),
                        )
                    });
                }
                {
                    let mut face: FacingType = FacingType_FACING_N;
                    'loop_: while ((face as i32) < (FacingType_FACING_COUNT as i32)) {
                        'for_body: {
                            newface = (unsafe {
                                let _f1: FacingType = toface;
                                operator_add_101(_f1, face)
                            });
                            newcell = (unsafe {
                                Adjacent_Cell_66((unsafe { Coord_Cell_102(self.Coord) }), newface)
                            });
                            if (unsafe {
                                MapClass::In_Radar_17(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_74,
                                    )),
                                    newcell,
                                )
                            }) && (((unsafe {
                                FootClass::Can_Enter_Cell(&*((&raw const *self) as *const FootClass), newcell, FacingType_FACING_NONE)
                            }) as i32)
                                == (MoveType_MOVE_OK as i32))
                            {
                                (unsafe {
                                    self.Assign_Destination((unsafe { crate::As_Target_103(newcell) }))
                                });
                            }
                        }
                        (unsafe {
                            let _value: *mut FacingType = &mut face;
                            operator_post_inc_11(_value, 0)
                        });
                    }
                }
            }
        }
    }
pub unsafe fn Limbo(&mut self) -> bool {
        if !(self.get_IsInLimbo() != 0) {
            (unsafe { self.Stop_Driver() });
            self.TrackNumber = -1_i32;
        }
        return (unsafe { TechnoClass::Limbo(((self as *mut DriveClass) as *mut TechnoClass)) });
    }
pub unsafe fn Do_Turn(this: *mut Self, mut dir: DirType) {
        assert!(((*this).get_IsActive() != 0));
        if ((dir as i32)
            != ((unsafe { FacingClass::to_DirType(&raw const (*this).PrimaryFacing) }) as i32))
        {
            (unsafe { FacingClass::Set_Desired(&raw mut (*this).PrimaryFacing, dir) });
        }
    }
pub unsafe fn Teleport_To(this: *mut Self, mut cell: i16) -> bool {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_132)).get_IsChronoKill() != 0) {
            (unsafe { TechnoClass::Kill_Cargo(this as *mut TechnoClass, std::ptr::null_mut()) });
        }
        (unsafe { (*this).Stop_Driver() });
        (unsafe { DriveClass::Force_Track(this as *mut DriveClass, -1_i32, 0_u32) });
        (unsafe {
            let _facing: DirType =
                (unsafe { FacingClass::Desired(&raw const (*this).PrimaryFacing) });
            FacingClass::Set_Current(&raw mut (*this).PrimaryFacing, _facing)
        });
        (unsafe { RadioClass::Transmit_Message_17(this as *mut RadioClass, RadioMessageType_RADIO_OVER_OUT) });
        (unsafe { (*this).Assign_Destination((0_u16)) });
        (unsafe { TechnoClass::Assign_Target(this as *mut TechnoClass, (0_u16)) });
        (unsafe { MissionClass::Assign_Mission(this as *mut MissionClass, MissionType_MISSION_NONE) });
        (unsafe { MissionClass::Commence(this as *mut MissionClass) });
        (unsafe { FootClass::Mark(&mut *(this as *mut FootClass), MarkType_MARK_UP) });
        if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) == (RTTIType_RTTI_UNIT as i32))
            && (((*(this as *mut UnitClass)).Flagged as i32) != (HousesType_HOUSE_NONE as i32))
        {
            (unsafe {
                let _cell: i16 = (unsafe { Coord_Cell_102((*this).Coord) });
                HouseClass::Flag_Attach_11(
                    &raw mut (*(unsafe {
                        HouseClass::As_Pointer((*(this as *mut UnitClass)).Flagged)
                    })),
                    _cell,
                    false,
                )
            });
        }
        if (((unsafe { FootClass::Can_Enter_Cell(&*(this as *const FootClass), cell, FacingType_FACING_NONE) }) as i32)
            != (MoveType_MOVE_OK as i32))
        {
            cell = (unsafe {
                MapClass::Nearby_Location_39(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_74)),
                    cell,
                    (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).Speed,
                )
            });
        }
        (*this).Coord = (unsafe { Cell_Coord_109(cell) });
        (unsafe { FootClass::Mark(&mut *(this as *mut FootClass), MarkType_MARK_DOWN) });
        (unsafe { TechnoClass::Look(this as *mut TechnoClass, false) });
        (unsafe { (*this).Per_Cell_Process(PCPType_PCP_END) });
        return (true);
    }
pub unsafe fn Force_Track(this: *mut Self, mut track: i32, mut coord: u32) {
        assert!(((*this).get_IsActive() != 0));
        (*this).TrackNumber = track;
        (*this).TrackIndex = 0;
        if ((coord) != (0_u32)) {
            (unsafe { FootClass::Start_Driver(&mut *(this as *mut FootClass), &mut coord) });
        }
    }
pub unsafe fn Smooth_Turn(this: *mut Self, mut adj: u32, mut dir: *mut DirType) -> u32 {
        assert!(((*this).get_IsActive() != 0));
        let mut workdir: DirType = (*dir);
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        let mut temp: i32 = 0_i32;
        let mut flags: DriveClass_TrackControlType =
            (*TrackControl_76_get_mut())
                [((*this).TrackNumber) as usize]
                .Flag;
        x = (unsafe { Coord_X_186(adj) });
        y = (unsafe { Coord_Y_187(adj) });
        if (((flags as i32) & (DriveClass_TrackControlType_F_T as i32)) != 0) {
            temp = x;
            x = y;
            y = temp;
            workdir = (((DirType_DIR_W as i32) - (workdir as i32)) as DirType);
        }
        if (((flags as i32) & (DriveClass_TrackControlType_F_X as i32)) != 0) {
            x = -x;
            workdir = ((-(workdir as i32)) as DirType);
        }
        if (((flags as i32) & (DriveClass_TrackControlType_F_Y as i32)) != 0) {
            y = -y;
            workdir = (((DirType_DIR_S as i32) - (workdir as i32)) as DirType);
        }
        (*dir) = workdir;
        return (unsafe {
            let _x: i32 = ((((unsafe { Coord_X_186((unsafe { FootClass::Head_To_Coord(this as *mut FootClass) })) })
                + (x)) as u16) as i32);
            let _y: i32 = ((((unsafe { Coord_Y_187((unsafe { FootClass::Head_To_Coord(this as *mut FootClass) })) })
                + (y)) as u16) as i32);
            XY_Coord_191(_x, _y)
        });
    }
pub unsafe fn While_Moving(this: *mut Self) -> bool {
        assert!(((*this).get_IsActive() != 0));
        if ((!((*this).get_IsDriving() != 0)) || (((*this).TrackNumber) == (-1_i32)))
            || (((*this).get_IsRotating() != 0)
                && (!((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).get_IsTurretEquipped() != 0)))
        {
            (*this).SpeedAccum = 0;
            return (false);
        }
        let mut maxspeed: MPHType = ((if ((unsafe {
            let _lvalue: i32 = (unsafe {
                let _lvalue: i32 =
                    ((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).MaxSpeed as i32);
                let mut _rvalue: *const fixed = &(*this).SpeedBias;
                operator_mul_17(_lvalue, _rvalue)
            });
            let mut _rvalue: *const fixed =
                &(*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) }))
                    .GroundspeedBias;
            operator_mul_17(_lvalue, _rvalue)
        }) < (MPHType_MPH_LIGHT_SPEED as i32))
        {
            (unsafe {
                let _lvalue: i32 = (unsafe {
                    let _lvalue: i32 =
                        ((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).MaxSpeed as i32);
                    let mut _rvalue: *const fixed = &(*this).SpeedBias;
                    operator_mul_17(_lvalue, _rvalue)
                });
                let mut _rvalue: *const fixed =
                    &(*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) }))
                        .GroundspeedBias;
                operator_mul_17(_lvalue, _rvalue)
            })
        } else {
            (MPHType_MPH_LIGHT_SPEED as i32)
        }) as MPHType);
        if ((*this).get_IsFormationMove() != 0) {
            maxspeed = (*this).FormationMaxSpeed;
        }
        let mut actual: i32 = 0_i32;
        if (((*(this as *mut UnitClass)).Flagged as i32) != (HousesType_HOUSE_NONE as i32)) {
            actual = (((*this).SpeedAccum)
                + (unsafe {
                    let _lvalue: i32 = ((maxspeed as i32) / (2));
                    let mut _rvalue: fixed = std::mem::zeroed();
                    fixed::construct_4(&raw mut _rvalue, (*this).Speed, 256);
                    operator_mul_17(_lvalue, &mut _rvalue)
                }));
        } else {
            actual = (((*this).SpeedAccum)
                + (unsafe {
                    let _lvalue: i32 = (maxspeed as i32);
                    let mut _rvalue: fixed = std::mem::zeroed();
                    fixed::construct_4(&raw mut _rvalue, (*this).Speed, 256);
                    operator_mul_17(_lvalue, &mut _rvalue)
                }));
        }
        if ((actual) > ((256) / (24))) {
            let mut track: *const DriveClass_TurnTrackType = std::ptr::null();
            let mut ptr: *const DriveClass_TrackType = std::ptr::null();
            let mut tracknum: i32 = 0_i32;
            let mut nextface: FacingType = (0 as c_char);
            let mut adj: bool = false;
            track = (&(*TrackControl_76_get_mut())
                [((*this).TrackNumber) as usize]
                as *const DriveClass_TurnTrackType);
            if ((*this).get_IsOnShortTrack() != 0) {
                tracknum = ((*track).StartTrack as i32);
            } else {
                tracknum = ((*track).Track as i32);
            }
            ptr = (*RawTracks_77_get_mut())
                [((tracknum) - (1)) as usize]
                .Track;
            nextface = (*this).Path[(0) as usize];
            adj = false;
            if ((nextface as i32) != (FacingType_FACING_NONE as i32))
                && (((unsafe { crate::Dir_Facing_99((*track).Facing) }) as i32) != (nextface as i32))
            {
                adj = true;
            }
            (unsafe { FootClass::Mark(&mut *(this as *mut FootClass), MarkType_MARK_UP) });
            'loop_: while ((actual) > ((256) / (24))) {
                let mut offset: u32 = 0_u32;
                let mut dir: DirType = 0_u8;
                actual -= ((256) / (24));
                offset = (*ptr.offset(((*this).TrackIndex) as isize)).Offset;
                if (offset != 0) || (!((*this).TrackIndex != 0)) {
                    dir = (*ptr.offset(((*this).TrackIndex) as isize)).Facing;
                    (*this).Coord = (unsafe { DriveClass::Smooth_Turn(this as *mut DriveClass, offset, &mut dir) });
                    (unsafe { FacingClass::Set(&raw mut (*this).PrimaryFacing, dir) });
                    if ((*this).TrackIndex != 0)
                        && (((*RawTracks_77_get_mut())
                            [((tracknum) - (1)) as usize]
                            .Cell)
                            == ((*this).TrackIndex))
                    {
                        (unsafe { FootClass::Mark(&mut *(this as *mut FootClass), MarkType_MARK_DOWN) });
                        (unsafe { (*this).Per_Cell_Process(PCPType_PCP_DURING) });
                        if !((*this).get_IsActive() != 0) {
                            return (false);
                        }
                        (unsafe { FootClass::Mark(&mut *(this as *mut FootClass), MarkType_MARK_UP) });
                    }
                    if ((((nextface as i32) != (FacingType_FACING_NONE as i32)) && (adj))
                        && (((*RawTracks_77_get_mut())
                            [((tracknum) - (1)) as usize]
                            .Jump)
                            == ((*this).TrackIndex)))
                        && ((*this).TrackIndex != 0)
                    {
                        let mut newtrack: *const DriveClass_TurnTrackType = std::ptr::null();
                        let mut tnum: i32 = 0_i32;
                        tnum = ((unsafe {
                            let _f1: FacingType = (unsafe { crate::Dir_Facing_99((*track).Facing) });
                            operator_mul_207(_f1, FacingType_FACING_COUNT)
                        }) + (nextface as i32));
                        newtrack =
                            (&(*TrackControl_76_get_mut())
                                [(tnum) as usize]
                                as *const DriveClass_TurnTrackType);
                        if ((*newtrack).Track != 0)
                            && ((*RawTracks_77_get_mut())
                                [(((*newtrack).Track as i32) - (1)) as usize]
                                .Entry
                                != 0)
                        {
                            let mut c: u32 = (unsafe { FootClass::Head_To_Coord(this as *mut FootClass) });
                            let mut oldspeed: i32 = (*this).Speed;
                            c = ((unsafe { Adjacent_Cell_66((c as i16), nextface) }) as u32);
                            'switch: {
                                match {
                                    ((unsafe {
                                        FootClass::Can_Enter_Cell(&*(this as *const FootClass), 
                                            (unsafe { Coord_Cell_102(c) }),
                                            nextface,
                                        )
                                    }) as i32)
                                } {
                                    __v if __v == (MoveType_MOVE_OK as i32) => {
                                        (*this).set_IsOnShortTrack( (false as u32));
                                        (*this).TrackNumber = tnum;
                                        track = newtrack;
                                        tracknum = ((*track).Track as i32);
                                        (*this).TrackIndex = (((*RawTracks_77_get_mut())
                                            [((tracknum) - (1)) as usize]
                                            .Entry)
                                            - (1));
                                        ptr = (*RawTracks_77_get_mut())
                                            [((tracknum) - (1)) as usize]
                                            .Track;
                                        adj = false;
                                        (unsafe { (*this).Stop_Driver() });
                                        (*this).set_IsDriving( (true as u32));
                                        (unsafe { (*this).Per_Cell_Process(PCPType_PCP_END) });
                                        (*this).set_IsDriving( (false as u32));
                                        if !((*this).get_IsActive() != 0) {
                                            return (false);
                                        }
                                        if (unsafe { FootClass::Start_Driver(&mut *(this as *mut FootClass), &mut c) }) {
                                            (unsafe { FootClass::Set_Speed(&mut *(this as *mut FootClass), oldspeed) });
                                            {
                                                let mut __tmp_45 = {
                                                    (((&mut (*this).Path[(0) as usize]
                                                        as *mut FacingType)
                                                        as *mut FacingType
                                                        as *mut c_char)
                                                        as *mut c_void)
                                                };
                                                let mut __tmp_46 = {
                                                    (((&mut (*this).Path[(1) as usize]
                                                        as *mut FacingType)
                                                        as *mut FacingType
                                                        as *mut c_char)
                                                        as *const c_void)
                                                };
                                                if (((9) - (1)) as usize) != 0 {
                                                    ::std::ptr::copy_nonoverlapping(
                                                        __tmp_46,
                                                        __tmp_45,
                                                        (((9) - (1)) as usize),
                                                    )
                                                }
                                                __tmp_45
                                            };
                                            (*this).Path[((9) - (1)) as usize] =
                                                FacingType_FACING_NONE;
                                        } else {
                                            (*this).Path[(0) as usize] = FacingType_FACING_NONE;
                                            (*this).TrackNumber = -1_i32;
                                            actual = 0;
                                        }
                                        break 'switch;
                                    }
                                    __v if __v == (MoveType_MOVE_CLOAK as i32) => {
                                        (unsafe {
                                            CellClass::Shimmer(
                                                &raw mut (*(unsafe {
                                                    MapClass::operator_index_5(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Map_74,
                                                        )),
                                                        c,
                                                    )
                                                })),
                                            )
                                        });
                                        break 'switch;
                                    }
                                    __v if __v == (MoveType_MOVE_TEMP as i32) => {
                                        if !((*(unsafe {
                                            CCPtr_HouseClass_::operator_arrow(
                                                &raw const (*this).House,
                                            )
                                        })).get_IsHuman()
                                            != 0)
                                        {
                                            (unsafe {
                                                CellClass::Incoming(
                                                    &raw mut (*(unsafe {
                                                        MapClass :: operator_index_5 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_74)) , c , )
                                                    })),
                                                    0_u32,
                                                    true,
                                                    true,
                                                )
                                            });
                                        }
                                        break 'switch;
                                    }
                                    _ => {}
                                }
                            };
                        }
                    }
                    (*this).TrackIndex.postfix_inc();
                } else {
                    actual = 0;
                    (*this).Coord = (unsafe { FootClass::Head_To_Coord(this as *mut FootClass) });
                    (unsafe { (*this).Stop_Driver() });
                    (*this).TrackNumber = -1_i32;
                    (*this).TrackIndex = (0 as i32);
                    (unsafe { FootClass::Mark(&mut *(this as *mut FootClass), MarkType_MARK_DOWN) });
                    (unsafe { (*this).Per_Cell_Process(PCPType_PCP_END) });
                    if !((*this).get_IsActive() != 0) {
                        return (false);
                    }
                    (unsafe { FootClass::Mark(&mut *(this as *mut FootClass), MarkType_MARK_UP) });
                    break;
                }
            }
            if ((*this).get_IsActive() != 0) {
                (unsafe { FootClass::Mark(&mut *(this as *mut FootClass), MarkType_MARK_DOWN) });
            }
        }
        (*this).SpeedAccum = actual;
        return (true);
    }
pub unsafe fn Start_Of_Move(this: *mut Self) -> bool {
        assert!(((*this).get_IsActive() != 0));
        let mut facing: FacingType = (0 as c_char);
        let mut dir: DirType = 0_u8;
        let mut facediff: i32 = 0_i32;
        let mut speed: i32 = 0_i32;
        let mut destcell: i16 = 0_i16;
        let mut ground: LandType = (0 as c_char);
        let mut dest: u32 = 0_u32;
        facing = (*this).Path[(0) as usize];
        if (!(unsafe { crate::Target_Legal_97((*this).NavCom) }))
            && ((facing as i32) == (FacingType_FACING_NONE as i32))
        {
            (*this).set_IsTurretLockedDown( (false as u32));
            (unsafe { (*this).Stop_Driver() });
            if (((*this).Mission as i32) == (MissionType_MISSION_MOVE as i32)) {
                (unsafe { TechnoClass::Enter_Idle_Mode(this as *mut TechnoClass, false) });
            }
            return (false);
        }
        if ((facing as i32) != (FacingType_FACING_NONE as i32)) {
            let mut dist: i32 = 0_i32;
            if ((unsafe { Is_Target_Vessel_208((*this).NavCom) })
                || (unsafe { Is_Target_Unit_70((*this).NavCom) }))
                || (unsafe { Is_Target_Infantry_69((*this).NavCom) })
            {
                dist = (unsafe {
                    Lepton_To_Cell_47(
                        (((unsafe {
                            let _coord: u32 = ((*this).NavCom as u32);
                            ObjectClass::Distance_24(this as *mut ObjectClass, _coord)
                        }) as u16) as i32),
                    )
                });
                if ((dist as usize)
                    < ((::std::mem::size_of::<[FacingType; 9]>() as usize)
                        .wrapping_div((::std::mem::size_of::<FacingType>() as usize))))
                {
                    (*this).Path[(dist) as usize] = FacingType_FACING_NONE;
                    facing = (*this).Path[(0) as usize];
                }
            }
        }
        if ((facing as i32) == (FacingType_FACING_NONE as i32)) {
            if ((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).PathDelay) })
                != (0_u32))
            {
                return (false);
            }
            if !(unsafe { FootClass::Basic_Path(this as *mut FootClass) }) {
                if ((!(unsafe { FootClass::Is_On_Priority_Mission(this as *mut FootClass) }))
                    && ((unsafe {
                        let _coord: u32 = ((*this).NavCom as u32);
                        ObjectClass::Distance_24(this as *mut ObjectClass, _coord)
                    }) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_132))
                        .CloseEnoughDistance)))
                    && ((((*this).Mission as i32) == (MissionType_MISSION_MOVE as i32))
                        || (((*this).Mission as i32) == (MissionType_MISSION_GUARD_AREA as i32)))
                {
                    (unsafe { (*this).Assign_Destination((0_u16)) });
                    if !((*this).get_IsActive() != 0) {
                        return (false);
                    }
                } else {
                    let mut cell: i16 = (unsafe {
                        let _cell: i16 = (unsafe {
                            Coord_Cell_102((unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) }))
                        });
                        let _dir: DirType =
                            (unsafe { FacingClass::Current(&raw const (*this).PrimaryFacing) });
                        Adjacent_Cell_209(_cell, _dir)
                    });
                    if (unsafe {
                        MapClass::In_Radar_17(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_74)),
                            cell,
                        )
                    }) {
                        let mut ok: MoveType =
                            (unsafe { FootClass::Can_Enter_Cell(&*(this as *const FootClass), cell, FacingType_FACING_NONE) });
                        if ((ok as i32) == (MoveType_MOVE_TEMP as i32)) {
                            let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                                MapClass::operator_index_2(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_74,
                                    )),
                                    cell,
                                )
                            }))
                                as *mut CellClass);
                            let mut blockage: *mut TechnoClass = (unsafe {
                                CellClass::Cell_Techno(&raw const (*(cellptr).cast_const()))
                            });
                            if (!(blockage).is_null())
                                && (unsafe {
                                    HouseClass::Is_Ally_5(
                                        &raw const (*(unsafe {
                                            CCPtr_HouseClass_::operator_arrow(
                                                &raw const (*this).House,
                                            )
                                        })
                                        .cast_const()),
                                        ((blockage).cast_const() as *const FootClass),
                                    )
                                })
                            {
                                if ((unsafe {
                                    let _coord: u32 = ((*this).NavCom as u32);
                                    ObjectClass::Distance_24(this as *mut ObjectClass, _coord)
                                }) < ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Rule_132,
                                ))
                                .CloseEnoughDistance))
                                    && (!(unsafe { RadioClass::In_Radio_Contact(this as *mut RadioClass) }))
                                {
                                    (unsafe { (*this).Assign_Destination((0_u16)) });
                                    return (false);
                                } else {
                                    (unsafe {
                                        CellClass::Incoming(&raw mut (*cellptr), 0_u32, true, false)
                                    });
                                }
                            }
                        }
                    }
                    if (((*this).TryTryAgain) > (0)) {
                        (*this).TryTryAgain.postfix_dec();
                    } else {
                        (unsafe { (*this).Assign_Destination((0_u16)) });
                        if !((*this).get_IsActive() != 0) {
                            return (false);
                        }
                        if ((*this).get_IsNewNavCom() != 0) {
                            (unsafe { crate::Sound_Effect_212((VocType_VOC_SCOLD as i32)) });
                        }
                        (*this).set_IsNewNavCom( (false as u32));
                    }
                }
                if ((!(unsafe { crate::Target_Legal_97((*this).NavCom) }))
                    && (unsafe { crate::Target_Legal_97((*this).TarCom) }))
                    && (!(unsafe {
                        let _target: u16 = (*this).TarCom;
                        TechnoClass::In_Range_59(this as *mut TechnoClass, _target, 0, true)
                    }))
                {
                    (*this).set_IsScanLimited( (true as u32));
                    if (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const (*this).Team) }) {
                        (unsafe {
                            TeamClass::Scan_Limit(
                                &raw mut (*(unsafe {
                                    CCPtr_TeamClass_::operator_arrow(&raw const (*this).Team)
                                })),
                            )
                        });
                    }
                    (unsafe { TechnoClass::Assign_Target(this as *mut TechnoClass, (0_u16)) });
                }
                (unsafe { (*this).Stop_Driver() });
                (*this).TrackNumber = -1_i32;
                (*this).set_IsTurretLockedDown( (false as u32));
                return (false);
            }
            let mut cell: i16 = (unsafe {
                let _cell: i16 =
                    (unsafe { Coord_Cell_102((unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) })) });
                let _dir: FacingType = (*this).Path[(0) as usize];
                Adjacent_Cell_66(_cell, _dir)
            });
            if (unsafe {
                MapClass::In_Radar_17(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_74)),
                    cell,
                )
            }) {
                let mut ok: MoveType =
                    (unsafe { FootClass::Can_Enter_Cell(&*(this as *const FootClass), cell, FacingType_FACING_NONE) });
                if ((ok as i32) == (MoveType_MOVE_TEMP as i32)) {
                    let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_74)),
                            cell,
                        )
                    })) as *mut CellClass);
                    let mut blockage: *mut TechnoClass =
                        (unsafe { CellClass::Cell_Techno(&raw const (*(cellptr).cast_const())) });
                    if (!(blockage).is_null())
                        && (unsafe {
                            HouseClass::Is_Ally_5(
                                &raw const (*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                                })
                                .cast_const()),
                                ((blockage).cast_const() as *const FootClass),
                            )
                        })
                    {
                        if ((unsafe {
                            let _coord: u32 = ((*this).NavCom as u32);
                            ObjectClass::Distance_24(this as *mut ObjectClass, _coord)
                        }) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_132))
                            .CloseEnoughDistance))
                            && (!(unsafe { RadioClass::In_Radio_Contact(this as *mut RadioClass) }))
                        {
                            (unsafe { (*this).Assign_Destination((0_u16)) });
                            return (false);
                        } else {
                            (unsafe {
                                CellClass::Incoming(&raw mut (*cellptr), 0_u32, true, false)
                            });
                        }
                    }
                }
            }
            (*this).TryTryAgain = (anon_73_PATH_RETRY as i32);
            facing = (*this).Path[(0) as usize];
        }
        dest = ((unsafe { Adjacent_Cell_66(((*this).Coord as i16), facing) }) as u32);
        dir = (unsafe { crate::Facing_Dir_213((facing as i32)) });
        facediff = (unsafe { FacingClass::Difference_13(&raw const (*this).PrimaryFacing, dir) });
        if (facediff != 0) {
            (unsafe { DriveClass::Do_Turn(this as *mut DriveClass, dir) });
            return (true);
        } else {
            destcell = (unsafe { Coord_Cell_102(dest) });
            (unsafe { FootClass::Mark(&mut *(this as *mut FootClass), MarkType_MARK_UP) });
            let mut cando: MoveType = (unsafe { FootClass::Can_Enter_Cell(&*(this as *const FootClass), destcell, facing) });
            (unsafe { FootClass::Mark(&mut *(this as *mut FootClass), MarkType_MARK_DOWN) });
            if ((cando as i32) != (MoveType_MOVE_OK as i32)) {
                if (((*this).Mission as i32) == (MissionType_MISSION_MOVE as i32))
                    && ((unsafe {
                        let _coord: u32 = ((*this).NavCom as u32);
                        ObjectClass::Distance_24(this as *mut ObjectClass, _coord)
                    }) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_132))
                        .CloseEnoughDistance))
                {
                    (unsafe { (*this).Assign_Destination((0_u16)) });
                    if !((*this).get_IsActive() != 0) {
                        return (false);
                    }
                }
                if ((cando as i32) == (MoveType_MOVE_TEMP as i32)) {
                    (unsafe {
                        CellClass::Incoming(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_2(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_74,
                                    )),
                                    destcell,
                                )
                            })),
                            0_u32,
                            true,
                            true,
                        )
                    });
                }
                if ((cando as i32) == (MoveType_MOVE_CLOAK as i32)) {
                    (unsafe {
                        CellClass::Shimmer(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_2(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_74,
                                    )),
                                    destcell,
                                )
                            })),
                        )
                    });
                }
                (unsafe { (*this).Stop_Driver() });
                if ((cando as i32) != (MoveType_MOVE_MOVING_BLOCK as i32)) {
                    (*this).Path[(0) as usize] = FacingType_FACING_NONE;
                }
                if ((cando as i32) == (MoveType_MOVE_DESTROYABLE as i32)) {
                    if !(unsafe {
                        CellClass::Cell_Object(
                            &raw const (*(unsafe {
                                MapClass::operator_index_2(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_74,
                                    )),
                                    destcell,
                                )
                            })),
                            0,
                            0,
                        )
                    })
                    .is_null()
                    {
                        if !(unsafe {
                            HouseClass::Is_Ally_6(
                                &raw const (*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                                })
                                .cast_const()),
                                (unsafe {
                                    CellClass::Cell_Object(
                                        &raw const (*(unsafe {
                                            MapClass::operator_index_2(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_74,
                                                )),
                                                destcell,
                                            )
                                        })),
                                        0,
                                        0,
                                    )
                                })
                                .cast_const(),
                            )
                        }) {
                            (unsafe {
                                MissionClass::Override_Mission(this as *mut MissionClass,  MissionType_MISSION_ATTACK , ( unsafe { ObjectClass :: As_Target ( &raw const ( * ( ( unsafe { CellClass :: Cell_Object ( &raw const ( * ( unsafe { MapClass :: operator_index_2 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_74)) , destcell , ) } ) ) , 0 , 0 , ) } ) ) .cast_const() ) , ) } ) , ( 0_u16 ) , )
                            });
                        }
                    } else {
                        if (((*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_74)),
                                destcell,
                            )
                        }))
                        .Overlay as i32)
                            != (OverlayType_OVERLAY_NONE as i32))
                            && ((*(unsafe {
                                OverlayTypeClass::As_Reference(
                                    (*(unsafe {
                                        MapClass::operator_index_2(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_74,
                                            )),
                                            destcell,
                                        )
                                    }))
                                    .Overlay,
                                )
                            })).get_IsWall()
                                != 0)
                        {
                            (unsafe {
                                MissionClass::Override_Mission(this as *mut MissionClass, 
                                    MissionType_MISSION_ATTACK,
                                    (unsafe { crate::As_Target_103(destcell) }),
                                    (0_u16),
                                )
                            });
                        }
                    }
                } else {
                    if ((*this).get_IsNewNavCom() != 0) {
                        (unsafe { crate::Sound_Effect_212((VocType_VOC_SCOLD as i32)) });
                    }
                }
                (*this).set_IsNewNavCom( (false as u32));
                (*this).TrackNumber = -1_i32;
                return (true);
            }
            ground = (unsafe {
                CellClass::Land_Type(
                    &raw const (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_74)),
                            destcell,
                        )
                    })),
                )
            });
            speed = (((*std::cell::LazyCell::force_mut(&mut *&raw mut Ground_210))
                [(ground) as usize]
                .Cost[((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).Speed) as usize]
                as i32)
                * (255));
            if ((*this).get_IsFormationMove() != 0) {
                speed = (((*std::cell::LazyCell::force_mut(&mut *&raw mut Ground_210))
                    [(ground) as usize]
                    .Cost[((*this).FormationSpeed) as usize] as i32)
                    * (255));
            }
            if !(speed != 0) {
                speed = 128;
            }
            if {
                let mut __tmp_47: fixed = std::mem::zeroed();
                (unsafe {
                    ((*{
                            (unsafe { ObjectClass::Health_Ratio(this as *mut ObjectClass, &raw mut __tmp_47) });
                            &mut __tmp_47
                        })) <= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_132)).ConditionYellow)
                })
            } {
                speed -= ((speed) / (4));
            }
            if ((speed) != ((*this).Speed)) {
                (unsafe { FootClass::Set_Speed(&mut *(this as *mut FootClass), speed) });
            }
            if ((cando as i32) != (MoveType_MOVE_OK as i32)) {
                (*this).Path[(0) as usize] = FacingType_FACING_NONE;
                (*this).TrackNumber = -1_i32;
                dest = (0_u32);
            } else {
                (unsafe { (*this).Overrun_Square((unsafe { Coord_Cell_102(dest) }), true) });
                let mut nextface: FacingType = (*this).Path[(1) as usize];
                if ((nextface as i32) == (FacingType_FACING_NONE as i32)) {
                    nextface = facing;
                }
                (*this).set_IsOnShortTrack( (false as u32));
                (*this).TrackNumber = ((unsafe {
                    let _f1: FacingType = facing;
                    operator_mul_207(_f1, FacingType_FACING_COUNT)
                }) + (nextface as i32));
                if (((*TrackControl_76_get_mut())
                    [((*this).TrackNumber) as usize]
                    .Track as i32)
                    == (0))
                {
                    (*this).Path[(0) as usize] = FacingType_FACING_NONE;
                    (*this).TrackNumber = -1_i32;
                    return (true);
                } else {
                    if ((((*TrackControl_76_get_mut())
                        [((*this).TrackNumber) as usize]
                        .Flag as i32)
                        & (DriveClass_TrackControlType_F_D as i32))
                        != 0)
                    {
                        if !(unsafe {
                            CellClass::Goodie_Check(
                                &raw mut (*(unsafe {
                                    MapClass::operator_index_2(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_74,
                                        )),
                                        destcell,
                                    )
                                })),
                                (this as *mut FootClass),
                                false,
                            )
                        }) {
                            cando = MoveType_MOVE_NO;
                            if !((*this).get_IsActive() != 0) {
                                return (false);
                            }
                        } else {
                            if !((*this).get_IsActive() != 0) {
                                return (false);
                            }
                            dest = ((unsafe { Adjacent_Cell_66((dest as i16), nextface) }) as u32);
                            destcell = (unsafe { Coord_Cell_102(dest) });
                            cando = (unsafe {
                                FootClass::Can_Enter_Cell(&*(this as *const FootClass), destcell, FacingType_FACING_NONE)
                            });
                        }
                        if !((*this).get_IsActive() != 0) {
                            return (false);
                        }
                        if ((cando as i32) != (MoveType_MOVE_OK as i32)) {
                            if ((cando as i32) == (MoveType_MOVE_TEMP as i32)) {
                                (unsafe {
                                    CellClass::Incoming(
                                        &raw mut (*(unsafe {
                                            MapClass::operator_index_2(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_74,
                                                )),
                                                destcell,
                                            )
                                        })),
                                        0_u32,
                                        true,
                                        true,
                                    )
                                });
                            }
                            if ((cando as i32) == (MoveType_MOVE_CLOAK as i32)) {
                                (unsafe {
                                    CellClass::Shimmer(
                                        &raw mut (*(unsafe {
                                            MapClass::operator_index_2(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_74,
                                                )),
                                                destcell,
                                            )
                                        })),
                                    )
                                });
                            }
                            (*this).Path[(0) as usize] = FacingType_FACING_NONE;
                            (*this).TrackNumber = -1_i32;
                            dest = (0_u32);
                            if ((cando as i32) == (MoveType_MOVE_DESTROYABLE as i32)) {
                                if !(unsafe {
                                    CellClass::Cell_Object(
                                        &raw const (*(unsafe {
                                            MapClass::operator_index_2(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_74,
                                                )),
                                                destcell,
                                            )
                                        })),
                                        0,
                                        0,
                                    )
                                })
                                .is_null()
                                {
                                    if !(unsafe {
                                        HouseClass :: Is_Ally_6 ( &raw const ( * ( ( unsafe { CCPtr_HouseClass_ :: operator_arrow ( &raw const ( * this ) . House , ) } ) ) .cast_const() ) , ( ( unsafe { CellClass :: Cell_Object ( &raw const ( * ( unsafe { MapClass :: operator_index_2 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_74)) , destcell , ) } ) ) , 0 , 0 , ) } ) ) .cast_const() , )
                                    }) {
                                        (unsafe {
                                            MissionClass::Override_Mission(this as *mut MissionClass,  MissionType_MISSION_ATTACK , ( unsafe { ObjectClass :: As_Target ( &raw const ( * ( ( unsafe { CellClass :: Cell_Object ( &raw const ( * ( unsafe { MapClass :: operator_index_2 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_74)) , destcell , ) } ) ) , 0 , 0 , ) } ) ) .cast_const() ) , ) } ) , ( 0_u16 ) , )
                                        });
                                    }
                                } else {
                                    if (((*(unsafe {
                                        MapClass::operator_index_2(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_74,
                                            )),
                                            destcell,
                                        )
                                    }))
                                    .Overlay as i32)
                                        != (OverlayType_OVERLAY_NONE as i32))
                                        && ((*(unsafe {
                                            OverlayTypeClass::As_Reference(
                                                (*(unsafe {
                                                    MapClass::operator_index_2(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Map_74,
                                                        )),
                                                        destcell,
                                                    )
                                                }))
                                                .Overlay,
                                            )
                                        })).get_IsWall()
                                            != 0)
                                    {
                                        (unsafe {
                                            MissionClass::Override_Mission(this as *mut MissionClass, 
                                                MissionType_MISSION_ATTACK,
                                                (unsafe { crate::As_Target_103(destcell) }),
                                                (0_u16),
                                            )
                                        });
                                    }
                                }
                                (*this).set_IsNewNavCom( (false as u32));
                                (*this).TrackIndex = 0;
                                return (true);
                            }
                        } else {
                            {
                                let mut __tmp_48 = {
                                    (((&mut (*this).Path[(0) as usize] as *mut FacingType)
                                        as *mut FacingType
                                        as *mut c_char)
                                        as *mut c_void)
                                };
                                let mut __tmp_49 = {
                                    (((&mut (*this).Path[(2) as usize] as *mut FacingType)
                                        as *mut FacingType
                                        as *mut c_char)
                                        as *const c_void)
                                };
                                if (((9) - (2)) as usize) != 0 {
                                    ::std::ptr::copy_nonoverlapping(
                                        __tmp_49,
                                        __tmp_48,
                                        (((9) - (2)) as usize),
                                    )
                                }
                                __tmp_48
                            };
                            (*this).Path[((9) - (2)) as usize] = FacingType_FACING_NONE;
                            (*this).set_IsPlanningToLook( (true as u32));
                        }
                    } else {
                        {
                            let mut __tmp_50 = {
                                (((&mut (*this).Path[(0) as usize] as *mut FacingType)
                                    as *mut FacingType
                                    as *mut c_char)
                                    as *mut c_void)
                            };
                            let mut __tmp_51 = {
                                (((&mut (*this).Path[(1) as usize] as *mut FacingType)
                                    as *mut FacingType
                                    as *mut c_char)
                                    as *const c_void)
                            };
                            if (((9) - (1)) as usize) != 0 {
                                ::std::ptr::copy_nonoverlapping(
                                    __tmp_51,
                                    __tmp_50,
                                    (((9) - (1)) as usize),
                                )
                            }
                            __tmp_50
                        };
                    }
                    (*this).Path[((9) - (1)) as usize] = FacingType_FACING_NONE;
                }
            }
            (*this).set_IsNewNavCom( (false as u32));
            (*this).TrackIndex = 0;
            if !(unsafe { FootClass::Start_Driver(&mut *(this as *mut FootClass), &mut dest) }) {
                (*this).TrackNumber = -1_i32;
                (*this).Path[(0) as usize] = FacingType_FACING_NONE;
                (unsafe { FootClass::Set_Speed(&mut *(this as *mut FootClass), 0) });
            }
        }
        return (false);
    }
pub unsafe fn Lay_Track(this: *mut Self) {
        assert!(((*this).get_IsActive() != 0));
    }
pub unsafe fn Mark_Track(this: *mut Self, mut headto: u32, mut type_: MarkType) {
        assert!(((*this).get_IsActive() != 0));
        let mut value: i32 = 0_i32;
        if ((type_ as i32) == (MarkType_MARK_UP as i32)) {
            value = (false as i32);
        } else {
            value = (true as i32);
        }
        if (headto != 0) {
            if (!((*this).get_IsOnShortTrack() != 0)) && (((*this).TrackNumber) != (-1_i32)) {
                let mut tracknum: i32 =
                    ((*TrackControl_76_get_mut())
                        [((*this).TrackNumber) as usize]
                        .Track as i32);
                if (tracknum != 0) {
                    let mut ptr: *const DriveClass_TrackType =
                        (*RawTracks_77_get_mut())
                            [((tracknum) - (1)) as usize]
                            .Track;
                    let mut cellidx: i32 =
                        (*RawTracks_77_get_mut())
                            [((tracknum) - (1)) as usize]
                            .Cell;
                    if ((cellidx) > (-1_i32)) {
                        let mut dir: DirType = (*ptr.offset((cellidx) as isize)).Facing;
                        if (((*this).TrackIndex) < (cellidx)) && ((cellidx) != (-1_i32)) {
                            let mut offset: u32 = (unsafe {
                                DriveClass::Smooth_Turn(
                                    this,
                                    (*ptr.offset((cellidx) as isize)).Offset,
                                    &mut dir,
                                )
                            });
                            (*(unsafe {
                                MapClass::operator_index_5(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_74,
                                    )),
                                    offset,
                                )
                            }))
                            .Flag
                            .Occupy
                            .Vehicle = (value as u32);
                        }
                    }
                }
            }
            (*(unsafe {
                MapClass::operator_index_5(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_74)),
                    headto,
                )
            }))
            .Flag
            .Occupy
            .Vehicle = (value as u32);
        }
    }
pub unsafe fn Ok_To_Move(&self, _a0: DirType) -> bool {
        assert!((self.get_IsActive() != 0));
        return true;
    }
pub unsafe fn Overrun_Square(&mut self, _a0: i16, _a1: bool) {}
pub unsafe fn Assign_Destination(&mut self, mut target: u16) {
        assert!((self.get_IsActive() != 0));
        if ((target as i32) == (self.NavCom as i32)) {
            return;
        }
        let b: *mut BuildingClass = (unsafe { crate::As_Building_104(target) });
        if (((!((b).is_null()))
            && (unsafe {
                BuildingClass::operator_eq(&raw const (*b), StructType_STRUCT_REFINERY)
            }))
            && (((unsafe { AbstractClass::What_Am_I(((self as *mut DriveClass) as *mut AbstractClass)) }) as i32)
                == (RTTIType_RTTI_UNIT as i32)))
            && ((*((unsafe { TechnoClass::Techno_Type_Class(((self as *mut DriveClass) as *mut TechnoClass)) })
                as *mut UnitTypeClass)).get_IsToHarvest()
                != 0)
        {
            if ((unsafe { RadioClass::Contact_With_Whom(((self as *mut DriveClass) as *mut RadioClass)) }) != (b as *mut TechnoClass))
                && (!(unsafe { RadioClass::In_Radio_Contact(&raw const (*(b as *const RadioClass))) }))
            {
                if (((unsafe {
                    RadioClass::Transmit_Message_16(((self as *mut DriveClass) as *mut RadioClass),
                        RadioMessageType_RADIO_HELLO,
                        (b as *mut RadioClass),
                    )
                }) as i32)
                    == (RadioMessageType_RADIO_ROGER as i32))
                {
                    if ((self.Mission as i32) != (MissionType_MISSION_ENTER as i32))
                        && ((self.Mission as i32) != (MissionType_MISSION_HARVEST as i32))
                    {
                        (unsafe {
                            MissionClass::Assign_Mission(((self as *mut DriveClass) as *mut MissionClass),
                                MissionType_MISSION_ENTER,
                            )
                        });
                        target = (0_u16);
                    } else {
                    }
                } else {
                }
            } else {
            }
        }
        (unsafe { FootClass::Assign_Destination((&raw mut *self) as *mut FootClass, target) });
        self.Path[(0) as usize] = FacingType_FACING_NONE;
        if (!(self.get_IsDriving() != 0))
            && ((self.Mission as i32) != (MissionType_MISSION_UNLOAD as i32))
        {
            (unsafe { DriveClass::Start_Of_Move((self as *mut DriveClass)) });
        }
    }
pub unsafe fn Per_Cell_Process(&mut self, why: PCPType) {
        assert!((self.get_IsActive() != 0));
        if ((why as i32) == (PCPType_PCP_END as i32)) {
            let mut cell: i16 = (unsafe { Coord_Cell_102(self.Coord) });
            if (((unsafe { crate::As_Cell_105(self.NavCom) }) as i32) == (cell as i32)) {
                self.set_IsTurretLockedDown( (false as u32));
                self.NavCom = (0_u16);
                self.Path[(0) as usize] = FacingType_FACING_NONE;
            }
            (unsafe { DriveClass::Lay_Track((self as *mut DriveClass)) });
        }
        (unsafe { FootClass::Per_Cell_Process((&raw mut *self) as *mut FootClass, why) });
    }
pub unsafe fn AI(&mut self) {
        assert!((self.get_IsActive() != 0));
        (unsafe { FootClass::AI((&raw mut *self) as *mut FootClass) });
        if (!(self.get_IsActive() != 0)) || ((self.Height) > (0)) {
            return;
        }
        if (self.get_IsMoebius() != 0) {
            if (((unsafe { AbstractClass::What_Am_I(((self as *mut DriveClass) as *mut AbstractClass)) }) as i32)
                != (RTTIType_RTTI_UNIT as i32))
                || (((*(*((self as *mut DriveClass) as *mut UnitClass)).Class).Type as i32)
                    != (UnitType_UNIT_CHRONOTANK as i32))
            {
                if ((unsafe {
                    CDTimerClass_FrameTimerClass_::to_u32(&raw const self.MoebiusCountDown)
                }) == (0_u32))
                {
                    self.set_IsMoebius( (false as u32));
                    (unsafe {
                        let _cell: i16 = self.MoebiusCell;
                        DriveClass::Teleport_To((self as *mut DriveClass), _cell)
                    });
                    self.MoebiusCell = 0_i16;
                }
            }
        }
        if ((self.TrackNumber) != (-1_i32)) {
            (unsafe { DriveClass::While_Moving((self as *mut DriveClass)) });
            if !(self.get_IsActive() != 0) {
                return;
            }
            if (((self.TrackNumber) == (-1_i32))
                && ((unsafe { crate::Target_Legal_97(self.NavCom) })
                    || ((self.Path[(0) as usize] as i32) != (FacingType_FACING_NONE as i32))))
                && ((((unsafe { AbstractClass::What_Am_I(((self as *mut DriveClass) as *mut AbstractClass)) }) as i32)
                    != (RTTIType_RTTI_UNIT as i32))
                    || (!((*((self as *mut DriveClass) as *mut UnitClass)).get_IsDumping() != 0)))
            {
                (unsafe { DriveClass::Start_Of_Move((self as *mut DriveClass)) });
                if !(self.get_IsActive() != 0) {
                    return;
                }
                (unsafe { DriveClass::While_Moving((self as *mut DriveClass)) });
                if !(self.get_IsActive() != 0) {
                    return;
                }
            }
        } else {
            if ((unsafe { FacingClass::Is_Rotating(&raw const self.PrimaryFacing) }) != 0) {
                (unsafe { FootClass::Mark(&mut *((&raw mut *self) as *mut FootClass), MarkType_MARK_CHANGE_REDRAW) });
                if ((unsafe {
                    let _rate: i32 = (unsafe {
                        let _lvalue: i32 = (*(unsafe {
                            TechnoClass::Techno_Type_Class(((self as *mut DriveClass) as *mut TechnoClass))
                        }))
                        .ROT;
                        let mut _rvalue: *const fixed = &(*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                        }))
                        .GroundspeedBias;
                        operator_mul_17(_lvalue, _rvalue)
                    });
                    FacingClass::Rotation_Adjust(&raw mut self.PrimaryFacing, _rate)
                }) != 0)
                {
                    (unsafe { FootClass::Mark(&mut *((&raw mut *self) as *mut FootClass), MarkType_MARK_CHANGE_REDRAW) });
                }
                if !(self.get_IsRotating() != 0) {
                    (unsafe { self.Per_Cell_Process(PCPType_PCP_ROTATION) });
                    if !(self.get_IsActive() != 0) {
                        return;
                    }
                }
            } else {
                if (((self.Mission as i32) != (MissionType_MISSION_GUARD as i32))
                    || (unsafe { crate::Target_Legal_97(self.NavCom) }))
                    && ((self.Mission as i32) != (MissionType_MISSION_UNLOAD as i32))
                {
                    if (unsafe { crate::Target_Legal_97(self.NavCom) })
                        || ((self.Path[(0) as usize] as i32) != (FacingType_FACING_NONE as i32))
                    {
                        let mut land: LandType = LandType_LAND_NONE;
                        if (((unsafe { AbstractClass::What_Am_I(((self as *mut DriveClass) as *mut AbstractClass)) })
                            as i32)
                            == (RTTIType_RTTI_INFANTRY as i32))
                            || (((unsafe { AbstractClass::What_Am_I(((self as *mut DriveClass) as *mut AbstractClass)) })
                                as i32)
                                == (RTTIType_RTTI_UNIT as i32))
                        {
                            land = (unsafe {
                                CellClass::Land_Type(
                                    &raw const (*(unsafe {
                                        MapClass::operator_index_5(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_74,
                                            )),
                                            (unsafe {
                                                ObjectClass::Center_Coord(((self as *mut DriveClass) as *mut ObjectClass))
                                            }),
                                        )
                                    })),
                                )
                            });
                        }
                        if (((((((self.get_IsLocked() != 0)
                            && ((self.Mission as i32) != (MissionType_MISSION_ENTER as i32)))
                            && (unsafe { crate::Target_Legal_97(self.NavCom) }))
                            && (!(unsafe {
                                let _cell: i16 = (unsafe { crate::As_Cell_105(self.NavCom) });
                                TechnoClass::Is_In_Same_Zone(((self as *mut DriveClass) as *mut TechnoClass), _cell)
                            })))
                            && ((land as i32) != (LandType_LAND_ROCK as i32)))
                            && ((land as i32) != (LandType_LAND_WATER as i32)))
                            && ((land as i32) != (LandType_LAND_RIVER as i32)))
                            && (!(!(unsafe {
                                CCPtr_TeamClass_::to_pmutTeamClass(&raw const self.Team)
                            })
                            .is_null()))
                        {
                            (unsafe { self.Stop_Driver() });
                            (unsafe { self.Assign_Destination((0_u16)) });
                        } else {
                            (unsafe { DriveClass::Start_Of_Move((self as *mut DriveClass)) });
                            if !(self.get_IsActive() != 0) {
                                return;
                            }
                            (unsafe { DriveClass::While_Moving((self as *mut DriveClass)) });
                            if !(self.get_IsActive() != 0) {
                                return;
                            }
                        }
                    } else {
                        (unsafe { self.Stop_Driver() });
                    }
                }
            }
        }
    }
#[allow(unconditional_panic)]
pub unsafe fn Debug_Dump(&self, mono: *mut MonoClass) {
        assert!((self.get_IsActive() != 0));
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                66,
                14,
                12,
                1,
                (if (self.get_IsMoebius() != 0) {
                    MonoClass_MonoAttribs_INVERSE
                } else {
                    MonoClass_MonoAttribs_NORMAL
                } as i32),
            )
        });
        (unsafe { FootClass::Debug_Dump((&raw const *self) as *const FootClass, mono) });
    }
pub unsafe fn Stop_Driver(&mut self) -> bool {
        assert!((self.get_IsActive() != 0));
        if ((unsafe { FootClass::Head_To_Coord(((self as *mut DriveClass) as *mut FootClass)) }) != 0) {
            let mut temp: i32 = (self.get_IsDown() as i32);
            if (temp != 0) {
                (unsafe { FootClass::Mark(&mut *((&raw mut *self) as *mut FootClass), MarkType_MARK_UP) });
            }
            (unsafe {
                let _headto: u32 = (unsafe { FootClass::Head_To_Coord(((self as *mut DriveClass) as *mut FootClass)) });
                DriveClass::Mark_Track((self as *mut DriveClass), _headto, MarkType_MARK_UP)
            });
            if (temp != 0) {
                (unsafe { FootClass::Mark(&mut *((&raw mut *self) as *mut FootClass), MarkType_MARK_DOWN) });
            }
        }
        return (unsafe { FootClass::Stop_Driver(&mut *((&raw mut *self) as *mut FootClass)) });
    }
pub unsafe fn Fixup_Path(&mut self, path: *mut PathType) {
        assert!((self.get_IsActive() != 0));
        let mut stage: [FacingType; 6] = [
            FacingType_FACING_N,
            FacingType_FACING_N,
            FacingType_FACING_N,
            FacingType_FACING_N,
            FacingType_FACING_N,
            FacingType_FACING_N,
        ];
        let mut facediff: i32 = 0_i32;
        let mut index: i32 = 0_i32;
        let mut counter: i32 = 0_i32;
        let mut ptr: *mut FacingType = std::ptr::null_mut();
        let mut ptr2: *mut FacingType = std::ptr::null_mut();
        let mut nextpath: FacingType = (0 as c_char);
        let mut cell: i16 = 0_i16;
        let mut ok: bool = false;
        if (!(!(path).is_null()))
            || (((*(*path).Command.offset((0) as isize)) as i32) == (FacingType_FACING_NONE as i32))
        {
            return;
        }
        if (((unsafe { AbstractClass::What_Am_I(((self as *mut DriveClass) as *mut AbstractClass)) }) as i32)
            == (RTTIType_RTTI_UNIT as i32))
            || (((unsafe { AbstractClass::What_Am_I(((self as *mut DriveClass) as *mut AbstractClass)) }) as i32)
                == (RTTIType_RTTI_VESSEL as i32))
        {
            return;
        }
        facediff = ((unsafe {
            FacingClass::Difference_13(
                &raw const self.PrimaryFacing,
                ((((*(*path).Command.offset((0) as isize)) as i32) << (5)) as DirType),
            )
        }) >> (5));
        if !(facediff != 0) {
            return;
        }
        if ((((unsafe {
            crate::Dir_Facing_99((unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) }))
        }) as i32)
            & (FacingType_FACING_NE as i32))
            != 0)
        {
            ptr = (&mut (*_dpath_107_get_mut())[(unsafe {
                let _f1: FacingType = ((if ((facediff) < (0)) {
                    -(facediff)
                } else {
                    (facediff)
                }) as FacingType);
                operator_sub_108(_f1, FacingType_FACING_NE)
            })
                as usize][(1) as usize] as *mut FacingType);
            counter = ((*_dpath_107_get_mut())[(unsafe {
                let _f1: FacingType = ((if ((facediff) < (0)) {
                    -(facediff)
                } else {
                    (facediff)
                }) as FacingType);
                operator_sub_108(_f1, FacingType_FACING_NE)
            })
                as usize][(0) as usize] as i32);
        } else {
            ptr = (&mut (*_path_106_get_mut())[(unsafe {
                let _f1: FacingType = ((if ((facediff) < (0)) {
                    -(facediff)
                } else {
                    (facediff)
                }) as FacingType);
                operator_sub_108(_f1, FacingType_FACING_NE)
            })
                as usize][(1) as usize] as *mut FacingType);
            counter = ((*_path_106_get_mut())[(unsafe {
                let _f1: FacingType = ((if ((facediff) < (0)) {
                    -(facediff)
                } else {
                    (facediff)
                }) as FacingType);
                operator_sub_108(_f1, FacingType_FACING_NE)
            })
                as usize][(0) as usize] as i32);
        }
        ptr2 = ptr;
        ok = true;
        cell = (unsafe { Coord_Cell_102(self.Coord) });
        nextpath = (unsafe {
            crate::Dir_Facing_99((unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) }))
        });
        index = 0;
        'loop_: while ((index) < (counter)) {
            'for_body: {
                if ((facediff) > (0)) {
                    nextpath = (unsafe {
                        let _f1: FacingType = nextpath;
                        operator_add_101(_f1, (*ptr.postfix_inc()))
                    });
                } else {
                    nextpath = (unsafe {
                        let _f1: FacingType = nextpath;
                        operator_sub_108(_f1, (*ptr.postfix_inc()))
                    });
                }
                stage[(index) as usize] = nextpath;
                cell = (unsafe { Adjacent_Cell_66(cell, nextpath) });
                if (((unsafe { FootClass::Can_Enter_Cell(&*((&raw const *self) as *const FootClass), cell, nextpath) }) as i32)
                    != (MoveType_MOVE_OK as i32))
                {
                    ok = false;
                    break 'loop_;
                }
            }
            index.postfix_inc();
        }
        if (!(ok))
            && ((if ((facediff) < (0)) {
                -(facediff)
            } else {
                (facediff)
            }) == (4))
        {
            ptr = ptr2;
            facediff = -facediff;
            ok = true;
            cell = (unsafe { Coord_Cell_102(self.Coord) });
            nextpath = (unsafe {
                crate::Dir_Facing_99((unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) }))
            });
            index = 0;
            'loop_: while ((index) < (counter)) {
                'for_body: {
                    if ((facediff) > (0)) {
                        nextpath = (unsafe {
                            let _f1: FacingType = nextpath;
                            operator_add_101(_f1, (*ptr.postfix_inc()))
                        });
                    } else {
                        nextpath = (unsafe {
                            let _f1: FacingType = nextpath;
                            operator_sub_108(_f1, (*ptr.postfix_inc()))
                        });
                    }
                    stage[(index) as usize] = nextpath;
                    cell = (unsafe {
                        Coord_Cell_102(
                            ((unsafe {
                                Adjacent_Cell_66(
                                    ((unsafe { Cell_Coord_109(cell) }) as i16),
                                    nextpath,
                                )
                            }) as u32),
                        )
                    });
                    if (((unsafe { FootClass::Can_Enter_Cell(&*((&raw const *self) as *const FootClass), cell, nextpath) }) as i32)
                        != (MoveType_MOVE_OK as i32))
                    {
                        ok = false;
                        break 'loop_;
                    }
                }
                index.postfix_inc();
            }
        }
        if ok {
            if (((*path).Length) <= (1)) {
                {
                    let mut __tmp_52 = {
                        (((&mut stage[(0) as usize] as *mut FacingType) as *mut FacingType
                            as *mut c_char) as *mut c_void)
                    };
                    let mut __tmp_53 =
                        { (((*path).Command as *mut c_char) as *const c_void) };
                    let mut __tmp_54 =
                        { ((if ((counter) > (1)) { (counter) } else { (1) }) as usize) };
                    if __tmp_54 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_53, __tmp_52, __tmp_54)
                    }
                    __tmp_52
                };
                (*path).Length = counter;
            } else {
                if (counter != 0) {
                    counter.postfix_dec();
                    (*(*path).Command.offset((0) as isize)) = stage[(counter) as usize];
                    (unsafe {
                        FootClass::Optimize_Moves(((self as *mut DriveClass) as *mut FootClass), path, MoveType_MOVE_OK)
                    });
                }
                if (counter != 0) {
                    {
                        let mut __tmp_55 = {
                            (((&mut (*(*path).Command.offset((0) as isize)) as *mut FacingType)
                                as *mut FacingType
                                as *mut c_char)
                                as *mut c_void)
                        };
                        let mut __tmp_56 = {
                            (((&mut (*(*path).Command.offset((counter) as isize))
                                as *mut FacingType) as *mut FacingType
                                as *mut c_char)
                                as *const c_void)
                        };
                        let mut __tmp_57 = { (((40) - (counter)) as usize) };
                        if __tmp_57 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_56, __tmp_55, __tmp_57)
                        }
                        __tmp_55
                    };
                    {
                        let mut __tmp_58 = {
                            (((&mut stage[(0) as usize] as *mut FacingType) as *mut FacingType
                                as *mut c_char)
                                as *mut c_void)
                        };
                        let mut __tmp_59 = {
                            (((&mut (*(*path).Command.offset((0) as isize)) as *mut FacingType)
                                as *mut FacingType
                                as *mut c_char)
                                as *const c_void)
                        };
                        let mut __tmp_60 = { (counter as usize) };
                        if __tmp_60 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_59, __tmp_58, __tmp_60)
                        }
                        __tmp_58
                    };
                    (*path).Length += counter;
                }
            }
            (*(*path).Command.offset(((*path).Length) as isize)) = FacingType_FACING_NONE;
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _response_91_SyncCell<T>(T);
impl<T> std::ops::Deref for _response_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _response_91_SyncCell<T> {}
unsafe impl<T> Send for _response_91_SyncCell<T> {}

pub unsafe fn __static_init__response_91() -> _response_91_SyncCell<[VocType; 6]> {
    _response_91_SyncCell(unsafe {
    [
        VocType_VOC_VEHIC,
        VocType_VOC_REPORT,
        VocType_VOC_YESSIR,
        VocType_VOC_YESSIR,
        VocType_VOC_YESSIR,
        VocType_VOC_AWAIT,
    ]

    })
}

/// The static, initialised exactly once.
pub static _response_91: std::sync::OnceLock<_response_91_SyncCell<[VocType; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _response_91_get() -> &'static [VocType; 6] {
    &_response_91.get_or_init(|| unsafe { __static_init__response_91() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _response_91_get_mut() -> &'static mut [VocType; 6] {
    let cell = _response_91.get_or_init(|| unsafe { __static_init__response_91() });
    &mut (*(cell as *const _response_91_SyncCell<[VocType; 6]> as *mut _response_91_SyncCell<[VocType; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _response_94_SyncCell<T>(T);
impl<T> std::ops::Deref for _response_94_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _response_94_SyncCell<T> {}
unsafe impl<T> Send for _response_94_SyncCell<T> {}

pub unsafe fn __static_init__response_94() -> _response_94_SyncCell<[VocType; 2]> {
    _response_94_SyncCell(unsafe {  [VocType_VOC_ACKNOWL, VocType_VOC_AFFIRM]
    })
}

/// The static, initialised exactly once.
pub static _response_94: std::sync::OnceLock<_response_94_SyncCell<[VocType; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _response_94_get() -> &'static [VocType; 2] {
    &_response_94.get_or_init(|| unsafe { __static_init__response_94() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _response_94_get_mut() -> &'static mut [VocType; 2] {
    let cell = _response_94.get_or_init(|| unsafe { __static_init__response_94() });
    &mut (*(cell as *const _response_94_SyncCell<[VocType; 2]> as *mut _response_94_SyncCell<[VocType; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _response_95_SyncCell<T>(T);
impl<T> std::ops::Deref for _response_95_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _response_95_SyncCell<T> {}
unsafe impl<T> Send for _response_95_SyncCell<T> {}

pub unsafe fn __static_init__response_95() -> _response_95_SyncCell<[VocType; 2]> {
    _response_95_SyncCell(unsafe {  [VocType_VOC_AFFIRM, VocType_VOC_ACKNOWL]
    })
}

/// The static, initialised exactly once.
pub static _response_95: std::sync::OnceLock<_response_95_SyncCell<[VocType; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _response_95_get() -> &'static [VocType; 2] {
    &_response_95.get_or_init(|| unsafe { __static_init__response_95() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _response_95_get_mut() -> &'static mut [VocType; 2] {
    let cell = _response_95.get_or_init(|| unsafe { __static_init__response_95() });
    &mut (*(cell as *const _response_95_SyncCell<[VocType; 2]> as *mut _response_95_SyncCell<[VocType; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _path_106_SyncCell<T>(T);
impl<T> std::ops::Deref for _path_106_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _path_106_SyncCell<T> {}
unsafe impl<T> Send for _path_106_SyncCell<T> {}

pub unsafe fn __static_init__path_106() -> _path_106_SyncCell<[[FacingType; 6]; 4]> {
    _path_106_SyncCell(unsafe {
        [
            [
                ((2) as FacingType),
                ((0) as FacingType),
                ((2) as FacingType),
                ((0) as FacingType),
                ((0) as FacingType),
                ((0) as FacingType),
            ],
            [
                ((3) as FacingType),
                ((0) as FacingType),
                ((2) as FacingType),
                ((2) as FacingType),
                ((0) as FacingType),
                ((0) as FacingType),
            ],
            [
                ((4) as FacingType),
                ((0) as FacingType),
                ((2) as FacingType),
                ((2) as FacingType),
                ((0) as FacingType),
                ((0) as FacingType),
            ],
            [
                ((4) as FacingType),
                ((0) as FacingType),
                ((2) as FacingType),
                ((2) as FacingType),
                ((1) as FacingType),
                ((0) as FacingType),
            ],
        ]

    })
}

/// The static, initialised exactly once.
pub static _path_106: std::sync::OnceLock<_path_106_SyncCell<[[FacingType; 6]; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _path_106_get() -> &'static [[FacingType; 6]; 4] {
    &_path_106.get_or_init(|| unsafe { __static_init__path_106() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _path_106_get_mut() -> &'static mut [[FacingType; 6]; 4] {
    let cell = _path_106.get_or_init(|| unsafe { __static_init__path_106() });
    &mut (*(cell as *const _path_106_SyncCell<[[FacingType; 6]; 4]> as *mut _path_106_SyncCell<[[FacingType; 6]; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _dpath_107_SyncCell<T>(T);
impl<T> std::ops::Deref for _dpath_107_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _dpath_107_SyncCell<T> {}
unsafe impl<T> Send for _dpath_107_SyncCell<T> {}

pub unsafe fn __static_init__dpath_107() -> _dpath_107_SyncCell<[[FacingType; 6]; 4]> {
    _dpath_107_SyncCell(unsafe {
        [
            [
                ((0) as FacingType),
                ((0) as FacingType),
                ((0) as FacingType),
                ((0) as FacingType),
                ((0) as FacingType),
                ((0) as FacingType),
            ],
            [
                ((3) as FacingType),
                ((0) as FacingType),
                ((2) as FacingType),
                ((2) as FacingType),
                ((0) as FacingType),
                ((0) as FacingType),
            ],
            [
                ((4) as FacingType),
                ((0) as FacingType),
                ((2) as FacingType),
                ((2) as FacingType),
                ((1) as FacingType),
                ((0) as FacingType),
            ],
            [
                ((5) as FacingType),
                ((0) as FacingType),
                ((2) as FacingType),
                ((2) as FacingType),
                ((1) as FacingType),
                ((0) as FacingType),
            ],
        ]

    })
}

/// The static, initialised exactly once.
pub static _dpath_107: std::sync::OnceLock<_dpath_107_SyncCell<[[FacingType; 6]; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _dpath_107_get() -> &'static [[FacingType; 6]; 4] {
    &_dpath_107.get_or_init(|| unsafe { __static_init__dpath_107() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _dpath_107_get_mut() -> &'static mut [[FacingType; 6]; 4] {
    let cell = _dpath_107.get_or_init(|| unsafe { __static_init__dpath_107() });
    &mut (*(cell as *const _dpath_107_SyncCell<[[FacingType; 6]; 4]> as *mut _dpath_107_SyncCell<[[FacingType; 6]; 4]>)).0
}
#[repr(C)]

pub struct TurretClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub StoredType: *const ObjectTypeClass,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u32,
    pub Bits_IsFalling: u32,
    pub Riser: i32,
    pub Height: i32,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Stage: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
    pub Rate: i32,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer_MissionClass: CDTimerClass_FrameTimerClass_,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 20],
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_55,
    pub Bits_IsToRedraw: u32,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Crew: CrewClass,
    pub Bits_IsUseless: u32,
    pub ArmorBias: fixed,
    pub FirepowerBias: fixed,
    pub IdleTimer: CDTimerClass_FrameTimerClass_,
    pub IronCurtainCountDown: CDTimerClass_FrameTimerClass_,
    pub SpiedBy: u32,
    pub ArchiveTarget: u16,
    pub House: CCPtr_HouseClass_,
    pub Cloak: CloakType,
    pub CloakingDevice: StageClass,
    pub CloakDelay: CDTimerClass_FrameTimerClass_,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub PrimaryFacing: FacingClass,
    pub Arm: CDTimerClass_FrameTimerClass_,
    pub Ammo: i32,
    pub ElectricZapDelay: i32,
    pub ElectricZapTarget: u32,
    pub ElectricZapWhich: i32,
    pub PurchasePrice: i32,
    pub IsDiscoveredByPlayerMask: u32,
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub LastMessage_FootClass: RadioMessageType,
    pub Radio_FootClass: *mut RadioClass,
    pub Crew_FootClass: CrewClass,
    pub ArmorBias_FootClass: fixed,
    pub FirepowerBias_FootClass: fixed,
    pub IdleTimer_FootClass: CDTimerClass_FrameTimerClass_,
    pub IronCurtainCountDown_FootClass: CDTimerClass_FrameTimerClass_,
    pub SpiedBy_FootClass: u32,
    pub ArchiveTarget_FootClass: u16,
    pub House_FootClass: CCPtr_HouseClass_,
    pub Cloak_FootClass: CloakType,
    pub CloakingDevice_FootClass: StageClass,
    pub CloakDelay_FootClass: CDTimerClass_FrameTimerClass_,
    pub TarCom_FootClass: u16,
    pub SuspendedTarCom_FootClass: u16,
    pub PrimaryFacing_FootClass: FacingClass,
    pub Arm_FootClass: CDTimerClass_FrameTimerClass_,
    pub Ammo_FootClass: i32,
    pub ElectricZapDelay_FootClass: i32,
    pub ElectricZapTarget_FootClass: u32,
    pub ElectricZapWhich_FootClass: i32,
    pub PurchasePrice_FootClass: i32,
    pub IsDiscoveredByPlayerMask_FootClass: u32,
    pub Bits_IsScanLimited: u32,
    pub Speed: i32,
    pub SpeedBias: fixed,
    pub XFormOffset: i32,
    pub YFormOffset: i32,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub NavQueue: [u16; 10],
    pub Team: CCPtr_TeamClass_,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    pub PathThreshhold: MoveType,
    pub PathDelay: CDTimerClass_FrameTimerClass_,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: CDTimerClass_FrameTimerClass_,
    pub FormationSpeed: SpeedType,
    pub FormationMaxSpeed: MPHType,
    HeadToCoord: u32,
    SaveLoadPadding_FootClass: [u8; 16],
    pub LastMessage_DriveClass: RadioMessageType,
    pub Radio_DriveClass: *mut RadioClass,
    pub Crew_DriveClass: CrewClass,
    pub IsUseless_DriveClass: u32,
    pub IsTickedOff_DriveClass: u32,
    pub IsCloakable_DriveClass: u32,
    pub IsLeader_DriveClass: u32,
    pub IsALoaner_DriveClass: u32,
    pub IsLocked_DriveClass: u32,
    pub IsInRecoilState_DriveClass: u32,
    pub IsTethered_DriveClass: u32,
    pub IsOwnedByPlayer_DriveClass: u32,
    pub IsDiscoveredByPlayer_DriveClass: u32,
    pub IsDiscoveredByComputer_DriveClass: u32,
    pub IsALemon_DriveClass: u32,
    pub IsSecondShot_DriveClass: u32,
    pub ArmorBias_DriveClass: fixed,
    pub FirepowerBias_DriveClass: fixed,
    pub IdleTimer_DriveClass: CDTimerClass_FrameTimerClass_,
    pub IronCurtainCountDown_DriveClass: CDTimerClass_FrameTimerClass_,
    pub SpiedBy_DriveClass: u32,
    pub ArchiveTarget_DriveClass: u16,
    pub House_DriveClass: CCPtr_HouseClass_,
    pub Cloak_DriveClass: CloakType,
    pub CloakingDevice_DriveClass: StageClass,
    pub CloakDelay_DriveClass: CDTimerClass_FrameTimerClass_,
    pub TarCom_DriveClass: u16,
    pub SuspendedTarCom_DriveClass: u16,
    pub PrimaryFacing_DriveClass: FacingClass,
    pub Arm_DriveClass: CDTimerClass_FrameTimerClass_,
    pub Ammo_DriveClass: i32,
    pub ElectricZapDelay_DriveClass: i32,
    pub ElectricZapTarget_DriveClass: u32,
    pub ElectricZapWhich_DriveClass: i32,
    pub PurchasePrice_DriveClass: i32,
    pub IsDiscoveredByPlayerMask_DriveClass: u32,
    pub Speed_DriveClass: i32,
    pub SpeedBias_DriveClass: fixed,
    pub XFormOffset_DriveClass: i32,
    pub YFormOffset_DriveClass: i32,
    pub NavCom_DriveClass: u16,
    pub SuspendedNavCom_DriveClass: u16,
    pub NavQueue_DriveClass: [u16; 10],
    pub Team_DriveClass: CCPtr_TeamClass_,
    pub Group_DriveClass: u8,
    pub Member_DriveClass: *mut FootClass,
    pub Path_DriveClass: [FacingType; 9],
    pub PathThreshhold_DriveClass: MoveType,
    pub PathDelay_DriveClass: CDTimerClass_FrameTimerClass_,
    pub TryTryAgain_DriveClass: i32,
    pub BaseAttackTimer_DriveClass: CDTimerClass_FrameTimerClass_,
    pub FormationSpeed_DriveClass: SpeedType,
    pub FormationMaxSpeed_DriveClass: MPHType,
    HeadToCoord_DriveClass: u32,
    SaveLoadPadding_DriveClass: [u8; 16],
    pub Bits_IsHarvesting: u32,
    pub MoebiusCountDown: CDTimerClass_FrameTimerClass_,
    pub MoebiusCell: i16,
    pub Bits_IsTurretLockedDown: u32,
    SpeedAccum: i32,
    TrackNumber: i32,
    TrackIndex: i32,
    pub Reload: TCountDownTimerClass,
    pub SecondaryFacing: FacingClass,
}
impl TurretClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl TurretClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFalling(&self) -> u32 {
        (((self.Bits_IsFalling >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFalling(&mut self, value: u32) {
        self.Bits_IsFalling = (self.Bits_IsFalling & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl TurretClass {
    #[inline]
    pub fn get_FlashCount(&self) -> u32 {
        (((self.Bits_FlashCount >> 0) & 0x7fu32) as u32)
    }

    #[inline]
    pub fn set_FlashCount(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x7fu32) << 0)) | ((((value & 0x7fu32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsBlushing(&self) -> u32 {
        (((self.Bits_FlashCount >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlushing(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

}

impl TurretClass {
    #[inline]
    pub fn get_IsToRedraw(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRedraw(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl TurretClass {
    #[inline]
    pub fn get_IsUseless(&self) -> u32 {
        (((self.Bits_IsUseless >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsUseless >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsUseless >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsUseless >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsUseless >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsUseless >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsUseless >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsUseless >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsUseless >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsUseless >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsUseless >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsUseless >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsUseless >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl TurretClass {
    #[inline]
    pub fn get_IsScanLimited(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScanLimited(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsFormationMove(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFormationMove(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsNavQueueLoop(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNavQueueLoop(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsScattering(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScattering(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsMovingOntoBridge(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMovingOntoBridge(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl TurretClass {
    #[inline]
    pub fn get_IsHarvesting(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHarvesting(&mut self, value: u32) {
        self.Bits_IsHarvesting = (self.Bits_IsHarvesting & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsMoebius(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMoebius(&mut self, value: u32) {
        self.Bits_IsHarvesting = (self.Bits_IsHarvesting & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsTurretLockedDown(&self) -> u32 {
        (((self.Bits_IsTurretLockedDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretLockedDown(&mut self, value: u32) {
        self.Bits_IsTurretLockedDown = (self.Bits_IsTurretLockedDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsOnShortTrack(&self) -> u32 {
        (((self.Bits_IsTurretLockedDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOnShortTrack(&mut self, value: u32) {
        self.Bits_IsTurretLockedDown = (self.Bits_IsTurretLockedDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

#[repr(C)]
#[derive(Default)]
pub struct TarComClass {}
#[repr(C)]

pub struct UnitClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub StoredType: *const ObjectTypeClass,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u32,
    pub Bits_IsFalling: u32,
    pub Riser: i32,
    pub Height: i32,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Stage: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
    pub Rate: i32,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer_MissionClass: CDTimerClass_FrameTimerClass_,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 20],
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_55,
    pub Bits_IsToRedraw: u32,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Crew: CrewClass,
    pub Bits_IsUseless: u32,
    pub ArmorBias: fixed,
    pub FirepowerBias: fixed,
    pub IdleTimer: CDTimerClass_FrameTimerClass_,
    pub IronCurtainCountDown: CDTimerClass_FrameTimerClass_,
    pub SpiedBy: u32,
    pub ArchiveTarget: u16,
    pub House: CCPtr_HouseClass_,
    pub Cloak: CloakType,
    pub CloakingDevice: StageClass,
    pub CloakDelay: CDTimerClass_FrameTimerClass_,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub PrimaryFacing: FacingClass,
    pub Arm: CDTimerClass_FrameTimerClass_,
    pub Ammo: i32,
    pub ElectricZapDelay: i32,
    pub ElectricZapTarget: u32,
    pub ElectricZapWhich: i32,
    pub PurchasePrice: i32,
    pub IsDiscoveredByPlayerMask: u32,
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub LastMessage_FootClass: RadioMessageType,
    pub Radio_FootClass: *mut RadioClass,
    pub Crew_FootClass: CrewClass,
    pub ArmorBias_FootClass: fixed,
    pub FirepowerBias_FootClass: fixed,
    pub IdleTimer_FootClass: CDTimerClass_FrameTimerClass_,
    pub IronCurtainCountDown_FootClass: CDTimerClass_FrameTimerClass_,
    pub SpiedBy_FootClass: u32,
    pub ArchiveTarget_FootClass: u16,
    pub House_FootClass: CCPtr_HouseClass_,
    pub Cloak_FootClass: CloakType,
    pub CloakingDevice_FootClass: StageClass,
    pub CloakDelay_FootClass: CDTimerClass_FrameTimerClass_,
    pub TarCom_FootClass: u16,
    pub SuspendedTarCom_FootClass: u16,
    pub PrimaryFacing_FootClass: FacingClass,
    pub Arm_FootClass: CDTimerClass_FrameTimerClass_,
    pub Ammo_FootClass: i32,
    pub ElectricZapDelay_FootClass: i32,
    pub ElectricZapTarget_FootClass: u32,
    pub ElectricZapWhich_FootClass: i32,
    pub PurchasePrice_FootClass: i32,
    pub IsDiscoveredByPlayerMask_FootClass: u32,
    pub Bits_IsScanLimited: u32,
    pub Speed: i32,
    pub SpeedBias: fixed,
    pub XFormOffset: i32,
    pub YFormOffset: i32,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub NavQueue: [u16; 10],
    pub Team: CCPtr_TeamClass_,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    pub PathThreshhold: MoveType,
    pub PathDelay: CDTimerClass_FrameTimerClass_,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: CDTimerClass_FrameTimerClass_,
    pub FormationSpeed: SpeedType,
    pub FormationMaxSpeed: MPHType,
    HeadToCoord: u32,
    SaveLoadPadding_FootClass: [u8; 16],
    pub LastMessage_DriveClass: RadioMessageType,
    pub Radio_DriveClass: *mut RadioClass,
    pub Crew_DriveClass: CrewClass,
    pub IsUseless_DriveClass: u32,
    pub IsTickedOff_DriveClass: u32,
    pub IsCloakable_DriveClass: u32,
    pub IsLeader_DriveClass: u32,
    pub IsALoaner_DriveClass: u32,
    pub IsLocked_DriveClass: u32,
    pub IsInRecoilState_DriveClass: u32,
    pub IsTethered_DriveClass: u32,
    pub IsOwnedByPlayer_DriveClass: u32,
    pub IsDiscoveredByPlayer_DriveClass: u32,
    pub IsDiscoveredByComputer_DriveClass: u32,
    pub IsALemon_DriveClass: u32,
    pub IsSecondShot_DriveClass: u32,
    pub ArmorBias_DriveClass: fixed,
    pub FirepowerBias_DriveClass: fixed,
    pub IdleTimer_DriveClass: CDTimerClass_FrameTimerClass_,
    pub IronCurtainCountDown_DriveClass: CDTimerClass_FrameTimerClass_,
    pub SpiedBy_DriveClass: u32,
    pub ArchiveTarget_DriveClass: u16,
    pub House_DriveClass: CCPtr_HouseClass_,
    pub Cloak_DriveClass: CloakType,
    pub CloakingDevice_DriveClass: StageClass,
    pub CloakDelay_DriveClass: CDTimerClass_FrameTimerClass_,
    pub TarCom_DriveClass: u16,
    pub SuspendedTarCom_DriveClass: u16,
    pub PrimaryFacing_DriveClass: FacingClass,
    pub Arm_DriveClass: CDTimerClass_FrameTimerClass_,
    pub Ammo_DriveClass: i32,
    pub ElectricZapDelay_DriveClass: i32,
    pub ElectricZapTarget_DriveClass: u32,
    pub ElectricZapWhich_DriveClass: i32,
    pub PurchasePrice_DriveClass: i32,
    pub IsDiscoveredByPlayerMask_DriveClass: u32,
    pub Speed_DriveClass: i32,
    pub SpeedBias_DriveClass: fixed,
    pub XFormOffset_DriveClass: i32,
    pub YFormOffset_DriveClass: i32,
    pub NavCom_DriveClass: u16,
    pub SuspendedNavCom_DriveClass: u16,
    pub NavQueue_DriveClass: [u16; 10],
    pub Team_DriveClass: CCPtr_TeamClass_,
    pub Group_DriveClass: u8,
    pub Member_DriveClass: *mut FootClass,
    pub Path_DriveClass: [FacingType; 9],
    pub PathThreshhold_DriveClass: MoveType,
    pub PathDelay_DriveClass: CDTimerClass_FrameTimerClass_,
    pub TryTryAgain_DriveClass: i32,
    pub BaseAttackTimer_DriveClass: CDTimerClass_FrameTimerClass_,
    pub FormationSpeed_DriveClass: SpeedType,
    pub FormationMaxSpeed_DriveClass: MPHType,
    HeadToCoord_DriveClass: u32,
    SaveLoadPadding_DriveClass: [u8; 16],
    pub Bits_IsHarvesting: u32,
    pub MoebiusCountDown: CDTimerClass_FrameTimerClass_,
    pub MoebiusCell: i16,
    pub Bits_IsTurretLockedDown: u32,
    SpeedAccum: i32,
    TrackNumber: i32,
    TrackIndex: i32,
    pub Reload: TCountDownTimerClass,
    pub SecondaryFacing: FacingClass,
    pub Class: *const UnitTypeClass,
    pub Flagged: HousesType,
    pub Bits_IsDumping: u32,
    pub HarvestTimer: TCountDownTimerClass,
    pub TiberiumUnloadRefinery: *mut BuildingClass,
    pub Gems: i32,
    pub Gold: i32,
    pub SaveLoadPadding_UnitClass: [u8; 28],
}
impl UnitClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl UnitClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFalling(&self) -> u32 {
        (((self.Bits_IsFalling >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFalling(&mut self, value: u32) {
        self.Bits_IsFalling = (self.Bits_IsFalling & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl UnitClass {
    #[inline]
    pub fn get_FlashCount(&self) -> u32 {
        (((self.Bits_FlashCount >> 0) & 0x7fu32) as u32)
    }

    #[inline]
    pub fn set_FlashCount(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x7fu32) << 0)) | ((((value & 0x7fu32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsBlushing(&self) -> u32 {
        (((self.Bits_FlashCount >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlushing(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

}

impl UnitClass {
    #[inline]
    pub fn get_IsToRedraw(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRedraw(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl UnitClass {
    #[inline]
    pub fn get_IsUseless(&self) -> u32 {
        (((self.Bits_IsUseless >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsUseless >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsUseless >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsUseless >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsUseless >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsUseless >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsUseless >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsUseless >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsUseless >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsUseless >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsUseless >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsUseless >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsUseless >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl UnitClass {
    #[inline]
    pub fn get_IsScanLimited(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScanLimited(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsFormationMove(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFormationMove(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsNavQueueLoop(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNavQueueLoop(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsScattering(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScattering(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsMovingOntoBridge(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMovingOntoBridge(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl UnitClass {
    #[inline]
    pub fn get_IsHarvesting(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHarvesting(&mut self, value: u32) {
        self.Bits_IsHarvesting = (self.Bits_IsHarvesting & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsMoebius(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMoebius(&mut self, value: u32) {
        self.Bits_IsHarvesting = (self.Bits_IsHarvesting & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsTurretLockedDown(&self) -> u32 {
        (((self.Bits_IsTurretLockedDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretLockedDown(&mut self, value: u32) {
        self.Bits_IsTurretLockedDown = (self.Bits_IsTurretLockedDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsOnShortTrack(&self) -> u32 {
        (((self.Bits_IsTurretLockedDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOnShortTrack(&mut self, value: u32) {
        self.Bits_IsTurretLockedDown = (self.Bits_IsTurretLockedDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl UnitClass {
    #[inline]
    pub fn get_IsDumping(&self) -> u32 {
        (((self.Bits_IsDumping >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDumping(&mut self, value: u32) {
        self.Bits_IsDumping = (self.Bits_IsDumping & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl UnitClass {
pub unsafe fn operator_eq(this: *const Self, mut type_: UnitType) -> bool {
        return ((!((*this).Class).is_null())
            && (((*(*this).Class).Type as i32) == (type_ as i32)));
    }
pub unsafe fn to_UnitType(this: *const Self) -> UnitType {
        return (if !((*this).Class).is_null() {
            (*(*this).Class).Type
        } else {
            UnitType_UNIT_NONE
        });
    }
}
#[repr(C)]

pub struct InfantryClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub StoredType: *const ObjectTypeClass,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u32,
    pub Bits_IsFalling: u32,
    pub Riser: i32,
    pub Height: i32,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Stage: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
    pub Rate: i32,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer_MissionClass: CDTimerClass_FrameTimerClass_,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 20],
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_55,
    pub Bits_IsToRedraw: u32,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Crew: CrewClass,
    pub Bits_IsUseless: u32,
    pub ArmorBias: fixed,
    pub FirepowerBias: fixed,
    pub IdleTimer: CDTimerClass_FrameTimerClass_,
    pub IronCurtainCountDown: CDTimerClass_FrameTimerClass_,
    pub SpiedBy: u32,
    pub ArchiveTarget: u16,
    pub House: CCPtr_HouseClass_,
    pub Cloak: CloakType,
    pub CloakingDevice: StageClass,
    pub CloakDelay: CDTimerClass_FrameTimerClass_,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub PrimaryFacing: FacingClass,
    pub Arm: CDTimerClass_FrameTimerClass_,
    pub Ammo: i32,
    pub ElectricZapDelay: i32,
    pub ElectricZapTarget: u32,
    pub ElectricZapWhich: i32,
    pub PurchasePrice: i32,
    pub IsDiscoveredByPlayerMask: u32,
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub LastMessage_FootClass: RadioMessageType,
    pub Radio_FootClass: *mut RadioClass,
    pub Crew_FootClass: CrewClass,
    pub ArmorBias_FootClass: fixed,
    pub FirepowerBias_FootClass: fixed,
    pub IdleTimer_FootClass: CDTimerClass_FrameTimerClass_,
    pub IronCurtainCountDown_FootClass: CDTimerClass_FrameTimerClass_,
    pub SpiedBy_FootClass: u32,
    pub ArchiveTarget_FootClass: u16,
    pub House_FootClass: CCPtr_HouseClass_,
    pub Cloak_FootClass: CloakType,
    pub CloakingDevice_FootClass: StageClass,
    pub CloakDelay_FootClass: CDTimerClass_FrameTimerClass_,
    pub TarCom_FootClass: u16,
    pub SuspendedTarCom_FootClass: u16,
    pub PrimaryFacing_FootClass: FacingClass,
    pub Arm_FootClass: CDTimerClass_FrameTimerClass_,
    pub Ammo_FootClass: i32,
    pub ElectricZapDelay_FootClass: i32,
    pub ElectricZapTarget_FootClass: u32,
    pub ElectricZapWhich_FootClass: i32,
    pub PurchasePrice_FootClass: i32,
    pub IsDiscoveredByPlayerMask_FootClass: u32,
    pub Bits_IsScanLimited: u32,
    pub Speed: i32,
    pub SpeedBias: fixed,
    pub XFormOffset: i32,
    pub YFormOffset: i32,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub NavQueue: [u16; 10],
    pub Team: CCPtr_TeamClass_,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    pub PathThreshhold: MoveType,
    pub PathDelay: CDTimerClass_FrameTimerClass_,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: CDTimerClass_FrameTimerClass_,
    pub FormationSpeed: SpeedType,
    pub FormationMaxSpeed: MPHType,
    HeadToCoord: u32,
    SaveLoadPadding_FootClass: [u8; 16],
    pub Class: *const InfantryTypeClass,
    pub Doing: DoType,
    pub Comment: TCountDownTimerClass,
    pub Bits_IsTechnician: u32,
    pub StopDriverFrame: i32,
    pub Fear: u8,
    pub SaveLoadPadding_InfantryClass: [u8; 32],
}
impl InfantryClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl InfantryClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFalling(&self) -> u32 {
        (((self.Bits_IsFalling >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFalling(&mut self, value: u32) {
        self.Bits_IsFalling = (self.Bits_IsFalling & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl InfantryClass {
    #[inline]
    pub fn get_FlashCount(&self) -> u32 {
        (((self.Bits_FlashCount >> 0) & 0x7fu32) as u32)
    }

    #[inline]
    pub fn set_FlashCount(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x7fu32) << 0)) | ((((value & 0x7fu32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsBlushing(&self) -> u32 {
        (((self.Bits_FlashCount >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlushing(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

}

impl InfantryClass {
    #[inline]
    pub fn get_IsToRedraw(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRedraw(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl InfantryClass {
    #[inline]
    pub fn get_IsUseless(&self) -> u32 {
        (((self.Bits_IsUseless >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsUseless >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsUseless >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsUseless >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsUseless >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsUseless >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsUseless >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsUseless >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsUseless >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsUseless >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsUseless >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsUseless >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsUseless >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl InfantryClass {
    #[inline]
    pub fn get_IsScanLimited(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScanLimited(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsFormationMove(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFormationMove(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsNavQueueLoop(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNavQueueLoop(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsScattering(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScattering(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsMovingOntoBridge(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMovingOntoBridge(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl InfantryClass {
    #[inline]
    pub fn get_IsTechnician(&self) -> u32 {
        (((self.Bits_IsTechnician >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTechnician(&mut self, value: u32) {
        self.Bits_IsTechnician = (self.Bits_IsTechnician & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsStoked(&self) -> u32 {
        (((self.Bits_IsTechnician >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStoked(&mut self, value: u32) {
        self.Bits_IsTechnician = (self.Bits_IsTechnician & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsProne(&self) -> u32 {
        (((self.Bits_IsTechnician >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsProne(&mut self, value: u32) {
        self.Bits_IsTechnician = (self.Bits_IsTechnician & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsBoxing(&self) -> u32 {
        (((self.Bits_IsTechnician >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBoxing(&mut self, value: u32) {
        self.Bits_IsTechnician = (self.Bits_IsTechnician & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

}

impl InfantryClass {
pub unsafe fn operator_eq(this: *const Self, mut type_: InfantryType) -> bool {
        return ((!((*this).Class).is_null())
            && (((*(*this).Class).Type as i32) == (type_ as i32)));
    }
pub unsafe fn to_InfantryType(this: *const Self) -> InfantryType {
        return (if !((*this).Class).is_null() {
            (*(*this).Class).Type
        } else {
            InfantryType_INFANTRY_NONE
        });
    }
}
#[repr(C)]

pub struct AircraftClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub StoredType: *const ObjectTypeClass,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u32,
    pub Bits_IsFalling: u32,
    pub Riser: i32,
    pub Height: i32,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Stage: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
    pub Rate: i32,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer_MissionClass: CDTimerClass_FrameTimerClass_,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 20],
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_55,
    pub Bits_IsToRedraw: u32,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Crew: CrewClass,
    pub Bits_IsUseless: u32,
    pub ArmorBias: fixed,
    pub FirepowerBias: fixed,
    pub IdleTimer: CDTimerClass_FrameTimerClass_,
    pub IronCurtainCountDown: CDTimerClass_FrameTimerClass_,
    pub SpiedBy: u32,
    pub ArchiveTarget: u16,
    pub House: CCPtr_HouseClass_,
    pub Cloak: CloakType,
    pub CloakingDevice: StageClass,
    pub CloakDelay: CDTimerClass_FrameTimerClass_,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub PrimaryFacing: FacingClass,
    pub Arm: CDTimerClass_FrameTimerClass_,
    pub Ammo: i32,
    pub ElectricZapDelay: i32,
    pub ElectricZapTarget: u32,
    pub ElectricZapWhich: i32,
    pub PurchasePrice: i32,
    pub IsDiscoveredByPlayerMask: u32,
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub LastMessage_FootClass: RadioMessageType,
    pub Radio_FootClass: *mut RadioClass,
    pub Crew_FootClass: CrewClass,
    pub ArmorBias_FootClass: fixed,
    pub FirepowerBias_FootClass: fixed,
    pub IdleTimer_FootClass: CDTimerClass_FrameTimerClass_,
    pub IronCurtainCountDown_FootClass: CDTimerClass_FrameTimerClass_,
    pub SpiedBy_FootClass: u32,
    pub ArchiveTarget_FootClass: u16,
    pub House_FootClass: CCPtr_HouseClass_,
    pub Cloak_FootClass: CloakType,
    pub CloakingDevice_FootClass: StageClass,
    pub CloakDelay_FootClass: CDTimerClass_FrameTimerClass_,
    pub TarCom_FootClass: u16,
    pub SuspendedTarCom_FootClass: u16,
    pub PrimaryFacing_FootClass: FacingClass,
    pub Arm_FootClass: CDTimerClass_FrameTimerClass_,
    pub Ammo_FootClass: i32,
    pub ElectricZapDelay_FootClass: i32,
    pub ElectricZapTarget_FootClass: u32,
    pub ElectricZapWhich_FootClass: i32,
    pub PurchasePrice_FootClass: i32,
    pub IsDiscoveredByPlayerMask_FootClass: u32,
    pub Bits_IsScanLimited: u32,
    pub Speed: i32,
    pub SpeedBias: fixed,
    pub XFormOffset: i32,
    pub YFormOffset: i32,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub NavQueue: [u16; 10],
    pub Team: CCPtr_TeamClass_,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    pub PathThreshhold: MoveType,
    pub PathDelay: CDTimerClass_FrameTimerClass_,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: CDTimerClass_FrameTimerClass_,
    pub FormationSpeed: SpeedType,
    pub FormationMaxSpeed: MPHType,
    HeadToCoord: u32,
    SaveLoadPadding_FootClass: [u8; 16],
    pub Class: *const AircraftTypeClass,
    pub SecondaryFacing: FacingClass,
    pub Bits_IsLanding: u32,
    pub Jitter: u8,
    pub Altitude: i32,
    pub SightTimer: TCountDownTimerClass,
    pub AttacksRemaining: c_char,
    pub ReinforcementStart: i32,
    pub SpeedAccum: u32,
    pub SpeedAdd: MPHType,
    pub SaveLoadPadding_AircraftClass: [u8; 28],
}
impl AircraftClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl AircraftClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFalling(&self) -> u32 {
        (((self.Bits_IsFalling >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFalling(&mut self, value: u32) {
        self.Bits_IsFalling = (self.Bits_IsFalling & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl AircraftClass {
    #[inline]
    pub fn get_FlashCount(&self) -> u32 {
        (((self.Bits_FlashCount >> 0) & 0x7fu32) as u32)
    }

    #[inline]
    pub fn set_FlashCount(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x7fu32) << 0)) | ((((value & 0x7fu32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsBlushing(&self) -> u32 {
        (((self.Bits_FlashCount >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlushing(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

}

impl AircraftClass {
    #[inline]
    pub fn get_IsToRedraw(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRedraw(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl AircraftClass {
    #[inline]
    pub fn get_IsUseless(&self) -> u32 {
        (((self.Bits_IsUseless >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsUseless >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsUseless >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsUseless >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsUseless >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsUseless >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsUseless >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsUseless >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsUseless >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsUseless >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsUseless >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsUseless >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsUseless >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl AircraftClass {
    #[inline]
    pub fn get_IsScanLimited(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScanLimited(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsFormationMove(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFormationMove(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsNavQueueLoop(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNavQueueLoop(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsScattering(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScattering(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsMovingOntoBridge(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMovingOntoBridge(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl AircraftClass {
    #[inline]
    pub fn get_IsLanding(&self) -> u32 {
        (((self.Bits_IsLanding >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLanding(&mut self, value: u32) {
        self.Bits_IsLanding = (self.Bits_IsLanding & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTakingOff(&self) -> u32 {
        (((self.Bits_IsLanding >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTakingOff(&mut self, value: u32) {
        self.Bits_IsLanding = (self.Bits_IsLanding & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsHoming(&self) -> u32 {
        (((self.Bits_IsLanding >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHoming(&mut self, value: u32) {
        self.Bits_IsLanding = (self.Bits_IsLanding & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsHovering(&self) -> u32 {
        (((self.Bits_IsLanding >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHovering(&mut self, value: u32) {
        self.Bits_IsLanding = (self.Bits_IsLanding & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

}

impl AircraftClass {
pub unsafe fn operator_eq(this: *const Self, mut type_: AircraftType) -> bool {
        return ((!((*this).Class).is_null())
            && (((*(*this).Class).Type as i32) == (type_ as i32)));
    }
pub unsafe fn to_AircraftType(this: *const Self) -> AircraftType {
        return (if !((*this).Class).is_null() {
            (*(*this).Class).Type
        } else {
            AircraftType_AIRCRAFT_NONE
        });
    }
}
#[repr(C)]

pub struct VesselClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub StoredType: *const ObjectTypeClass,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u32,
    pub Bits_IsFalling: u32,
    pub Riser: i32,
    pub Height: i32,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Stage: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
    pub Rate: i32,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer_MissionClass: CDTimerClass_FrameTimerClass_,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 20],
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_55,
    pub Bits_IsToRedraw: u32,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Crew: CrewClass,
    pub Bits_IsUseless: u32,
    pub ArmorBias: fixed,
    pub FirepowerBias: fixed,
    pub IdleTimer: CDTimerClass_FrameTimerClass_,
    pub IronCurtainCountDown: CDTimerClass_FrameTimerClass_,
    pub SpiedBy: u32,
    pub ArchiveTarget: u16,
    pub House: CCPtr_HouseClass_,
    pub Cloak: CloakType,
    pub CloakingDevice: StageClass,
    pub CloakDelay: CDTimerClass_FrameTimerClass_,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub PrimaryFacing: FacingClass,
    pub Arm: CDTimerClass_FrameTimerClass_,
    pub Ammo: i32,
    pub ElectricZapDelay: i32,
    pub ElectricZapTarget: u32,
    pub ElectricZapWhich: i32,
    pub PurchasePrice: i32,
    pub IsDiscoveredByPlayerMask: u32,
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub LastMessage_FootClass: RadioMessageType,
    pub Radio_FootClass: *mut RadioClass,
    pub Crew_FootClass: CrewClass,
    pub ArmorBias_FootClass: fixed,
    pub FirepowerBias_FootClass: fixed,
    pub IdleTimer_FootClass: CDTimerClass_FrameTimerClass_,
    pub IronCurtainCountDown_FootClass: CDTimerClass_FrameTimerClass_,
    pub SpiedBy_FootClass: u32,
    pub ArchiveTarget_FootClass: u16,
    pub House_FootClass: CCPtr_HouseClass_,
    pub Cloak_FootClass: CloakType,
    pub CloakingDevice_FootClass: StageClass,
    pub CloakDelay_FootClass: CDTimerClass_FrameTimerClass_,
    pub TarCom_FootClass: u16,
    pub SuspendedTarCom_FootClass: u16,
    pub PrimaryFacing_FootClass: FacingClass,
    pub Arm_FootClass: CDTimerClass_FrameTimerClass_,
    pub Ammo_FootClass: i32,
    pub ElectricZapDelay_FootClass: i32,
    pub ElectricZapTarget_FootClass: u32,
    pub ElectricZapWhich_FootClass: i32,
    pub PurchasePrice_FootClass: i32,
    pub IsDiscoveredByPlayerMask_FootClass: u32,
    pub Bits_IsScanLimited: u32,
    pub Speed: i32,
    pub SpeedBias: fixed,
    pub XFormOffset: i32,
    pub YFormOffset: i32,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub NavQueue: [u16; 10],
    pub Team: CCPtr_TeamClass_,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    pub PathThreshhold: MoveType,
    pub PathDelay: CDTimerClass_FrameTimerClass_,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: CDTimerClass_FrameTimerClass_,
    pub FormationSpeed: SpeedType,
    pub FormationMaxSpeed: MPHType,
    HeadToCoord: u32,
    SaveLoadPadding_FootClass: [u8; 16],
    pub Class: *const VesselTypeClass,
    pub SaveLoadPadding_VesselClass: [u8; 16],
}
impl VesselClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl VesselClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFalling(&self) -> u32 {
        (((self.Bits_IsFalling >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFalling(&mut self, value: u32) {
        self.Bits_IsFalling = (self.Bits_IsFalling & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl VesselClass {
    #[inline]
    pub fn get_FlashCount(&self) -> u32 {
        (((self.Bits_FlashCount >> 0) & 0x7fu32) as u32)
    }

    #[inline]
    pub fn set_FlashCount(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x7fu32) << 0)) | ((((value & 0x7fu32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsBlushing(&self) -> u32 {
        (((self.Bits_FlashCount >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlushing(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

}

impl VesselClass {
    #[inline]
    pub fn get_IsToRedraw(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRedraw(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl VesselClass {
    #[inline]
    pub fn get_IsUseless(&self) -> u32 {
        (((self.Bits_IsUseless >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsUseless >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsUseless >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsUseless >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsUseless >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsUseless >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsUseless >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsUseless >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsUseless >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsUseless >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsUseless >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsUseless >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsUseless >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl VesselClass {
    #[inline]
    pub fn get_IsScanLimited(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScanLimited(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsFormationMove(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFormationMove(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsNavQueueLoop(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNavQueueLoop(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsScattering(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScattering(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsMovingOntoBridge(&self) -> u32 {
        (((self.Bits_IsScanLimited >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMovingOntoBridge(&mut self, value: u32) {
        self.Bits_IsScanLimited = (self.Bits_IsScanLimited & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl VesselClass {
pub unsafe fn operator_eq(this: *const Self, mut type_: VesselType) -> bool {
        return ((!((*this).Class).is_null())
            && (((*(*this).Class).Type as i32) == (type_ as i32)));
    }
pub unsafe fn to_VesselType(this: *const Self) -> VesselType {
        return (if !((*this).Class).is_null() {
            (*(*this).Class).Type
        } else {
            VesselType_VESSEL_NONE
        });
    }
}
impl Default for VesselClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VesselClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]

pub struct BuildingClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub StoredType: *const ObjectTypeClass,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u32,
    pub Bits_IsFalling: u32,
    pub Riser: i32,
    pub Height: i32,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Stage: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
    pub Rate: i32,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer_MissionClass: CDTimerClass_FrameTimerClass_,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 20],
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_55,
    pub Bits_IsToRedraw: u32,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Crew: CrewClass,
    pub Bits_IsUseless: u32,
    pub ArmorBias: fixed,
    pub FirepowerBias: fixed,
    pub IdleTimer: CDTimerClass_FrameTimerClass_,
    pub IronCurtainCountDown: CDTimerClass_FrameTimerClass_,
    pub SpiedBy: u32,
    pub ArchiveTarget: u16,
    pub House: CCPtr_HouseClass_,
    pub Cloak: CloakType,
    pub CloakingDevice: StageClass,
    pub CloakDelay: CDTimerClass_FrameTimerClass_,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub PrimaryFacing: FacingClass,
    pub Arm: CDTimerClass_FrameTimerClass_,
    pub Ammo: i32,
    pub ElectricZapDelay: i32,
    pub ElectricZapTarget: u32,
    pub ElectricZapWhich: i32,
    pub PurchasePrice: i32,
    pub IsDiscoveredByPlayerMask: u32,
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub Class: *const BuildingTypeClass,
    pub Factory: *mut FactoryClass,
    pub ActLike: HousesType,
    pub Bits_IsReadyToCommence: u32,
    pub CountDown: TCountDownTimerClass,
    pub BState: BStateType,
    pub QueueBState: BStateType,
    pub WhoLastHurtMe: HousesType,
    pub WhomToRepay: u16,
    pub LastStrength: i32,
    pub PlacementDelay: TCountDownTimerClass,
    pub SaveLoadPadding_BuildingClass: [u8; 32],
}
impl BuildingClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl BuildingClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFalling(&self) -> u32 {
        (((self.Bits_IsFalling >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFalling(&mut self, value: u32) {
        self.Bits_IsFalling = (self.Bits_IsFalling & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl BuildingClass {
    #[inline]
    pub fn get_FlashCount(&self) -> u32 {
        (((self.Bits_FlashCount >> 0) & 0x7fu32) as u32)
    }

    #[inline]
    pub fn set_FlashCount(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x7fu32) << 0)) | ((((value & 0x7fu32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsBlushing(&self) -> u32 {
        (((self.Bits_FlashCount >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlushing(&mut self, value: u32) {
        self.Bits_FlashCount = (self.Bits_FlashCount & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

}

impl BuildingClass {
    #[inline]
    pub fn get_IsToRedraw(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRedraw(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl BuildingClass {
    #[inline]
    pub fn get_IsUseless(&self) -> u32 {
        (((self.Bits_IsUseless >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsUseless >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsUseless >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsUseless >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsUseless >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsUseless >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsUseless >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsUseless >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsUseless >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsUseless >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsUseless >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsUseless >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsUseless >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsUseless = (self.Bits_IsUseless & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl BuildingClass {
    #[inline]
    pub fn get_IsReadyToCommence(&self) -> u32 {
        (((self.Bits_IsReadyToCommence >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsReadyToCommence(&mut self, value: u32) {
        self.Bits_IsReadyToCommence = (self.Bits_IsReadyToCommence & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRepairing(&self) -> u32 {
        (((self.Bits_IsReadyToCommence >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairing(&mut self, value: u32) {
        self.Bits_IsReadyToCommence = (self.Bits_IsReadyToCommence & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsWrenchVisible(&self) -> u32 {
        (((self.Bits_IsReadyToCommence >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsWrenchVisible(&mut self, value: u32) {
        self.Bits_IsReadyToCommence = (self.Bits_IsReadyToCommence & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsGoingToBlow(&self) -> u32 {
        (((self.Bits_IsReadyToCommence >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsGoingToBlow(&mut self, value: u32) {
        self.Bits_IsReadyToCommence = (self.Bits_IsReadyToCommence & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSurvivorless(&self) -> u32 {
        (((self.Bits_IsReadyToCommence >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSurvivorless(&mut self, value: u32) {
        self.Bits_IsReadyToCommence = (self.Bits_IsReadyToCommence & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsCharging(&self) -> u32 {
        (((self.Bits_IsReadyToCommence >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCharging(&mut self, value: u32) {
        self.Bits_IsReadyToCommence = (self.Bits_IsReadyToCommence & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsCharged(&self) -> u32 {
        (((self.Bits_IsReadyToCommence >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCharged(&mut self, value: u32) {
        self.Bits_IsReadyToCommence = (self.Bits_IsReadyToCommence & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsCaptured(&self) -> u32 {
        (((self.Bits_IsReadyToCommence >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCaptured(&mut self, value: u32) {
        self.Bits_IsReadyToCommence = (self.Bits_IsReadyToCommence & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

}

impl BuildingClass {
pub unsafe fn operator_eq(this: *const Self, mut type_: StructType) -> bool {
        return ((!((*this).Class).is_null())
            && (((*(*this).Class).Type as i32) == (type_ as i32)));
    }
pub unsafe fn Is_Building(this: *const Self) -> bool {
        return (true);
    }
pub unsafe fn to_StructType(this: *const Self) -> StructType {
        return (if !((*this).Class).is_null() {
            (*(*this).Class).Type
        } else {
            StructType_STRUCT_NONE
        });
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct AnimClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub StoredType: *const ObjectTypeClass,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u32,
    pub Bits_IsFalling: u32,
    pub Riser: i32,
    pub Height: i32,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Object: *mut ObjectClass,
    pub SortTarget: u16,
    pub OwnerHouse: HousesType,
    pub Loops: c_char,
    pub Bits_IsToDelete: u32,
    pub VisibleFlags: u32,
    pub Class: *const AnimTypeClass,
    pub Delay: u8,
    pub Accum: u8,
    pub VirtualAnim: *mut AnimClass,
    pub KillTime: u64,
    pub SaveLoadPadding_AnimClass: [u8; 24],
}
impl AnimClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl AnimClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFalling(&self) -> u32 {
        (((self.Bits_IsFalling >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFalling(&mut self, value: u32) {
        self.Bits_IsFalling = (self.Bits_IsFalling & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl AnimClass {
    #[inline]
    pub fn get_IsToDelete(&self) -> u32 {
        (((self.Bits_IsToDelete >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDelete(&mut self, value: u32) {
        self.Bits_IsToDelete = (self.Bits_IsToDelete & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsBrandNew(&self) -> u32 {
        (((self.Bits_IsToDelete >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBrandNew(&mut self, value: u32) {
        self.Bits_IsToDelete = (self.Bits_IsToDelete & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsAlternate(&self) -> u32 {
        (((self.Bits_IsToDelete >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAlternate(&mut self, value: u32) {
        self.Bits_IsToDelete = (self.Bits_IsToDelete & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsInvisible(&self) -> u32 {
        (((self.Bits_IsToDelete >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInvisible(&mut self, value: u32) {
        self.Bits_IsToDelete = (self.Bits_IsToDelete & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

}

impl Default for AnimClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BulletClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub StoredType: *const ObjectTypeClass,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u32,
    pub Bits_IsFalling: u32,
    pub Riser: i32,
    pub Height: i32,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Class: *const BulletTypeClass,
    pub Payback: *mut TechnoClass,
    pub PrimaryFacing: FacingClass,
    pub Bits_IsInaccurate: u32,
    pub Altitude: i32,
    pub Riser_BulletClass: i8,
    pub TarCom: u16,
    pub Bits_IsLocked: u32,
    pub SaveLoadPadding_BulletClass: [u8; 32],
}
impl BulletClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl BulletClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsFalling(&self) -> u32 {
        (((self.Bits_IsFalling >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFalling(&mut self, value: u32) {
        self.Bits_IsFalling = (self.Bits_IsFalling & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl BulletClass {
    #[inline]
    pub fn get_IsInaccurate(&self) -> u32 {
        (((self.Bits_IsInaccurate >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInaccurate(&mut self, value: u32) {
        self.Bits_IsInaccurate = (self.Bits_IsInaccurate & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToAnimate(&self) -> u32 {
        (((self.Bits_IsInaccurate >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToAnimate(&mut self, value: u32) {
        self.Bits_IsInaccurate = (self.Bits_IsInaccurate & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsLocked >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsLocked = (self.Bits_IsLocked & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl Default for BulletClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FactoryClass {
    /// Packed bitfields: IsActive bits 0..1, IsSuspended bits 1..2, IsDifferent bits 2..3, IsBlocked bits 3..4.
    pub Bits_IsActive: u32,
    pub Balance: i32,
    pub OriginalBalance: i32,
    pub Object: *mut TechnoClass,
    pub SpecialItem: i32,
    pub House: *mut HouseClass,
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
    pub SaveLoadPadding: [u8; 32],
}
impl FactoryClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsSuspended(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSuspended(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsDifferent(&self) -> u32 {
        (((self.Bits_IsActive >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDifferent(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsBlocked(&self) -> u32 {
        (((self.Bits_IsActive >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlocked(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

}

impl FactoryClass {
    pub unsafe fn Is_Building(this: *const Self) -> bool {
        return (false);
    }
    pub unsafe fn Is_Blocked(this: *mut Self) -> bool {
        return ((*this).get_IsBlocked() != 0);
    }
    pub unsafe fn Set_Is_Blocked(this: *mut Self, mut set: bool) {
        (*this).set_IsBlocked( (set as u32));
    }
}
impl Default for FactoryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FactoryClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct TeamClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub Class: *const TeamTypeClass,
    pub House: *mut HouseClass,
    pub Bits_IsForcedActive: u32,
    pub Center: i16,
    pub ObjectiveCenter: i16,
    pub MissionTarget: u16,
    pub Target: u16,
    pub Total: i32,
    pub Risk: i32,
    pub SuspendTimer: TCountDownTimerClass,
    pub CurrentMission: i32,
    pub TimeOut: TCountDownTimerClass,
    pub Member: *mut FootClass,
    pub SaveLoadPadding_TeamClass: [u8; 32],
}
impl TeamClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl TeamClass {
    #[inline]
    pub fn get_IsForcedActive(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsForcedActive(&mut self, value: u32) {
        self.Bits_IsForcedActive = (self.Bits_IsForcedActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsHasBeen(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHasBeen(&mut self, value: u32) {
        self.Bits_IsForcedActive = (self.Bits_IsForcedActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsFullStrength(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFullStrength(&mut self, value: u32) {
        self.Bits_IsForcedActive = (self.Bits_IsForcedActive & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsUnderStrength(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnderStrength(&mut self, value: u32) {
        self.Bits_IsForcedActive = (self.Bits_IsForcedActive & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsReforming(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsReforming(&mut self, value: u32) {
        self.Bits_IsForcedActive = (self.Bits_IsForcedActive & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsLagging(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLagging(&mut self, value: u32) {
        self.Bits_IsForcedActive = (self.Bits_IsForcedActive & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsAltered(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAltered(&mut self, value: u32) {
        self.Bits_IsForcedActive = (self.Bits_IsForcedActive & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsMoving(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMoving(&mut self, value: u32) {
        self.Bits_IsForcedActive = (self.Bits_IsForcedActive & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsNextMission(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNextMission(&mut self, value: u32) {
        self.Bits_IsForcedActive = (self.Bits_IsForcedActive & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_Suspended(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_Suspended(&mut self, value: u32) {
        self.Bits_IsForcedActive = (self.Bits_IsForcedActive & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerClass {
    pub Class: *const TriggerTypeClass,
    pub House: HousesType,
    pub Event: EventType,
    pub Cell: i16,
    pub Action: c_char,
    pub Name: [c_char; 20],
}
impl Default for TriggerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AnimTypeClass {
    pub Type: AnimType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BulletTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub RTTI_ObjectTypeClass: RTTIType,
    pub ID_ObjectTypeClass: i32,
    pub IniName_ObjectTypeClass: [c_char; 24],
    pub FullName_ObjectTypeClass: i32,
    pub Bits_IsCrushable: u32,
    pub GraphicName: [c_char; 16],
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub DimensionData: *mut c_void,
    pub RadarIcon: *const c_void,
    pub Type: BulletType,
    pub Bits_IsAntiGround: u32,
    pub ROT: i32,
}
impl BulletTypeClass {
    #[inline]
    pub fn get_IsCrushable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrushable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsStealthy(&self) -> u32 {
        (((self.Bits_IsCrushable >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStealthy(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsSelectable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelectable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLegalTarget(&self) -> u32 {
        (((self.Bits_IsCrushable >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLegalTarget(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsInsignificant(&self) -> u32 {
        (((self.Bits_IsCrushable >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInsignificant(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsImmune(&self) -> u32 {
        (((self.Bits_IsCrushable >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsImmune(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsFlammable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlammable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsSentient(&self) -> u32 {
        (((self.Bits_IsCrushable >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSentient(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsFootprint(&self) -> u32 {
        (((self.Bits_IsCrushable >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFootprint(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

}

impl BulletTypeClass {
    #[inline]
    pub fn get_IsAntiGround(&self) -> u32 {
        (((self.Bits_IsAntiGround >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAntiGround(&mut self, value: u32) {
        self.Bits_IsAntiGround = (self.Bits_IsAntiGround & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsAntiAircraft(&self) -> u32 {
        (((self.Bits_IsAntiGround >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAntiAircraft(&mut self, value: u32) {
        self.Bits_IsAntiGround = (self.Bits_IsAntiGround & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsDropping(&self) -> u32 {
        (((self.Bits_IsAntiGround >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDropping(&mut self, value: u32) {
        self.Bits_IsAntiGround = (self.Bits_IsAntiGround & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsSubSurface(&self) -> u32 {
        (((self.Bits_IsAntiGround >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSubSurface(&mut self, value: u32) {
        self.Bits_IsAntiGround = (self.Bits_IsAntiGround & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsInaccurate(&self) -> u32 {
        (((self.Bits_IsAntiGround >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInaccurate(&mut self, value: u32) {
        self.Bits_IsAntiGround = (self.Bits_IsAntiGround & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OverlayTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub RTTI_ObjectTypeClass: RTTIType,
    pub ID_ObjectTypeClass: i32,
    pub IniName_ObjectTypeClass: [c_char; 24],
    pub FullName_ObjectTypeClass: i32,
    pub Bits_IsCrushable: u32,
    pub GraphicName: [c_char; 16],
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub DimensionData: *mut c_void,
    pub RadarIcon: *const c_void,
    pub Bits_IsWall: u32,
    pub Type: OverlayType,
    pub FullName_OverlayTypeClass: i32,
    pub Land: LandType,
    pub DamageLevels: i32,
    pub DamagePoints: i32,
}
impl OverlayTypeClass {
    #[inline]
    pub fn get_IsCrushable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrushable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsStealthy(&self) -> u32 {
        (((self.Bits_IsCrushable >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStealthy(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsSelectable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelectable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLegalTarget(&self) -> u32 {
        (((self.Bits_IsCrushable >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLegalTarget(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsInsignificant(&self) -> u32 {
        (((self.Bits_IsCrushable >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInsignificant(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsImmune(&self) -> u32 {
        (((self.Bits_IsCrushable >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsImmune(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsFlammable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlammable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsSentient(&self) -> u32 {
        (((self.Bits_IsCrushable >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSentient(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsFootprint(&self) -> u32 {
        (((self.Bits_IsCrushable >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFootprint(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

}

impl OverlayTypeClass {
    #[inline]
    pub fn get_IsWall(&self) -> u32 {
        (((self.Bits_IsWall >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsWall(&mut self, value: u32) {
        self.Bits_IsWall = (self.Bits_IsWall & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsWooden(&self) -> u32 {
        (((self.Bits_IsWall >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsWooden(&mut self, value: u32) {
        self.Bits_IsWall = (self.Bits_IsWall & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseTypeClass {
    pub House: HousesType,
    pub IniName: *const c_char,
    pub FullName: i32,
    pub Suffix: [c_char; 4],
    pub Lemon: u32,
    pub Color: u8,
    pub BrightColor: u8,
    pub RemapTable: *const u8,
    pub RemapColor: PlayerColorType,
    pub Prefix: c_char,
    pub FirepowerBias: f32,
    pub GroundspeedBias: f32,
    pub AirspeedBias: f32,
    pub ArmorBias: f32,
    pub ROFBias: f32,
    pub CostBias: f32,
    pub BuildSpeedBias: f32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TeamTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub Bits_IsActive: u32,
    pub RecruitPriority: i32,
    pub InitNum: u8,
    pub MaxAllowed: u8,
    pub Fear: u8,
    pub House: HousesType,
    pub MissionCount: i32,
    pub MissionList: [TeamMissionStruct; 20],
    pub ClassCount: u8,
    pub Class: [*const TechnoTypeClass; 5],
    pub DesiredNum: [u8; 5],
    pub Origin: i32,
    pub SaveLoadPadding: [u8; 32],
}
impl TeamTypeClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRoundAbout(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRoundAbout(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLearning(&self) -> u32 {
        (((self.Bits_IsActive >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLearning(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsSuicide(&self) -> u32 {
        (((self.Bits_IsActive >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSuicide(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsAutocreate(&self) -> u32 {
        (((self.Bits_IsActive >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAutocreate(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsMercenary(&self) -> u32 {
        (((self.Bits_IsActive >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMercenary(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsPrebuilt(&self) -> u32 {
        (((self.Bits_IsActive >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPrebuilt(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsReinforcable(&self) -> u32 {
        (((self.Bits_IsActive >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsReinforcable(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsTransient(&self) -> u32 {
        (((self.Bits_IsActive >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTransient(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct UnitTrackerClass {
    pub UnitTotals: *mut i32,
    pub UnitCount: i32,
    pub InNetworkFormat: i32,
}
impl UnitTrackerClass {
    pub unsafe fn construct_1(this: *mut Self, mut count: i32) {
        (&raw mut (*this).UnitTotals).write(std::ptr::null_mut());
        (&raw mut (*this).UnitCount).write(count);
        (&raw mut (*this).InNetworkFormat).write(0);
    }
}
impl Default for UnitTrackerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitTrackerClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SidebarClass_SidebarColumn {
    /// Packed bitfields: IsToRedraw bits 0..1.
    pub Bits_IsToRedraw: u32,
}
impl SidebarClass_SidebarColumn {
    #[inline]
    pub fn get_IsToRedraw(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRedraw(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl SidebarClass_SidebarColumn {
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).set_IsToRedraw( 1_u32);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SidebarClass {
    pub SideX: i32,
    pub SideY: i32,
    pub SideBarWidth: i32,
    pub SideWidth: i32,
    pub SideHeight: i32,
    pub TopHeight: i32,
    pub MaxVisible: i32,
    pub ButtonOneWidth: i32,
    pub ButtonTwoWidth: i32,
    pub ButtonThreeWidth: i32,
    pub ButtonHeight: i32,
    pub Column: [SidebarClass_SidebarColumn; 2],
    /// Packed bitfields: IsSidebarActive bits 0..1, IsToRedraw bits 1..2, IsRepairActive bits 2..3, IsUpgradeActive bits 3..4, IsDemolishActive bits 4..5.
    pub Bits_IsSidebarActive: u32,
}
impl SidebarClass {
    #[inline]
    pub fn get_IsSidebarActive(&self) -> u32 {
        (((self.Bits_IsSidebarActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSidebarActive(&mut self, value: u32) {
        self.Bits_IsSidebarActive = (self.Bits_IsSidebarActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToRedraw(&self) -> u32 {
        (((self.Bits_IsSidebarActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRedraw(&mut self, value: u32) {
        self.Bits_IsSidebarActive = (self.Bits_IsSidebarActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsRepairActive(&self) -> u32 {
        (((self.Bits_IsSidebarActive >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairActive(&mut self, value: u32) {
        self.Bits_IsSidebarActive = (self.Bits_IsSidebarActive & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsUpgradeActive(&self) -> u32 {
        (((self.Bits_IsSidebarActive >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUpgradeActive(&mut self, value: u32) {
        self.Bits_IsSidebarActive = (self.Bits_IsSidebarActive & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsDemolishActive(&self) -> u32 {
        (((self.Bits_IsSidebarActive >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDemolishActive(&mut self, value: u32) {
        self.Bits_IsSidebarActive = (self.Bits_IsSidebarActive & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

}

impl Default for SidebarClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SidebarClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_110 {
    pub Center: u32,
    pub NW: u32,
    pub NE: u32,
    pub SW: u32,
    pub SE: u32,
    pub Vehicle: u32,
    pub Monolith: u32,
    pub Building: u32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union anon_75 {
    pub Occupy: anon_110,
    pub Composite: u8,
}
impl Default for anon_75 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
    pub Zones: [u8; 8],
    pub Trigger: *mut TriggerClass,
    /// Packed bitfields: IsPlot bits 0..1, IsCursorHere bits 1..2, IsMapped bits 2..3, IsVisible bits 3..4, IsTrigger bits 4..5, IsWaypoint bits 5..6, IsRadarCursor bits 6..7, IsFlagged bits 7..8.
    pub Bits_IsPlot: u32,
    pub TType: TemplateType,
    pub TIcon: u8,
    pub Overlay: OverlayType,
    pub OverlayData: u8,
    pub Smudge: SmudgeType,
    pub SmudgeData: u8,
    pub Owner: HousesType,
    pub InfType: HousesType,
    pub OccupierPtr: *mut ObjectClass,
    pub Overlapper: [*mut ObjectClass; 3],
    pub IsMappedByPlayerMask: u32,
    pub IsVisibleByPlayerMask: u32,
    pub Flag: anon_75,
    pub Land: LandType,
    pub OverrideLand: LandType,
    pub CTFFlag: *mut AnimClass,
    pub SaveLoadPadding: [u8; 28],
}
impl CellClass {
    #[inline]
    pub fn get_IsPlot(&self) -> u32 {
        (((self.Bits_IsPlot >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlot(&mut self, value: u32) {
        self.Bits_IsPlot = (self.Bits_IsPlot & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsCursorHere(&self) -> u32 {
        (((self.Bits_IsPlot >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCursorHere(&mut self, value: u32) {
        self.Bits_IsPlot = (self.Bits_IsPlot & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsMapped(&self) -> u32 {
        (((self.Bits_IsPlot >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMapped(&mut self, value: u32) {
        self.Bits_IsPlot = (self.Bits_IsPlot & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsVisible(&self) -> u32 {
        (((self.Bits_IsPlot >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsVisible(&mut self, value: u32) {
        self.Bits_IsPlot = (self.Bits_IsPlot & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsTrigger(&self) -> u32 {
        (((self.Bits_IsPlot >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTrigger(&mut self, value: u32) {
        self.Bits_IsPlot = (self.Bits_IsPlot & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsWaypoint(&self) -> u32 {
        (((self.Bits_IsPlot >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsWaypoint(&mut self, value: u32) {
        self.Bits_IsPlot = (self.Bits_IsPlot & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsRadarCursor(&self) -> u32 {
        (((self.Bits_IsPlot >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRadarCursor(&mut self, value: u32) {
        self.Bits_IsPlot = (self.Bits_IsPlot & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsFlagged(&self) -> u32 {
        (((self.Bits_IsPlot >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlagged(&mut self, value: u32) {
        self.Bits_IsPlot = (self.Bits_IsPlot & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

}

impl CellClass {
    pub unsafe fn Is_Spot_Free(this: *const Self, mut spot_index: i32) -> bool {
        return (!((((*this).Flag.Composite as i32) & ((1) << (spot_index))) != 0));
    }
    pub unsafe fn Land_Type(this: *const Self) -> LandType {
        return ((*this).Land);
    }
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RadarClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MapClass_LayerList {}
impl MapClass_LayerList {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (0);
    }
    pub unsafe fn operator_index(this: *const Self, mut index: i32) -> *const ObjectClass {
        return std::ptr::null();
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapClass {
    pub SideX: i32,
    pub SideY: i32,
    pub SideBarWidth: i32,
    pub SideWidth: i32,
    pub SideHeight: i32,
    pub TopHeight: i32,
    pub MaxVisible: i32,
    pub ButtonOneWidth: i32,
    pub ButtonTwoWidth: i32,
    pub ButtonThreeWidth: i32,
    pub ButtonHeight: i32,
    pub Column: [SidebarClass_SidebarColumn; 2],
    pub Bits_IsSidebarActive: u32,
    pub UnitShadow: *const c_void,
    pub UnitShadowAir: *const c_void,
    pub TacPixelX: i32,
    pub TacPixelY: i32,
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub TotalValue: i32,
    pub XSize: i32,
    pub YSize: i32,
    pub Size: i32,
    pub TiberiumGrowth: [i16; 50],
    pub TiberiumGrowthCount: i32,
    pub TiberiumSpread: [i16; 50],
    pub TiberiumSpreadCount: i32,
    pub TiberiumScan: i16,
    pub Bits_IsForwardScan: u32,
    pub PendingObjectPtr: *mut TechnoClass,
    pub PendingObject: *const TechnoTypeClass,
    pub PendingHouse: HousesType,
    pub Bits_IsTargettingMode: u32,
    pub FadingLight: [u8; 256],
    pub FadingShade: u8,
    pub Layer: [MapClass_LayerList; 8],
    pub Cells: [CellClass; 4096],
    pub SaveLoadPadding: [u8; 1024],
}
impl MapClass {
    #[inline]
    pub fn get_IsSidebarActive(&self) -> u32 {
        (((self.Bits_IsSidebarActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSidebarActive(&mut self, value: u32) {
        self.Bits_IsSidebarActive = (self.Bits_IsSidebarActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToRedraw(&self) -> u32 {
        (((self.Bits_IsSidebarActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRedraw(&mut self, value: u32) {
        self.Bits_IsSidebarActive = (self.Bits_IsSidebarActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsRepairActive(&self) -> u32 {
        (((self.Bits_IsSidebarActive >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairActive(&mut self, value: u32) {
        self.Bits_IsSidebarActive = (self.Bits_IsSidebarActive & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsUpgradeActive(&self) -> u32 {
        (((self.Bits_IsSidebarActive >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUpgradeActive(&mut self, value: u32) {
        self.Bits_IsSidebarActive = (self.Bits_IsSidebarActive & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsDemolishActive(&self) -> u32 {
        (((self.Bits_IsSidebarActive >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDemolishActive(&mut self, value: u32) {
        self.Bits_IsSidebarActive = (self.Bits_IsSidebarActive & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

}

impl MapClass {
    #[inline]
    pub fn get_IsForwardScan(&self) -> u32 {
        (((self.Bits_IsForwardScan >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsForwardScan(&mut self, value: u32) {
        self.Bits_IsForwardScan = (self.Bits_IsForwardScan & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTargettingMode(&self) -> u32 {
        (((self.Bits_IsTargettingMode >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTargettingMode(&mut self, value: u32) {
        self.Bits_IsTargettingMode = (self.Bits_IsTargettingMode & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsSellMode(&self) -> u32 {
        (((self.Bits_IsTargettingMode >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSellMode(&mut self, value: u32) {
        self.Bits_IsTargettingMode = (self.Bits_IsTargettingMode & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl MapClass {
    pub unsafe fn operator_index_2(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*this).Cells[(cell as u16) as usize]);
    }
    pub unsafe fn operator_index_3(this: *const Self, mut cell: i16) -> *const CellClass {
        return &((*this).Cells[(cell as u16) as usize]);
    }
    pub unsafe fn operator_index_4(this: *mut Self, mut cell: i32) -> *mut CellClass {
        return &mut ((*this).Cells[(cell) as usize]);
    }
    pub unsafe fn operator_index_5(this: *mut Self, mut coord: u32) -> *mut CellClass {
        return &mut ((*this).Cells[((unsafe { Coord_Cell_102(coord) }) as u16) as usize]);
    }
    pub unsafe fn operator_index_6(this: *const Self, mut coord: u32) -> *const CellClass {
        return &((*this).Cells[((unsafe { Coord_Cell_102(coord) }) as u16) as usize]);
    }
    pub unsafe fn operator_index_13(this: *const Self, mut cell: i32) -> *const CellClass {
        return &((*this).Cells[(cell) as usize]);
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DifficultyClass {
    pub FirepowerBias: f32,
    pub GroundspeedBias: f32,
    pub AirspeedBias: f32,
    pub ArmorBias: f32,
    pub ROFBias: f32,
    pub CostBias: f32,
    pub BuildSpeedBias: f32,
    pub RepairDelay: f32,
    pub BuildDelay: f32,
    /// Packed bitfields: IsBuildSlowdown bits 0..1, IsWallDestroyer bits 1..2, IsWoodDestroyer bits 2..3, IsContentScan bits 3..4.
    pub Bits_IsBuildSlowdown: u32,
}
impl DifficultyClass {
    #[inline]
    pub fn get_IsBuildSlowdown(&self) -> u32 {
        (((self.Bits_IsBuildSlowdown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBuildSlowdown(&mut self, value: u32) {
        self.Bits_IsBuildSlowdown = (self.Bits_IsBuildSlowdown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsWallDestroyer(&self) -> u32 {
        (((self.Bits_IsBuildSlowdown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsWallDestroyer(&mut self, value: u32) {
        self.Bits_IsBuildSlowdown = (self.Bits_IsBuildSlowdown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsWoodDestroyer(&self) -> u32 {
        (((self.Bits_IsBuildSlowdown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsWoodDestroyer(&mut self, value: u32) {
        self.Bits_IsBuildSlowdown = (self.Bits_IsBuildSlowdown & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsContentScan(&self) -> u32 {
        (((self.Bits_IsBuildSlowdown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsContentScan(&mut self, value: u32) {
        self.Bits_IsBuildSlowdown = (self.Bits_IsBuildSlowdown & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

}

impl Default for DifficultyClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DifficultyClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WarheadTypeClass {
    pub ID: i32,
    pub Modifier: [i32; 16],
    pub SpreadFactor: i32,
    /// Packed bitfields: IsWallDestroyer bits 0..1, IsWoodDestroyer bits 1..2, IsHE bits 2..3.
    pub Bits_IsWallDestroyer: u32,
    pub Damage: i32,
}
impl WarheadTypeClass {
    #[inline]
    pub fn get_IsWallDestroyer(&self) -> u32 {
        (((self.Bits_IsWallDestroyer >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsWallDestroyer(&mut self, value: u32) {
        self.Bits_IsWallDestroyer = (self.Bits_IsWallDestroyer & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsWoodDestroyer(&self) -> u32 {
        (((self.Bits_IsWallDestroyer >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsWoodDestroyer(&mut self, value: u32) {
        self.Bits_IsWallDestroyer = (self.Bits_IsWallDestroyer & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsHE(&self) -> u32 {
        (((self.Bits_IsWallDestroyer >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHE(&mut self, value: u32) {
        self.Bits_IsWallDestroyer = (self.Bits_IsWallDestroyer & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

}

impl Default for WarheadTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WarheadTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WeaponTypeClass {
    pub ID: i32,
    pub Attack: i32,
    pub Range: i32,
    pub ROF: i32,
    pub Bullet: *const BulletTypeClass,
    pub WarheadPtr: *const WarheadTypeClass,
    /// Packed bitfields: IsSupressed bits 0..1, IsTurboBoosted bits 1..2, IsElectric bits 2..3.
    pub Bits_IsSupressed: u32,
    pub MaxSpeed: i32,
    pub Anim: AnimType,
    pub Sound: i32,
    pub Burst: i32,
}
impl WeaponTypeClass {
    #[inline]
    pub fn get_IsSupressed(&self) -> u32 {
        (((self.Bits_IsSupressed >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSupressed(&mut self, value: u32) {
        self.Bits_IsSupressed = (self.Bits_IsSupressed & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTurboBoosted(&self) -> u32 {
        (((self.Bits_IsSupressed >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurboBoosted(&mut self, value: u32) {
        self.Bits_IsSupressed = (self.Bits_IsSupressed & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsElectric(&self) -> u32 {
        (((self.Bits_IsSupressed >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsElectric(&mut self, value: u32) {
        self.Bits_IsSupressed = (self.Bits_IsSupressed & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

}

impl Default for WeaponTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WeaponTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseClass_HouseControl {
    pub TechLevel: i32,
    pub MaxUnit: u32,
    pub Edge: SourceType,
}
#[repr(C)]

pub struct HouseClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub ActLike: HousesType,
    pub Enemy: HousesType,
    /// Packed bitfields: IsHuman bits 0..1, IsPlayerControl bits 1..2, IsDiscovered bits 2..3, IsActive bits 3..4, IsQueuedMovementToggle bits 4..5.
    pub Bits_IsHuman: u32,
    pub FirepowerBias: fixed,
    pub GroundspeedBias: fixed,
    pub AirspeedBias: fixed,
    pub ArmorBias: fixed,
    pub ROFBias: fixed,
    pub CostBias: fixed,
    pub BuildSpeedBias: fixed,
    pub IQ: i32,
    pub Difficulty: DiffType,
    pub Class: *mut HouseTypeClass,
    pub PointTotal: i32,
    pub UnitsLost: i32,
    pub BuildingsLost: i32,
    pub UnitsKilled: [i32; 20],
    pub BuildingsKilled: [i32; 20],
    pub DestroyedBuildings: *mut UnitTrackerClass,
    pub DestroyedUnits: *mut UnitTrackerClass,
    pub DestroyedInfantry: *mut UnitTrackerClass,
    pub DestroyedAircraft: *mut UnitTrackerClass,
    pub UnitToTeleport: u16,
    pub WhoLastHurtMe: HousesType,
    pub BScan: i32,
    pub Power: i32,
    pub Drain: i32,
    pub Control: HouseClass_HouseControl,
}
impl HouseClass {
    #[inline]
    pub fn get_IsHuman(&self) -> u32 {
        (((self.Bits_IsHuman >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHuman(&mut self, value: u32) {
        self.Bits_IsHuman = (self.Bits_IsHuman & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsPlayerControl(&self) -> u32 {
        (((self.Bits_IsHuman >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlayerControl(&mut self, value: u32) {
        self.Bits_IsHuman = (self.Bits_IsHuman & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsDiscovered(&self) -> u32 {
        (((self.Bits_IsHuman >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscovered(&mut self, value: u32) {
        self.Bits_IsHuman = (self.Bits_IsHuman & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsHuman >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsHuman = (self.Bits_IsHuman & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsQueuedMovementToggle(&self) -> u32 {
        (((self.Bits_IsHuman >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsQueuedMovementToggle(&mut self, value: u32) {
        self.Bits_IsHuman = (self.Bits_IsHuman & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

}

impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = std::mem::zeroed();

                __v
            }
        }
    }
}
pub type RulesClass_eHealthBarDisplayMode = u32;
pub const RulesClass_eHealthBarDisplayMode_HB_DAMAGED: RulesClass_eHealthBarDisplayMode = 0;
pub const RulesClass_eHealthBarDisplayMode_HB_ALWAYS: RulesClass_eHealthBarDisplayMode = 1;
pub const RulesClass_eHealthBarDisplayMode_HB_SELECTED: RulesClass_eHealthBarDisplayMode = 2;
pub type RulesClass_eResourceBarDisplayMode = u32;
pub const RulesClass_eResourceBarDisplayMode_RB_SELECTED: RulesClass_eResourceBarDisplayMode = 0;
pub const RulesClass_eResourceBarDisplayMode_RB_ALWAYS: RulesClass_eResourceBarDisplayMode = 1;
#[repr(C)]

pub struct RulesClass {
    /// Packed bitfields: IsScatter bits 0..1, IsChronoKill bits 1..2.
    pub Bits_IsScatter: u32,
    pub CloseEnoughDistance: i32,
    pub StrayDistance: i32,
    pub PathDelay: i32,
    pub BaseSizeAdd: i32,
    pub PowerSurplus: i32,
    pub AttackInterval: i32,
    pub PowerEmergencyFraction: u16,
    pub RefineryLimit: i32,
    pub RefineryRatio: u16,
    pub BarracksLimit: i32,
    pub BarracksRatio: u16,
    pub WarLimit: i32,
    pub WarRatio: u16,
    pub DefenseLimit: i32,
    pub DefenseRatio: u16,
    pub AALimit: i32,
    pub AARatio: u16,
    pub TeslaLimit: i32,
    pub TeslaRatio: u16,
    pub HelipadLimit: i32,
    pub HelipadRatio: u16,
    pub AirstripLimit: i32,
    pub AirstripRatio: u16,
    pub MaxIQ: i32,
    pub IQProduction: i32,
    pub IQAircraft: i32,
    pub IQHarvester: i32,
    pub InfantryReserve: i32,
    pub InfantryBaseMult: i32,
    pub IsComputerParanoid: bool,
    pub AllowSuperWeapons: bool,
    pub CloakDelay: i32,
    pub BailCount: i32,
    pub ConditionGreen: fixed,
    pub ConditionYellow: fixed,
    pub ConditionRed: fixed,
    pub RepairRate: i32,
    pub BaseDefenseDelay: i32,
    pub IsTreeTarget: bool,
    pub IsSmartDefense: bool,
    pub IQContentScan: i32,
    pub SupressRadius: i32,
    pub NervousBias: fixed,
    pub TurboBoost: i32,
    pub ExplosionSpread: i32,
    pub SuspendPriority: i32,
    pub RefundPercent: i32,
    pub URepairStep: i32,
    pub URepairPercent: i32,
    pub RepairStep: i32,
    pub RepairPercent: i32,
    pub HealthBarDisplayMode: RulesClass_eHealthBarDisplayMode,
    pub ResourceBarDisplayMode: RulesClass_eResourceBarDisplayMode,
    pub BuildSpeedBias: fixed,
    pub Diff: [DifficultyClass; 3],
}
impl RulesClass {
    #[inline]
    pub fn get_IsScatter(&self) -> u32 {
        (((self.Bits_IsScatter >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScatter(&mut self, value: u32) {
        self.Bits_IsScatter = (self.Bits_IsScatter & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsChronoKill(&self) -> u32 {
        (((self.Bits_IsScatter >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsChronoKill(&mut self, value: u32) {
        self.Bits_IsScatter = (self.Bits_IsScatter & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl Default for RulesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RulesClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionClass {
    pub Type: GameEnum,
}
impl Default for SessionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ScenarioClass {
    pub Scenario: i32,
    pub Waypoint: [i32; 26],
    pub FadeTimer: i32,
    pub IsFadingColor: bool,
    pub IsFadingBW: bool,
}
impl Default for ScenarioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScenarioClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {}
impl GraphicViewPortClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut buffer: *const c_void,
        mut x: i32,
        mut y: i32,
        mut width: i32,
        mut height: i32,
    ) {
    }
    pub unsafe fn Remap(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut width: i32,
        mut height: i32,
        mut shade: u8,
    ) {
    }
    pub unsafe fn Draw_Rect(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
    }
    pub unsafe fn Draw_Line(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
    }
    pub unsafe fn Get_Graphic_Buffer(this: *const Self) -> *const c_void {
        return std::ptr::null();
    }
    pub unsafe fn Get_XPos(this: *const Self) -> i32 {
        return (0);
    }
    pub unsafe fn Get_YPos(this: *const Self) -> i32 {
        return (0);
    }
    pub unsafe fn Fill_Rect(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
    }
}
pub unsafe fn BStart_113(mut bench: i32) {}
pub unsafe fn BEnd_114(mut bench: i32) {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MissionControlEntry {
    pub IsNoThreat: bool,
    pub IsZombie: bool,
    pub IsRecruitable: bool,
    pub IsRetaliate: bool,
    pub IsScatter: bool,
    pub IsParalyzed: bool,
    pub Rate: i32,
    pub AARate: i32,
}
impl MissionControlEntry {
    pub unsafe fn Normal_Delay(this: *const Self) -> i32 {
        return (((15) * (60)) * ((*this).Rate));
    }
    pub unsafe fn AA_Delay(this: *const Self) -> i32 {
        return (((15) * (60)) * ((*this).AARate));
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TeamFormDataStruct {
    pub TeamSpeed: [SpeedType; 8],
    pub TeamMaxSpeed: [MPHType; 8],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DisplayClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ColorRemapEntry {
    pub RemapTable: *const c_void,
}
pub unsafe fn Lepton_To_Pixel_124(mut lepton: i32) -> i32 {
    return (lepton);
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MPlayerScoreType {
    pub Name: [c_char; 12],
    pub Wins: i32,
    pub Kills: [i32; 4],
    pub Color: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GameOptionsClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialClass {
    /// Packed bitfields: IsJurassic bits 0..1, IsCaptureTheFlag bits 1..2, IsVisceroids bits 2..3, IsEarlyWin bits 3..4, IsThreePoint bits 4..5.
    pub Bits_IsJurassic: u32,
}
impl SpecialClass {
    #[inline]
    pub fn get_IsJurassic(&self) -> u32 {
        (((self.Bits_IsJurassic >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsJurassic(&mut self, value: u32) {
        self.Bits_IsJurassic = (self.Bits_IsJurassic & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsCaptureTheFlag(&self) -> u32 {
        (((self.Bits_IsJurassic >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCaptureTheFlag(&mut self, value: u32) {
        self.Bits_IsJurassic = (self.Bits_IsJurassic & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsVisceroids(&self) -> u32 {
        (((self.Bits_IsJurassic >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsVisceroids(&mut self, value: u32) {
        self.Bits_IsJurassic = (self.Bits_IsJurassic & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsEarlyWin(&self) -> u32 {
        (((self.Bits_IsJurassic >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsEarlyWin(&mut self, value: u32) {
        self.Bits_IsJurassic = (self.Bits_IsJurassic & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsThreePoint(&self) -> u32 {
        (((self.Bits_IsJurassic >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsThreePoint(&mut self, value: u32) {
        self.Bits_IsJurassic = (self.Bits_IsJurassic & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

}

impl Default for SpecialClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SpecialClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct IPXManagerClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicBufferClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BaseNodeClass {
    pub Type: StructType,
    pub Coord: u32,
}
impl Default for BaseNodeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BaseNodeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BaseClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MessagesClass {}
pub unsafe fn Coord_X_186(mut coord: u32) -> i32 {
    return ((((coord) >> (16)) & (65535_u32)) as i32);
}
pub unsafe fn Coord_Y_187(mut coord: u32) -> i32 {
    return ((((coord) >> (0)) & (65535_u32)) as i32);
}
pub unsafe fn Cell_X_188(mut cell: i16) -> i32 {
    return (((cell as u16) as i32) & (63));
}
pub unsafe fn Cell_Y_189(mut cell: i16) -> i32 {
    return ((((cell as u16) as i32) >> (6)) & (63));
}
pub unsafe fn XY_Cell_190(mut x: i32, mut y: i32) -> i16 {
    return (((((y) & (63)) << (6)) | ((x) & (63))) as i16);
}
pub unsafe fn XY_Coord_191(mut x: i32, mut y: i32) -> u32 {
    return (((((x) & (65535)) as u32) << (16)) | (((y) & (65535)) as u32));
}
pub unsafe fn Cell_Coord_109(mut cell: i16) -> u32 {
    return (unsafe {
        let _x: i32 = (unsafe { Cell_X_188(cell) });
        let _y: i32 = (unsafe { Cell_Y_189(cell) });
        XY_Coord_191(_x, _y)
    });
}
pub unsafe fn Coord_Cell_102(mut coord: u32) -> i16 {
    let mut value: u32 = coord;
    return (((((value) >> (8)) & (255_u32)) | (((value) >> (26)) & (63_u32))) as i16);
}
pub unsafe fn Coord_Move_192(mut coord: u32, mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        let _x: i32 = ((unsafe { Coord_X_186(coord) }) + (x));
        let _y: i32 = ((unsafe { Coord_Y_187(coord) }) + (y));
        XY_Coord_191(_x, _y)
    });
}
pub unsafe fn Cell_To_Lepton_193(mut cell: i16) -> i32 {
    return (cell as i32);
}
pub unsafe fn Random_Pick_98(mut low: i32, mut high: i32) -> i32 {
    return (low);
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut type_: StructType) -> *const BuildingTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_180))
            [(type_ as i32) as usize]);
    }
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut type_: UnitType) -> *const UnitTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypes_181))
            [(type_ as i32) as usize]);
    }
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut type_: InfantryType) -> *const InfantryTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_182))
            [(type_ as i32) as usize]);
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut type_: AircraftType) -> *const AircraftTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypes_183))
            [(type_ as i32) as usize]);
    }
}
impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: HousesType) -> *const HouseTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_179))
            [(house as i32) as usize]);
    }
}
impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_185))
            [(type_ as i32) as usize]);
    }
}
pub unsafe fn Direction256_194(mut coord1: u32, mut coord2: u32) -> DirType {
    return (unsafe {
        let _srcx: i32 = (unsafe { Coord_X_186(coord1) });
        let _srcy: i32 = (unsafe { Coord_Y_187(coord1) });
        let _dstx: i32 = (unsafe { Coord_X_186(coord2) });
        let _dsty: i32 = (unsafe { Coord_Y_187(coord2) });
        Desired_Facing256_67(_srcx, _srcy, _dstx, _dsty)
    });
}
pub unsafe fn operator_inc_195(m: *mut MoveType) -> *mut MoveType {
    (*m) = ((((*m) as i32) + (1)) as MoveType);
    return m;
}
pub unsafe fn operator_post_inc_196(m: *mut MoveType, mut _a1: i32) -> MoveType {
    let mut old: MoveType = (*m);
    (*m) = ((((*m) as i32) + (1)) as MoveType);
    return old;
}
pub unsafe fn operator_bitor_assign_197(a: *mut ThreatType, mut b: ThreatType) -> *mut ThreatType {
    (*a) = ((((*a) as i32) | (b as i32)) as ThreatType);
    return a;
}
pub unsafe fn operator_bitnot_198(mut a: ThreatType) -> ThreatType {
    return ((!(a as i32)) as ThreatType);
}
pub unsafe fn Desired_Facing8_202(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) -> DirType {
    let mut index: i32 = 0;
    let mut xdiff: i32 = ((x2) - (x1));
    if ((xdiff) < (0)) {
        index |= 192;
        xdiff = -xdiff;
    }
    let mut ydiff: i32 = ((y1) - (y2));
    if ((ydiff) < (0)) {
        index ^= 64;
        ydiff = -ydiff;
    }
    let mut bigger: u32 = 0_u32;
    let mut smaller: u32 = 0_u32;
    if ((xdiff) < (ydiff)) {
        smaller = (xdiff as u32);
        bigger = (ydiff as u32);
    } else {
        smaller = (ydiff as u32);
        bigger = (xdiff as u32);
    }
    if ((((bigger).wrapping_add(1_u32)).wrapping_div(2_u32)) <= (smaller)) {
        index += 32;
        return ((index) as DirType);
    }
    let mut frac: i32 = ((((smaller).wrapping_mul(32_u32)).wrapping_div(bigger)) as i32);
    if ((xdiff) > (ydiff)) {
        index += ((32) - ((frac) >> (1)));
    } else {
        index += ((64) + ((frac) >> (1)));
    }
    return (((index) & (255)) as DirType);
}
pub unsafe fn Direction8_100(mut coord1: u32, mut coord2: u32) -> DirType {
    return (unsafe {
        let _x1: i32 = (((coord1) & (65535_u32)) as i32);
        let _y1: i32 = ((((coord1) >> (16)) & (65535_u32)) as i32);
        let _x2: i32 = (((coord2) & (65535_u32)) as i32);
        let _y2: i32 = ((((coord2) >> (16)) & (65535_u32)) as i32);
        Desired_Facing8_202(_x1, _y1, _x2, _y2)
    });
}
pub unsafe fn operator_add_101(mut f1: FacingType, mut f2: FacingType) -> FacingType {
    return ((((f1 as i32) + (f2 as i32)) & (7)) as FacingType);
}
pub unsafe fn operator_add_203(mut f1: FacingType, mut f2: i32) -> FacingType {
    return ((((f1 as i32) + (f2)) & (7)) as FacingType);
}
pub unsafe fn operator_sub_108(mut f1: FacingType, mut f2: FacingType) -> FacingType {
    return ((((f1 as i32) - (f2 as i32)) & (7)) as FacingType);
}
pub unsafe fn operator_sub_204(mut f1: FacingType, mut f2: i32) -> FacingType {
    return ((((f1 as i32) - (f2)) & (7)) as FacingType);
}
pub unsafe fn operator_add_assign_205(f1: *mut FacingType, mut f2: FacingType) -> FacingType {
    (*f1) = (((((*f1) as i32) + (f2 as i32)) & (7)) as FacingType);
    return (*f1);
}
pub unsafe fn operator_add_assign_206(f1: *mut FacingType, mut f2: i32) -> FacingType {
    (*f1) = (((((*f1) as i32) + (f2)) & (7)) as FacingType);
    return (*f1);
}
pub unsafe fn operator_mul_207(mut f1: FacingType, mut f2: FacingType) -> i32 {
    return ((f1 as i32) * (f2 as i32));
}
pub unsafe fn Is_Target_Vessel_208(mut a: u16) -> bool {
    return (((unsafe { Target_Kind_0(a) }) as i32) == (RTTIType_RTTI_VESSEL as i32));
}
pub unsafe fn Adjacent_Cell_209(mut cell: i16, mut dir: DirType) -> i16 {
    return (((cell as i32)
        + ((*AdjacentCell_64_get_mut())
            [(unsafe { crate::Dir_Facing_99(dir) }) as usize] as i32)) as i16);
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GroundType {
    pub Color: i32,
    pub Cost: [u8; 7],
    pub Build: bool,
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Track1_90_SyncCell<T>(T);
impl<T> std::ops::Deref for Track1_90_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Track1_90_SyncCell<T> {}
unsafe impl<T> Send for Track1_90_SyncCell<T> {}

unsafe fn __static_init_Track1_90() -> Track1_90_SyncCell<[DriveClass_TrackType; 24]> {
    Track1_90_SyncCell(unsafe {
        [
            DriveClass_TrackType {
                Offset: 16056320_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 15335424_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 14614528_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 13893632_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 13172736_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 12451840_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 11730944_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 11010048_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 10289152_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 9568256_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 8847360_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 8126464_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 7405568_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 6684672_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 5963776_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 5242880_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4521984_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 3801088_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 3080192_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 2359296_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1638400_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 917504_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 196608_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 0_u32,
                Facing: ((0) as DirType),
            },
        ]

    })
}

/// The static, initialised exactly once.
pub static Track1_90: std::sync::OnceLock<Track1_90_SyncCell<[DriveClass_TrackType; 24]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Track1_90_get() -> &'static [DriveClass_TrackType; 24] {
    &Track1_90.get_or_init(|| unsafe { __static_init_Track1_90() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Track1_90_get_mut() -> &'static mut [DriveClass_TrackType; 24] {
    let cell = Track1_90.get_or_init(|| unsafe { __static_init_Track1_90() });
    &mut (*(cell as *const Track1_90_SyncCell<[DriveClass_TrackType; 24]> as *mut Track1_90_SyncCell<[DriveClass_TrackType; 24]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Track2_89_SyncCell<T>(T);
impl<T> std::ops::Deref for Track2_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Track2_89_SyncCell<T> {}
unsafe impl<T> Send for Track2_89_SyncCell<T> {}

unsafe fn __static_init_Track2_89() -> Track2_89_SyncCell<[DriveClass_TrackType; 32]> {
    Track2_89_SyncCell(unsafe {
        [
            DriveClass_TrackType {
                Offset: 16318216_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 15793936_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 15269656_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 14745376_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 14221096_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 13696816_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 13172536_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 12648256_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 12123976_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 11599696_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 11075416_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 10551136_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 10026856_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 9502576_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 8978296_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 8454016_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 7929736_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 7405456_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 6881176_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 6356896_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 5832616_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 5308336_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4784056_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4259776_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 3735496_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 3211216_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 2686936_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 2162656_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1638376_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1114096_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 589816_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 0_u32,
                Facing: ((32) as DirType),
            },
        ]

    })
}

/// The static, initialised exactly once.
pub static Track2_89: std::sync::OnceLock<Track2_89_SyncCell<[DriveClass_TrackType; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Track2_89_get() -> &'static [DriveClass_TrackType; 32] {
    &Track2_89.get_or_init(|| unsafe { __static_init_Track2_89() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Track2_89_get_mut() -> &'static mut [DriveClass_TrackType; 32] {
    let cell = Track2_89.get_or_init(|| unsafe { __static_init_Track2_89() });
    &mut (*(cell as *const Track2_89_SyncCell<[DriveClass_TrackType; 32]> as *mut Track2_89_SyncCell<[DriveClass_TrackType; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Track3_88_SyncCell<T>(T);
impl<T> std::ops::Deref for Track3_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Track3_88_SyncCell<T> {}
unsafe impl<T> Send for Track3_88_SyncCell<T> {}

unsafe fn __static_init_Track3_88() -> Track3_88_SyncCell<[DriveClass_TrackType; 55]> {
    Track3_88_SyncCell(unsafe {
        [
            DriveClass_TrackType {
                Offset: 32898816_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 32177920_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 31457024_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 30736128_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 30015232_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 29294336_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 28573440_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 27852544_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 27131648_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 26410752_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 25689856_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 25231104_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 24510208_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 23854848_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 23133954_u32,
                Facing: ((1) as DirType),
            },
            DriveClass_TrackType {
                Offset: 22413060_u32,
                Facing: ((3) as DirType),
            },
            DriveClass_TrackType {
                Offset: 21823238_u32,
                Facing: ((4) as DirType),
            },
            DriveClass_TrackType {
                Offset: 21102344_u32,
                Facing: ((5) as DirType),
            },
            DriveClass_TrackType {
                Offset: 20446987_u32,
                Facing: ((7) as DirType),
            },
            DriveClass_TrackType {
                Offset: 19857167_u32,
                Facing: ((8) as DirType),
            },
            DriveClass_TrackType {
                Offset: 19201811_u32,
                Facing: ((9) as DirType),
            },
            DriveClass_TrackType {
                Offset: 18546455_u32,
                Facing: ((11) as DirType),
            },
            DriveClass_TrackType {
                Offset: 17891099_u32,
                Facing: ((12) as DirType),
            },
            DriveClass_TrackType {
                Offset: 17301279_u32,
                Facing: ((13) as DirType),
            },
            DriveClass_TrackType {
                Offset: 16580388_u32,
                Facing: ((15) as DirType),
            },
            DriveClass_TrackType {
                Offset: 15990568_u32,
                Facing: ((16) as DirType),
            },
            DriveClass_TrackType {
                Offset: 15531820_u32,
                Facing: ((17) as DirType),
            },
            DriveClass_TrackType {
                Offset: 14745394_u32,
                Facing: ((19) as DirType),
            },
            DriveClass_TrackType {
                Offset: 14155574_u32,
                Facing: ((20) as DirType),
            },
            DriveClass_TrackType {
                Offset: 13631293_u32,
                Facing: ((21) as DirType),
            },
            DriveClass_TrackType {
                Offset: 13041474_u32,
                Facing: ((23) as DirType),
            },
            DriveClass_TrackType {
                Offset: 12255049_u32,
                Facing: ((24) as DirType),
            },
            DriveClass_TrackType {
                Offset: 11599693_u32,
                Facing: ((25) as DirType),
            },
            DriveClass_TrackType {
                Offset: 11075416_u32,
                Facing: ((27) as DirType),
            },
            DriveClass_TrackType {
                Offset: 10551136_u32,
                Facing: ((28) as DirType),
            },
            DriveClass_TrackType {
                Offset: 10026856_u32,
                Facing: ((29) as DirType),
            },
            DriveClass_TrackType {
                Offset: 9502576_u32,
                Facing: ((31) as DirType),
            },
            DriveClass_TrackType {
                Offset: 8978296_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 8454016_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 7929736_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 7405456_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 6881176_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 6356896_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 5832616_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 5308336_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4784056_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4259776_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 3735496_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 3211216_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 2686936_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 2162656_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1638376_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1114096_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 589816_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 0_u32,
                Facing: ((32) as DirType),
            },
        ]

    })
}

/// The static, initialised exactly once.
pub static Track3_88: std::sync::OnceLock<Track3_88_SyncCell<[DriveClass_TrackType; 55]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Track3_88_get() -> &'static [DriveClass_TrackType; 55] {
    &Track3_88.get_or_init(|| unsafe { __static_init_Track3_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Track3_88_get_mut() -> &'static mut [DriveClass_TrackType; 55] {
    let cell = Track3_88.get_or_init(|| unsafe { __static_init_Track3_88() });
    &mut (*(cell as *const Track3_88_SyncCell<[DriveClass_TrackType; 55]> as *mut Track3_88_SyncCell<[DriveClass_TrackType; 55]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Track4_87_SyncCell<T>(T);
impl<T> std::ops::Deref for Track4_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Track4_87_SyncCell<T> {}
unsafe impl<T> Send for Track4_87_SyncCell<T> {}

unsafe fn __static_init_Track4_87() -> Track4_87_SyncCell<[DriveClass_TrackType; 39]> {
    Track4_87_SyncCell(unsafe {
        [
            DriveClass_TrackType {
                Offset: 16121600_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 15466240_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 14745344_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 14024448_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 13369089_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 12648195_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 11927301_u32,
                Facing: ((1) as DirType),
            },
            DriveClass_TrackType {
                Offset: 11271943_u32,
                Facing: ((1) as DirType),
            },
            DriveClass_TrackType {
                Offset: 10551050_u32,
                Facing: ((2) as DirType),
            },
            DriveClass_TrackType {
                Offset: 9830157_u32,
                Facing: ((3) as DirType),
            },
            DriveClass_TrackType {
                Offset: 9174800_u32,
                Facing: ((4) as DirType),
            },
            DriveClass_TrackType {
                Offset: 8453908_u32,
                Facing: ((5) as DirType),
            },
            DriveClass_TrackType {
                Offset: 7733016_u32,
                Facing: ((8) as DirType),
            },
            DriveClass_TrackType {
                Offset: 7208732_u32,
                Facing: ((12) as DirType),
            },
            DriveClass_TrackType {
                Offset: 6553378_u32,
                Facing: ((16) as DirType),
            },
            DriveClass_TrackType {
                Offset: 5963557_u32,
                Facing: ((20) as DirType),
            },
            DriveClass_TrackType {
                Offset: 5439275_u32,
                Facing: ((23) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4783922_u32,
                Facing: ((27) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4259639_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 3735357_u32,
                Facing: ((36) as DirType),
            },
            DriveClass_TrackType {
                Offset: 3211078_u32,
                Facing: ((39) as DirType),
            },
            DriveClass_TrackType {
                Offset: 2883407_u32,
                Facing: ((43) as DirType),
            },
            DriveClass_TrackType {
                Offset: 2424664_u32,
                Facing: ((47) as DirType),
            },
            DriveClass_TrackType {
                Offset: 2162528_u32,
                Facing: ((51) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1834861_u32,
                Facing: ((54) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1572729_u32,
                Facing: ((57) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1376130_u32,
                Facing: ((60) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1179535_u32,
                Facing: ((62) as DirType),
            },
            DriveClass_TrackType {
                Offset: 917400_u32,
                Facing: ((63) as DirType),
            },
            DriveClass_TrackType {
                Offset: 655266_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 458668_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 327605_u32,
                Facing: ((66) as DirType),
            },
            DriveClass_TrackType {
                Offset: 262080_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 196555_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 131029_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 65504_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 65515_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 65525_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 0_u32,
                Facing: ((64) as DirType),
            },
        ]

    })
}

/// The static, initialised exactly once.
pub static Track4_87: std::sync::OnceLock<Track4_87_SyncCell<[DriveClass_TrackType; 39]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Track4_87_get() -> &'static [DriveClass_TrackType; 39] {
    &Track4_87.get_or_init(|| unsafe { __static_init_Track4_87() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Track4_87_get_mut() -> &'static mut [DriveClass_TrackType; 39] {
    let cell = Track4_87.get_or_init(|| unsafe { __static_init_Track4_87() });
    &mut (*(cell as *const Track4_87_SyncCell<[DriveClass_TrackType; 39]> as *mut Track4_87_SyncCell<[DriveClass_TrackType; 39]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Track5_86_SyncCell<T>(T);
impl<T> std::ops::Deref for Track5_86_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Track5_86_SyncCell<T> {}
unsafe impl<T> Send for Track5_86_SyncCell<T> {}

unsafe fn __static_init_Track5_86() -> Track5_86_SyncCell<[DriveClass_TrackType; 62]> {
    Track5_86_SyncCell(unsafe {
        [
            DriveClass_TrackType {
                Offset: 4294508040_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293983760_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293459480_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4292935200_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4292410920_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4291886640_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4291362360_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4290838080_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4290313800_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4289789520_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4289265240_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4288740960_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4288216680_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4287692400_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4287168120_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4286643840_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4286119560_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4285660816_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4285202071_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4284677791_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4284153512_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4283694768_u32,
                Facing: ((35) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4283170487_u32,
                Facing: ((38) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4282711742_u32,
                Facing: ((41) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4282318532_u32,
                Facing: ((44) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4281990862_u32,
                Facing: ((47) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4281663192_u32,
                Facing: ((50) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4281401056_u32,
                Facing: ((53) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4281204459_u32,
                Facing: ((56) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4281138933_u32,
                Facing: ((59) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4281073408_u32,
                Facing: ((62) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4281138955_u32,
                Facing: ((66) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4281204501_u32,
                Facing: ((69) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4281401119_u32,
                Facing: ((72) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4281663272_u32,
                Facing: ((75) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4281990960_u32,
                Facing: ((78) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4282318650_u32,
                Facing: ((81) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4282711876_u32,
                Facing: ((84) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4283170635_u32,
                Facing: ((87) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4283694928_u32,
                Facing: ((90) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4284153688_u32,
                Facing: ((93) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4284677984_u32,
                Facing: ((96) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4285202280_u32,
                Facing: ((96) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4285661040_u32,
                Facing: ((96) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4286119800_u32,
                Facing: ((96) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4286644096_u32,
                Facing: ((96) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4287168392_u32,
                Facing: ((96) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4287692688_u32,
                Facing: ((96) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4288216984_u32,
                Facing: ((96) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4288741280_u32,
                Facing: ((96) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4289265576_u32,
                Facing: ((96) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4289789872_u32,
                Facing: ((96) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4290314168_u32,
                Facing: ((96) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4290838464_u32,
                Facing: ((96) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4291362760_u32,
                Facing: ((96) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4291887056_u32,
                Facing: ((96) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4292411352_u32,
                Facing: ((96) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4292935648_u32,
                Facing: ((96) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293459944_u32,
                Facing: ((96) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293984240_u32,
                Facing: ((96) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4294508536_u32,
                Facing: ((96) as DirType),
            },
            DriveClass_TrackType {
                Offset: 0_u32,
                Facing: ((96) as DirType),
            },
        ]

    })
}

/// The static, initialised exactly once.
pub static Track5_86: std::sync::OnceLock<Track5_86_SyncCell<[DriveClass_TrackType; 62]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Track5_86_get() -> &'static [DriveClass_TrackType; 62] {
    &Track5_86.get_or_init(|| unsafe { __static_init_Track5_86() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Track5_86_get_mut() -> &'static mut [DriveClass_TrackType; 62] {
    let cell = Track5_86.get_or_init(|| unsafe { __static_init_Track5_86() });
    &mut (*(cell as *const Track5_86_SyncCell<[DriveClass_TrackType; 62]> as *mut Track5_86_SyncCell<[DriveClass_TrackType; 62]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Track6_85_SyncCell<T>(T);
impl<T> std::ops::Deref for Track6_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Track6_85_SyncCell<T> {}
unsafe impl<T> Send for Track6_85_SyncCell<T> {}

unsafe fn __static_init_Track6_85() -> Track6_85_SyncCell<[DriveClass_TrackType; 57]> {
    Track6_85_SyncCell(unsafe {
        [
            DriveClass_TrackType {
                Offset: 16842240_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 16317960_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 15793680_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 15269400_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 14745120_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 14220840_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 13696560_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 13172280_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 12648000_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 12123720_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 11599440_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 11075160_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 10550880_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 10026600_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 9502320_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 8978040_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 8453760_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 7929480_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 7405200_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 6880920_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 6356640_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 5832360_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 5635758_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 5177016_u32,
                Facing: ((35) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4783808_u32,
                Facing: ((37) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4390601_u32,
                Facing: ((40) as DirType),
            },
            DriveClass_TrackType {
                Offset: 3931858_u32,
                Facing: ((43) as DirType),
            },
            DriveClass_TrackType {
                Offset: 3669722_u32,
                Facing: ((45) as DirType),
            },
            DriveClass_TrackType {
                Offset: 3342051_u32,
                Facing: ((48) as DirType),
            },
            DriveClass_TrackType {
                Offset: 2883307_u32,
                Facing: ((51) as DirType),
            },
            DriveClass_TrackType {
                Offset: 2555637_u32,
                Facing: ((53) as DirType),
            },
            DriveClass_TrackType {
                Offset: 2293502_u32,
                Facing: ((56) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1900296_u32,
                Facing: ((59) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1703698_u32,
                Facing: ((61) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1441563_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1179430_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 982832_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 786233_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 655171_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 524110_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 393047_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 261986_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 130925_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 65399_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 65408_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 65419_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 65429_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 65440_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 65451_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 65461_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 65472_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 65483_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 65493_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 65504_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 65515_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 65525_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 0_u32,
                Facing: ((64) as DirType),
            },
        ]

    })
}

/// The static, initialised exactly once.
pub static Track6_85: std::sync::OnceLock<Track6_85_SyncCell<[DriveClass_TrackType; 57]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Track6_85_get() -> &'static [DriveClass_TrackType; 57] {
    &Track6_85.get_or_init(|| unsafe { __static_init_Track6_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Track6_85_get_mut() -> &'static mut [DriveClass_TrackType; 57] {
    let cell = Track6_85.get_or_init(|| unsafe { __static_init_Track6_85() });
    &mut (*(cell as *const Track6_85_SyncCell<[DriveClass_TrackType; 57]> as *mut Track6_85_SyncCell<[DriveClass_TrackType; 57]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Track7_84_SyncCell<T>(T);
impl<T> std::ops::Deref for Track7_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Track7_84_SyncCell<T> {}
unsafe impl<T> Send for Track7_84_SyncCell<T> {}

unsafe fn __static_init_Track7_84() -> Track7_84_SyncCell<[DriveClass_TrackType; 28]> {
    Track7_84_SyncCell(unsafe {
        [
            DriveClass_TrackType {
                Offset: 458751_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 851966_u32,
                Facing: ((4) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1179644_u32,
                Facing: ((8) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1638394_u32,
                Facing: ((12) as DirType),
            },
            DriveClass_TrackType {
                Offset: 2097142_u32,
                Facing: ((16) as DirType),
            },
            DriveClass_TrackType {
                Offset: 2424819_u32,
                Facing: ((19) as DirType),
            },
            DriveClass_TrackType {
                Offset: 2883568_u32,
                Facing: ((22) as DirType),
            },
            DriveClass_TrackType {
                Offset: 3211261_u32,
                Facing: ((23) as DirType),
            },
            DriveClass_TrackType {
                Offset: 3538923_u32,
                Facing: ((24) as DirType),
            },
            DriveClass_TrackType {
                Offset: 3735528_u32,
                Facing: ((25) as DirType),
            },
            DriveClass_TrackType {
                Offset: 3997670_u32,
                Facing: ((26) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4259811_u32,
                Facing: ((27) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4456416_u32,
                Facing: ((28) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4653021_u32,
                Facing: ((29) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4456415_u32,
                Facing: ((30) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4259809_u32,
                Facing: ((30) as DirType),
            },
            DriveClass_TrackType {
                Offset: 3997667_u32,
                Facing: ((30) as DirType),
            },
            DriveClass_TrackType {
                Offset: 3735525_u32,
                Facing: ((30) as DirType),
            },
            DriveClass_TrackType {
                Offset: 3538919_u32,
                Facing: ((31) as DirType),
            },
            DriveClass_TrackType {
                Offset: 3211241_u32,
                Facing: ((31) as DirType),
            },
            DriveClass_TrackType {
                Offset: 2883563_u32,
                Facing: ((31) as DirType),
            },
            DriveClass_TrackType {
                Offset: 2424813_u32,
                Facing: ((31) as DirType),
            },
            DriveClass_TrackType {
                Offset: 2097137_u32,
                Facing: ((31) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1638388_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1179639_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 851962_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 458749_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 0_u32,
                Facing: ((32) as DirType),
            },
        ]

    })
}

/// The static, initialised exactly once.
pub static Track7_84: std::sync::OnceLock<Track7_84_SyncCell<[DriveClass_TrackType; 28]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Track7_84_get() -> &'static [DriveClass_TrackType; 28] {
    &Track7_84.get_or_init(|| unsafe { __static_init_Track7_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Track7_84_get_mut() -> &'static mut [DriveClass_TrackType; 28] {
    let cell = Track7_84.get_or_init(|| unsafe { __static_init_Track7_84() });
    &mut (*(cell as *const Track7_84_SyncCell<[DriveClass_TrackType; 28]> as *mut Track7_84_SyncCell<[DriveClass_TrackType; 28]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Track8_83_SyncCell<T>(T);
impl<T> std::ops::Deref for Track8_83_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Track8_83_SyncCell<T> {}
unsafe impl<T> Send for Track8_83_SyncCell<T> {}

unsafe fn __static_init_Track8_83() -> Track8_83_SyncCell<[DriveClass_TrackType; 22]> {
    Track8_83_SyncCell(unsafe {
        [
            DriveClass_TrackType {
                Offset: 262140_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 458743_u32,
                Facing: ((36) as DirType),
            },
            DriveClass_TrackType {
                Offset: 720881_u32,
                Facing: ((40) as DirType),
            },
            DriveClass_TrackType {
                Offset: 851947_u32,
                Facing: ((44) as DirType),
            },
            DriveClass_TrackType {
                Offset: 917476_u32,
                Facing: ((46) as DirType),
            },
            DriveClass_TrackType {
                Offset: 983004_u32,
                Facing: ((48) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1048533_u32,
                Facing: ((50) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1114064_u32,
                Facing: ((52) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1179593_u32,
                Facing: ((54) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1245122_u32,
                Facing: ((56) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1179584_u32,
                Facing: ((58) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1114050_u32,
                Facing: ((60) as DirType),
            },
            DriveClass_TrackType {
                Offset: 982985_u32,
                Facing: ((62) as DirType),
            },
            DriveClass_TrackType {
                Offset: 851919_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 720853_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 589786_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 458722_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 327657_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 196591_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 131061_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 65529_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 0_u32,
                Facing: ((64) as DirType),
            },
        ]

    })
}

/// The static, initialised exactly once.
pub static Track8_83: std::sync::OnceLock<Track8_83_SyncCell<[DriveClass_TrackType; 22]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Track8_83_get() -> &'static [DriveClass_TrackType; 22] {
    &Track8_83.get_or_init(|| unsafe { __static_init_Track8_83() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Track8_83_get_mut() -> &'static mut [DriveClass_TrackType; 22] {
    let cell = Track8_83.get_or_init(|| unsafe { __static_init_Track8_83() });
    &mut (*(cell as *const Track8_83_SyncCell<[DriveClass_TrackType; 22]> as *mut Track8_83_SyncCell<[DriveClass_TrackType; 22]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Track9_82_SyncCell<T>(T);
impl<T> std::ops::Deref for Track9_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Track9_82_SyncCell<T> {}
unsafe impl<T> Send for Track9_82_SyncCell<T> {}

unsafe fn __static_init_Track9_82() -> Track9_82_SyncCell<[DriveClass_TrackType; 31]> {
    Track9_82_SyncCell(unsafe {
        [
            DriveClass_TrackType {
                Offset: 4294246402_u32,
                Facing: ((0) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293591044_u32,
                Facing: ((2) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4292870150_u32,
                Facing: ((4) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4292149257_u32,
                Facing: ((6) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4291690508_u32,
                Facing: ((9) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4291297295_u32,
                Facing: ((11) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4290773010_u32,
                Facing: ((13) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4290248725_u32,
                Facing: ((16) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4290773010_u32,
                Facing: ((18) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4291297294_u32,
                Facing: ((20) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4291690506_u32,
                Facing: ((22) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4292149252_u32,
                Facing: ((24) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4292739072_u32,
                Facing: ((26) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293525496_u32,
                Facing: ((28) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293853170_u32,
                Facing: ((30) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4294311915_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4294836193_u32,
                Facing: ((34) as DirType),
            },
            DriveClass_TrackType {
                Offset: 196568_u32,
                Facing: ((36) as DirType),
            },
            DriveClass_TrackType {
                Offset: 524242_u32,
                Facing: ((39) as DirType),
            },
            DriveClass_TrackType {
                Offset: 786379_u32,
                Facing: ((41) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1114053_u32,
                Facing: ((43) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1310654_u32,
                Facing: ((45) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1441719_u32,
                Facing: ((48) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1310654_u32,
                Facing: ((50) as DirType),
            },
            DriveClass_TrackType {
                Offset: 1179589_u32,
                Facing: ((52) as DirType),
            },
            DriveClass_TrackType {
                Offset: 786380_u32,
                Facing: ((54) as DirType),
            },
            DriveClass_TrackType {
                Offset: 589780_u32,
                Facing: ((56) as DirType),
            },
            DriveClass_TrackType {
                Offset: 393183_u32,
                Facing: ((58) as DirType),
            },
            DriveClass_TrackType {
                Offset: 262123_u32,
                Facing: ((62) as DirType),
            },
            DriveClass_TrackType {
                Offset: 131061_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 0_u32,
                Facing: ((64) as DirType),
            },
        ]

    })
}

/// The static, initialised exactly once.
pub static Track9_82: std::sync::OnceLock<Track9_82_SyncCell<[DriveClass_TrackType; 31]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Track9_82_get() -> &'static [DriveClass_TrackType; 31] {
    &Track9_82.get_or_init(|| unsafe { __static_init_Track9_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Track9_82_get_mut() -> &'static mut [DriveClass_TrackType; 31] {
    let cell = Track9_82.get_or_init(|| unsafe { __static_init_Track9_82() });
    &mut (*(cell as *const Track9_82_SyncCell<[DriveClass_TrackType; 31]> as *mut Track9_82_SyncCell<[DriveClass_TrackType; 31]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Track10_81_SyncCell<T>(T);
impl<T> std::ops::Deref for Track10_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Track10_81_SyncCell<T> {}
unsafe impl<T> Send for Track10_81_SyncCell<T> {}

unsafe fn __static_init_Track10_81() -> Track10_81_SyncCell<[DriveClass_TrackType; 28]> {
    Track10_81_SyncCell(unsafe {
        [
            DriveClass_TrackType {
                Offset: 4294311947_u32,
                Facing: ((32) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293918741_u32,
                Facing: ((37) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293591072_u32,
                Facing: ((42) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293460011_u32,
                Facing: ((47) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293197874_u32,
                Facing: ((52) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293066808_u32,
                Facing: ((57) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4292870208_u32,
                Facing: ((60) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293001272_u32,
                Facing: ((62) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293132338_u32,
                Facing: ((64) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293197866_u32,
                Facing: ((68) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293263390_u32,
                Facing: ((70) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293328917_u32,
                Facing: ((72) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293394443_u32,
                Facing: ((74) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293459968_u32,
                Facing: ((76) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293459957_u32,
                Facing: ((78) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293394411_u32,
                Facing: ((80) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293328864_u32,
                Facing: ((82) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293263317_u32,
                Facing: ((84) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293197774_u32,
                Facing: ((86) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293066693_u32,
                Facing: ((88) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4292935616_u32,
                Facing: ((90) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293132229_u32,
                Facing: ((92) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293263310_u32,
                Facing: ((94) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293525461_u32,
                Facing: ((95) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293656544_u32,
                Facing: ((96) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4293984235_u32,
                Facing: ((96) as DirType),
            },
            DriveClass_TrackType {
                Offset: 4294377461_u32,
                Facing: ((96) as DirType),
            },
            DriveClass_TrackType {
                Offset: 0_u32,
                Facing: ((96) as DirType),
            },
        ]

    })
}

/// The static, initialised exactly once.
pub static Track10_81: std::sync::OnceLock<Track10_81_SyncCell<[DriveClass_TrackType; 28]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Track10_81_get() -> &'static [DriveClass_TrackType; 28] {
    &Track10_81.get_or_init(|| unsafe { __static_init_Track10_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Track10_81_get_mut() -> &'static mut [DriveClass_TrackType; 28] {
    let cell = Track10_81.get_or_init(|| unsafe { __static_init_Track10_81() });
    &mut (*(cell as *const Track10_81_SyncCell<[DriveClass_TrackType; 28]> as *mut Track10_81_SyncCell<[DriveClass_TrackType; 28]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Track11_80_SyncCell<T>(T);
impl<T> std::ops::Deref for Track11_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Track11_80_SyncCell<T> {}
unsafe impl<T> Send for Track11_80_SyncCell<T> {}

unsafe fn __static_init_Track11_80() -> Track11_80_SyncCell<[DriveClass_TrackType; 14]> {
    Track11_80_SyncCell(unsafe {
        [
            DriveClass_TrackType {
                Offset: 16777216_u32,
                Facing: DirType_DIR_SW,
            },
            DriveClass_TrackType {
                Offset: 15925256_u32,
                Facing: DirType_DIR_SW,
            },
            DriveClass_TrackType {
                Offset: 15007760_u32,
                Facing: DirType_DIR_SW_X1,
            },
            DriveClass_TrackType {
                Offset: 14024728_u32,
                Facing: DirType_DIR_SW_X1,
            },
            DriveClass_TrackType {
                Offset: 13107232_u32,
                Facing: DirType_DIR_SW_X1,
            },
            DriveClass_TrackType {
                Offset: 12124200_u32,
                Facing: DirType_DIR_SW_X1,
            },
            DriveClass_TrackType {
                Offset: 11206704_u32,
                Facing: DirType_DIR_SW_X2,
            },
            DriveClass_TrackType {
                Offset: 10223672_u32,
                Facing: DirType_DIR_SW_X2,
            },
            DriveClass_TrackType {
                Offset: 9240640_u32,
                Facing: DirType_DIR_SW_X2,
            },
            DriveClass_TrackType {
                Offset: 8323144_u32,
                Facing: DirType_DIR_SW_X2,
            },
            DriveClass_TrackType {
                Offset: 7405648_u32,
                Facing: DirType_DIR_SW_X2,
            },
            DriveClass_TrackType {
                Offset: 6553688_u32,
                Facing: DirType_DIR_SW_X2,
            },
            DriveClass_TrackType {
                Offset: 5570656_u32,
                Facing: DirType_DIR_SW_X2,
            },
            DriveClass_TrackType {
                Offset: 0_u32,
                Facing: DirType_DIR_SW_X2,
            },
        ]

    })
}

/// The static, initialised exactly once.
pub static Track11_80: std::sync::OnceLock<Track11_80_SyncCell<[DriveClass_TrackType; 14]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Track11_80_get() -> &'static [DriveClass_TrackType; 14] {
    &Track11_80.get_or_init(|| unsafe { __static_init_Track11_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Track11_80_get_mut() -> &'static mut [DriveClass_TrackType; 14] {
    let cell = Track11_80.get_or_init(|| unsafe { __static_init_Track11_80() });
    &mut (*(cell as *const Track11_80_SyncCell<[DriveClass_TrackType; 14]> as *mut Track11_80_SyncCell<[DriveClass_TrackType; 14]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Track12_79_SyncCell<T>(T);
impl<T> std::ops::Deref for Track12_79_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Track12_79_SyncCell<T> {}
unsafe impl<T> Send for Track12_79_SyncCell<T> {}

unsafe fn __static_init_Track12_79() -> Track12_79_SyncCell<[DriveClass_TrackType; 13]> {
    Track12_79_SyncCell(unsafe {
        [
            DriveClass_TrackType {
                Offset: 4283760736_u32,
                Facing: DirType_DIR_SW_X2,
            },
            DriveClass_TrackType {
                Offset: 4284743768_u32,
                Facing: DirType_DIR_SW_X2,
            },
            DriveClass_TrackType {
                Offset: 4285595728_u32,
                Facing: DirType_DIR_SW_X2,
            },
            DriveClass_TrackType {
                Offset: 4286513224_u32,
                Facing: DirType_DIR_SW_X2,
            },
            DriveClass_TrackType {
                Offset: 4287430720_u32,
                Facing: DirType_DIR_SW_X2,
            },
            DriveClass_TrackType {
                Offset: 4288413752_u32,
                Facing: DirType_DIR_SW_X2,
            },
            DriveClass_TrackType {
                Offset: 4289396784_u32,
                Facing: DirType_DIR_SW_X2,
            },
            DriveClass_TrackType {
                Offset: 4290314280_u32,
                Facing: DirType_DIR_SW_X1,
            },
            DriveClass_TrackType {
                Offset: 4291297312_u32,
                Facing: DirType_DIR_SW_X1,
            },
            DriveClass_TrackType {
                Offset: 4292214808_u32,
                Facing: DirType_DIR_SW_X1,
            },
            DriveClass_TrackType {
                Offset: 4293197840_u32,
                Facing: DirType_DIR_SW_X1,
            },
            DriveClass_TrackType {
                Offset: 4294115336_u32,
                Facing: DirType_DIR_SW,
            },
            DriveClass_TrackType {
                Offset: 0_u32,
                Facing: DirType_DIR_SW,
            },
        ]

    })
}

/// The static, initialised exactly once.
pub static Track12_79: std::sync::OnceLock<Track12_79_SyncCell<[DriveClass_TrackType; 13]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Track12_79_get() -> &'static [DriveClass_TrackType; 13] {
    &Track12_79.get_or_init(|| unsafe { __static_init_Track12_79() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Track12_79_get_mut() -> &'static mut [DriveClass_TrackType; 13] {
    let cell = Track12_79.get_or_init(|| unsafe { __static_init_Track12_79() });
    &mut (*(cell as *const Track12_79_SyncCell<[DriveClass_TrackType; 13]> as *mut Track12_79_SyncCell<[DriveClass_TrackType; 13]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Track13_78_SyncCell<T>(T);
impl<T> std::ops::Deref for Track13_78_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Track13_78_SyncCell<T> {}
unsafe impl<T> Send for Track13_78_SyncCell<T> {}

unsafe fn __static_init_Track13_78() -> Track13_78_SyncCell<[DriveClass_TrackType; 36]> {
    Track13_78_SyncCell(unsafe {
        [
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-35_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-34_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-33_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-32_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-31_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-30_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-29_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-28_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-27_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-26_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-25_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-24_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-23_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-22_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-21_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-20_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-19_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-18_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-17_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-16_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-15_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-14_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-13_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-12_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-11_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-10_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-9_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-8_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-7_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-6_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-5_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-4_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-3_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-2_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: (((((0) * (256)) / (24)) + ((((-1_i32) * (256)) / (24)) << (16))) as u32),
                Facing: DirType_DIR_S,
            },
            DriveClass_TrackType {
                Offset: 0_u32,
                Facing: DirType_DIR_S,
            },
        ]

    })
}

/// The static, initialised exactly once.
pub static Track13_78: std::sync::OnceLock<Track13_78_SyncCell<[DriveClass_TrackType; 36]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Track13_78_get() -> &'static [DriveClass_TrackType; 36] {
    &Track13_78.get_or_init(|| unsafe { __static_init_Track13_78() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Track13_78_get_mut() -> &'static mut [DriveClass_TrackType; 36] {
    let cell = Track13_78.get_or_init(|| unsafe { __static_init_Track13_78() });
    &mut (*(cell as *const Track13_78_SyncCell<[DriveClass_TrackType; 36]> as *mut Track13_78_SyncCell<[DriveClass_TrackType; 36]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RawTracks_77_SyncCell<T>(T);
impl<T> std::ops::Deref for RawTracks_77_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RawTracks_77_SyncCell<T> {}
unsafe impl<T> Send for RawTracks_77_SyncCell<T> {}

unsafe fn __static_init_RawTracks_77() -> RawTracks_77_SyncCell<[DriveClass_RawTrackType; 13]> {
    RawTracks_77_SyncCell(unsafe {
        [
            DriveClass_RawTrackType {
                Track: (*Track1_90_get_mut()).as_ptr(),
                Jump: -1_i32,
                Entry: 0,
                Cell: -1_i32,
            },
            DriveClass_RawTrackType {
                Track: (*Track2_89_get_mut()).as_ptr(),
                Jump: -1_i32,
                Entry: 0,
                Cell: -1_i32,
            },
            DriveClass_RawTrackType {
                Track: (*Track3_88_get_mut()).as_ptr(),
                Jump: 37,
                Entry: 12,
                Cell: 22,
            },
            DriveClass_RawTrackType {
                Track: (*Track4_87_get_mut()).as_ptr(),
                Jump: 26,
                Entry: 11,
                Cell: 19,
            },
            DriveClass_RawTrackType {
                Track: (*Track5_86_get_mut()).as_ptr(),
                Jump: 45,
                Entry: 15,
                Cell: 31,
            },
            DriveClass_RawTrackType {
                Track: (*Track6_85_get_mut()).as_ptr(),
                Jump: 44,
                Entry: 16,
                Cell: 27,
            },
            DriveClass_RawTrackType {
                Track: (*Track7_84_get_mut()).as_ptr(),
                Jump: -1_i32,
                Entry: 0,
                Cell: -1_i32,
            },
            DriveClass_RawTrackType {
                Track: (*Track8_83_get_mut()).as_ptr(),
                Jump: -1_i32,
                Entry: 0,
                Cell: -1_i32,
            },
            DriveClass_RawTrackType {
                Track: (*Track9_82_get_mut()).as_ptr(),
                Jump: -1_i32,
                Entry: 0,
                Cell: -1_i32,
            },
            DriveClass_RawTrackType {
                Track: (*Track10_81_get_mut()).as_ptr(),
                Jump: -1_i32,
                Entry: 0,
                Cell: -1_i32,
            },
            DriveClass_RawTrackType {
                Track: (*Track11_80_get_mut()).as_ptr(),
                Jump: -1_i32,
                Entry: 0,
                Cell: -1_i32,
            },
            DriveClass_RawTrackType {
                Track: (*Track12_79_get_mut()).as_ptr(),
                Jump: -1_i32,
                Entry: 0,
                Cell: -1_i32,
            },
            DriveClass_RawTrackType {
                Track: (*Track13_78_get_mut()).as_ptr(),
                Jump: -1_i32,
                Entry: 0,
                Cell: -1_i32,
            },
        ]

    })
}

/// The static, initialised exactly once.
pub static RawTracks_77: std::sync::OnceLock<RawTracks_77_SyncCell<[DriveClass_RawTrackType; 13]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RawTracks_77_get() -> &'static [DriveClass_RawTrackType; 13] {
    &RawTracks_77.get_or_init(|| unsafe { __static_init_RawTracks_77() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RawTracks_77_get_mut() -> &'static mut [DriveClass_RawTrackType; 13] {
    let cell = RawTracks_77.get_or_init(|| unsafe { __static_init_RawTracks_77() });
    &mut (*(cell as *const RawTracks_77_SyncCell<[DriveClass_RawTrackType; 13]> as *mut RawTracks_77_SyncCell<[DriveClass_RawTrackType; 13]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TrackControl_76_SyncCell<T>(T);
impl<T> std::ops::Deref for TrackControl_76_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TrackControl_76_SyncCell<T> {}
unsafe impl<T> Send for TrackControl_76_SyncCell<T> {}

unsafe fn __static_init_TrackControl_76() -> TrackControl_76_SyncCell<[DriveClass_TurnTrackType; 67]> {
    TrackControl_76_SyncCell(unsafe {
        [
            DriveClass_TurnTrackType {
                Track: (1 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_N,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (3 as c_char),
                StartTrack: (7 as c_char),
                Facing: DirType_DIR_NE,
                Flag: DriveClass_TrackControlType_F_D,
            },
            DriveClass_TurnTrackType {
                Track: (4 as c_char),
                StartTrack: (9 as c_char),
                Facing: DirType_DIR_E,
                Flag: DriveClass_TrackControlType_F_D,
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_SE,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_S,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_SW,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (4 as c_char),
                StartTrack: (9 as c_char),
                Facing: DirType_DIR_W,
                Flag: (((DriveClass_TrackControlType_F_X as i32)
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (3 as c_char),
                StartTrack: (7 as c_char),
                Facing: DirType_DIR_NW,
                Flag: (((DriveClass_TrackControlType_F_X as i32)
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (6 as c_char),
                StartTrack: (8 as c_char),
                Facing: DirType_DIR_N,
                Flag: (((((DriveClass_TrackControlType_F_T as i32)
                    | (DriveClass_TrackControlType_F_X as i32))
                    | (DriveClass_TrackControlType_F_Y as i32))
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (2 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_NE,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (6 as c_char),
                StartTrack: (8 as c_char),
                Facing: DirType_DIR_E,
                Flag: DriveClass_TrackControlType_F_D,
            },
            DriveClass_TurnTrackType {
                Track: (5 as c_char),
                StartTrack: (10 as c_char),
                Facing: DirType_DIR_SE,
                Flag: DriveClass_TrackControlType_F_D,
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_S,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_SW,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_W,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (5 as c_char),
                StartTrack: (10 as c_char),
                Facing: DirType_DIR_NW,
                Flag: (((((DriveClass_TrackControlType_F_T as i32)
                    | (DriveClass_TrackControlType_F_X as i32))
                    | (DriveClass_TrackControlType_F_Y as i32))
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (4 as c_char),
                StartTrack: (9 as c_char),
                Facing: DirType_DIR_N,
                Flag: (((((DriveClass_TrackControlType_F_T as i32)
                    | (DriveClass_TrackControlType_F_X as i32))
                    | (DriveClass_TrackControlType_F_Y as i32))
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (3 as c_char),
                StartTrack: (7 as c_char),
                Facing: DirType_DIR_NE,
                Flag: (((((DriveClass_TrackControlType_F_T as i32)
                    | (DriveClass_TrackControlType_F_X as i32))
                    | (DriveClass_TrackControlType_F_Y as i32))
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (1 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_E,
                Flag: (((DriveClass_TrackControlType_F_T as i32)
                    | (DriveClass_TrackControlType_F_X as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (3 as c_char),
                StartTrack: (7 as c_char),
                Facing: DirType_DIR_SE,
                Flag: ((((DriveClass_TrackControlType_F_T as i32)
                    | (DriveClass_TrackControlType_F_X as i32))
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (4 as c_char),
                StartTrack: (9 as c_char),
                Facing: DirType_DIR_S,
                Flag: ((((DriveClass_TrackControlType_F_T as i32)
                    | (DriveClass_TrackControlType_F_X as i32))
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_SW,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_W,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_NW,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_N,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (5 as c_char),
                StartTrack: (10 as c_char),
                Facing: DirType_DIR_NE,
                Flag: (((DriveClass_TrackControlType_F_Y as i32)
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (6 as c_char),
                StartTrack: (8 as c_char),
                Facing: DirType_DIR_E,
                Flag: (((DriveClass_TrackControlType_F_Y as i32)
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (2 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_SE,
                Flag: DriveClass_TrackControlType_F_Y,
            },
            DriveClass_TurnTrackType {
                Track: (6 as c_char),
                StartTrack: (8 as c_char),
                Facing: DirType_DIR_S,
                Flag: ((((DriveClass_TrackControlType_F_T as i32)
                    | (DriveClass_TrackControlType_F_X as i32))
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (5 as c_char),
                StartTrack: (10 as c_char),
                Facing: DirType_DIR_SW,
                Flag: ((((DriveClass_TrackControlType_F_T as i32)
                    | (DriveClass_TrackControlType_F_X as i32))
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_W,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_NW,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_N,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_NE,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (4 as c_char),
                StartTrack: (9 as c_char),
                Facing: DirType_DIR_E,
                Flag: (((DriveClass_TrackControlType_F_Y as i32)
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (3 as c_char),
                StartTrack: (7 as c_char),
                Facing: DirType_DIR_SE,
                Flag: (((DriveClass_TrackControlType_F_Y as i32)
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (1 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_S,
                Flag: DriveClass_TrackControlType_F_Y,
            },
            DriveClass_TurnTrackType {
                Track: (3 as c_char),
                StartTrack: (7 as c_char),
                Facing: DirType_DIR_SW,
                Flag: ((((DriveClass_TrackControlType_F_X as i32)
                    | (DriveClass_TrackControlType_F_Y as i32))
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (4 as c_char),
                StartTrack: (9 as c_char),
                Facing: DirType_DIR_W,
                Flag: ((((DriveClass_TrackControlType_F_X as i32)
                    | (DriveClass_TrackControlType_F_Y as i32))
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_NW,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_N,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_NE,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_E,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (5 as c_char),
                StartTrack: (10 as c_char),
                Facing: DirType_DIR_SE,
                Flag: (((DriveClass_TrackControlType_F_T as i32)
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (6 as c_char),
                StartTrack: (8 as c_char),
                Facing: DirType_DIR_S,
                Flag: (((DriveClass_TrackControlType_F_T as i32)
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (2 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_SW,
                Flag: DriveClass_TrackControlType_F_T,
            },
            DriveClass_TurnTrackType {
                Track: (6 as c_char),
                StartTrack: (8 as c_char),
                Facing: DirType_DIR_W,
                Flag: ((((DriveClass_TrackControlType_F_X as i32)
                    | (DriveClass_TrackControlType_F_Y as i32))
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (5 as c_char),
                StartTrack: (10 as c_char),
                Facing: DirType_DIR_NW,
                Flag: ((((DriveClass_TrackControlType_F_X as i32)
                    | (DriveClass_TrackControlType_F_Y as i32))
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (4 as c_char),
                StartTrack: (9 as c_char),
                Facing: DirType_DIR_N,
                Flag: ((((DriveClass_TrackControlType_F_T as i32)
                    | (DriveClass_TrackControlType_F_Y as i32))
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_NE,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_E,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_SE,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (4 as c_char),
                StartTrack: (9 as c_char),
                Facing: DirType_DIR_S,
                Flag: (((DriveClass_TrackControlType_F_T as i32)
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (3 as c_char),
                StartTrack: (7 as c_char),
                Facing: DirType_DIR_SW,
                Flag: (((DriveClass_TrackControlType_F_T as i32)
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (1 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_W,
                Flag: DriveClass_TrackControlType_F_T,
            },
            DriveClass_TurnTrackType {
                Track: (3 as c_char),
                StartTrack: (7 as c_char),
                Facing: DirType_DIR_NW,
                Flag: ((((DriveClass_TrackControlType_F_T as i32)
                    | (DriveClass_TrackControlType_F_Y as i32))
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (6 as c_char),
                StartTrack: (8 as c_char),
                Facing: DirType_DIR_N,
                Flag: ((((DriveClass_TrackControlType_F_T as i32)
                    | (DriveClass_TrackControlType_F_Y as i32))
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (5 as c_char),
                StartTrack: (10 as c_char),
                Facing: DirType_DIR_NE,
                Flag: ((((DriveClass_TrackControlType_F_T as i32)
                    | (DriveClass_TrackControlType_F_Y as i32))
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_E,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_SE,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (0 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_S,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (5 as c_char),
                StartTrack: (10 as c_char),
                Facing: DirType_DIR_SW,
                Flag: (((DriveClass_TrackControlType_F_X as i32)
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (6 as c_char),
                StartTrack: (8 as c_char),
                Facing: DirType_DIR_W,
                Flag: (((DriveClass_TrackControlType_F_X as i32)
                    | (DriveClass_TrackControlType_F_D as i32))
                    as DriveClass_TrackControlType),
            },
            DriveClass_TurnTrackType {
                Track: (2 as c_char),
                StartTrack: (0 as c_char),
                Facing: DirType_DIR_NW,
                Flag: DriveClass_TrackControlType_F_X,
            },
            DriveClass_TurnTrackType {
                Track: (11 as c_char),
                StartTrack: (11 as c_char),
                Facing: DirType_DIR_SW,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (12 as c_char),
                StartTrack: (12 as c_char),
                Facing: DirType_DIR_SW_X2,
                Flag: DriveClass_TrackControlType_F_,
            },
            DriveClass_TurnTrackType {
                Track: (13 as c_char),
                StartTrack: (13 as c_char),
                Facing: DirType_DIR_SW,
                Flag: DriveClass_TrackControlType_F_,
            },
        ]

    })
}

/// The static, initialised exactly once.
pub static TrackControl_76: std::sync::OnceLock<TrackControl_76_SyncCell<[DriveClass_TurnTrackType; 67]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TrackControl_76_get() -> &'static [DriveClass_TurnTrackType; 67] {
    &TrackControl_76.get_or_init(|| unsafe { __static_init_TrackControl_76() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TrackControl_76_get_mut() -> &'static mut [DriveClass_TurnTrackType; 67] {
    let cell = TrackControl_76.get_or_init(|| unsafe { __static_init_TrackControl_76() });
    &mut (*(cell as *const TrackControl_76_SyncCell<[DriveClass_TurnTrackType; 67]> as *mut TrackControl_76_SyncCell<[DriveClass_TurnTrackType; 67]>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *PRECISION_16_get();
    *AdjacentCell_64_get();
    *Track1_90_get();
    *Track2_89_get();
    *Track3_88_get();
    *Track4_87_get();
    *Track5_86_get();
    *Track6_85_get();
    *Track7_84_get();
    *Track8_83_get();
    *Track9_82_get();
    *Track10_81_get();
    *Track11_80_get();
    *Track12_79_get();
    *Track13_78_get();
    *RawTracks_77_get();
    *TrackControl_76_get();
}
