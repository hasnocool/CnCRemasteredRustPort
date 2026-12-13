use std::ffi::{c_char, c_void};

// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
// ---------------------------------------------------------------------------

pub static mut Frame_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut _1_2_38: std::cell::LazyCell<fixed> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BodyShape_48: std::cell::LazyCell<[i32; 32]> = std::cell::LazyCell::new(|| [0; 32]);
pub static mut SelectShapes_50: std::cell::LazyCell<*const c_void> =
    std::cell::LazyCell::new(|| std::ptr::null());
pub static mut Map_56: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PlayerPtr_58: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut ScenarioInit_60: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut Rule_61: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Session_62: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Scen_63: std::cell::LazyCell<ScenarioClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Buildings_66: std::cell::LazyCell<DynamicVectorClass_BuildingClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Units_67: std::cell::LazyCell<DynamicVectorClass_UnitClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Options_94: std::cell::LazyCell<GameOptionsClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Special_95: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Base_104: std::cell::LazyCell<BaseClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTypes_108: std::cell::LazyCell<[HouseTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_109: std::cell::LazyCell<DynamicVectorClass_BuildingTypeClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_110: std::cell::LazyCell<[UnitTypeClass; 14]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_111: std::cell::LazyCell<[InfantryTypeClass; 24]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_112: std::cell::LazyCell<[AircraftTypeClass; 7]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_114: std::cell::LazyCell<[OverlayTypeClass; 25]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Debug_Map_133: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut IsTheaterShape_134: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut Vessels_135: std::cell::LazyCell<DynamicVectorClass_VesselClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OutList_136: std::cell::LazyCell<DynamicVectorClass_EventClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut MissionControl_137: std::cell::LazyCell<[MissionControlClass; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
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
pub unsafe fn Target_Kind_1(mut a: u16) -> KindType {
    return (((a as u32) >> (12)) as KindType);
}
pub unsafe fn Build_Target_2(mut kind: KindType, mut value: i32) -> u16 {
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
pub type SpecialWeaponType = c_char;
pub const SpecialWeaponType_SPC_NONE: SpecialWeaponType = -1;
pub const SpecialWeaponType_SPC_SONAR_PULSE: SpecialWeaponType = 0;
pub const SpecialWeaponType_SPC_NUCLEAR_BOMB: SpecialWeaponType = 1;
pub const SpecialWeaponType_SPC_CHRONOSPHERE: SpecialWeaponType = 2;
pub const SpecialWeaponType_SPC_PARA_BOMB: SpecialWeaponType = 3;
pub const SpecialWeaponType_SPC_PARA_INFANTRY: SpecialWeaponType = 4;
pub const SpecialWeaponType_SPC_SPY_MISSION: SpecialWeaponType = 5;
pub const SpecialWeaponType_SPC_IRON_CURTAIN: SpecialWeaponType = 6;
pub const SpecialWeaponType_SPC_GPS: SpecialWeaponType = 7;
pub const SpecialWeaponType_SPC_COUNT: SpecialWeaponType = 8;
pub const SpecialWeaponType_SPC_FIRST: SpecialWeaponType = 0;
pub const SpecialWeaponType_SPC_ANY: SpecialWeaponType = 1;
pub type MissionType = c_char;
pub const MissionType_MISSION_NONE: MissionType = -1;
pub const MissionType_MISSION_SLEEP: MissionType = 0;
pub const MissionType_MISSION_ATTACK: MissionType = 1;
pub const MissionType_MISSION_MOVE: MissionType = 2;
pub const MissionType_MISSION_RETREAT: MissionType = 3;
pub const MissionType_MISSION_GUARD: MissionType = 4;
pub const MissionType_MISSION_STICKY: MissionType = 5;
pub const MissionType_MISSION_ENTER: MissionType = 6;
pub const MissionType_MISSION_CAPTURE: MissionType = 7;
pub const MissionType_MISSION_HARVEST: MissionType = 8;
pub const MissionType_MISSION_GUARD_AREA: MissionType = 9;
pub const MissionType_MISSION_RETURN: MissionType = 10;
pub const MissionType_MISSION_STOP: MissionType = 11;
pub const MissionType_MISSION_AMBUSH: MissionType = 12;
pub const MissionType_MISSION_HUNT: MissionType = 13;
pub const MissionType_MISSION_TIMED_HUNT: MissionType = 14;
pub const MissionType_MISSION_UNLOAD: MissionType = 15;
pub const MissionType_MISSION_SABOTAGE: MissionType = 16;
pub const MissionType_MISSION_CONSTRUCTION: MissionType = 17;
pub const MissionType_MISSION_DECONSTRUCTION: MissionType = 18;
pub const MissionType_MISSION_REPAIR: MissionType = 19;
pub const MissionType_MISSION_RESCUE: MissionType = 20;
pub const MissionType_MISSION_MISSILE: MissionType = 21;
pub const MissionType_MISSION_COUNT: MissionType = 22;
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
pub const StructType_STRUCT_COUNT: StructType = 84;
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
pub const InfantryType_INFANTRY_COUNT: InfantryType = 24;
pub const InfantryType_INFANTRY_FIRST: InfantryType = 0;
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
pub const UnitType_UNIT_COUNT: UnitType = 14;
pub const UnitType_UNIT_FIRST: UnitType = 0;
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
pub type VesselType = c_char;
pub const VesselType_VESSEL_NONE: VesselType = -1;
pub const VesselType_VESSEL_SS: VesselType = 0;
pub const VesselType_VESSEL_DD: VesselType = 1;
pub const VesselType_VESSEL_CA: VesselType = 2;
pub const VesselType_VESSEL_TRANSPORT: VesselType = 3;
pub const VesselType_VESSEL_PT: VesselType = 4;
pub const VesselType_VESSEL_COUNT: VesselType = 5;
pub const VesselType_VESSEL_FIRST: VesselType = 0;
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
pub const VoxType_VOX_COUNT: VoxType = 46;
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
pub type LandType = u8;
pub const LandType_LAND_CLEAR: LandType = 0;
pub const LandType_LAND_ROAD: LandType = 1;
pub const LandType_LAND_WATER: LandType = 2;
pub const LandType_LAND_ROCK: LandType = 3;
pub const LandType_LAND_WALL: LandType = 4;
pub const LandType_LAND_TIBERIUM: LandType = 5;
pub const LandType_LAND_BEACH: LandType = 6;
pub const LandType_LAND_COUNT: LandType = 7;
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
pub const MarkType_MARK_OVERLAP_DOWN: MarkType = 3;
pub const MarkType_MARK_OVERLAP_UP: MarkType = 4;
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
pub const AnimType_ANIM_GRENADE: AnimType = 1;
pub const AnimType_ANIM_FRAG1: AnimType = 2;
pub const AnimType_ANIM_FRAG2: AnimType = 3;
pub const AnimType_ANIM_VEH_HIT1: AnimType = 4;
pub const AnimType_ANIM_VEH_HIT2: AnimType = 5;
pub const AnimType_ANIM_VEH_HIT3: AnimType = 6;
pub const AnimType_ANIM_ART_EXP1: AnimType = 7;
pub const AnimType_ANIM_NAPALM1: AnimType = 8;
pub const AnimType_ANIM_NAPALM2: AnimType = 9;
pub const AnimType_ANIM_NAPALM3: AnimType = 10;
pub const AnimType_ANIM_SMOKE_PUFF: AnimType = 11;
pub const AnimType_ANIM_PIFF: AnimType = 12;
pub const AnimType_ANIM_PIFFPIFF: AnimType = 13;
pub const AnimType_ANIM_FLAME_N: AnimType = 14;
pub const AnimType_ANIM_FLAME_NE: AnimType = 15;
pub const AnimType_ANIM_FLAME_E: AnimType = 16;
pub const AnimType_ANIM_FLAME_SE: AnimType = 17;
pub const AnimType_ANIM_FLAME_S: AnimType = 18;
pub const AnimType_ANIM_FLAME_SW: AnimType = 19;
pub const AnimType_ANIM_FLAME_W: AnimType = 20;
pub const AnimType_ANIM_FLAME_NW: AnimType = 21;
pub const AnimType_ANIM_CHEM_N: AnimType = 22;
pub const AnimType_ANIM_CHEM_NE: AnimType = 23;
pub const AnimType_ANIM_CHEM_E: AnimType = 24;
pub const AnimType_ANIM_CHEM_SE: AnimType = 25;
pub const AnimType_ANIM_CHEM_S: AnimType = 26;
pub const AnimType_ANIM_CHEM_SW: AnimType = 27;
pub const AnimType_ANIM_CHEM_W: AnimType = 28;
pub const AnimType_ANIM_CHEM_NW: AnimType = 29;
pub const AnimType_ANIM_FIRE_SMALL: AnimType = 30;
pub const AnimType_ANIM_FIRE_MED: AnimType = 31;
pub const AnimType_ANIM_FIRE_MED2: AnimType = 32;
pub const AnimType_ANIM_FIRE_TINY: AnimType = 33;
pub const AnimType_ANIM_MUZZLE_FLASH: AnimType = 34;
pub const AnimType_ANIM_SMOKE_M: AnimType = 35;
pub const AnimType_ANIM_BURN_SMALL: AnimType = 36;
pub const AnimType_ANIM_BURN_MED: AnimType = 37;
pub const AnimType_ANIM_BURN_BIG: AnimType = 38;
pub const AnimType_ANIM_ON_FIRE_SMALL: AnimType = 39;
pub const AnimType_ANIM_ON_FIRE_MED: AnimType = 40;
pub const AnimType_ANIM_ON_FIRE_BIG: AnimType = 41;
pub const AnimType_ANIM_SAM_N: AnimType = 42;
pub const AnimType_ANIM_SAM_NE: AnimType = 43;
pub const AnimType_ANIM_SAM_E: AnimType = 44;
pub const AnimType_ANIM_SAM_SE: AnimType = 45;
pub const AnimType_ANIM_SAM_S: AnimType = 46;
pub const AnimType_ANIM_SAM_SW: AnimType = 47;
pub const AnimType_ANIM_SAM_W: AnimType = 48;
pub const AnimType_ANIM_SAM_NW: AnimType = 49;
pub const AnimType_ANIM_GUN_N: AnimType = 50;
pub const AnimType_ANIM_GUN_NE: AnimType = 51;
pub const AnimType_ANIM_GUN_E: AnimType = 52;
pub const AnimType_ANIM_GUN_SE: AnimType = 53;
pub const AnimType_ANIM_GUN_S: AnimType = 54;
pub const AnimType_ANIM_GUN_SW: AnimType = 55;
pub const AnimType_ANIM_GUN_W: AnimType = 56;
pub const AnimType_ANIM_GUN_NW: AnimType = 57;
pub const AnimType_ANIM_LZ_SMOKE: AnimType = 58;
pub const AnimType_ANIM_ION_CANNON: AnimType = 59;
pub const AnimType_ANIM_ATOM_BLAST: AnimType = 60;
pub const AnimType_ANIM_CRATE_DEVIATOR: AnimType = 61;
pub const AnimType_ANIM_CRATE_DOLLAR: AnimType = 62;
pub const AnimType_ANIM_CRATE_EARTH: AnimType = 63;
pub const AnimType_ANIM_CRATE_EMPULSE: AnimType = 64;
pub const AnimType_ANIM_CRATE_INVUN: AnimType = 65;
pub const AnimType_ANIM_CRATE_MINE: AnimType = 66;
pub const AnimType_ANIM_CRATE_RAPID: AnimType = 67;
pub const AnimType_ANIM_CRATE_STEALTH: AnimType = 68;
pub const AnimType_ANIM_CRATE_MISSILE: AnimType = 69;
pub const AnimType_ANIM_ATOM_DOOR: AnimType = 70;
pub const AnimType_ANIM_MOVE_FLASH: AnimType = 71;
pub const AnimType_ANIM_OILFIELD_BURN: AnimType = 72;
pub const AnimType_ANIM_TRIC_DIE: AnimType = 73;
pub const AnimType_ANIM_TREX_DIE: AnimType = 74;
pub const AnimType_ANIM_STEG_DIE: AnimType = 75;
pub const AnimType_ANIM_RAPT_DIE: AnimType = 76;
pub const AnimType_ANIM_CHEM_BALL: AnimType = 77;
pub const AnimType_ANIM_FLAG: AnimType = 78;
pub const AnimType_ANIM_BEACON: AnimType = 79;
pub const AnimType_ANIM_FIRE_SMALL_VIRTUAL: AnimType = 80;
pub const AnimType_ANIM_FIRE_MED_VIRTUAL: AnimType = 81;
pub const AnimType_ANIM_FIRE_MED2_VIRTUAL: AnimType = 82;
pub const AnimType_ANIM_FIRE_TINY_VIRTUAL: AnimType = 83;
pub const AnimType_ANIM_BEACON_VIRTUAL: AnimType = 84;
pub const AnimType_ANIM_COUNT: AnimType = 85;
pub const AnimType_ANIM_FIRST: AnimType = 0;
pub type BulletType = c_char;
pub const BulletType_BULLET_NONE: BulletType = -1;
pub const BulletType_BULLET_SNIPER: BulletType = 0;
pub const BulletType_BULLET_BULLET: BulletType = 1;
pub const BulletType_BULLET_APDS: BulletType = 2;
pub const BulletType_BULLET_HE: BulletType = 3;
pub const BulletType_BULLET_SSM: BulletType = 4;
pub const BulletType_BULLET_SSM2: BulletType = 5;
pub const BulletType_BULLET_SAM: BulletType = 6;
pub const BulletType_BULLET_TOW: BulletType = 7;
pub const BulletType_BULLET_FLAME: BulletType = 8;
pub const BulletType_BULLET_CHEMSPRAY: BulletType = 9;
pub const BulletType_BULLET_NAPALM: BulletType = 10;
pub const BulletType_BULLET_GRENADE: BulletType = 11;
pub const BulletType_BULLET_LASER: BulletType = 12;
pub const BulletType_BULLET_NUKE_UP: BulletType = 13;
pub const BulletType_BULLET_NUKE_DOWN: BulletType = 14;
pub const BulletType_BULLET_HONEST_JOHN: BulletType = 15;
pub const BulletType_BULLET_SPREADFIRE: BulletType = 16;
pub const BulletType_BULLET_HEADBUTT: BulletType = 17;
pub const BulletType_BULLET_TREXBITE: BulletType = 18;
pub const BulletType_BULLET_COUNT: BulletType = 19;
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
pub const TemplateType_TEMPLATE_SHORE24: TemplateType = 173;
pub const TemplateType_TEMPLATE_SHORE25: TemplateType = 174;
pub const TemplateType_TEMPLATE_SHORE26: TemplateType = 175;
pub const TemplateType_TEMPLATE_SHORE27: TemplateType = 176;
pub const TemplateType_TEMPLATE_SHORE28: TemplateType = 177;
pub const TemplateType_TEMPLATE_SHORE29: TemplateType = 178;
pub const TemplateType_TEMPLATE_SHORE30: TemplateType = 179;
pub const TemplateType_TEMPLATE_SHORE31: TemplateType = 180;
pub const TemplateType_TEMPLATE_PATCH16: TemplateType = 181;
pub const TemplateType_TEMPLATE_PATCH17: TemplateType = 182;
pub const TemplateType_TEMPLATE_PATCH18: TemplateType = 183;
pub const TemplateType_TEMPLATE_PATCH19: TemplateType = 184;
pub const TemplateType_TEMPLATE_PATCH20: TemplateType = 185;
pub const TemplateType_TEMPLATE_SHORE34: TemplateType = 186;
pub const TemplateType_TEMPLATE_SHORE35: TemplateType = 187;
pub const TemplateType_TEMPLATE_SHORE36: TemplateType = 188;
pub const TemplateType_TEMPLATE_SHORE37: TemplateType = 189;
pub const TemplateType_TEMPLATE_SHORE38: TemplateType = 190;
pub const TemplateType_TEMPLATE_SHORE39: TemplateType = 191;
pub const TemplateType_TEMPLATE_SHORE40: TemplateType = 192;
pub const TemplateType_TEMPLATE_SHORE41: TemplateType = 193;
pub const TemplateType_TEMPLATE_SHORE42: TemplateType = 194;
pub const TemplateType_TEMPLATE_SHORE43: TemplateType = 195;
pub const TemplateType_TEMPLATE_SHORE44: TemplateType = 196;
pub const TemplateType_TEMPLATE_SHORE45: TemplateType = 197;
pub const TemplateType_TEMPLATE_SHORE46: TemplateType = 198;
pub const TemplateType_TEMPLATE_SHORE47: TemplateType = 199;
pub const TemplateType_TEMPLATE_SHORE48: TemplateType = 200;
pub const TemplateType_TEMPLATE_SHORE49: TemplateType = 201;
pub const TemplateType_TEMPLATE_SHORE50: TemplateType = 202;
pub const TemplateType_TEMPLATE_SHORE51: TemplateType = 203;
pub const TemplateType_TEMPLATE_SHORE52: TemplateType = 204;
pub const TemplateType_TEMPLATE_SHORE53: TemplateType = 205;
pub const TemplateType_TEMPLATE_SHORE54: TemplateType = 206;
pub const TemplateType_TEMPLATE_SHORE55: TemplateType = 207;
pub const TemplateType_TEMPLATE_SHORE56: TemplateType = 208;
pub const TemplateType_TEMPLATE_SHORE57: TemplateType = 209;
pub const TemplateType_TEMPLATE_SHORE58: TemplateType = 210;
pub const TemplateType_TEMPLATE_SHORE59: TemplateType = 211;
pub const TemplateType_TEMPLATE_SHORE60: TemplateType = 212;
pub const TemplateType_TEMPLATE_SHORE61: TemplateType = 213;
pub const TemplateType_TEMPLATE_SHORE62: TemplateType = 214;
pub const TemplateType_TEMPLATE_SHORE63: TemplateType = 215;
pub const TemplateType_TEMPLATE_COUNT: TemplateType = 216;
pub const TemplateType_TEMPLATE_NONE: TemplateType = 255;
pub const TemplateType_TEMPLATE_FIRST: TemplateType = 0;
pub type WarheadType = c_char;
pub const WarheadType_WARHEAD_NONE: WarheadType = -1;
pub const WarheadType_WARHEAD_SA: WarheadType = 0;
pub const WarheadType_WARHEAD_HE: WarheadType = 1;
pub const WarheadType_WARHEAD_AP: WarheadType = 2;
pub const WarheadType_WARHEAD_FIRE: WarheadType = 3;
pub const WarheadType_WARHEAD_LASER: WarheadType = 4;
pub const WarheadType_WARHEAD_PB: WarheadType = 5;
pub const WarheadType_WARHEAD_FIST: WarheadType = 6;
pub const WarheadType_WARHEAD_FOOT: WarheadType = 7;
pub const WarheadType_WARHEAD_HOLLOW_POINT: WarheadType = 8;
pub const WarheadType_WARHEAD_SPORE: WarheadType = 9;
pub const WarheadType_WARHEAD_HEADBUTT: WarheadType = 10;
pub const WarheadType_WARHEAD_FEEDME: WarheadType = 11;
pub const WarheadType_WARHEAD_COUNT: WarheadType = 12;
pub type WeaponType = c_char;
pub const WeaponType_WEAPON_NONE: WeaponType = -1;
pub const WeaponType_WEAPON_RIFLE: WeaponType = 0;
pub const WeaponType_WEAPON_CHAIN_GUN: WeaponType = 1;
pub const WeaponType_WEAPON_PISTOL: WeaponType = 2;
pub const WeaponType_WEAPON_M16: WeaponType = 3;
pub const WeaponType_WEAPON_DRAGON: WeaponType = 4;
pub const WeaponType_WEAPON_FLAMETHROWER: WeaponType = 5;
pub const WeaponType_WEAPON_FLAME_TONGUE: WeaponType = 6;
pub const WeaponType_WEAPON_CHEMSPRAY: WeaponType = 7;
pub const WeaponType_WEAPON_GRENADE: WeaponType = 8;
pub const WeaponType_WEAPON_75MM: WeaponType = 9;
pub const WeaponType_WEAPON_105MM: WeaponType = 10;
pub const WeaponType_WEAPON_120MM: WeaponType = 11;
pub const WeaponType_WEAPON_TURRET_GUN: WeaponType = 12;
pub const WeaponType_WEAPON_MAMMOTH_TUSK: WeaponType = 13;
pub const WeaponType_WEAPON_MLRS: WeaponType = 14;
pub const WeaponType_WEAPON_155MM: WeaponType = 15;
pub const WeaponType_WEAPON_M60MG: WeaponType = 16;
pub const WeaponType_WEAPON_TOMAHAWK: WeaponType = 17;
pub const WeaponType_WEAPON_TOW_TWO: WeaponType = 18;
pub const WeaponType_WEAPON_NAPALM: WeaponType = 19;
pub const WeaponType_WEAPON_OBELISK_LASER: WeaponType = 20;
pub const WeaponType_WEAPON_NIKE: WeaponType = 21;
pub const WeaponType_WEAPON_HONEST_JOHN: WeaponType = 22;
pub const WeaponType_WEAPON_STEG: WeaponType = 23;
pub const WeaponType_WEAPON_TREX: WeaponType = 24;
pub const WeaponType_WEAPON_COUNT: WeaponType = 25;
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
pub const RadioMessageType_RADIO_KICK: RadioMessageType = 30;
pub const RadioMessageType_RADIO_PUNCH: RadioMessageType = 31;
pub const RadioMessageType_RADIO_PREPARE_TO_BOX: RadioMessageType = 32;
pub const RadioMessageType_RADIO_NEED_REPAIR: RadioMessageType = 33;
pub const RadioMessageType_RADIO_ON_DEPOT: RadioMessageType = 34;
pub const RadioMessageType_RADIO_COUNT: RadioMessageType = 35;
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
pub unsafe fn operator_post_inc_3(mut value: *mut HousesType, mut _a1: i32) -> *mut HousesType {
    (*value) = ((((*value) as i32) + (1)) as HousesType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_4(mut value: *mut StructType, mut _a1: i32) -> *mut StructType {
    (*value) = ((((*value) as i32) + (1)) as StructType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_5(mut value: *mut UnitType, mut _a1: i32) -> *mut UnitType {
    (*value) = ((((*value) as i32) + (1)) as UnitType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_6(mut value: *mut InfantryType, mut _a1: i32) -> *mut InfantryType {
    (*value) = ((((*value) as i32) + (1)) as InfantryType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_7(mut value: *mut AircraftType, mut _a1: i32) -> *mut AircraftType {
    (*value) = ((((*value) as i32) + (1)) as AircraftType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_8(mut value: *mut ZoneType, mut _a1: i32) -> *mut ZoneType {
    (*value) = ((((*value) as i32) + (1)) as ZoneType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_9(mut value: *mut UrgencyType, mut _a1: i32) -> *mut UrgencyType {
    (*value) = ((((*value) as i32) + (1)) as UrgencyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_10(mut value: *mut FacingType, mut _a1: i32) -> *mut FacingType {
    (*value) = ((((*value) as i32) + (1)) as FacingType);
    return &mut (*value);
}
pub unsafe fn operator_post_dec_11(mut value: *mut FacingType, mut _a1: i32) -> *mut FacingType {
    (*value) = ((((*value) as i32) - (1)) as FacingType);
    return &mut (*value);
}
pub unsafe fn operator_post_dec_12(mut value: *mut UrgencyType, mut _a1: i32) -> *mut UrgencyType {
    (*value) = ((((*value) as i32) - (1)) as UrgencyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_13(
    mut value: *mut StrategyType,
    mut _a1: i32,
) -> *mut StrategyType {
    (*value) = ((((*value) as i32) + (1)) as StrategyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_14(mut value: *mut DiffType, mut _a1: i32) -> *mut DiffType {
    (*value) = ((((*value) as i32) + (1)) as DiffType);
    return &mut (*value);
}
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
pub type ResultType = u8;
pub const ResultType_RESULT_NONE: ResultType = 0;
pub const ResultType_RESULT_LIGHT: ResultType = 1;
pub const ResultType_RESULT_HALF: ResultType = 2;
pub const ResultType_RESULT_MAJOR: ResultType = 3;
pub const ResultType_RESULT_DESTROYED: ResultType = 4;
pub type CheckPointType = u8;
pub const CheckPointType_CHECK_STACK: CheckPointType = 0;
pub const CheckPointType_CHECK_DOWNWIND: CheckPointType = 1;
pub const CheckPointType_CHECK_CROSSWIND: CheckPointType = 2;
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
pub type RemapType = u8;
pub const RemapType_REMAP_NONE: RemapType = 0;
pub const RemapType_REMAP_NORMAL: RemapType = 1;
pub const RemapType_REMAP_ALTERNATE: RemapType = 2;
pub type MZoneType = u8;
pub const MZoneType_MZONE_NORMAL: MZoneType = 0;
pub const MZoneType_MZONE_CRUSHER: MZoneType = 1;
pub const MZoneType_MZONE_DESTROYER: MZoneType = 2;
pub const MZoneType_MZONE_WATER: MZoneType = 3;
pub const MZoneType_MZONE_COUNT: MZoneType = 4;
pub const MZoneType_MZONE_FIRST: MZoneType = 0;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PRECISION_15_SyncCell<T>(T);
impl<T> std::ops::Deref for PRECISION_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for PRECISION_15_SyncCell<T> {}
unsafe impl<T> Send for PRECISION_15_SyncCell<T> {}

unsafe fn __static_init_PRECISION_15() -> PRECISION_15_SyncCell<u32> {
    PRECISION_15_SyncCell(unsafe { (((1) << (16)) as u32) })
}

/// The static, initialised exactly once.
pub static PRECISION_15: std::sync::OnceLock<PRECISION_15_SyncCell<u32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_15_get() -> &'static u32 {
    &PRECISION_15
        .get_or_init(|| unsafe { __static_init_PRECISION_15() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_15_get_mut() -> &'static mut u32 {
    let cell = PRECISION_15.get_or_init(|| unsafe { __static_init_PRECISION_15() });
    &mut (*(cell as *const PRECISION_15_SyncCell<u32> as *mut PRECISION_15_SyncCell<u32>)).0
}
pub unsafe fn operator_mul_16(mut lvalue: i32, rvalue: *const fixed) -> i32 {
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
pub unsafe fn operator_div_17(mut lvalue: i32, rvalue: *const fixed) -> i32 {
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
pub unsafe fn operator_add_18(mut lvalue: i32, rvalue: *const fixed) -> i32 {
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
pub unsafe fn operator_sub_19(mut lvalue: i32, rvalue: *const fixed) -> i32 {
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
pub unsafe fn operator_lt_20(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_8: fixed = std::mem::zeroed();
        (unsafe {
            (*{
                fixed::construct_2(&raw mut __tmp_8, lvalue);
                &mut __tmp_8
            }) < (*(rvalue))
        })
    };
}
pub unsafe fn operator_gt_21(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_9: fixed = std::mem::zeroed();
        (unsafe {
            (*{
                fixed::construct_2(&raw mut __tmp_9, lvalue);
                &mut __tmp_9
            }) > (*(rvalue))
        })
    };
}
pub unsafe fn operator_le_22(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_10: fixed = std::mem::zeroed();
        (unsafe {
            (*{
                fixed::construct_2(&raw mut __tmp_10, lvalue);
                &mut __tmp_10
            }) <= (*(rvalue))
        })
    };
}
pub unsafe fn operator_ge_23(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_11: fixed = std::mem::zeroed();
        (unsafe {
            (*{
                fixed::construct_2(&raw mut __tmp_11, lvalue);
                &mut __tmp_11
            }) >= (*(rvalue))
        })
    };
}
pub unsafe fn operator_eq_24(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_12: fixed = std::mem::zeroed();
        (unsafe {
            (*{
                fixed::construct_2(&raw mut __tmp_12, lvalue);
                &mut __tmp_12
            }) == (*(rvalue))
        })
    };
}
pub unsafe fn operator_ne_25(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_13: fixed = std::mem::zeroed();
        (unsafe {
            (*{
                fixed::construct_2(&raw mut __tmp_13, lvalue);
                &mut __tmp_13
            }) != (*(rvalue))
        })
    };
}
pub unsafe fn operator_mul_assign_26(lvalue: *mut i32, rvalue: *const fixed) -> i32 {
    (*lvalue) = (unsafe {
        let _lvalue: i32 = (*lvalue);
        operator_mul_16(_lvalue, rvalue)
    });
    return (*lvalue);
}
pub unsafe fn operator_div_assign_27(lvalue: *mut i32, rvalue: *const fixed) -> i32 {
    (*lvalue) = (unsafe {
        let _lvalue: i32 = (*lvalue);
        operator_div_17(_lvalue, rvalue)
    });
    return (*lvalue);
}
pub unsafe fn operator_add_assign_28(lvalue: *mut i32, rvalue: *const fixed) -> i32 {
    (*lvalue) = (unsafe {
        let _lvalue: i32 = (*lvalue);
        operator_add_18(_lvalue, rvalue)
    });
    return (*lvalue);
}
pub unsafe fn operator_sub_assign_29(lvalue: *mut i32, rvalue: *const fixed) -> i32 {
    (*lvalue) = (unsafe {
        let _lvalue: i32 = (*lvalue);
        operator_sub_19(_lvalue, rvalue)
    });
    return (*lvalue);
}
pub unsafe fn Round_Up_30(__return: *mut fixed, mut value: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Round_Up(&raw mut temp) });
    std::ptr::write(__return, temp);
    return;
}
pub unsafe fn Round_Down_31(__return: *mut fixed, mut value: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Round_Down(&raw mut temp) });
    std::ptr::write(__return, temp);
    return;
}
pub unsafe fn Round_32(__return: *mut fixed, mut value: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Round(&raw mut temp) });
    std::ptr::write(__return, temp);
    return;
}
pub unsafe fn Saturate_33(__return: *mut fixed, mut value: *const fixed, mut capvalue: u32) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Saturate_43(&raw mut temp, capvalue) });
    std::ptr::write(__return, temp);
    return;
}
pub unsafe fn Saturate_34(__return: *mut fixed, mut value: *const fixed, capvalue: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Saturate_44(&raw mut temp, capvalue) });
    std::ptr::write(__return, temp);
    return;
}
pub unsafe fn Sub_Saturate_35(__return: *mut fixed, mut value: *const fixed, mut capvalue: u32) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Sub_Saturate_45(&raw mut temp, capvalue) });
    std::ptr::write(__return, temp);
    return;
}
pub unsafe fn Sub_Saturate_36(
    __return: *mut fixed,
    mut value: *const fixed,
    capvalue: *const fixed,
) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Sub_Saturate_46(&raw mut temp, capvalue) });
    std::ptr::write(__return, temp);
    return;
}
pub unsafe fn Inverse_37(__return: *mut fixed, mut value: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Inverse(&raw mut temp) });
    std::ptr::write(__return, temp);
    return;
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_44 {
    pub Fraction: u16,
    pub Whole: u16,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union anon_43 {
    pub Composite: anon_44,
    pub Raw: u32,
}
impl Default for anon_43 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fixed {
    Data: anon_43,
}
impl fixed {
    pub unsafe fn construct_5(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        (&raw mut (*this).Data).write(<anon_43>::default());
        (*this).Data.Raw = if (denominator != 0) {
            ((((numerator as u64).wrapping_mul(((*PRECISION_15_get_mut()) as u64)))
                .wrapping_div(((denominator as u32) as u64))) as u32)
        } else {
            0_u32
        };
    }
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Data).write(<anon_43>::default());
        (*this).Data.Composite.Fraction = 0_u16;
        (*this).Data.Composite.Whole = (value as u16);
    }
    pub unsafe fn construct_2(this: *mut Self, mut value: u32) {
        (&raw mut (*this).Data).write(<anon_43>::default());
        (*this).Data.Composite.Fraction = 0_u16;
        (*this).Data.Composite.Whole = (value as u16);
    }
    pub unsafe fn construct_3(this: *mut Self, mut value: f32) {
        (&raw mut (*this).Data).write(<anon_43>::default());
        value += ((1_f32) / (((*PRECISION_15_get_mut()) << (1)) as f32));
        (*this).Data.Composite.Fraction = ((((value) - (((value as u16) as i32) as f32))
            * ((*PRECISION_15_get_mut()) as f32))
            as u16);
        (*this).Data.Composite.Whole = (value as u16);
    }
    pub unsafe fn construct_4(this: *mut Self, mut ascii: *const c_char) {
        (&raw mut (*this).Data).write(<anon_43>::default());
        (*this).Data.Raw = 0_u32;
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Data.Raw as u64)
            .wrapping_add((((*PRECISION_15_get_mut()) >> (1)) as u64)))
        .wrapping_div(((*PRECISION_15_get_mut()) as u64))) as u32);
    }
    pub unsafe fn operator_mul_assign_9(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Data.Raw = (((((*this).Data.Raw as u64).wrapping_mul(((*rvalue).Data.Raw as u64)))
            .wrapping_div(((*PRECISION_15_get_mut()) as u64))) as u32);
        return &mut (*this);
    }
    pub unsafe fn operator_mul_assign_10(this: *mut Self, mut rvalue: i32) -> *mut fixed {
        (*this).Data.Raw = ((*this).Data.Raw).wrapping_mul((rvalue as u32));
        return &mut (*this);
    }
    pub unsafe fn operator_div_assign_11(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        if (((*rvalue).Data.Raw) != (0_u32)) && (((*rvalue).Data.Raw) != (*PRECISION_15_get_mut()))
        {
            (*this).Data.Raw = ((((((*this).Data.Raw as u64)
                .wrapping_mul(((*PRECISION_15_get_mut()) as u64)))
            .wrapping_add((((*PRECISION_15_get_mut()) >> (1)) as u64)))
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
            std::ptr::write(
                __return,
                *(unsafe {
                    fixed::operator_mul_assign_9(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_14, 1);
                            &mut __tmp_14
                        }),
                        rvalue,
                    )
                }),
            );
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
                                std::ptr::copy(this, &raw mut __tmp_15, 1);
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
            std::ptr::write(
                __return,
                *(unsafe {
                    fixed::operator_div_assign_11(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_16, 1);
                            &mut __tmp_16
                        }),
                        rvalue,
                    )
                }),
            );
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
                                std::ptr::copy(this, &raw mut __tmp_17, 1);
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
            std::ptr::write(
                __return,
                *(unsafe {
                    fixed::operator_add_assign(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_18, 1);
                            &mut __tmp_18
                        }),
                        rvalue,
                    )
                }),
            );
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
                                std::ptr::copy(this, &raw mut __tmp_19, 1);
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
            std::ptr::write(
                __return,
                *(unsafe {
                    fixed::operator_sub_assign(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_20, 1);
                            &mut __tmp_20
                        }),
                        rvalue,
                    )
                }),
            );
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
                                std::ptr::copy(this, &raw mut __tmp_21, 1);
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
            std::ptr::write(
                __return,
                *(unsafe {
                    fixed::operator_shr_assign(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_22, 1);
                            &mut __tmp_22
                        }),
                        rvalue,
                    )
                }),
            );
        };
        return;
    }
    pub unsafe fn operator_shl(this: *const Self, __return: *mut fixed, mut rvalue: u32) {
        {
            let mut __tmp_23: fixed = std::mem::zeroed();
            std::ptr::write(
                __return,
                *(unsafe {
                    fixed::operator_shl_assign(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_23, 1);
                            &mut __tmp_23
                        }),
                        rvalue,
                    )
                }),
            );
        };
        return;
    }
    pub unsafe fn operator_not(this: *const Self) -> bool {
        return (((*this).Data.Raw) == (0_u32));
    }
    pub unsafe fn operator_lt_34(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw) < ((rvalue as u32).wrapping_mul((*PRECISION_15_get_mut()))));
    }
    pub unsafe fn operator_gt_35(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw) > ((rvalue as u32).wrapping_mul((*PRECISION_15_get_mut()))));
    }
    pub unsafe fn operator_le_36(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw) <= ((rvalue as u32).wrapping_mul((*PRECISION_15_get_mut()))));
    }
    pub unsafe fn operator_ge_37(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw) >= ((rvalue as u32).wrapping_mul((*PRECISION_15_get_mut()))));
    }
    pub unsafe fn operator_eq_38(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw) == ((rvalue as u32).wrapping_mul((*PRECISION_15_get_mut()))));
    }
    pub unsafe fn operator_ne_39(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw) != ((rvalue as u32).wrapping_mul((*PRECISION_15_get_mut()))));
    }
    pub unsafe fn Round_Up(this: *mut Self) {
        (*this).Data.Raw = ((*this).Data.Raw)
            .wrapping_add((((*PRECISION_15_get_mut()).wrapping_sub((1_u32 as u32))) as u32));
        (*this).Data.Composite.Fraction = 0_u16;
    }
    pub unsafe fn Round_Down(this: *mut Self) {
        (*this).Data.Composite.Fraction = 0_u16;
    }
    pub unsafe fn Round(this: *mut Self) {
        if (((*this).Data.Composite.Fraction as u32) >= ((*PRECISION_15_get_mut()) >> (1))) {
            (unsafe { fixed::Round_Up(this) });
        }
        (unsafe { fixed::Round_Down(this) });
    }
    pub unsafe fn Saturate_43(this: *mut Self, mut capvalue: u32) {
        if (((*this).Data.Raw) > ((capvalue).wrapping_mul((*PRECISION_15_get_mut())))) {
            (*this).Data.Raw = (capvalue).wrapping_mul((*PRECISION_15_get_mut()));
        }
    }
    pub unsafe fn Saturate_44(this: *mut Self, capvalue: *const fixed) {
        if (unsafe { (*this) > (*(capvalue)) }) {
            (*this) = (*capvalue);
        }
    }
    pub unsafe fn Sub_Saturate_45(this: *mut Self, mut capvalue: u32) {
        if (((*this).Data.Raw) >= ((capvalue).wrapping_mul((*PRECISION_15_get_mut())))) {
            (*this).Data.Raw =
                ((capvalue).wrapping_mul((*PRECISION_15_get_mut()))).wrapping_sub((1_u32 as u32));
        }
    }
    pub unsafe fn Sub_Saturate_46(this: *mut Self, capvalue: *const fixed) {
        if (unsafe { (*this) >= (*(capvalue)) }) {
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct NoInitClass {}
impl Default for NoInitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NoInitClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_HouseTypeClass_ {
    Ptr: *mut HouseTypeClass,
}
impl CCPtr_HouseTypeClass_ {
    pub unsafe fn operator_arrow(this: *const Self) -> *mut HouseTypeClass {
        return ((*this).Ptr);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_TriggerClass_ {
    Ptr: *mut TriggerClass,
}
impl CCPtr_TriggerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut ptr: *mut TriggerClass) {
        (&raw mut (*this).Ptr).write(ptr);
    }
    pub unsafe fn operator_arrow(this: *const Self) -> *mut TriggerClass {
        return ((*this).Ptr);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (!(((*this).Ptr).is_null()));
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCPtr_TriggerTypeClass_ {
    Ptr: *mut TriggerTypeClass,
}
impl CCPtr_TriggerTypeClass_ {
    pub unsafe fn operator_arrow(this: *const Self) -> *mut TriggerTypeClass {
        return ((*this).Ptr);
    }
}
impl Default for CCPtr_TriggerTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCPtr_TriggerTypeClass_ = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_BuildingTypeClass_ {
    Ptr: *mut BuildingTypeClass,
}
impl CCPtr_BuildingTypeClass_ {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Ptr).write(std::ptr::null_mut());
    }
    pub unsafe fn construct_2(this: *mut Self, mut ptr: *mut BuildingTypeClass) {
        (&raw mut (*this).Ptr).write(ptr);
    }
    pub unsafe fn to_pmutBuildingTypeClass(this: *const Self) -> *mut BuildingTypeClass {
        return ((*this).Ptr);
    }
    pub unsafe fn operator_arrow(this: *const Self) -> *mut BuildingTypeClass {
        return ((*this).Ptr);
    }
    pub unsafe fn operator_deref(this: *const Self) -> *mut BuildingTypeClass {
        return &mut (*(*this).Ptr);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCPtr_FactoryClass_ {
    Ptr: *mut FactoryClass,
}
impl CCPtr_FactoryClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut ptr: *mut FactoryClass) {
        (&raw mut (*this).Ptr).write(ptr);
    }
    pub unsafe fn to_pmutFactoryClass(this: *const Self) -> *mut FactoryClass {
        return ((*this).Ptr);
    }
    pub unsafe fn operator_arrow(this: *const Self) -> *mut FactoryClass {
        return ((*this).Ptr);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (!(((*this).Ptr).is_null()));
    }
}
impl Default for CCPtr_FactoryClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCPtr_FactoryClass_ = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FrameTimerClass {}
impl FrameTimerClass {
    pub unsafe fn operator_call(this: *const Self) -> i32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0)) as i32);
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0)) as i32);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CDTimerClass_FrameTimerClass_ {
    Timer: FrameTimerClass,
    DelayTime: u32,
    Started: u32,
    WasStarted: bool,
}
impl CDTimerClass_FrameTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        (&raw mut (*this).Timer).write(<FrameTimerClass>::default());
        (&raw mut (*this).DelayTime).write((set as u32));
        (&raw mut (*this).Started)
            .write(((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) }) as u32));
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn construct_2(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Timer).write(<FrameTimerClass>::default());
        (&raw mut (*this).DelayTime).write(0_u32);
        (&raw mut (*this).Started).write(4294967295_u32);
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn Value(this: *const Self) -> u32 {
        let mut remain: u32 = (*this).DelayTime;
        if (((*this).Started) != (4294967295_u32)) {
            let mut value: u32 =
                (((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) })
                    - ((*this).Started as i32)) as u32);
            if ((value) < (remain)) {
                return ((remain).wrapping_sub(value));
            } else {
                return ((0) as u32);
            }
        }
        return (remain);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (unsafe { CDTimerClass_FrameTimerClass_::Value(this) });
    }
    pub unsafe fn Start(this: *mut Self) {
        (*this).WasStarted = true;
        if (((*this).Started) == (4294967295_u32)) {
            (*this).Started =
                ((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) }) as u32);
        }
    }
    pub unsafe fn Set_Delay(this: *mut Self, mut value: u32) {
        (*this).DelayTime = value;
    }
}
pub type LayerType = c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_SURFACE: LayerType = 0;
pub const LayerType_LAYER_GROUND: LayerType = 1;
pub const LayerType_LAYER_AIR: LayerType = 2;
pub const LayerType_LAYER_TOP: LayerType = 3;
pub const LayerType_LAYER_COUNT: LayerType = 4;
pub const LayerType_LAYER_FIRST: LayerType = 0;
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
        (unsafe { TCountDownTimerClass::Set(this, set) });
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (unsafe { TCountDownTimerClass::Time(this) });
    }
    pub unsafe fn Set(this: *mut Self, mut set: i32) {
        (*this).Started = (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0));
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
        return (((unsafe { TCountDownTimerClass::Time(this) }) == (0)) as i32);
    }
    pub unsafe fn Time(this: *const Self) -> i32 {
        let mut remain: i32 = (((*this).DelayTime)
            - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0)) - ((*this).Started)));
        if ((remain) < (0)) {
            remain = 0;
        }
        return (remain);
    }
}
pub type anon_45 = u32;
pub const anon_45_ANIMATION_STAGES: anon_45 = 102;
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
        self.Bits_IsPresent =
            (self.Bits_IsPresent & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsOneTime(&self) -> u32 {
        (((self.Bits_IsPresent >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOneTime(&mut self, value: u32) {
        self.Bits_IsPresent =
            (self.Bits_IsPresent & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsReady(&self) -> u32 {
        (((self.Bits_IsPresent >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsReady(&mut self, value: u32) {
        self.Bits_IsPresent =
            (self.Bits_IsPresent & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsSuspended(&self) -> u32 {
        (((self.Bits_IsPresent >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSuspended(&mut self, value: u32) {
        self.Bits_IsPresent =
            (self.Bits_IsPresent & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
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
        self.Bits_IsToRedraw =
            (self.Bits_IsToRedraw & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsUp(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUp(&mut self, value: u32) {
        self.Bits_IsToRedraw =
            (self.Bits_IsToRedraw & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsAudible(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAudible(&mut self, value: u32) {
        self.Bits_IsToRedraw =
            (self.Bits_IsToRedraw & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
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
pub type MonoClass_MonoType = u32;
pub const MonoClass_MonoType_NORMAL: MonoClass_MonoType = 0;
pub const MonoClass_MonoType_INVERSE: MonoClass_MonoType = 1;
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
    pub unsafe fn construct_1(this: *mut Self, mut dir: DirType) {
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
        (unsafe { FacingClass::Set_Current(this, facing) });
        (unsafe { FacingClass::Set_Desired(this, facing) });
    }
    pub unsafe fn Get(this: *const Self) -> DirType {
        return (*this).CurrentFacing;
    }
    pub unsafe fn Is_Rotating(this: *const Self) -> i32 {
        return ((((*this).DesiredFacing as i32) != ((*this).CurrentFacing as i32)) as i32);
    }
    pub unsafe fn Difference_11(this: *const Self) -> i32 {
        return (((((*((&(*this).DesiredFacing as *const DirType) as *mut u8)) as i32)
            - ((*((&(*this).CurrentFacing as *const DirType) as *mut u8)) as i32))
            as i8) as i32);
    }
    pub unsafe fn Difference_12(this: *const Self, mut facing: DirType) -> i32 {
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
pub struct StageClass {
    pub Stage: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
    pub Rate: i32,
}
impl StageClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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
            CDTimerClass_FrameTimerClass_::Set_Delay(&raw mut (*this).Timer, (rate as u32))
        });
        (unsafe { CDTimerClass_FrameTimerClass_::Start(&raw mut (*this).Timer) });
        (*this).Rate = rate;
    }
    pub unsafe fn AI(this: *mut Self) {}
    pub unsafe fn About_To_Change(this: *const Self) -> bool {
        return (((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).Timer) })
            == (0_u32))
            && (((*this).Rate) != (0)));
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
pub struct WeaponTypeClass {
    pub Bullet: *const BulletTypeClass,
    /// Packed bitfields: IsElectric bits 0..1, IsWallDestroyer bits 1..2.
    pub Bits_IsElectric: u32,
}
impl WeaponTypeClass {
    #[inline]
    pub fn get_IsElectric(&self) -> u32 {
        (((self.Bits_IsElectric >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsElectric(&mut self, value: u32) {
        self.Bits_IsElectric =
            (self.Bits_IsElectric & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsWallDestroyer(&self) -> u32 {
        (((self.Bits_IsElectric >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsWallDestroyer(&mut self, value: u32) {
        self.Bits_IsElectric =
            (self.Bits_IsElectric & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }
}

impl WeaponTypeClass {
    pub unsafe fn Allowed_Threats(this: *const Self) -> ThreatType {
        return ((0) as ThreatType);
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
#[derive(Copy, Clone)]
pub struct HouseStaticClass {
    pub IQ: i32,
    pub TechLevel: i32,
    pub Allies: i32,
    pub MaxUnit: u32,
    pub MaxBuilding: u32,
    pub MaxInfantry: u32,
    pub MaxVessel: u32,
    pub MaxAircraft: u32,
    pub InitialCredits: i32,
    pub Edge: SourceType,
}
impl HouseStaticClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).IQ).write(0);
        (&raw mut (*this).TechLevel).write(0);
        (&raw mut (*this).Allies).write(0);
        (&raw mut (*this).MaxUnit).write(0_u32);
        (&raw mut (*this).MaxBuilding).write(0_u32);
        (&raw mut (*this).MaxInfantry).write(0_u32);
        (&raw mut (*this).MaxVessel).write(0_u32);
        (&raw mut (*this).MaxAircraft).write(0_u32);
        (&raw mut (*this).InitialCredits).write(0);
        (&raw mut (*this).Edge).write(((0) as SourceType));
    }
}
impl Default for HouseStaticClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseStaticClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_46 {
    pub AirDefense: i32,
    pub ArmorDefense: i32,
    pub InfantryDefense: i32,
}
#[repr(C)]

pub struct HouseClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub Class: CCPtr_HouseTypeClass_,
    pub Difficulty: DiffType,
    pub FirepowerBias: fixed,
    pub GroundspeedBias: fixed,
    pub AirspeedBias: fixed,
    pub ArmorBias: fixed,
    pub ROFBias: fixed,
    pub CostBias: fixed,
    pub BuildSpeedBias: fixed,
    pub RepairDelay: fixed,
    pub BuildDelay: fixed,
    pub Control: HouseStaticClass,
    pub ActLike: HousesType,
    /// Packed bitfields: IsActive bits 0..1, IsHuman bits 1..2, WasHuman bits 2..3, IsPlayerControl bits 3..4, IsStarted bits 4..5, IsAlerted bits 5..6, IsBaseBuilding bits 6..7, IsDiscovered bits 7..8, IsMaxedOut bits 8..9, IsDefeated bits 9..10, IsToDie bits 10..11, IsToWin bits 11..12, IsToLose bits 12..13, IsCivEvacuated bits 13..14, IsRecalcNeeded bits 14..15, IsVisionary bits 15..16, IsTiberiumShort bits 16..17, IsSpied bits 17..18, IsThieved bits 18..19, DidRepair bits 19..20, IsGPSActive bits 20..21, IsBuiltSomething bits 21..22, IsResigner bits 22..23, IsGiverUpper bits 23..24, IsParanoid bits 24..25, IsToLook bits 25..26, IsQueuedMovementToggle bits 26..27.
    pub Bits_IsActive: u32,
    pub IQ: i32,
    pub State: StateType,
    pub SuperWeapon: [SuperClass; 8],
    pub JustBuiltStructure: StructType,
    pub JustBuiltInfantry: InfantryType,
    pub JustBuiltUnit: UnitType,
    pub JustBuiltAircraft: AircraftType,
    pub JustBuiltVessel: VesselType,
    pub Blockage: i32,
    pub RepairTimer: CDTimerClass_FrameTimerClass_,
    pub AlertTime: CDTimerClass_FrameTimerClass_,
    pub BorrowedTime: CDTimerClass_FrameTimerClass_,
    pub BScan: u32,
    pub ActiveBScan: u32,
    pub OldBScan: u32,
    pub UScan: u32,
    pub ActiveUScan: u32,
    pub OldUScan: u32,
    pub IScan: u32,
    pub ActiveIScan: u32,
    pub OldIScan: u32,
    pub AScan: u32,
    pub ActiveAScan: u32,
    pub OldAScan: u32,
    pub VScan: u32,
    pub ActiveVScan: u32,
    pub OldVScan: u32,
    pub CreditsSpent: u32,
    pub HarvestedCredits: u32,
    pub StolenBuildingsCredits: i32,
    pub CurUnits: u32,
    pub CurBuildings: u32,
    pub CurInfantry: u32,
    pub CurVessels: u32,
    pub CurAircraft: u32,
    pub Tiberium: i32,
    pub Credits: i32,
    pub Capacity: i32,
    pub AircraftTotals: *mut UnitTrackerClass,
    pub InfantryTotals: *mut UnitTrackerClass,
    pub UnitTotals: *mut UnitTrackerClass,
    pub BuildingTotals: *mut UnitTrackerClass,
    pub VesselTotals: *mut UnitTrackerClass,
    pub AircraftFactories: i32,
    pub InfantryFactories: i32,
    pub UnitFactories: i32,
    pub VesselFactories: i32,
    pub BuildingFactories: i32,
    pub Power: i32,
    pub Drain: i32,
    pub AircraftFactory: i32,
    pub InfantryFactory: i32,
    pub UnitFactory: i32,
    pub VesselFactory: i32,
    pub BuildingFactory: i32,
    pub Radar: RadarEnum,
    pub FlagLocation: u16,
    pub FlagHome: i16,
    pub UnitsKilled: [u32; 20],
    pub UnitsLost: u32,
    pub BuildingsKilled: [u32; 20],
    pub BuildingsLost: u32,
    pub WhoLastHurtMe: HousesType,
    pub StartLocationOverride: i32,
    pub Center: u32,
    pub Radius: i32,
    pub ZoneInfo: [anon_46; 5],
    pub LATime: i32,
    pub LAType: RTTIType,
    pub LAZone: ZoneType,
    pub LAEnemy: HousesType,
    pub ToCapture: u16,
    pub RadarSpied: i32,
    pub PointTotal: i32,
    pub Enemy: HousesType,
    pub NukeDest: i16,
    pub BuildStructure: StructType,
    pub CapturedBuildings: *mut UnitTrackerClass,
}
impl HouseClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsHuman(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHuman(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_WasHuman(&self) -> u32 {
        (((self.Bits_IsActive >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_WasHuman(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsPlayerControl(&self) -> u32 {
        (((self.Bits_IsActive >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlayerControl(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsStarted(&self) -> u32 {
        (((self.Bits_IsActive >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStarted(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsAlerted(&self) -> u32 {
        (((self.Bits_IsActive >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAlerted(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsBaseBuilding(&self) -> u32 {
        (((self.Bits_IsActive >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBaseBuilding(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsDiscovered(&self) -> u32 {
        (((self.Bits_IsActive >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscovered(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsMaxedOut(&self) -> u32 {
        (((self.Bits_IsActive >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMaxedOut(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }

    #[inline]
    pub fn get_IsDefeated(&self) -> u32 {
        (((self.Bits_IsActive >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDefeated(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 9)) | (((value & 0x1u32) as u32) << 9);
    }

    #[inline]
    pub fn get_IsToDie(&self) -> u32 {
        (((self.Bits_IsActive >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDie(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 10)) | (((value & 0x1u32) as u32) << 10);
    }

    #[inline]
    pub fn get_IsToWin(&self) -> u32 {
        (((self.Bits_IsActive >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToWin(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 11)) | (((value & 0x1u32) as u32) << 11);
    }

    #[inline]
    pub fn get_IsToLose(&self) -> u32 {
        (((self.Bits_IsActive >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToLose(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 12)) | (((value & 0x1u32) as u32) << 12);
    }

    #[inline]
    pub fn get_IsCivEvacuated(&self) -> u32 {
        (((self.Bits_IsActive >> 13) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCivEvacuated(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 13)) | (((value & 0x1u32) as u32) << 13);
    }

    #[inline]
    pub fn get_IsRecalcNeeded(&self) -> u32 {
        (((self.Bits_IsActive >> 14) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecalcNeeded(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 14)) | (((value & 0x1u32) as u32) << 14);
    }

    #[inline]
    pub fn get_IsVisionary(&self) -> u32 {
        (((self.Bits_IsActive >> 15) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsVisionary(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 15)) | (((value & 0x1u32) as u32) << 15);
    }

    #[inline]
    pub fn get_IsTiberiumShort(&self) -> u32 {
        (((self.Bits_IsActive >> 16) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTiberiumShort(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 16)) | (((value & 0x1u32) as u32) << 16);
    }

    #[inline]
    pub fn get_IsSpied(&self) -> u32 {
        (((self.Bits_IsActive >> 17) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSpied(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 17)) | (((value & 0x1u32) as u32) << 17);
    }

    #[inline]
    pub fn get_IsThieved(&self) -> u32 {
        (((self.Bits_IsActive >> 18) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsThieved(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 18)) | (((value & 0x1u32) as u32) << 18);
    }

    #[inline]
    pub fn get_DidRepair(&self) -> u32 {
        (((self.Bits_IsActive >> 19) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_DidRepair(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 19)) | (((value & 0x1u32) as u32) << 19);
    }

    #[inline]
    pub fn get_IsGPSActive(&self) -> u32 {
        (((self.Bits_IsActive >> 20) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsGPSActive(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 20)) | (((value & 0x1u32) as u32) << 20);
    }

    #[inline]
    pub fn get_IsBuiltSomething(&self) -> u32 {
        (((self.Bits_IsActive >> 21) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBuiltSomething(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 21)) | (((value & 0x1u32) as u32) << 21);
    }

    #[inline]
    pub fn get_IsResigner(&self) -> u32 {
        (((self.Bits_IsActive >> 22) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsResigner(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 22)) | (((value & 0x1u32) as u32) << 22);
    }

    #[inline]
    pub fn get_IsGiverUpper(&self) -> u32 {
        (((self.Bits_IsActive >> 23) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsGiverUpper(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 23)) | (((value & 0x1u32) as u32) << 23);
    }

    #[inline]
    pub fn get_IsParanoid(&self) -> u32 {
        (((self.Bits_IsActive >> 24) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsParanoid(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 24)) | (((value & 0x1u32) as u32) << 24);
    }

    #[inline]
    pub fn get_IsToLook(&self) -> u32 {
        (((self.Bits_IsActive >> 25) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToLook(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 25)) | (((value & 0x1u32) as u32) << 25);
    }

    #[inline]
    pub fn get_IsQueuedMovementToggle(&self) -> u32 {
        (((self.Bits_IsActive >> 26) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsQueuedMovementToggle(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 26)) | (((value & 0x1u32) as u32) << 26);
    }
}

impl HouseClass {
    pub unsafe fn As_Pointer_34(mut house: i32) -> *mut HouseClass {
        return (unsafe { HouseClass::As_Pointer_33(((house) as HousesType)) });
    }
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
    pub ID: i32,
}
impl AbstractClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }
}

impl AbstractClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Coord).write(0_u32);
        (*this).set_IsActive(0_u32);
        (*this).set_IsRecentlyCreated(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).ID).write(0);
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub ID: i32,
    pub Coord_ObjectClass: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub RTTI_ObjectClass: RTTIType,
    pub Id_ObjectClass: i32,
    pub ID_ObjectClass: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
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
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }
}

impl ObjectClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached =
            (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }
}

impl ObjectClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (*this).set_IsDown(0_u32);
        (*this).set_IsToDamage(0_u32);
        (*this).set_IsToDisplay(0_u32);
        (*this).set_IsInLimbo(0_u32);
        (*this).set_IsSelected(0_u32);
        (&raw mut (*this).IsSelectedMask).write(0_u16);
        (*this).set_IsAnimAttached(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        CCPtr_TriggerClass_::construct_1(&raw mut (*this).Trigger, std::ptr::null_mut());
        (&raw mut (*this).Strength).write(0_i16);
        (&raw mut (*this).SaveLoadPadding_ObjectClass).write([0_u8; 16]);
    }
    pub unsafe fn IsInLimboFlag(this: *const Self) -> bool {
        return (((*this).get_IsInLimbo()) != 0);
    }
    unsafe fn Scatter(&mut self, mut threat: u32, forced: bool, nokidding: bool) {}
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
#[derive(Clone)]
pub struct MissionClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub ID: i32,
    pub Coord_ObjectClass: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub RTTI_ObjectClass: RTTIType,
    pub Id_ObjectClass: i32,
    pub ID_ObjectClass: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Coord_MissionClass: u32,
    pub IsActive_MissionClass: u32,
    pub IsRecentlyCreated_MissionClass: u32,
    pub RTTI_MissionClass: RTTIType,
    pub Id_MissionClass: i32,
    pub ID_MissionClass: i32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask_MissionClass: u16,
    pub IsAnimAttached: u32,
    pub Next_MissionClass: *mut ObjectClass,
    pub Trigger_MissionClass: CCPtr_TriggerClass_,
    pub Strength_MissionClass: i16,
    pub SaveLoadPadding_MissionClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
}
impl MissionClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }
}

impl MissionClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached =
            (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }
}

impl MissionClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Mission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).SuspendedMission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).MissionQueue).write(MissionType_MISSION_NONE);
        (&raw mut (*this).Status).write((0 as c_char));
        TCountDownTimerClass::construct(&raw mut (*this).Timer, 0);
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
    pub ID: i32,
    pub Coord_ObjectClass: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub RTTI_ObjectClass: RTTIType,
    pub Id_ObjectClass: i32,
    pub ID_ObjectClass: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Coord_MissionClass: u32,
    pub IsActive_MissionClass: u32,
    pub IsRecentlyCreated_MissionClass: u32,
    pub RTTI_MissionClass: RTTIType,
    pub Id_MissionClass: i32,
    pub ID_MissionClass: i32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask_MissionClass: u16,
    pub IsAnimAttached: u32,
    pub Next_MissionClass: *mut ObjectClass,
    pub Trigger_MissionClass: CCPtr_TriggerClass_,
    pub Strength_MissionClass: i16,
    pub SaveLoadPadding_MissionClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LParam: i32,
}
impl RadioClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }
}

impl RadioClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached =
            (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }
}

impl RadioClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).LastMessage).write(((0) as RadioMessageType));
        (&raw mut (*this).Radio).write(std::ptr::null_mut());
        (&raw mut (*this).LParam).write(0);
    }
    pub unsafe fn In_Radio_Contact(this: *const Self) -> bool {
        return (!(((*this).Radio).is_null()));
    }
    pub unsafe fn Contact_With_Whom(this: *const Self) -> *mut TechnoClass {
        return ((*this).Radio as *mut TechnoClass);
    }
    pub unsafe fn Transmit_Message_7(
        this: *mut Self,
        mut message: RadioMessageType,
    ) -> RadioMessageType {
        return (unsafe {
            let _param: *mut i32 = &mut (*this).LParam;
            RadioClass::Transmit_Message_6(
                (this as *mut RadioClass),
                message,
                _param,
                std::ptr::null_mut(),
            )
        });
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
pub struct TechnoClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub ID: i32,
    pub Coord_ObjectClass: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub RTTI_ObjectClass: RTTIType,
    pub Id_ObjectClass: i32,
    pub ID_ObjectClass: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Coord_MissionClass: u32,
    pub IsActive_MissionClass: u32,
    pub IsRecentlyCreated_MissionClass: u32,
    pub RTTI_MissionClass: RTTIType,
    pub Id_MissionClass: i32,
    pub ID_MissionClass: i32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask_MissionClass: u16,
    pub IsAnimAttached: u32,
    pub Next_MissionClass: *mut ObjectClass,
    pub Trigger_MissionClass: CCPtr_TriggerClass_,
    pub Strength_MissionClass: i16,
    pub SaveLoadPadding_MissionClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LParam: i32,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub LParam_TechnoClass: i32,
    pub Bits_IsUseless: u32,
    pub ClassOf: *const TechnoTypeClass,
    pub Bits_IsTickedOff: u32,
    pub ArchiveTarget: u16,
    pub House: *mut HouseClass,
    pub Cloak: CloakType,
    pub CloakingDevice: StageClass,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub PrimaryFacing: FacingClass,
    pub Arm: u8,
    pub Ammo: i32,
    pub Lines: [[i32; 5]; 3],
    pub LineCount: i32,
    pub LineFrame: i32,
    pub LineMaxFrames: i32,
    pub PurchasePrice: i32,
    pub IsDiscoveredByPlayerMask: u32,
    pub SpiedBy: u32,
    pub CargoQuantity: u8,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 20],
    pub SaveLoadPadding_TechnoClass: [u8; 16],
}
impl TechnoClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }
}

impl TechnoClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached =
            (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }
}

impl TechnoClass {
    #[inline]
    pub fn get_IsUseless(&self) -> u32 {
        (((self.Bits_IsUseless >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits_IsUseless =
            (self.Bits_IsUseless & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 9)) | (((value & 0x1u32) as u32) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 10)) | (((value & 0x1u32) as u32) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 11)) | (((value & 0x1u32) as u32) << 11);
    }

    #[inline]
    pub fn get_FlashCount(&self) -> u32 {
        (((self.Bits_FlashCount >> 0) & 0x7fu32) as u32)
    }

    #[inline]
    pub fn set_FlashCount(&mut self, value: u32) {
        self.Bits_FlashCount =
            (self.Bits_FlashCount & !((0x7fu32) << 0)) | (((value & 0x7fu32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsBlushing(&self) -> u32 {
        (((self.Bits_FlashCount >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlushing(&mut self, value: u32) {
        self.Bits_FlashCount =
            (self.Bits_FlashCount & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }
}

impl TechnoClass {
    pub unsafe fn As_Techno_3(this: *const Self) -> *mut TechnoClass {
        return (this as *mut TechnoClass);
    }
    pub unsafe fn Class_Of(this: *const Self) -> *const TechnoTypeClass {
        return &(*(*this).ClassOf);
    }
    pub unsafe fn Techno_Type_Class(this: *const Self) -> *const TechnoTypeClass {
        return ((*this).ClassOf);
    }
    pub unsafe fn Is_Something_Attached(this: *const Self) -> bool {
        return (false);
    }
    pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return (true);
    }
    pub unsafe fn Is_Owned_By_Player(this: *const Self) -> bool {
        return (((*this).get_IsOwnedByPlayer()) != 0);
    }
    pub unsafe fn Is_Selected_By_Player(this: *const Self) -> bool {
        return (((*this).get_IsSelected()) != 0);
    }
    pub unsafe fn Is_Discovered_By_Player_26(this: *const Self) -> bool {
        return (((*this).get_IsDiscoveredByPlayer()) != 0);
    }
    pub unsafe fn Is_Discovered_By_Player_27(
        this: *const Self,
        mut player: *mut HouseClass,
    ) -> bool {
        return (((*this).get_IsDiscoveredByPlayer()) != 0);
    }
    pub unsafe fn Assign_Destination(this: *mut Self, mut target: u16) {
        (*this).ArchiveTarget = target;
    }
    pub unsafe fn Assign_Target(this: *mut Self, mut target: u16) {
        (*this).TarCom = target;
    }
    pub unsafe fn Greatest_Threat(this: *const Self, mut threat: ThreatType) -> u16 {
        return (0_u16);
    }
    pub unsafe fn Captured(this: *mut Self, mut newowner: *mut HouseClass) -> bool {
        return (false);
    }
    pub unsafe fn Docking_Coord(this: *const Self) -> u32 {
        return (unsafe { ObjectClass::Center_Coord((this as *mut ObjectClass)) });
    }
    pub unsafe fn Draw_It(this: *const Self, mut x: i32, mut y: i32, mut window: WindowNumberType) {
    }
    pub unsafe fn Limbo(this: *mut Self) -> bool {
        (*this).set_IsInLimbo(1_u32);
        return (true);
    }
    pub unsafe fn Mark(this: *mut Self, mut mark: MarkType) -> bool {
        return (true);
    }
    pub unsafe fn Render_Coord(this: *const Self) -> u32 {
        return ((*this).Coord);
    }
    pub unsafe fn Refund_Amount(this: *const Self) -> i32 {
        return (0);
    }
    pub unsafe fn Door_Stage(this: *const Self) -> i32 {
        return (0);
    }
    pub unsafe fn Is_Door_Open(this: *const Self) -> bool {
        return (false);
    }
    pub unsafe fn Is_Door_Closed(this: *const Self) -> bool {
        return (true);
    }
    pub unsafe fn Graphic_Logic(this: *mut Self) -> bool {
        return (false);
    }
    pub unsafe fn Fetch_Rate(this: *const Self) -> i32 {
        return (0);
    }
    pub unsafe fn Time_To_Redraw(this: *mut Self) -> bool {
        return (false);
    }
    pub unsafe fn Clear_Redraw_Flag(this: *mut Self) {}
    pub unsafe fn Open_Door(this: *mut Self, mut rate: i32, mut stages: i32) -> bool {
        return (false);
    }
    pub unsafe fn Close_Door(this: *mut Self, mut rate: i32, mut stages: i32) -> bool {
        return (false);
    }
    pub unsafe fn Attached_Object(this: *const Self) -> *mut FootClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Detach_Object(this: *mut Self) -> *mut FootClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Attach(this: *mut Self, mut object: *mut FootClass) {}
    pub unsafe fn Set_Active(this: *mut Self) {
        (*this).set_IsActive(1_u32);
    }
    pub unsafe fn Clicked_As_Target(this: *mut Self, mut house: HousesType) {}
    pub unsafe fn Look(this: *mut Self, mut redraw: bool) {}
    pub unsafe fn Do_Uncloak(this: *mut Self) {}
    pub unsafe fn Fire_At(this: *mut Self, mut target: u16, mut which: i32) -> bool {
        return (false);
    }
    pub unsafe fn What_Weapon_Should_I_Use(this: *mut Self, mut target: u16) -> i32 {
        return (0);
    }
    pub unsafe fn In_Range_57(this: *const Self, mut coord: u32, mut which: i32) -> bool {
        return (false);
    }
    pub unsafe fn In_Range_58(this: *const Self, mut target: u16, mut which: i32) -> bool {
        return (false);
    }
    pub unsafe fn In_Range_59(
        this: *const Self,
        mut target: *const ObjectClass,
        mut which: i32,
    ) -> bool {
        return (false);
    }
    pub unsafe fn Fire_Direction(this: *const Self) -> DirType {
        return (DirType_DIR_N);
    }
    pub unsafe fn Target_Coord(this: *const Self) -> u32 {
        return (unsafe { ObjectClass::Center_Coord((this as *mut ObjectClass)) });
    }
    pub unsafe fn Exit_Coord(this: *const Self) -> u32 {
        return ((*this).Coord);
    }
    pub unsafe fn Spied_By(this: *const Self) -> u32 {
        return ((*this).SpiedBy);
    }
    pub unsafe fn Can_Enter_Cell(
        this: *const Self,
        mut cell: i16,
        mut facing: FacingType,
    ) -> MoveType {
        return (MoveType_MOVE_OK);
    }
    pub unsafe fn Can_Repair(this: *const Self) -> bool {
        return (false);
    }
    pub unsafe fn What_Action_79(this: *const Self, mut target: *const ObjectClass) -> ActionType {
        return (ActionType_ACTION_NONE);
    }
    pub unsafe fn What_Action_80(this: *const Self, mut cell: i16) -> ActionType {
        return (ActionType_ACTION_NONE);
    }
    pub unsafe fn Sell_Back(this: *mut Self, mut control: i32) -> bool {
        return (false);
    }
    pub unsafe fn Debug_Dump(this: *const Self, mut mono: *mut MonoClass) {}
    pub unsafe fn Fetch_Stage(this: *const Self) -> i32 {
        return (unsafe { StageClass::Fetch_Stage(&raw const (*this).CloakingDevice) });
    }
    pub unsafe fn Set_Stage(this: *mut Self, mut stage: i32) {
        (unsafe { StageClass::Set_Stage(&raw mut (*this).CloakingDevice, stage) });
    }
    pub unsafe fn Set_Rate(this: *mut Self, mut rate: i32) {
        (unsafe { StageClass::Set_Rate(&raw mut (*this).CloakingDevice, rate) });
    }
}
impl Default for TechnoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct FootClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub ID: i32,
    pub Coord_ObjectClass: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub RTTI_ObjectClass: RTTIType,
    pub Id_ObjectClass: i32,
    pub ID_ObjectClass: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Coord_MissionClass: u32,
    pub IsActive_MissionClass: u32,
    pub IsRecentlyCreated_MissionClass: u32,
    pub RTTI_MissionClass: RTTIType,
    pub Id_MissionClass: i32,
    pub ID_MissionClass: i32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask_MissionClass: u16,
    pub IsAnimAttached: u32,
    pub Next_MissionClass: *mut ObjectClass,
    pub Trigger_MissionClass: CCPtr_TriggerClass_,
    pub Strength_MissionClass: i16,
    pub SaveLoadPadding_MissionClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LParam: i32,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub LParam_TechnoClass: i32,
    pub Bits_IsUseless: u32,
    pub ClassOf: *const TechnoTypeClass,
    pub Bits_IsTickedOff: u32,
    pub ArchiveTarget: u16,
    pub House: *mut HouseClass,
    pub Cloak: CloakType,
    pub CloakingDevice: StageClass,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub PrimaryFacing: FacingClass,
    pub Arm: u8,
    pub Ammo: i32,
    pub Lines: [[i32; 5]; 3],
    pub LineCount: i32,
    pub LineFrame: i32,
    pub LineMaxFrames: i32,
    pub PurchasePrice: i32,
    pub IsDiscoveredByPlayerMask: u32,
    pub SpiedBy: u32,
    pub CargoQuantity: u8,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 20],
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub LastMessage_FootClass: RadioMessageType,
    pub Radio_FootClass: *mut RadioClass,
    pub LParam_FootClass: i32,
    pub IsUseless: u32,
    pub ClassOf_FootClass: *const TechnoTypeClass,
    pub IsTickedOff: u32,
    pub IsCloakable: u32,
    pub IsLeader: u32,
    pub IsALoaner: u32,
    pub IsLocked: u32,
    pub IsInRecoilState: u32,
    pub IsTethered: u32,
    pub IsOwnedByPlayer: u32,
    pub IsDiscoveredByPlayer: u32,
    pub IsDiscoveredByComputer: u32,
    pub IsALemon: u32,
    pub IsSecondShot: u32,
    pub ArchiveTarget_FootClass: u16,
    pub House_FootClass: *mut HouseClass,
    pub Cloak_FootClass: CloakType,
    pub CloakingDevice_FootClass: StageClass,
    pub TarCom_FootClass: u16,
    pub SuspendedTarCom_FootClass: u16,
    pub PrimaryFacing_FootClass: FacingClass,
    pub Arm_FootClass: u8,
    pub Ammo_FootClass: i32,
    pub Lines_FootClass: [[i32; 5]; 3],
    pub LineCount_FootClass: i32,
    pub LineFrame_FootClass: i32,
    pub LineMaxFrames_FootClass: i32,
    pub PurchasePrice_FootClass: i32,
    pub IsDiscoveredByPlayerMask_FootClass: u32,
    pub SpiedBy_FootClass: u32,
    pub CargoQuantity_FootClass: u8,
    pub FlashCount: u32,
    pub IsBlushing: u32,
    pub FlashCountPerPlayer_FootClass: [u32; 20],
    pub Bits_IsZoneCheat: u32,
    pub Speed: u8,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub Team: *mut TeamClass,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    pub PathDelay: TCountDownTimerClass,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: TCountDownTimerClass,
    pub HeadToCoord: u32,
    pub SaveLoadPadding_FootClass: [u8; 16],
}
impl FootClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }
}

impl FootClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached =
            (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }
}

impl FootClass {
    #[inline]
    pub fn get_IsUseless(&self) -> u32 {
        (((self.Bits_IsUseless >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits_IsUseless =
            (self.Bits_IsUseless & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 9)) | (((value & 0x1u32) as u32) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 10)) | (((value & 0x1u32) as u32) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 11)) | (((value & 0x1u32) as u32) << 11);
    }

    #[inline]
    pub fn get_FlashCount(&self) -> u32 {
        (((self.Bits_FlashCount >> 0) & 0x7fu32) as u32)
    }

    #[inline]
    pub fn set_FlashCount(&mut self, value: u32) {
        self.Bits_FlashCount =
            (self.Bits_FlashCount & !((0x7fu32) << 0)) | (((value & 0x7fu32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsBlushing(&self) -> u32 {
        (((self.Bits_FlashCount >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlushing(&mut self, value: u32) {
        self.Bits_FlashCount =
            (self.Bits_FlashCount & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }
}

impl FootClass {
    #[inline]
    pub fn get_IsZoneCheat(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsZoneCheat(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }
}

impl FootClass {
    pub unsafe fn Offload_Tiberium_Bail(this: *mut Self) -> i32 {
        return (0);
    }
    pub unsafe fn Tiberium_Load(this: *mut Self) -> i32 {
        return (0);
    }
    pub unsafe fn Can_Enter_Cell(
        this: *const Self,
        mut cell: i16,
        mut facing: FacingType,
    ) -> MoveType {
        return (MoveType_MOVE_OK);
    }
}
pub type anon_47 = u32;
pub const anon_47_OUT_OF_WEAPON_FACTORY: anon_47 = 1;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DriveClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub ID: i32,
    pub Coord_ObjectClass: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub RTTI_ObjectClass: RTTIType,
    pub Id_ObjectClass: i32,
    pub ID_ObjectClass: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Coord_MissionClass: u32,
    pub IsActive_MissionClass: u32,
    pub IsRecentlyCreated_MissionClass: u32,
    pub RTTI_MissionClass: RTTIType,
    pub Id_MissionClass: i32,
    pub ID_MissionClass: i32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask_MissionClass: u16,
    pub IsAnimAttached: u32,
    pub Next_MissionClass: *mut ObjectClass,
    pub Trigger_MissionClass: CCPtr_TriggerClass_,
    pub Strength_MissionClass: i16,
    pub SaveLoadPadding_MissionClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LParam: i32,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub LParam_TechnoClass: i32,
    pub Bits_IsUseless: u32,
    pub ClassOf: *const TechnoTypeClass,
    pub Bits_IsTickedOff: u32,
    pub ArchiveTarget: u16,
    pub House: *mut HouseClass,
    pub Cloak: CloakType,
    pub CloakingDevice: StageClass,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub PrimaryFacing: FacingClass,
    pub Arm: u8,
    pub Ammo: i32,
    pub Lines: [[i32; 5]; 3],
    pub LineCount: i32,
    pub LineFrame: i32,
    pub LineMaxFrames: i32,
    pub PurchasePrice: i32,
    pub IsDiscoveredByPlayerMask: u32,
    pub SpiedBy: u32,
    pub CargoQuantity: u8,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 20],
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub LastMessage_FootClass: RadioMessageType,
    pub Radio_FootClass: *mut RadioClass,
    pub LParam_FootClass: i32,
    pub IsUseless: u32,
    pub ClassOf_FootClass: *const TechnoTypeClass,
    pub IsTickedOff: u32,
    pub IsCloakable: u32,
    pub IsLeader: u32,
    pub IsALoaner: u32,
    pub IsLocked: u32,
    pub IsInRecoilState: u32,
    pub IsTethered: u32,
    pub IsOwnedByPlayer: u32,
    pub IsDiscoveredByPlayer: u32,
    pub IsDiscoveredByComputer: u32,
    pub IsALemon: u32,
    pub IsSecondShot: u32,
    pub ArchiveTarget_FootClass: u16,
    pub House_FootClass: *mut HouseClass,
    pub Cloak_FootClass: CloakType,
    pub CloakingDevice_FootClass: StageClass,
    pub TarCom_FootClass: u16,
    pub SuspendedTarCom_FootClass: u16,
    pub PrimaryFacing_FootClass: FacingClass,
    pub Arm_FootClass: u8,
    pub Ammo_FootClass: i32,
    pub Lines_FootClass: [[i32; 5]; 3],
    pub LineCount_FootClass: i32,
    pub LineFrame_FootClass: i32,
    pub LineMaxFrames_FootClass: i32,
    pub PurchasePrice_FootClass: i32,
    pub IsDiscoveredByPlayerMask_FootClass: u32,
    pub SpiedBy_FootClass: u32,
    pub CargoQuantity_FootClass: u8,
    pub FlashCount: u32,
    pub IsBlushing: u32,
    pub FlashCountPerPlayer_FootClass: [u32; 20],
    pub Bits_IsZoneCheat: u32,
    pub Speed: u8,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub Team: *mut TeamClass,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    pub PathDelay: TCountDownTimerClass,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: TCountDownTimerClass,
    pub HeadToCoord: u32,
    pub SaveLoadPadding_FootClass: [u8; 16],
    pub Class: *const UnitTypeClass,
    pub SimLeptonX: i16,
    pub SimLeptonY: i16,
    pub Tiberium: u8,
    pub Bits_IsHarvesting: u32,
    pub SpeedAccum: u8,
    pub TrackNumber: c_char,
    pub TrackIndex: c_char,
}
impl DriveClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }
}

impl DriveClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached =
            (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }
}

impl DriveClass {
    #[inline]
    pub fn get_IsUseless(&self) -> u32 {
        (((self.Bits_IsUseless >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits_IsUseless =
            (self.Bits_IsUseless & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 9)) | (((value & 0x1u32) as u32) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 10)) | (((value & 0x1u32) as u32) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 11)) | (((value & 0x1u32) as u32) << 11);
    }

    #[inline]
    pub fn get_FlashCount(&self) -> u32 {
        (((self.Bits_FlashCount >> 0) & 0x7fu32) as u32)
    }

    #[inline]
    pub fn set_FlashCount(&mut self, value: u32) {
        self.Bits_FlashCount =
            (self.Bits_FlashCount & !((0x7fu32) << 0)) | (((value & 0x7fu32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsBlushing(&self) -> u32 {
        (((self.Bits_FlashCount >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlushing(&mut self, value: u32) {
        self.Bits_FlashCount =
            (self.Bits_FlashCount & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }
}

impl DriveClass {
    #[inline]
    pub fn get_IsZoneCheat(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsZoneCheat(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }
}

impl DriveClass {
    #[inline]
    pub fn get_IsHarvesting(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHarvesting(&mut self, value: u32) {
        self.Bits_IsHarvesting =
            (self.Bits_IsHarvesting & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsReturning(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsReturning(&mut self, value: u32) {
        self.Bits_IsHarvesting =
            (self.Bits_IsHarvesting & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsTurretLockedDown(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretLockedDown(&mut self, value: u32) {
        self.Bits_IsHarvesting =
            (self.Bits_IsHarvesting & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsOnShortTrack(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOnShortTrack(&mut self, value: u32) {
        self.Bits_IsHarvesting =
            (self.Bits_IsHarvesting & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }
}

impl Default for DriveClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DriveClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct TurretClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub ID: i32,
    pub Coord_ObjectClass: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub RTTI_ObjectClass: RTTIType,
    pub Id_ObjectClass: i32,
    pub ID_ObjectClass: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Coord_MissionClass: u32,
    pub IsActive_MissionClass: u32,
    pub IsRecentlyCreated_MissionClass: u32,
    pub RTTI_MissionClass: RTTIType,
    pub Id_MissionClass: i32,
    pub ID_MissionClass: i32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask_MissionClass: u16,
    pub IsAnimAttached: u32,
    pub Next_MissionClass: *mut ObjectClass,
    pub Trigger_MissionClass: CCPtr_TriggerClass_,
    pub Strength_MissionClass: i16,
    pub SaveLoadPadding_MissionClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LParam: i32,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub LParam_TechnoClass: i32,
    pub Bits_IsUseless: u32,
    pub ClassOf: *const TechnoTypeClass,
    pub Bits_IsTickedOff: u32,
    pub ArchiveTarget: u16,
    pub House: *mut HouseClass,
    pub Cloak: CloakType,
    pub CloakingDevice: StageClass,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub PrimaryFacing: FacingClass,
    pub Arm: u8,
    pub Ammo: i32,
    pub Lines: [[i32; 5]; 3],
    pub LineCount: i32,
    pub LineFrame: i32,
    pub LineMaxFrames: i32,
    pub PurchasePrice: i32,
    pub IsDiscoveredByPlayerMask: u32,
    pub SpiedBy: u32,
    pub CargoQuantity: u8,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 20],
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub LastMessage_FootClass: RadioMessageType,
    pub Radio_FootClass: *mut RadioClass,
    pub LParam_FootClass: i32,
    pub IsUseless: u32,
    pub ClassOf_FootClass: *const TechnoTypeClass,
    pub IsTickedOff: u32,
    pub IsCloakable: u32,
    pub IsLeader: u32,
    pub IsALoaner: u32,
    pub IsLocked: u32,
    pub IsInRecoilState: u32,
    pub IsTethered: u32,
    pub IsOwnedByPlayer: u32,
    pub IsDiscoveredByPlayer: u32,
    pub IsDiscoveredByComputer: u32,
    pub IsALemon: u32,
    pub IsSecondShot: u32,
    pub ArchiveTarget_FootClass: u16,
    pub House_FootClass: *mut HouseClass,
    pub Cloak_FootClass: CloakType,
    pub CloakingDevice_FootClass: StageClass,
    pub TarCom_FootClass: u16,
    pub SuspendedTarCom_FootClass: u16,
    pub PrimaryFacing_FootClass: FacingClass,
    pub Arm_FootClass: u8,
    pub Ammo_FootClass: i32,
    pub Lines_FootClass: [[i32; 5]; 3],
    pub LineCount_FootClass: i32,
    pub LineFrame_FootClass: i32,
    pub LineMaxFrames_FootClass: i32,
    pub PurchasePrice_FootClass: i32,
    pub IsDiscoveredByPlayerMask_FootClass: u32,
    pub SpiedBy_FootClass: u32,
    pub CargoQuantity_FootClass: u8,
    pub FlashCount: u32,
    pub IsBlushing: u32,
    pub FlashCountPerPlayer_FootClass: [u32; 20],
    pub Bits_IsZoneCheat: u32,
    pub Speed: u8,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub Team: *mut TeamClass,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    pub PathDelay: TCountDownTimerClass,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: TCountDownTimerClass,
    pub HeadToCoord: u32,
    pub SaveLoadPadding_FootClass: [u8; 16],
    pub Class: *const UnitTypeClass,
    pub SimLeptonX: i16,
    pub SimLeptonY: i16,
    pub Tiberium: u8,
    pub Bits_IsHarvesting: u32,
    pub SpeedAccum: u8,
    pub TrackNumber: c_char,
    pub TrackIndex: c_char,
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
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }
}

impl TurretClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached =
            (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }
}

impl TurretClass {
    #[inline]
    pub fn get_IsUseless(&self) -> u32 {
        (((self.Bits_IsUseless >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits_IsUseless =
            (self.Bits_IsUseless & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 9)) | (((value & 0x1u32) as u32) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 10)) | (((value & 0x1u32) as u32) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 11)) | (((value & 0x1u32) as u32) << 11);
    }

    #[inline]
    pub fn get_FlashCount(&self) -> u32 {
        (((self.Bits_FlashCount >> 0) & 0x7fu32) as u32)
    }

    #[inline]
    pub fn set_FlashCount(&mut self, value: u32) {
        self.Bits_FlashCount =
            (self.Bits_FlashCount & !((0x7fu32) << 0)) | (((value & 0x7fu32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsBlushing(&self) -> u32 {
        (((self.Bits_FlashCount >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlushing(&mut self, value: u32) {
        self.Bits_FlashCount =
            (self.Bits_FlashCount & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }
}

impl TurretClass {
    #[inline]
    pub fn get_IsZoneCheat(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsZoneCheat(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }
}

impl TurretClass {
    #[inline]
    pub fn get_IsHarvesting(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHarvesting(&mut self, value: u32) {
        self.Bits_IsHarvesting =
            (self.Bits_IsHarvesting & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsReturning(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsReturning(&mut self, value: u32) {
        self.Bits_IsHarvesting =
            (self.Bits_IsHarvesting & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsTurretLockedDown(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretLockedDown(&mut self, value: u32) {
        self.Bits_IsHarvesting =
            (self.Bits_IsHarvesting & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsOnShortTrack(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOnShortTrack(&mut self, value: u32) {
        self.Bits_IsHarvesting =
            (self.Bits_IsHarvesting & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TarComClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub ID: i32,
    pub Coord_ObjectClass: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub RTTI_ObjectClass: RTTIType,
    pub Id_ObjectClass: i32,
    pub ID_ObjectClass: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Coord_MissionClass: u32,
    pub IsActive_MissionClass: u32,
    pub IsRecentlyCreated_MissionClass: u32,
    pub RTTI_MissionClass: RTTIType,
    pub Id_MissionClass: i32,
    pub ID_MissionClass: i32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask_MissionClass: u16,
    pub IsAnimAttached: u32,
    pub Next_MissionClass: *mut ObjectClass,
    pub Trigger_MissionClass: CCPtr_TriggerClass_,
    pub Strength_MissionClass: i16,
    pub SaveLoadPadding_MissionClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LParam: i32,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub LParam_TechnoClass: i32,
    pub Bits_IsUseless: u32,
    pub ClassOf: *const TechnoTypeClass,
    pub Bits_IsTickedOff: u32,
    pub ArchiveTarget: u16,
    pub House: *mut HouseClass,
    pub Cloak: CloakType,
    pub CloakingDevice: StageClass,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub PrimaryFacing: FacingClass,
    pub Arm: u8,
    pub Ammo: i32,
    pub Lines: [[i32; 5]; 3],
    pub LineCount: i32,
    pub LineFrame: i32,
    pub LineMaxFrames: i32,
    pub PurchasePrice: i32,
    pub IsDiscoveredByPlayerMask: u32,
    pub SpiedBy: u32,
    pub CargoQuantity: u8,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 20],
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub LastMessage_FootClass: RadioMessageType,
    pub Radio_FootClass: *mut RadioClass,
    pub LParam_FootClass: i32,
    pub IsUseless: u32,
    pub ClassOf_FootClass: *const TechnoTypeClass,
    pub IsTickedOff: u32,
    pub IsCloakable: u32,
    pub IsLeader: u32,
    pub IsALoaner: u32,
    pub IsLocked: u32,
    pub IsInRecoilState: u32,
    pub IsTethered: u32,
    pub IsOwnedByPlayer: u32,
    pub IsDiscoveredByPlayer: u32,
    pub IsDiscoveredByComputer: u32,
    pub IsALemon: u32,
    pub IsSecondShot: u32,
    pub ArchiveTarget_FootClass: u16,
    pub House_FootClass: *mut HouseClass,
    pub Cloak_FootClass: CloakType,
    pub CloakingDevice_FootClass: StageClass,
    pub TarCom_FootClass: u16,
    pub SuspendedTarCom_FootClass: u16,
    pub PrimaryFacing_FootClass: FacingClass,
    pub Arm_FootClass: u8,
    pub Ammo_FootClass: i32,
    pub Lines_FootClass: [[i32; 5]; 3],
    pub LineCount_FootClass: i32,
    pub LineFrame_FootClass: i32,
    pub LineMaxFrames_FootClass: i32,
    pub PurchasePrice_FootClass: i32,
    pub IsDiscoveredByPlayerMask_FootClass: u32,
    pub SpiedBy_FootClass: u32,
    pub CargoQuantity_FootClass: u8,
    pub FlashCount: u32,
    pub IsBlushing: u32,
    pub FlashCountPerPlayer_FootClass: [u32; 20],
    pub Bits_IsZoneCheat: u32,
    pub Speed: u8,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub Team: *mut TeamClass,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    pub PathDelay: TCountDownTimerClass,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: TCountDownTimerClass,
    pub HeadToCoord: u32,
    pub SaveLoadPadding_FootClass: [u8; 16],
    pub Class: *const UnitTypeClass,
    pub SimLeptonX: i16,
    pub SimLeptonY: i16,
    pub Tiberium: u8,
    pub Bits_IsHarvesting: u32,
    pub SpeedAccum: u8,
    pub TrackNumber: c_char,
    pub TrackIndex: c_char,
    pub Reload: TCountDownTimerClass,
    pub SecondaryFacing: FacingClass,
}
impl TarComClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }
}

impl TarComClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached =
            (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }
}

impl TarComClass {
    #[inline]
    pub fn get_IsUseless(&self) -> u32 {
        (((self.Bits_IsUseless >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits_IsUseless =
            (self.Bits_IsUseless & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 9)) | (((value & 0x1u32) as u32) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 10)) | (((value & 0x1u32) as u32) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 11)) | (((value & 0x1u32) as u32) << 11);
    }

    #[inline]
    pub fn get_FlashCount(&self) -> u32 {
        (((self.Bits_FlashCount >> 0) & 0x7fu32) as u32)
    }

    #[inline]
    pub fn set_FlashCount(&mut self, value: u32) {
        self.Bits_FlashCount =
            (self.Bits_FlashCount & !((0x7fu32) << 0)) | (((value & 0x7fu32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsBlushing(&self) -> u32 {
        (((self.Bits_FlashCount >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlushing(&mut self, value: u32) {
        self.Bits_FlashCount =
            (self.Bits_FlashCount & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }
}

impl TarComClass {
    #[inline]
    pub fn get_IsZoneCheat(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsZoneCheat(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }
}

impl TarComClass {
    #[inline]
    pub fn get_IsHarvesting(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHarvesting(&mut self, value: u32) {
        self.Bits_IsHarvesting =
            (self.Bits_IsHarvesting & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsReturning(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsReturning(&mut self, value: u32) {
        self.Bits_IsHarvesting =
            (self.Bits_IsHarvesting & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsTurretLockedDown(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretLockedDown(&mut self, value: u32) {
        self.Bits_IsHarvesting =
            (self.Bits_IsHarvesting & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsOnShortTrack(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOnShortTrack(&mut self, value: u32) {
        self.Bits_IsHarvesting =
            (self.Bits_IsHarvesting & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }
}

#[repr(C)]
#[derive(Clone)]
pub struct UnitClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub ID: i32,
    pub Coord_ObjectClass: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub RTTI_ObjectClass: RTTIType,
    pub Id_ObjectClass: i32,
    pub ID_ObjectClass: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Coord_MissionClass: u32,
    pub IsActive_MissionClass: u32,
    pub IsRecentlyCreated_MissionClass: u32,
    pub RTTI_MissionClass: RTTIType,
    pub Id_MissionClass: i32,
    pub ID_MissionClass: i32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask_MissionClass: u16,
    pub IsAnimAttached: u32,
    pub Next_MissionClass: *mut ObjectClass,
    pub Trigger_MissionClass: CCPtr_TriggerClass_,
    pub Strength_MissionClass: i16,
    pub SaveLoadPadding_MissionClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LParam: i32,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub LParam_TechnoClass: i32,
    pub Bits_IsUseless: u32,
    pub ClassOf: *const TechnoTypeClass,
    pub Bits_IsTickedOff: u32,
    pub ArchiveTarget: u16,
    pub House: *mut HouseClass,
    pub Cloak: CloakType,
    pub CloakingDevice: StageClass,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub PrimaryFacing: FacingClass,
    pub Arm: u8,
    pub Ammo: i32,
    pub Lines: [[i32; 5]; 3],
    pub LineCount: i32,
    pub LineFrame: i32,
    pub LineMaxFrames: i32,
    pub PurchasePrice: i32,
    pub IsDiscoveredByPlayerMask: u32,
    pub SpiedBy: u32,
    pub CargoQuantity: u8,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 20],
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub LastMessage_FootClass: RadioMessageType,
    pub Radio_FootClass: *mut RadioClass,
    pub LParam_FootClass: i32,
    pub IsUseless: u32,
    pub ClassOf_FootClass: *const TechnoTypeClass,
    pub IsTickedOff: u32,
    pub IsCloakable: u32,
    pub IsLeader: u32,
    pub IsALoaner: u32,
    pub IsLocked: u32,
    pub IsInRecoilState: u32,
    pub IsTethered: u32,
    pub IsOwnedByPlayer: u32,
    pub IsDiscoveredByPlayer: u32,
    pub IsDiscoveredByComputer: u32,
    pub IsALemon: u32,
    pub IsSecondShot: u32,
    pub ArchiveTarget_FootClass: u16,
    pub House_FootClass: *mut HouseClass,
    pub Cloak_FootClass: CloakType,
    pub CloakingDevice_FootClass: StageClass,
    pub TarCom_FootClass: u16,
    pub SuspendedTarCom_FootClass: u16,
    pub PrimaryFacing_FootClass: FacingClass,
    pub Arm_FootClass: u8,
    pub Ammo_FootClass: i32,
    pub Lines_FootClass: [[i32; 5]; 3],
    pub LineCount_FootClass: i32,
    pub LineFrame_FootClass: i32,
    pub LineMaxFrames_FootClass: i32,
    pub PurchasePrice_FootClass: i32,
    pub IsDiscoveredByPlayerMask_FootClass: u32,
    pub SpiedBy_FootClass: u32,
    pub CargoQuantity_FootClass: u8,
    pub FlashCount: u32,
    pub IsBlushing: u32,
    pub FlashCountPerPlayer_FootClass: [u32; 20],
    pub Bits_IsZoneCheat: u32,
    pub Speed: u8,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub Team: *mut TeamClass,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    pub PathDelay: TCountDownTimerClass,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: TCountDownTimerClass,
    pub HeadToCoord: u32,
    pub SaveLoadPadding_FootClass: [u8; 16],
    pub Class: *const UnitTypeClass,
    pub SimLeptonX: i16,
    pub SimLeptonY: i16,
    pub Tiberium: u8,
    pub Bits_IsHarvesting: u32,
    pub SpeedAccum: u8,
    pub TrackNumber: c_char,
    pub TrackIndex: c_char,
    pub Reload: TCountDownTimerClass,
    pub SecondaryFacing: FacingClass,
    pub Flagged: HousesType,
    pub HarvestTimer: TCountDownTimerClass,
    pub TiberiumUnloadRefinery: *mut BuildingClass,
    pub SaveLoadPadding_UnitClass: [u8; 28],
}
impl UnitClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }
}

impl UnitClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached =
            (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }
}

impl UnitClass {
    #[inline]
    pub fn get_IsUseless(&self) -> u32 {
        (((self.Bits_IsUseless >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits_IsUseless =
            (self.Bits_IsUseless & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 9)) | (((value & 0x1u32) as u32) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 10)) | (((value & 0x1u32) as u32) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 11)) | (((value & 0x1u32) as u32) << 11);
    }

    #[inline]
    pub fn get_FlashCount(&self) -> u32 {
        (((self.Bits_FlashCount >> 0) & 0x7fu32) as u32)
    }

    #[inline]
    pub fn set_FlashCount(&mut self, value: u32) {
        self.Bits_FlashCount =
            (self.Bits_FlashCount & !((0x7fu32) << 0)) | (((value & 0x7fu32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsBlushing(&self) -> u32 {
        (((self.Bits_FlashCount >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlushing(&mut self, value: u32) {
        self.Bits_FlashCount =
            (self.Bits_FlashCount & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }
}

impl UnitClass {
    #[inline]
    pub fn get_IsZoneCheat(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsZoneCheat(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }
}

impl UnitClass {
    #[inline]
    pub fn get_IsHarvesting(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHarvesting(&mut self, value: u32) {
        self.Bits_IsHarvesting =
            (self.Bits_IsHarvesting & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsReturning(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsReturning(&mut self, value: u32) {
        self.Bits_IsHarvesting =
            (self.Bits_IsHarvesting & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsTurretLockedDown(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretLockedDown(&mut self, value: u32) {
        self.Bits_IsHarvesting =
            (self.Bits_IsHarvesting & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsOnShortTrack(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOnShortTrack(&mut self, value: u32) {
        self.Bits_IsHarvesting =
            (self.Bits_IsHarvesting & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }
}

impl UnitClass {
    pub unsafe fn operator_eq(this: *const Self, mut type_: UnitType) -> bool {
        return ((!((*this).Class).is_null())
            && (((*(*this).Class).Type as i32) == (type_ as i32)));
    }
    pub unsafe fn Nearby_Location(
        this: *mut Self,
        mut techno: *mut TechnoClass,
        mut index: i32,
    ) -> i16 {
        return ((0) as i16);
    }
    pub unsafe fn Force_Track(this: *mut Self, mut track: i32, mut coord: u32) {}
    pub unsafe fn Set_Speed(this: *mut Self, mut speed: i32) {}
}
#[repr(C)]
#[derive(Clone)]
pub struct InfantryClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub ID: i32,
    pub Coord_ObjectClass: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub RTTI_ObjectClass: RTTIType,
    pub Id_ObjectClass: i32,
    pub ID_ObjectClass: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Coord_MissionClass: u32,
    pub IsActive_MissionClass: u32,
    pub IsRecentlyCreated_MissionClass: u32,
    pub RTTI_MissionClass: RTTIType,
    pub Id_MissionClass: i32,
    pub ID_MissionClass: i32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask_MissionClass: u16,
    pub IsAnimAttached: u32,
    pub Next_MissionClass: *mut ObjectClass,
    pub Trigger_MissionClass: CCPtr_TriggerClass_,
    pub Strength_MissionClass: i16,
    pub SaveLoadPadding_MissionClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LParam: i32,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub LParam_TechnoClass: i32,
    pub Bits_IsUseless: u32,
    pub ClassOf: *const TechnoTypeClass,
    pub Bits_IsTickedOff: u32,
    pub ArchiveTarget: u16,
    pub House: *mut HouseClass,
    pub Cloak: CloakType,
    pub CloakingDevice: StageClass,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub PrimaryFacing: FacingClass,
    pub Arm: u8,
    pub Ammo: i32,
    pub Lines: [[i32; 5]; 3],
    pub LineCount: i32,
    pub LineFrame: i32,
    pub LineMaxFrames: i32,
    pub PurchasePrice: i32,
    pub IsDiscoveredByPlayerMask: u32,
    pub SpiedBy: u32,
    pub CargoQuantity: u8,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 20],
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub LastMessage_FootClass: RadioMessageType,
    pub Radio_FootClass: *mut RadioClass,
    pub LParam_FootClass: i32,
    pub IsUseless: u32,
    pub ClassOf_FootClass: *const TechnoTypeClass,
    pub IsTickedOff: u32,
    pub IsCloakable: u32,
    pub IsLeader: u32,
    pub IsALoaner: u32,
    pub IsLocked: u32,
    pub IsInRecoilState: u32,
    pub IsTethered: u32,
    pub IsOwnedByPlayer: u32,
    pub IsDiscoveredByPlayer: u32,
    pub IsDiscoveredByComputer: u32,
    pub IsALemon: u32,
    pub IsSecondShot: u32,
    pub ArchiveTarget_FootClass: u16,
    pub House_FootClass: *mut HouseClass,
    pub Cloak_FootClass: CloakType,
    pub CloakingDevice_FootClass: StageClass,
    pub TarCom_FootClass: u16,
    pub SuspendedTarCom_FootClass: u16,
    pub PrimaryFacing_FootClass: FacingClass,
    pub Arm_FootClass: u8,
    pub Ammo_FootClass: i32,
    pub Lines_FootClass: [[i32; 5]; 3],
    pub LineCount_FootClass: i32,
    pub LineFrame_FootClass: i32,
    pub LineMaxFrames_FootClass: i32,
    pub PurchasePrice_FootClass: i32,
    pub IsDiscoveredByPlayerMask_FootClass: u32,
    pub SpiedBy_FootClass: u32,
    pub CargoQuantity_FootClass: u8,
    pub FlashCount: u32,
    pub IsBlushing: u32,
    pub FlashCountPerPlayer_FootClass: [u32; 20],
    pub Bits_IsZoneCheat: u32,
    pub Speed: u8,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub Team: *mut TeamClass,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    pub PathDelay: TCountDownTimerClass,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: TCountDownTimerClass,
    pub HeadToCoord: u32,
    pub SaveLoadPadding_FootClass: [u8; 16],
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
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }
}

impl InfantryClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached =
            (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }
}

impl InfantryClass {
    #[inline]
    pub fn get_IsUseless(&self) -> u32 {
        (((self.Bits_IsUseless >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits_IsUseless =
            (self.Bits_IsUseless & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 9)) | (((value & 0x1u32) as u32) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 10)) | (((value & 0x1u32) as u32) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 11)) | (((value & 0x1u32) as u32) << 11);
    }

    #[inline]
    pub fn get_FlashCount(&self) -> u32 {
        (((self.Bits_FlashCount >> 0) & 0x7fu32) as u32)
    }

    #[inline]
    pub fn set_FlashCount(&mut self, value: u32) {
        self.Bits_FlashCount =
            (self.Bits_FlashCount & !((0x7fu32) << 0)) | (((value & 0x7fu32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsBlushing(&self) -> u32 {
        (((self.Bits_FlashCount >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlushing(&mut self, value: u32) {
        self.Bits_FlashCount =
            (self.Bits_FlashCount & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }
}

impl InfantryClass {
    #[inline]
    pub fn get_IsZoneCheat(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsZoneCheat(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }
}

impl InfantryClass {
    #[inline]
    pub fn get_IsTechnician(&self) -> u32 {
        (((self.Bits_IsTechnician >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTechnician(&mut self, value: u32) {
        self.Bits_IsTechnician =
            (self.Bits_IsTechnician & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsStoked(&self) -> u32 {
        (((self.Bits_IsTechnician >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStoked(&mut self, value: u32) {
        self.Bits_IsTechnician =
            (self.Bits_IsTechnician & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsProne(&self) -> u32 {
        (((self.Bits_IsTechnician >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsProne(&mut self, value: u32) {
        self.Bits_IsTechnician =
            (self.Bits_IsTechnician & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsBoxing(&self) -> u32 {
        (((self.Bits_IsTechnician >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBoxing(&mut self, value: u32) {
        self.Bits_IsTechnician =
            (self.Bits_IsTechnician & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }
}

impl InfantryClass {
    pub unsafe fn operator_eq(this: *const Self, mut type_: InfantryType) -> bool {
        return ((!((*this).Class).is_null())
            && (((*(*this).Class).Type as i32) == (type_ as i32)));
    }
    pub unsafe fn operator_ne(this: *const Self, mut type_: InfantryType) -> bool {
        return (!(unsafe {
            InfantryClass::operator_eq(&raw const (*(this as *const InfantryClass)), type_)
        }));
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct AircraftClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub ID: i32,
    pub Coord_ObjectClass: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub RTTI_ObjectClass: RTTIType,
    pub Id_ObjectClass: i32,
    pub ID_ObjectClass: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Coord_MissionClass: u32,
    pub IsActive_MissionClass: u32,
    pub IsRecentlyCreated_MissionClass: u32,
    pub RTTI_MissionClass: RTTIType,
    pub Id_MissionClass: i32,
    pub ID_MissionClass: i32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask_MissionClass: u16,
    pub IsAnimAttached: u32,
    pub Next_MissionClass: *mut ObjectClass,
    pub Trigger_MissionClass: CCPtr_TriggerClass_,
    pub Strength_MissionClass: i16,
    pub SaveLoadPadding_MissionClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LParam: i32,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub LParam_TechnoClass: i32,
    pub Bits_IsUseless: u32,
    pub ClassOf: *const TechnoTypeClass,
    pub Bits_IsTickedOff: u32,
    pub ArchiveTarget: u16,
    pub House: *mut HouseClass,
    pub Cloak: CloakType,
    pub CloakingDevice: StageClass,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub PrimaryFacing: FacingClass,
    pub Arm: u8,
    pub Ammo: i32,
    pub Lines: [[i32; 5]; 3],
    pub LineCount: i32,
    pub LineFrame: i32,
    pub LineMaxFrames: i32,
    pub PurchasePrice: i32,
    pub IsDiscoveredByPlayerMask: u32,
    pub SpiedBy: u32,
    pub CargoQuantity: u8,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 20],
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub LastMessage_FootClass: RadioMessageType,
    pub Radio_FootClass: *mut RadioClass,
    pub LParam_FootClass: i32,
    pub IsUseless: u32,
    pub ClassOf_FootClass: *const TechnoTypeClass,
    pub IsTickedOff: u32,
    pub IsCloakable: u32,
    pub IsLeader: u32,
    pub IsALoaner: u32,
    pub IsLocked: u32,
    pub IsInRecoilState: u32,
    pub IsTethered: u32,
    pub IsOwnedByPlayer: u32,
    pub IsDiscoveredByPlayer: u32,
    pub IsDiscoveredByComputer: u32,
    pub IsALemon: u32,
    pub IsSecondShot: u32,
    pub ArchiveTarget_FootClass: u16,
    pub House_FootClass: *mut HouseClass,
    pub Cloak_FootClass: CloakType,
    pub CloakingDevice_FootClass: StageClass,
    pub TarCom_FootClass: u16,
    pub SuspendedTarCom_FootClass: u16,
    pub PrimaryFacing_FootClass: FacingClass,
    pub Arm_FootClass: u8,
    pub Ammo_FootClass: i32,
    pub Lines_FootClass: [[i32; 5]; 3],
    pub LineCount_FootClass: i32,
    pub LineFrame_FootClass: i32,
    pub LineMaxFrames_FootClass: i32,
    pub PurchasePrice_FootClass: i32,
    pub IsDiscoveredByPlayerMask_FootClass: u32,
    pub SpiedBy_FootClass: u32,
    pub CargoQuantity_FootClass: u8,
    pub FlashCount: u32,
    pub IsBlushing: u32,
    pub FlashCountPerPlayer_FootClass: [u32; 20],
    pub Bits_IsZoneCheat: u32,
    pub Speed: u8,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub Team: *mut TeamClass,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    pub PathDelay: TCountDownTimerClass,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: TCountDownTimerClass,
    pub HeadToCoord: u32,
    pub SaveLoadPadding_FootClass: [u8; 16],
    pub Class: *const AircraftTypeClass,
    pub SecondaryFacing: FacingClass,
    pub Bits_IsLanding: u32,
    pub Jitter: u8,
    pub Altitude: i32,
    pub Height: i32,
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
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }
}

impl AircraftClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached =
            (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }
}

impl AircraftClass {
    #[inline]
    pub fn get_IsUseless(&self) -> u32 {
        (((self.Bits_IsUseless >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits_IsUseless =
            (self.Bits_IsUseless & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 9)) | (((value & 0x1u32) as u32) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 10)) | (((value & 0x1u32) as u32) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 11)) | (((value & 0x1u32) as u32) << 11);
    }

    #[inline]
    pub fn get_FlashCount(&self) -> u32 {
        (((self.Bits_FlashCount >> 0) & 0x7fu32) as u32)
    }

    #[inline]
    pub fn set_FlashCount(&mut self, value: u32) {
        self.Bits_FlashCount =
            (self.Bits_FlashCount & !((0x7fu32) << 0)) | (((value & 0x7fu32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsBlushing(&self) -> u32 {
        (((self.Bits_FlashCount >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlushing(&mut self, value: u32) {
        self.Bits_FlashCount =
            (self.Bits_FlashCount & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }
}

impl AircraftClass {
    #[inline]
    pub fn get_IsZoneCheat(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsZoneCheat(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }
}

impl AircraftClass {
    #[inline]
    pub fn get_IsLanding(&self) -> u32 {
        (((self.Bits_IsLanding >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLanding(&mut self, value: u32) {
        self.Bits_IsLanding =
            (self.Bits_IsLanding & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsTakingOff(&self) -> u32 {
        (((self.Bits_IsLanding >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTakingOff(&mut self, value: u32) {
        self.Bits_IsLanding =
            (self.Bits_IsLanding & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsHoming(&self) -> u32 {
        (((self.Bits_IsLanding >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHoming(&mut self, value: u32) {
        self.Bits_IsLanding =
            (self.Bits_IsLanding & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsHovering(&self) -> u32 {
        (((self.Bits_IsLanding >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHovering(&mut self, value: u32) {
        self.Bits_IsLanding =
            (self.Bits_IsLanding & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }
}

impl AircraftClass {
    pub unsafe fn operator_eq(this: *const Self, mut type_: AircraftType) -> bool {
        return ((!((*this).Class).is_null())
            && (((*(*this).Class).Type as i32) == (type_ as i32)));
    }
    pub unsafe fn Pose_Dir(this: *const Self) -> DirType {
        return (DirType_DIR_N);
    }
    pub unsafe fn In_Which_Layer(this: *const Self) -> LayerType {
        return (LayerType_LAYER_GROUND);
    }
    pub unsafe fn Nearby_Location(this: *mut Self, mut techno: *mut TechnoClass) -> u32 {
        return ((*this).Coord);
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
    pub ID: i32,
    pub Coord_ObjectClass: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub RTTI_ObjectClass: RTTIType,
    pub Id_ObjectClass: i32,
    pub ID_ObjectClass: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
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
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }
}

impl AnimClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached =
            (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }
}

impl AnimClass {
    #[inline]
    pub fn get_IsToDelete(&self) -> u32 {
        (((self.Bits_IsToDelete >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDelete(&mut self, value: u32) {
        self.Bits_IsToDelete =
            (self.Bits_IsToDelete & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsBrandNew(&self) -> u32 {
        (((self.Bits_IsToDelete >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBrandNew(&mut self, value: u32) {
        self.Bits_IsToDelete =
            (self.Bits_IsToDelete & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsAlternate(&self) -> u32 {
        (((self.Bits_IsToDelete >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAlternate(&mut self, value: u32) {
        self.Bits_IsToDelete =
            (self.Bits_IsToDelete & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsInvisible(&self) -> u32 {
        (((self.Bits_IsToDelete >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInvisible(&mut self, value: u32) {
        self.Bits_IsToDelete =
            (self.Bits_IsToDelete & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }
}

impl AnimClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Object).write(std::ptr::null_mut());
        (&raw mut (*this).SortTarget).write(0_u16);
        (&raw mut (*this).OwnerHouse).write((0 as c_char));
        (&raw mut (*this).Loops).write((0 as c_char));
        (*this).set_IsToDelete(0_u32);
        (*this).set_IsBrandNew(0_u32);
        (*this).set_IsAlternate(0_u32);
        (*this).set_IsInvisible(0_u32);
        (&raw mut (*this).VisibleFlags).write(0_u32);
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Delay).write(0_u8);
        (&raw mut (*this).Accum).write(0_u8);
        (&raw mut (*this).VirtualAnim).write(std::ptr::null_mut());
        (&raw mut (*this).KillTime).write(0_u64);
        (&raw mut (*this).SaveLoadPadding_AnimClass).write([0_u8; 24]);
        (*this).RTTI = RTTIType_RTTI_ANIM;
    }
    pub unsafe fn Attach_To(this: *mut Self, mut techno: *mut TechnoClass) {}
    pub unsafe fn Fetch_Stage(this: *const Self) -> i32 {
        return (0);
    }
    pub unsafe fn Set_Stage(this: *mut Self, mut stage: i32) {}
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
    pub ID: i32,
    pub Coord_ObjectClass: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub RTTI_ObjectClass: RTTIType,
    pub Id_ObjectClass: i32,
    pub ID_ObjectClass: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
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
    pub Riser: i8,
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
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }
}

impl BulletClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached =
            (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }
}

impl BulletClass {
    #[inline]
    pub fn get_IsInaccurate(&self) -> u32 {
        (((self.Bits_IsInaccurate >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInaccurate(&mut self, value: u32) {
        self.Bits_IsInaccurate =
            (self.Bits_IsInaccurate & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsToAnimate(&self) -> u32 {
        (((self.Bits_IsInaccurate >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToAnimate(&mut self, value: u32) {
        self.Bits_IsInaccurate =
            (self.Bits_IsInaccurate & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsLocked >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsLocked =
            (self.Bits_IsLocked & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }
}

impl BulletClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Payback).write(std::ptr::null_mut());

        (*this).set_IsInaccurate(0_u32);
        (*this).set_IsToAnimate(0_u32);
        (&raw mut (*this).Altitude).write(0_i32);
        (&raw mut (*this).Riser).write(0_i8);
        (&raw mut (*this).TarCom).write(0_u16);
        (*this).set_IsLocked(0_u32);
        (&raw mut (*this).SaveLoadPadding_BulletClass).write([0_u8; 32]);
        (*this).RTTI = RTTIType_RTTI_BULLET;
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
pub type anon_49 = u32;
pub const anon_49_STEP_COUNT: anon_49 = 54;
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
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsSuspended(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSuspended(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsDifferent(&self) -> u32 {
        (((self.Bits_IsActive >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDifferent(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsBlocked(&self) -> u32 {
        (((self.Bits_IsActive >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlocked(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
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
        (*this).set_IsBlocked((set as u32));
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
    pub ID: i32,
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
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }
}

impl TeamClass {
    #[inline]
    pub fn get_IsForcedActive(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsForcedActive(&mut self, value: u32) {
        self.Bits_IsForcedActive =
            (self.Bits_IsForcedActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsHasBeen(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHasBeen(&mut self, value: u32) {
        self.Bits_IsForcedActive =
            (self.Bits_IsForcedActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsFullStrength(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFullStrength(&mut self, value: u32) {
        self.Bits_IsForcedActive =
            (self.Bits_IsForcedActive & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsUnderStrength(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnderStrength(&mut self, value: u32) {
        self.Bits_IsForcedActive =
            (self.Bits_IsForcedActive & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsReforming(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsReforming(&mut self, value: u32) {
        self.Bits_IsForcedActive =
            (self.Bits_IsForcedActive & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsLagging(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLagging(&mut self, value: u32) {
        self.Bits_IsForcedActive =
            (self.Bits_IsForcedActive & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsAltered(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAltered(&mut self, value: u32) {
        self.Bits_IsForcedActive =
            (self.Bits_IsForcedActive & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsMoving(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMoving(&mut self, value: u32) {
        self.Bits_IsForcedActive =
            (self.Bits_IsForcedActive & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsNextMission(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNextMission(&mut self, value: u32) {
        self.Bits_IsForcedActive =
            (self.Bits_IsForcedActive & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }

    #[inline]
    pub fn get_Suspended(&self) -> u32 {
        (((self.Bits_IsForcedActive >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_Suspended(&mut self, value: u32) {
        self.Bits_IsForcedActive =
            (self.Bits_IsForcedActive & !((0x1u32) << 9)) | (((value & 0x1u32) as u32) << 9);
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerTypeClass {
    pub IniName: *const c_char,
}
impl Default for TriggerTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerClass {
    pub House: HousesType,
    pub Event: EventType,
    pub Action: c_char,
    pub Name: [c_char; 20],
    pub AttachCount: i32,
    pub Class: CCPtr_TriggerTypeClass_,
}
impl TriggerClass {
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (!((this).is_null()));
    }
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
#[derive(Copy, Clone)]
pub struct OverlayClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub ID: i32,
    pub Coord_ObjectClass: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub RTTI_ObjectClass: RTTIType,
    pub Id_ObjectClass: i32,
    pub ID_ObjectClass: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub House: HousesType,
}
impl OverlayClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }
}

impl OverlayClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached =
            (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }
}

impl OverlayClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut type_: OverlayType,
        mut cell: i16,
        mut house: HousesType,
    ) {
        (&raw mut (*this).House).write(house);
        (*this).RTTI = RTTIType_RTTI_OVERLAY;
    }
}
impl Default for OverlayClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SmudgeClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub ID: i32,
    pub Coord_ObjectClass: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub RTTI_ObjectClass: RTTIType,
    pub Id_ObjectClass: i32,
    pub ID_ObjectClass: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
}
impl SmudgeClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }
}

impl SmudgeClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached =
            (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }
}

impl SmudgeClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: SmudgeType) {}
    pub unsafe fn construct_2(this: *mut Self, mut type_: SmudgeType, mut coord: u32) {}
    pub unsafe fn construct_3(
        this: *mut Self,
        mut type_: SmudgeType,
        mut coord: u32,
        mut house: HousesType,
    ) {
    }
    pub unsafe fn Disown(this: *mut Self, mut cell: i16) {}
}
impl Default for SmudgeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct VesselClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub ID: i32,
    pub Coord_ObjectClass: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub RTTI_ObjectClass: RTTIType,
    pub Id_ObjectClass: i32,
    pub ID_ObjectClass: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Coord_MissionClass: u32,
    pub IsActive_MissionClass: u32,
    pub IsRecentlyCreated_MissionClass: u32,
    pub RTTI_MissionClass: RTTIType,
    pub Id_MissionClass: i32,
    pub ID_MissionClass: i32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask_MissionClass: u16,
    pub IsAnimAttached: u32,
    pub Next_MissionClass: *mut ObjectClass,
    pub Trigger_MissionClass: CCPtr_TriggerClass_,
    pub Strength_MissionClass: i16,
    pub SaveLoadPadding_MissionClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LParam: i32,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub LParam_TechnoClass: i32,
    pub Bits_IsUseless: u32,
    pub ClassOf: *const TechnoTypeClass,
    pub Bits_IsTickedOff: u32,
    pub ArchiveTarget: u16,
    pub House: *mut HouseClass,
    pub Cloak: CloakType,
    pub CloakingDevice: StageClass,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub PrimaryFacing: FacingClass,
    pub Arm: u8,
    pub Ammo: i32,
    pub Lines: [[i32; 5]; 3],
    pub LineCount: i32,
    pub LineFrame: i32,
    pub LineMaxFrames: i32,
    pub PurchasePrice: i32,
    pub IsDiscoveredByPlayerMask: u32,
    pub SpiedBy: u32,
    pub CargoQuantity: u8,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 20],
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub LastMessage_FootClass: RadioMessageType,
    pub Radio_FootClass: *mut RadioClass,
    pub LParam_FootClass: i32,
    pub IsUseless: u32,
    pub ClassOf_FootClass: *const TechnoTypeClass,
    pub IsTickedOff: u32,
    pub IsCloakable: u32,
    pub IsLeader: u32,
    pub IsALoaner: u32,
    pub IsLocked: u32,
    pub IsInRecoilState: u32,
    pub IsTethered: u32,
    pub IsOwnedByPlayer: u32,
    pub IsDiscoveredByPlayer: u32,
    pub IsDiscoveredByComputer: u32,
    pub IsALemon: u32,
    pub IsSecondShot: u32,
    pub ArchiveTarget_FootClass: u16,
    pub House_FootClass: *mut HouseClass,
    pub Cloak_FootClass: CloakType,
    pub CloakingDevice_FootClass: StageClass,
    pub TarCom_FootClass: u16,
    pub SuspendedTarCom_FootClass: u16,
    pub PrimaryFacing_FootClass: FacingClass,
    pub Arm_FootClass: u8,
    pub Ammo_FootClass: i32,
    pub Lines_FootClass: [[i32; 5]; 3],
    pub LineCount_FootClass: i32,
    pub LineFrame_FootClass: i32,
    pub LineMaxFrames_FootClass: i32,
    pub PurchasePrice_FootClass: i32,
    pub IsDiscoveredByPlayerMask_FootClass: u32,
    pub SpiedBy_FootClass: u32,
    pub CargoQuantity_FootClass: u8,
    pub FlashCount: u32,
    pub IsBlushing: u32,
    pub FlashCountPerPlayer_FootClass: [u32; 20],
    pub Bits_IsZoneCheat: u32,
    pub Speed: u8,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub Team: *mut TeamClass,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    pub PathDelay: TCountDownTimerClass,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: TCountDownTimerClass,
    pub HeadToCoord: u32,
    pub SaveLoadPadding_FootClass: [u8; 16],
    pub Class: *const VesselTypeClass,
    pub Bits_IsSelfRepairing: u32,
}
impl VesselClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }
}

impl VesselClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached =
            (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }
}

impl VesselClass {
    #[inline]
    pub fn get_IsUseless(&self) -> u32 {
        (((self.Bits_IsUseless >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits_IsUseless =
            (self.Bits_IsUseless & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 9)) | (((value & 0x1u32) as u32) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 10)) | (((value & 0x1u32) as u32) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 11)) | (((value & 0x1u32) as u32) << 11);
    }

    #[inline]
    pub fn get_FlashCount(&self) -> u32 {
        (((self.Bits_FlashCount >> 0) & 0x7fu32) as u32)
    }

    #[inline]
    pub fn set_FlashCount(&mut self, value: u32) {
        self.Bits_FlashCount =
            (self.Bits_FlashCount & !((0x7fu32) << 0)) | (((value & 0x7fu32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsBlushing(&self) -> u32 {
        (((self.Bits_FlashCount >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlushing(&mut self, value: u32) {
        self.Bits_FlashCount =
            (self.Bits_FlashCount & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }
}

impl VesselClass {
    #[inline]
    pub fn get_IsZoneCheat(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsZoneCheat(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits_IsZoneCheat >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits_IsZoneCheat =
            (self.Bits_IsZoneCheat & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }
}

impl VesselClass {
    #[inline]
    pub fn get_IsSelfRepairing(&self) -> u32 {
        (((self.Bits_IsSelfRepairing >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelfRepairing(&mut self, value: u32) {
        self.Bits_IsSelfRepairing =
            (self.Bits_IsSelfRepairing & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsToSelfRepair(&self) -> u32 {
        (((self.Bits_IsSelfRepairing >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToSelfRepair(&mut self, value: u32) {
        self.Bits_IsSelfRepairing =
            (self.Bits_IsSelfRepairing & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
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
#[derive(Copy, Clone)]
pub struct TargetClass {
    pub Target: u16,
}
impl TargetClass {
    pub unsafe fn construct_1(this: *mut Self, mut target: u16) {
        (&raw mut (*this).Target).write(target);
    }
    pub unsafe fn construct_2(this: *mut Self, mut techno: *mut TechnoClass) {
        (&raw mut (*this).Target).write(if !(techno).is_null() {
            (unsafe { ObjectClass::As_Target(&raw const (*(techno as *const ObjectClass))) })
        } else {
            (0_u16)
        });
    }
}
impl Default for TargetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TargetClass = std::mem::zeroed();

                __v
            }
        }
    }
}
pub type EventClass_EventType = u32;
pub const EventClass_EventType_PRIMARY: EventClass_EventType = 0;
pub const EventClass_EventType_ARCHIVE: EventClass_EventType = 1;
pub const EventClass_EventType_SELL: EventClass_EventType = 2;
pub const EventClass_EventType_ANIM_MOVE_FLASH: EventClass_EventType = 3;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EventClass {}
impl EventClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: i32, mut target: TargetClass) {}
    pub unsafe fn construct_2(
        this: *mut Self,
        mut type_: i32,
        mut a: TargetClass,
        mut b: TargetClass,
    ) {
    }
    pub unsafe fn construct_3(
        this: *mut Self,
        mut type_: i32,
        mut house: HousesType,
        mut coord: u32,
        mut flags: u32,
    ) {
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
pub struct MissionControlClass {}
impl MissionControlClass {
    pub unsafe fn Normal_Delay(this: *const Self) -> i32 {
        return (0);
    }
    pub unsafe fn AA_Delay(this: *const Self) -> i32 {
        return (0);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AbstractTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
    pub RTTI: RTTIType,
}
impl AbstractTypeClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).RTTI);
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
#[derive(Copy, Clone, Default)]
pub struct ObjectTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
    pub RTTI: RTTIType,
    pub Bits_IsCrushable: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
}
impl ObjectTypeClass {
    #[inline]
    pub fn get_IsCrushable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrushable(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsStealthy(&self) -> u32 {
        (((self.Bits_IsCrushable >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStealthy(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsSelectable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelectable(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsLegalTarget(&self) -> u32 {
        (((self.Bits_IsCrushable >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLegalTarget(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsInsignificant(&self) -> u32 {
        (((self.Bits_IsCrushable >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInsignificant(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsImmune(&self) -> u32 {
        (((self.Bits_IsCrushable >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsImmune(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsFlammable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlammable(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsSentient(&self) -> u32 {
        (((self.Bits_IsCrushable >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSentient(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TechnoTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
    pub RTTI: RTTIType,
    pub Bits_IsCrushable: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
    pub Bits_IsLeader: u32,
    pub SightRange: i32,
    pub Cost: i32,
    pub Scenario: u8,
    pub Level: u8,
    pub Pre: i32,
    pub Risk: i32,
    pub Reward: i32,
    pub MaxSpeed: MPHType,
    pub MaxAmmo: i32,
    pub Ownable: u16,
    pub CameoData: *const c_void,
    pub Primary: WeaponType,
    pub Secondary: WeaponType,
    pub Remap: RemapType,
    pub Bits_IsDoubleOwned: u32,
    pub MZone: MZoneType,
    pub MaxPassengers: i32,
    pub Prerequisite: i32,
    pub Speed: SpeedType,
    pub Rotation: i32,
    pub ROT: i32,
    pub PrimaryWeapon: *const WeaponTypeClass,
    pub SecondaryWeapon: *const WeaponTypeClass,
    pub Points: i32,
}
impl TechnoTypeClass {
    #[inline]
    pub fn get_IsCrushable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrushable(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsStealthy(&self) -> u32 {
        (((self.Bits_IsCrushable >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStealthy(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsSelectable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelectable(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsLegalTarget(&self) -> u32 {
        (((self.Bits_IsCrushable >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLegalTarget(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsInsignificant(&self) -> u32 {
        (((self.Bits_IsCrushable >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInsignificant(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsImmune(&self) -> u32 {
        (((self.Bits_IsCrushable >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsImmune(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsFlammable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlammable(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsSentient(&self) -> u32 {
        (((self.Bits_IsCrushable >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSentient(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }
}

impl TechnoTypeClass {
    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsLeader >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsScanner(&self) -> u32 {
        (((self.Bits_IsLeader >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScanner(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsNominal(&self) -> u32 {
        (((self.Bits_IsLeader >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNominal(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsTheater(&self) -> u32 {
        (((self.Bits_IsLeader >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTheater(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsTurretEquipped(&self) -> u32 {
        (((self.Bits_IsLeader >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretEquipped(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsTwoShooter(&self) -> u32 {
        (((self.Bits_IsLeader >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTwoShooter(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsRepairable(&self) -> u32 {
        (((self.Bits_IsLeader >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairable(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsBuildable(&self) -> u32 {
        (((self.Bits_IsLeader >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBuildable(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsCrew(&self) -> u32 {
        (((self.Bits_IsLeader >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrew(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }

    #[inline]
    pub fn get_IsTransporter(&self) -> u32 {
        (((self.Bits_IsLeader >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTransporter(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 9)) | (((value & 0x1u32) as u32) << 9);
    }

    #[inline]
    pub fn get_IsDoubleOwned(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDoubleOwned(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsInvisible(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInvisible(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsRemappable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRemappable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsSelfHealing(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelfHealing(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsExploding(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsExploding(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsJammer(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsJammer(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }
}

impl TechnoTypeClass {
    pub unsafe fn Who_Can_Build_Me_2(
        this: *const Self,
        mut must_have_frame: bool,
        mut must_have_power: bool,
        mut house: HousesType,
    ) -> bool {
        return (false);
    }
    pub unsafe fn Cost_Of(this: *const Self) -> i32 {
        return ((*this).Cost);
    }
    pub unsafe fn Is_Two_Shooter(this: *const Self) -> bool {
        return (((*this).get_IsTwoShooter()) != 0);
    }
    pub unsafe fn Raw_Cost(this: *const Self) -> i32 {
        return ((*this).Cost);
    }
    pub unsafe fn Repair_Cost(this: *const Self) -> i32 {
        return (0);
    }
    pub unsafe fn Repair_Step(this: *const Self) -> i32 {
        return (0);
    }
    pub unsafe fn Max_Pips(this: *const Self) -> i32 {
        return (0);
    }
    pub unsafe fn Get_Cameo_Data(this: *const Self) -> *const c_void {
        return ((*this).CameoData);
    }
    pub unsafe fn Legal_Placement_2(this: *const Self, mut cell: i16) -> i32 {
        return (0);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingTypeClass_AnimControlType {
    pub Start: i32,
    pub Count: i32,
    pub Rate: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
    pub RTTI: RTTIType,
    pub Bits_IsCrushable: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
    pub Bits_IsLeader: u32,
    pub SightRange: i32,
    pub Cost: i32,
    pub Scenario: u8,
    pub Level: u8,
    pub Pre: i32,
    pub Risk: i32,
    pub Reward: i32,
    pub MaxSpeed: MPHType,
    pub MaxAmmo: i32,
    pub Ownable: u16,
    pub CameoData: *const c_void,
    pub Primary: WeaponType,
    pub Secondary: WeaponType,
    pub Remap: RemapType,
    pub Bits_IsDoubleOwned: u32,
    pub MZone: MZoneType,
    pub MaxPassengers: i32,
    pub Prerequisite: i32,
    pub Speed: SpeedType,
    pub Rotation: i32,
    pub ROT: i32,
    pub PrimaryWeapon: *const WeaponTypeClass,
    pub SecondaryWeapon: *const WeaponTypeClass,
    pub Points: i32,
    pub Bits_IsBase: u32,
    pub ToBuild: RTTIType,
    pub ExitPoint: u32,
    pub ExitCoordinate: u32,
    pub FoundationFace: FacingType,
    pub Adjacent: i32,
    pub ExitList: *const i16,
    pub Type: StructType,
    pub CanEnter: u32,
    pub StartFace: DirType,
    pub Capacity: u32,
    pub Power: i32,
    pub Drain: i32,
    pub Size: BSizeType,
    pub Anims: [BuildingTypeClass_AnimControlType; 6],
    pub OccupyList: *const i16,
    pub OverlapList: *const i16,
    pub BuildupData: *const c_void,
    pub WarFactoryOverlay: *const c_void,
}
impl BuildingTypeClass {
    #[inline]
    pub fn get_IsCrushable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrushable(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsStealthy(&self) -> u32 {
        (((self.Bits_IsCrushable >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStealthy(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsSelectable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelectable(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsLegalTarget(&self) -> u32 {
        (((self.Bits_IsCrushable >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLegalTarget(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsInsignificant(&self) -> u32 {
        (((self.Bits_IsCrushable >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInsignificant(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsImmune(&self) -> u32 {
        (((self.Bits_IsCrushable >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsImmune(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsFlammable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlammable(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsSentient(&self) -> u32 {
        (((self.Bits_IsCrushable >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSentient(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }
}

impl BuildingTypeClass {
    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsLeader >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsScanner(&self) -> u32 {
        (((self.Bits_IsLeader >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScanner(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsNominal(&self) -> u32 {
        (((self.Bits_IsLeader >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNominal(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsTheater(&self) -> u32 {
        (((self.Bits_IsLeader >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTheater(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsTurretEquipped(&self) -> u32 {
        (((self.Bits_IsLeader >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretEquipped(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsTwoShooter(&self) -> u32 {
        (((self.Bits_IsLeader >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTwoShooter(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsRepairable(&self) -> u32 {
        (((self.Bits_IsLeader >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairable(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsBuildable(&self) -> u32 {
        (((self.Bits_IsLeader >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBuildable(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsCrew(&self) -> u32 {
        (((self.Bits_IsLeader >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrew(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }

    #[inline]
    pub fn get_IsTransporter(&self) -> u32 {
        (((self.Bits_IsLeader >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTransporter(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 9)) | (((value & 0x1u32) as u32) << 9);
    }

    #[inline]
    pub fn get_IsDoubleOwned(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDoubleOwned(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsInvisible(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInvisible(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsRemappable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRemappable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsSelfHealing(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelfHealing(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsExploding(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsExploding(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsJammer(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsJammer(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }
}

impl BuildingTypeClass {
    #[inline]
    pub fn get_IsBase(&self) -> u32 {
        (((self.Bits_IsBase >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBase(&mut self, value: u32) {
        self.Bits_IsBase = (self.Bits_IsBase & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsFake(&self) -> u32 {
        (((self.Bits_IsBase >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFake(&mut self, value: u32) {
        self.Bits_IsBase = (self.Bits_IsBase & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsPowered(&self) -> u32 {
        (((self.Bits_IsBase >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPowered(&mut self, value: u32) {
        self.Bits_IsBase = (self.Bits_IsBase & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsBibbed(&self) -> u32 {
        (((self.Bits_IsBase >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBibbed(&mut self, value: u32) {
        self.Bits_IsBase = (self.Bits_IsBase & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsWall(&self) -> u32 {
        (((self.Bits_IsBase >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsWall(&mut self, value: u32) {
        self.Bits_IsBase = (self.Bits_IsBase & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsFactory(&self) -> u32 {
        (((self.Bits_IsBase >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFactory(&mut self, value: u32) {
        self.Bits_IsBase = (self.Bits_IsBase & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsSimpleDamage(&self) -> u32 {
        (((self.Bits_IsBase >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSimpleDamage(&mut self, value: u32) {
        self.Bits_IsBase = (self.Bits_IsBase & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsSturdy(&self) -> u32 {
        (((self.Bits_IsBase >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSturdy(&mut self, value: u32) {
        self.Bits_IsBase = (self.Bits_IsBase & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsCaptureable(&self) -> u32 {
        (((self.Bits_IsBase >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCaptureable(&mut self, value: u32) {
        self.Bits_IsBase = (self.Bits_IsBase & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }

    #[inline]
    pub fn get_IsRegulated(&self) -> u32 {
        (((self.Bits_IsBase >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRegulated(&mut self, value: u32) {
        self.Bits_IsBase = (self.Bits_IsBase & !((0x1u32) << 9)) | (((value & 0x1u32) as u32) << 9);
    }

    #[inline]
    pub fn get_IsUnsellable(&self) -> u32 {
        (((self.Bits_IsBase >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnsellable(&mut self, value: u32) {
        self.Bits_IsBase =
            (self.Bits_IsBase & !((0x1u32) << 10)) | (((value & 0x1u32) as u32) << 10);
    }
}

impl BuildingTypeClass {
    pub unsafe fn Is_Factory(this: *const Self) -> bool {
        return (((*this).get_IsFactory()) != 0);
    }
    pub unsafe fn Get_Buildup_Data(this: *const Self) -> *const c_void {
        return ((*this).BuildupData);
    }
    pub unsafe fn Bib_And_Offset(
        this: *const Self,
        bib: *mut SmudgeType,
        mut cell: *mut i16,
    ) -> bool {
        return (false);
    }
    pub unsafe fn Width(this: *const Self) -> i32 {
        return (0);
    }
    pub unsafe fn Height(this: *const Self) -> i32 {
        return (0);
    }
    pub unsafe fn Flush_For_Placement(
        this: *const Self,
        mut cell: i16,
        mut house: *mut HouseClass,
    ) -> bool {
        return (false);
    }
    pub unsafe fn As_Reference(mut type_: StructType) -> *const BuildingTypeClass {
        return &(*(*(unsafe {
            DynamicVectorClass_BuildingTypeClass_ptr_::Ptr_6(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_109)),
                (type_ as i32),
            )
        })));
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct VesselTypeClass {
    pub Type: VesselType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
    pub RTTI: RTTIType,
    pub Bits_IsCrushable: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
    pub Bits_IsLeader: u32,
    pub SightRange: i32,
    pub Cost: i32,
    pub Scenario: u8,
    pub Level: u8,
    pub Pre: i32,
    pub Risk: i32,
    pub Reward: i32,
    pub MaxSpeed: MPHType,
    pub MaxAmmo: i32,
    pub Ownable: u16,
    pub CameoData: *const c_void,
    pub Primary: WeaponType,
    pub Secondary: WeaponType,
    pub Remap: RemapType,
    pub Bits_IsDoubleOwned: u32,
    pub MZone: MZoneType,
    pub MaxPassengers: i32,
    pub Prerequisite: i32,
    pub Speed: SpeedType,
    pub Rotation: i32,
    pub ROT: i32,
    pub PrimaryWeapon: *const WeaponTypeClass,
    pub SecondaryWeapon: *const WeaponTypeClass,
    pub Points: i32,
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
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsStealthy(&self) -> u32 {
        (((self.Bits_IsCrushable >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStealthy(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsSelectable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelectable(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsLegalTarget(&self) -> u32 {
        (((self.Bits_IsCrushable >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLegalTarget(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsInsignificant(&self) -> u32 {
        (((self.Bits_IsCrushable >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInsignificant(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsImmune(&self) -> u32 {
        (((self.Bits_IsCrushable >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsImmune(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsFlammable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlammable(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsSentient(&self) -> u32 {
        (((self.Bits_IsCrushable >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSentient(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }
}

impl UnitTypeClass {
    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsLeader >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsScanner(&self) -> u32 {
        (((self.Bits_IsLeader >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScanner(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsNominal(&self) -> u32 {
        (((self.Bits_IsLeader >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNominal(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsTheater(&self) -> u32 {
        (((self.Bits_IsLeader >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTheater(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsTurretEquipped(&self) -> u32 {
        (((self.Bits_IsLeader >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretEquipped(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsTwoShooter(&self) -> u32 {
        (((self.Bits_IsLeader >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTwoShooter(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsRepairable(&self) -> u32 {
        (((self.Bits_IsLeader >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairable(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsBuildable(&self) -> u32 {
        (((self.Bits_IsLeader >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBuildable(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsCrew(&self) -> u32 {
        (((self.Bits_IsLeader >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrew(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }

    #[inline]
    pub fn get_IsTransporter(&self) -> u32 {
        (((self.Bits_IsLeader >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTransporter(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 9)) | (((value & 0x1u32) as u32) << 9);
    }

    #[inline]
    pub fn get_IsDoubleOwned(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDoubleOwned(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsInvisible(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInvisible(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsRemappable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRemappable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsSelfHealing(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelfHealing(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsExploding(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsExploding(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsJammer(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsJammer(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }
}

impl UnitTypeClass {
    #[inline]
    pub fn get_IsCrateGoodie(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrateGoodie(&mut self, value: u32) {
        self.Bits_IsCrateGoodie =
            (self.Bits_IsCrateGoodie & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsPieceOfEight(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPieceOfEight(&mut self, value: u32) {
        self.Bits_IsCrateGoodie =
            (self.Bits_IsCrateGoodie & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsCrusher(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrusher(&mut self, value: u32) {
        self.Bits_IsCrateGoodie =
            (self.Bits_IsCrateGoodie & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsToHarvest(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToHarvest(&mut self, value: u32) {
        self.Bits_IsCrateGoodie =
            (self.Bits_IsCrateGoodie & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsChunkyShape(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsChunkyShape(&mut self, value: u32) {
        self.Bits_IsCrateGoodie =
            (self.Bits_IsCrateGoodie & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsRadarEquipped(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRadarEquipped(&mut self, value: u32) {
        self.Bits_IsCrateGoodie =
            (self.Bits_IsCrateGoodie & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsFireAnim(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFireAnim(&mut self, value: u32) {
        self.Bits_IsCrateGoodie =
            (self.Bits_IsCrateGoodie & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsLockTurret(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLockTurret(&mut self, value: u32) {
        self.Bits_IsCrateGoodie =
            (self.Bits_IsCrateGoodie & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsTracked(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTracked(&mut self, value: u32) {
        self.Bits_IsCrateGoodie =
            (self.Bits_IsCrateGoodie & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }

    #[inline]
    pub fn get_IsGigundo(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsGigundo(&mut self, value: u32) {
        self.Bits_IsCrateGoodie =
            (self.Bits_IsCrateGoodie & !((0x1u32) << 9)) | (((value & 0x1u32) as u32) << 9);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsCrateGoodie =
            (self.Bits_IsCrateGoodie & !((0x1u32) << 10)) | (((value & 0x1u32) as u32) << 10);
    }

    #[inline]
    pub fn get_IsAnimating(&self) -> u32 {
        (((self.Bits_IsCrateGoodie >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimating(&mut self, value: u32) {
        self.Bits_IsCrateGoodie =
            (self.Bits_IsCrateGoodie & !((0x1u32) << 11)) | (((value & 0x1u32) as u32) << 11);
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct InfantryTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
    pub RTTI: RTTIType,
    pub Bits_IsCrushable: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
    pub Bits_IsLeader: u32,
    pub SightRange: i32,
    pub Cost: i32,
    pub Scenario: u8,
    pub Level: u8,
    pub Pre: i32,
    pub Risk: i32,
    pub Reward: i32,
    pub MaxSpeed: MPHType,
    pub MaxAmmo: i32,
    pub Ownable: u16,
    pub CameoData: *const c_void,
    pub Primary: WeaponType,
    pub Secondary: WeaponType,
    pub Remap: RemapType,
    pub Bits_IsDoubleOwned: u32,
    pub MZone: MZoneType,
    pub MaxPassengers: i32,
    pub Prerequisite: i32,
    pub Speed: SpeedType,
    pub Rotation: i32,
    pub ROT: i32,
    pub PrimaryWeapon: *const WeaponTypeClass,
    pub SecondaryWeapon: *const WeaponTypeClass,
    pub Points: i32,
    pub Bits_IsFemale: u32,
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
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsStealthy(&self) -> u32 {
        (((self.Bits_IsCrushable >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStealthy(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsSelectable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelectable(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsLegalTarget(&self) -> u32 {
        (((self.Bits_IsCrushable >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLegalTarget(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsInsignificant(&self) -> u32 {
        (((self.Bits_IsCrushable >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInsignificant(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsImmune(&self) -> u32 {
        (((self.Bits_IsCrushable >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsImmune(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsFlammable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlammable(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsSentient(&self) -> u32 {
        (((self.Bits_IsCrushable >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSentient(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }
}

impl InfantryTypeClass {
    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsLeader >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsScanner(&self) -> u32 {
        (((self.Bits_IsLeader >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScanner(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsNominal(&self) -> u32 {
        (((self.Bits_IsLeader >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNominal(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsTheater(&self) -> u32 {
        (((self.Bits_IsLeader >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTheater(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsTurretEquipped(&self) -> u32 {
        (((self.Bits_IsLeader >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretEquipped(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsTwoShooter(&self) -> u32 {
        (((self.Bits_IsLeader >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTwoShooter(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsRepairable(&self) -> u32 {
        (((self.Bits_IsLeader >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairable(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsBuildable(&self) -> u32 {
        (((self.Bits_IsLeader >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBuildable(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsCrew(&self) -> u32 {
        (((self.Bits_IsLeader >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrew(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }

    #[inline]
    pub fn get_IsTransporter(&self) -> u32 {
        (((self.Bits_IsLeader >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTransporter(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 9)) | (((value & 0x1u32) as u32) << 9);
    }

    #[inline]
    pub fn get_IsDoubleOwned(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDoubleOwned(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsInvisible(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInvisible(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsRemappable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRemappable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsSelfHealing(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelfHealing(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsExploding(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsExploding(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsJammer(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsJammer(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }
}

impl InfantryTypeClass {
    #[inline]
    pub fn get_IsFemale(&self) -> u32 {
        (((self.Bits_IsFemale >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFemale(&mut self, value: u32) {
        self.Bits_IsFemale =
            (self.Bits_IsFemale & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsDog(&self) -> u32 {
        (((self.Bits_IsFemale >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDog(&mut self, value: u32) {
        self.Bits_IsFemale =
            (self.Bits_IsFemale & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsCrawling(&self) -> u32 {
        (((self.Bits_IsFemale >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrawling(&mut self, value: u32) {
        self.Bits_IsFemale =
            (self.Bits_IsFemale & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsCapture(&self) -> u32 {
        (((self.Bits_IsFemale >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCapture(&mut self, value: u32) {
        self.Bits_IsFemale =
            (self.Bits_IsFemale & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsFraidyCat(&self) -> u32 {
        (((self.Bits_IsFemale >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFraidyCat(&mut self, value: u32) {
        self.Bits_IsFemale =
            (self.Bits_IsFemale & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsCivilian(&self) -> u32 {
        (((self.Bits_IsFemale >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCivilian(&mut self, value: u32) {
        self.Bits_IsFemale =
            (self.Bits_IsFemale & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsAvoidingTiberium(&self) -> u32 {
        (((self.Bits_IsFemale >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAvoidingTiberium(&mut self, value: u32) {
        self.Bits_IsFemale =
            (self.Bits_IsFemale & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }
}

impl Default for InfantryTypeClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
    pub RTTI: RTTIType,
    pub Bits_IsCrushable: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
    pub Bits_IsLeader: u32,
    pub SightRange: i32,
    pub Cost: i32,
    pub Scenario: u8,
    pub Level: u8,
    pub Pre: i32,
    pub Risk: i32,
    pub Reward: i32,
    pub MaxSpeed: MPHType,
    pub MaxAmmo: i32,
    pub Ownable: u16,
    pub CameoData: *const c_void,
    pub Primary: WeaponType,
    pub Secondary: WeaponType,
    pub Remap: RemapType,
    pub Bits_IsDoubleOwned: u32,
    pub MZone: MZoneType,
    pub MaxPassengers: i32,
    pub Prerequisite: i32,
    pub Speed: SpeedType,
    pub Rotation: i32,
    pub ROT: i32,
    pub PrimaryWeapon: *const WeaponTypeClass,
    pub SecondaryWeapon: *const WeaponTypeClass,
    pub Points: i32,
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
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsStealthy(&self) -> u32 {
        (((self.Bits_IsCrushable >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStealthy(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsSelectable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelectable(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsLegalTarget(&self) -> u32 {
        (((self.Bits_IsCrushable >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLegalTarget(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsInsignificant(&self) -> u32 {
        (((self.Bits_IsCrushable >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInsignificant(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsImmune(&self) -> u32 {
        (((self.Bits_IsCrushable >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsImmune(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsFlammable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlammable(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsSentient(&self) -> u32 {
        (((self.Bits_IsCrushable >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSentient(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }
}

impl AircraftTypeClass {
    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsLeader >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsScanner(&self) -> u32 {
        (((self.Bits_IsLeader >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScanner(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsNominal(&self) -> u32 {
        (((self.Bits_IsLeader >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNominal(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsTheater(&self) -> u32 {
        (((self.Bits_IsLeader >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTheater(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsTurretEquipped(&self) -> u32 {
        (((self.Bits_IsLeader >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretEquipped(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsTwoShooter(&self) -> u32 {
        (((self.Bits_IsLeader >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTwoShooter(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsRepairable(&self) -> u32 {
        (((self.Bits_IsLeader >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairable(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsBuildable(&self) -> u32 {
        (((self.Bits_IsLeader >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBuildable(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsCrew(&self) -> u32 {
        (((self.Bits_IsLeader >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrew(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }

    #[inline]
    pub fn get_IsTransporter(&self) -> u32 {
        (((self.Bits_IsLeader >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTransporter(&mut self, value: u32) {
        self.Bits_IsLeader =
            (self.Bits_IsLeader & !((0x1u32) << 9)) | (((value & 0x1u32) as u32) << 9);
    }

    #[inline]
    pub fn get_IsDoubleOwned(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDoubleOwned(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsInvisible(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInvisible(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsRemappable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRemappable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsSelfHealing(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelfHealing(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsExploding(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsExploding(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsJammer(&self) -> u32 {
        (((self.Bits_IsDoubleOwned >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsJammer(&mut self, value: u32) {
        self.Bits_IsDoubleOwned =
            (self.Bits_IsDoubleOwned & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }
}

impl AircraftTypeClass {
    #[inline]
    pub fn get_IsFixedWing(&self) -> u32 {
        (((self.Bits_IsFixedWing >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFixedWing(&mut self, value: u32) {
        self.Bits_IsFixedWing =
            (self.Bits_IsFixedWing & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsLandable(&self) -> u32 {
        (((self.Bits_IsFixedWing >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLandable(&mut self, value: u32) {
        self.Bits_IsFixedWing =
            (self.Bits_IsFixedWing & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsRotorEquipped(&self) -> u32 {
        (((self.Bits_IsFixedWing >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotorEquipped(&mut self, value: u32) {
        self.Bits_IsFixedWing =
            (self.Bits_IsFixedWing & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsRotorCustom(&self) -> u32 {
        (((self.Bits_IsFixedWing >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotorCustom(&mut self, value: u32) {
        self.Bits_IsFixedWing =
            (self.Bits_IsFixedWing & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AnimTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
    pub RTTI: RTTIType,
    pub Bits_IsCrushable: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
    pub Type: AnimType,
}
impl AnimTypeClass {
    #[inline]
    pub fn get_IsCrushable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrushable(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsStealthy(&self) -> u32 {
        (((self.Bits_IsCrushable >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStealthy(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsSelectable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelectable(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsLegalTarget(&self) -> u32 {
        (((self.Bits_IsCrushable >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLegalTarget(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsInsignificant(&self) -> u32 {
        (((self.Bits_IsCrushable >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInsignificant(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsImmune(&self) -> u32 {
        (((self.Bits_IsCrushable >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsImmune(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsFlammable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlammable(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsSentient(&self) -> u32 {
        (((self.Bits_IsCrushable >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSentient(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BulletTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
    pub RTTI: RTTIType,
    pub Bits_IsCrushable: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
    pub Type: BulletType,
    pub Bits_IsAntiGround: u32,
}
impl BulletTypeClass {
    #[inline]
    pub fn get_IsCrushable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrushable(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsStealthy(&self) -> u32 {
        (((self.Bits_IsCrushable >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStealthy(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsSelectable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelectable(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsLegalTarget(&self) -> u32 {
        (((self.Bits_IsCrushable >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLegalTarget(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsInsignificant(&self) -> u32 {
        (((self.Bits_IsCrushable >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInsignificant(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsImmune(&self) -> u32 {
        (((self.Bits_IsCrushable >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsImmune(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsFlammable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlammable(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsSentient(&self) -> u32 {
        (((self.Bits_IsCrushable >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSentient(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }
}

impl BulletTypeClass {
    #[inline]
    pub fn get_IsAntiGround(&self) -> u32 {
        (((self.Bits_IsAntiGround >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAntiGround(&mut self, value: u32) {
        self.Bits_IsAntiGround =
            (self.Bits_IsAntiGround & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsAntiAircraft(&self) -> u32 {
        (((self.Bits_IsAntiGround >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAntiAircraft(&mut self, value: u32) {
        self.Bits_IsAntiGround =
            (self.Bits_IsAntiGround & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsAntiSub(&self) -> u32 {
        (((self.Bits_IsAntiGround >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAntiSub(&mut self, value: u32) {
        self.Bits_IsAntiGround =
            (self.Bits_IsAntiGround & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OverlayTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
    pub RTTI: RTTIType,
    pub Bits_IsCrushable: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
    pub Bits_IsWall: u32,
    pub Type: OverlayType,
    pub FullName: i32,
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
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsStealthy(&self) -> u32 {
        (((self.Bits_IsCrushable >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStealthy(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsSelectable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelectable(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsLegalTarget(&self) -> u32 {
        (((self.Bits_IsCrushable >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLegalTarget(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsInsignificant(&self) -> u32 {
        (((self.Bits_IsCrushable >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInsignificant(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsImmune(&self) -> u32 {
        (((self.Bits_IsCrushable >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsImmune(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsFlammable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlammable(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsSentient(&self) -> u32 {
        (((self.Bits_IsCrushable >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSentient(&mut self, value: u32) {
        self.Bits_IsCrushable =
            (self.Bits_IsCrushable & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }
}

impl OverlayTypeClass {
    #[inline]
    pub fn get_IsWall(&self) -> u32 {
        (((self.Bits_IsWall >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsWall(&mut self, value: u32) {
        self.Bits_IsWall = (self.Bits_IsWall & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }
}

impl OverlayTypeClass {
    pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_114))
            [(type_ as i32) as usize]);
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
    /// Packed bitfields: IsActive bits 0..1, IsRoundAbout bits 1..2, IsLearning bits 2..3, IsSuicide bits 3..4, IsAutocreate bits 4..5, IsMercenary bits 5..6, IsPrebuilt bits 6..7, IsReinforcable bits 7..8, IsTransient bits 8..9.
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
    pub SaveLoadPadding: [u8; 32],
}
impl TeamTypeClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsRoundAbout(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRoundAbout(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsLearning(&self) -> u32 {
        (((self.Bits_IsActive >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLearning(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsSuicide(&self) -> u32 {
        (((self.Bits_IsActive >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSuicide(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsAutocreate(&self) -> u32 {
        (((self.Bits_IsActive >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAutocreate(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsMercenary(&self) -> u32 {
        (((self.Bits_IsActive >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMercenary(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsPrebuilt(&self) -> u32 {
        (((self.Bits_IsActive >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPrebuilt(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsReinforcable(&self) -> u32 {
        (((self.Bits_IsActive >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsReinforcable(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsTransient(&self) -> u32 {
        (((self.Bits_IsActive >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTransient(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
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
    pub unsafe fn Increment_Unit_Total_4(this: *mut Self, mut id: i32) {}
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
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_BuildingClass_ptr_ {
    Items: [*mut BuildingClass; 1024],
    ActiveCount: i32,
}
impl DynamicVectorClass_BuildingClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Free_All(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
    pub unsafe fn Ptr_6(this: *mut Self, mut index: i32) -> *mut *mut BuildingClass {
        return &mut ((*this).Items[(index) as usize]);
    }
    pub unsafe fn ID(this: *const Self, mut object: *const c_void) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if (((&(*this).Items[(i) as usize] as *const *mut BuildingClass)
                        as *const c_void)
                        == (object))
                    {
                        return (i);
                    }
                }
                i.postfix_inc();
            }
        }
        return (-1_i32);
    }
    pub unsafe fn Allocate(this: *mut Self) -> *mut *mut BuildingClass {
        if (((*this).ActiveCount) >= (1024)) {
            return std::ptr::null_mut();
        }
        let mut mem: *mut c_void = cnc_malloc(::std::mem::size_of::<BuildingClass>());
        (*this).Items[((*this).ActiveCount) as usize] = (mem as *mut BuildingClass);
        (*this).ActiveCount.postfix_inc();
        return (mem as *mut *mut BuildingClass);
    }
    pub unsafe fn Free(this: *mut Self, mut object: *mut BuildingClass) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (object)) {
                        (*this).Items[(i) as usize] =
                            (*this).Items[(((*this).ActiveCount) - (1)) as usize];
                        (*this).ActiveCount.postfix_dec();
                        return;
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for DynamicVectorClass_BuildingClass_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_BuildingClass_ptr_ {
                Items: [std::ptr::null_mut(); 1024],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_UnitClass_ptr_ {
    Items: [*mut UnitClass; 1024],
    ActiveCount: i32,
}
impl DynamicVectorClass_UnitClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Ptr_6(this: *mut Self, mut index: i32) -> *mut *mut UnitClass {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl Default for DynamicVectorClass_UnitClass_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_UnitClass_ptr_ {
                Items: [std::ptr::null_mut(); 1024],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_BaseNodeClass_ {
    Items: [BaseNodeClass; 1024],
    ActiveCount: i32,
}
impl DynamicVectorClass_BaseNodeClass_ {
    pub unsafe fn Add(this: *mut Self, object: *const BaseNodeClass) -> i32 {
        if (((*this).ActiveCount) >= (1024)) {
            return (-1_i32);
        }
        (*this).Items[((*this).ActiveCount) as usize] = (*object);
        return ((*this).ActiveCount.postfix_inc());
    }
}
impl Default for DynamicVectorClass_BaseNodeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_BaseNodeClass_ = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_BuildingTypeClass_ptr_ {
    Items: [*mut BuildingTypeClass; 1024],
    ActiveCount: i32,
}
impl DynamicVectorClass_BuildingTypeClass_ptr_ {
    pub unsafe fn Ptr_6(this: *mut Self, mut index: i32) -> *mut *mut BuildingTypeClass {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl Default for DynamicVectorClass_BuildingTypeClass_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_BuildingTypeClass_ptr_ {
                Items: [std::ptr::null_mut(); 1024],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_VesselClass_ptr_ {
    Items: [*mut VesselClass; 1024],
    ActiveCount: i32,
}
impl DynamicVectorClass_VesselClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Ptr_6(this: *mut Self, mut index: i32) -> *mut *mut VesselClass {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl Default for DynamicVectorClass_VesselClass_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_VesselClass_ptr_ {
                Items: [std::ptr::null_mut(); 1024],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_EventClass_ {
    Items: [EventClass; 1024],
    ActiveCount: i32,
}
impl DynamicVectorClass_EventClass_ {
    pub unsafe fn Add(this: *mut Self, object: *const EventClass) -> i32 {
        if (((*this).ActiveCount) >= (1024)) {
            return (-1_i32);
        }
        (*this).Items[((*this).ActiveCount) as usize] = (*object);
        return ((*this).ActiveCount.postfix_inc());
    }
}
impl Default for DynamicVectorClass_EventClass_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_EventClass_ {
                Items: [<EventClass>::default(); 1024],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SidebarClass_SidebarColumn {
    pub IsToRedraw: u32,
}
impl SidebarClass_SidebarColumn {
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRedraw = 1_u32;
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
        self.Bits_IsSidebarActive =
            (self.Bits_IsSidebarActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsToRedraw(&self) -> u32 {
        (((self.Bits_IsSidebarActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRedraw(&mut self, value: u32) {
        self.Bits_IsSidebarActive =
            (self.Bits_IsSidebarActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsRepairActive(&self) -> u32 {
        (((self.Bits_IsSidebarActive >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairActive(&mut self, value: u32) {
        self.Bits_IsSidebarActive =
            (self.Bits_IsSidebarActive & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsUpgradeActive(&self) -> u32 {
        (((self.Bits_IsSidebarActive >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUpgradeActive(&mut self, value: u32) {
        self.Bits_IsSidebarActive =
            (self.Bits_IsSidebarActive & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsDemolishActive(&self) -> u32 {
        (((self.Bits_IsSidebarActive >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDemolishActive(&mut self, value: u32) {
        self.Bits_IsSidebarActive =
            (self.Bits_IsSidebarActive & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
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
pub struct anon_52 {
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
pub union anon_51 {
    pub Occupy: anon_52,
    pub Composite: u8,
}
impl Default for anon_51 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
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
    pub Flag: anon_51,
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
        self.Bits_IsPlot = (self.Bits_IsPlot & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsCursorHere(&self) -> u32 {
        (((self.Bits_IsPlot >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCursorHere(&mut self, value: u32) {
        self.Bits_IsPlot = (self.Bits_IsPlot & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsMapped(&self) -> u32 {
        (((self.Bits_IsPlot >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMapped(&mut self, value: u32) {
        self.Bits_IsPlot = (self.Bits_IsPlot & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsVisible(&self) -> u32 {
        (((self.Bits_IsPlot >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsVisible(&mut self, value: u32) {
        self.Bits_IsPlot = (self.Bits_IsPlot & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsTrigger(&self) -> u32 {
        (((self.Bits_IsPlot >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTrigger(&mut self, value: u32) {
        self.Bits_IsPlot = (self.Bits_IsPlot & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsWaypoint(&self) -> u32 {
        (((self.Bits_IsPlot >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsWaypoint(&mut self, value: u32) {
        self.Bits_IsPlot = (self.Bits_IsPlot & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsRadarCursor(&self) -> u32 {
        (((self.Bits_IsPlot >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRadarCursor(&mut self, value: u32) {
        self.Bits_IsPlot = (self.Bits_IsPlot & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsFlagged(&self) -> u32 {
        (((self.Bits_IsPlot >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlagged(&mut self, value: u32) {
        self.Bits_IsPlot = (self.Bits_IsPlot & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }
}

impl CellClass {
    pub unsafe fn Is_Spot_Free(this: *const Self, mut spot_index: i32) -> bool {
        return (!((((*this).Flag.Composite as i32) & ((1) << (spot_index))) != 0));
    }
    pub unsafe fn Incoming(this: *mut Self, mut coord: u32, mut a: bool, mut b: bool) {}
    pub unsafe fn Is_Visible_5(this: *const Self) -> bool {
        return (false);
    }
    pub unsafe fn Is_Visible_6(this: *const Self, mut house: *mut HouseClass) -> bool {
        return (false);
    }
    pub unsafe fn Closest_Free_Spot(this: *const Self, mut coord: u32, mut fake: bool) -> u32 {
        return (coord);
    }
    pub unsafe fn Is_Clear_To_Build(this: *const Self, mut loco: SpeedType) -> bool {
        return (true);
    }
    pub unsafe fn Is_Clear_To_Move(
        this: *const Self,
        mut loco: SpeedType,
        mut zonecheck: bool,
        mut a: bool,
    ) -> bool {
        return (true);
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
#[derive(Copy, Clone)]
pub struct RadarClass {}
impl RadarClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut redraw: bool) {}
}
impl Default for RadarClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RadarClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PowerClass {
    pub IsToRedraw: bool,
}
impl Default for PowerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PowerClass = std::mem::zeroed();

                __v
            }
        }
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
        self.Bits_IsSidebarActive =
            (self.Bits_IsSidebarActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsToRedraw(&self) -> u32 {
        (((self.Bits_IsSidebarActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRedraw(&mut self, value: u32) {
        self.Bits_IsSidebarActive =
            (self.Bits_IsSidebarActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsRepairActive(&self) -> u32 {
        (((self.Bits_IsSidebarActive >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairActive(&mut self, value: u32) {
        self.Bits_IsSidebarActive =
            (self.Bits_IsSidebarActive & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsUpgradeActive(&self) -> u32 {
        (((self.Bits_IsSidebarActive >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUpgradeActive(&mut self, value: u32) {
        self.Bits_IsSidebarActive =
            (self.Bits_IsSidebarActive & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsDemolishActive(&self) -> u32 {
        (((self.Bits_IsSidebarActive >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDemolishActive(&mut self, value: u32) {
        self.Bits_IsSidebarActive =
            (self.Bits_IsSidebarActive & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }
}

impl MapClass {
    #[inline]
    pub fn get_IsForwardScan(&self) -> u32 {
        (((self.Bits_IsForwardScan >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsForwardScan(&mut self, value: u32) {
        self.Bits_IsForwardScan =
            (self.Bits_IsForwardScan & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsTargettingMode(&self) -> u32 {
        (((self.Bits_IsTargettingMode >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTargettingMode(&mut self, value: u32) {
        self.Bits_IsTargettingMode =
            (self.Bits_IsTargettingMode & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsSellMode(&self) -> u32 {
        (((self.Bits_IsTargettingMode >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSellMode(&mut self, value: u32) {
        self.Bits_IsTargettingMode =
            (self.Bits_IsTargettingMode & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }
}

impl MapClass {
    pub unsafe fn operator_index_2(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*this).Cells[(cell as u16) as usize]);
    }
    pub unsafe fn operator_index_3(this: *mut Self, mut coord: u32) -> *mut CellClass {
        return &mut ((*this).Cells[(unsafe { Coord_Cell_53(coord) }) as usize]);
    }
    pub unsafe fn operator_index_4(this: *const Self, mut coord: u32) -> *const CellClass {
        return &((*this).Cells[(unsafe { Coord_Cell_53(coord) }) as usize]);
    }
    pub unsafe fn Pick_Up(this: *mut Self, mut cell: i16, mut techno: *mut TechnoClass) {}
    pub unsafe fn Place_Down(this: *mut Self, mut cell: i16, mut techno: *mut TechnoClass) {}
    pub unsafe fn Refresh_Cells(this: *mut Self, mut cell: i16, mut list: *const i16) {}
    pub unsafe fn Jam_From(
        this: *mut Self,
        mut cell: i16,
        mut radius: i32,
        mut house: *mut HouseClass,
    ) {
    }
    pub unsafe fn Pixel_To_Coord(this: *mut Self, mut x: i32, mut y: i32) -> u32 {
        return (unsafe { XY_Coord_54(x, y) });
    }
    pub unsafe fn Sight_From(
        this: *mut Self,
        mut cell: i16,
        mut range: i32,
        mut house: *mut HouseClass,
    ) {
    }
    pub unsafe fn UnJam_From(
        this: *mut Self,
        mut cell: i16,
        mut radius: i32,
        mut house: *mut HouseClass,
    ) {
    }
    pub unsafe fn Radar_Pixel(this: *mut Self, mut cell: i16) {}
    pub unsafe fn operator_index_13(this: *const Self, mut cell: i16) -> *const CellClass {
        return &((*this).Cells[(cell as u16) as usize]);
    }
    pub unsafe fn operator_index_14(this: *mut Self, mut cell: i32) -> *mut CellClass {
        return &mut ((*this).Cells[(cell) as usize]);
    }
    pub unsafe fn operator_index_15(this: *const Self, mut cell: i32) -> *const CellClass {
        return &((*this).Cells[(cell) as usize]);
    }
    pub unsafe fn Add_25(this: *mut Self, mut type_: RTTIType, mut id: i32, mut buildable: bool) {}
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
    /// Packed bitfields: IsBuildSlowdown bits 0..1, IsWallDestroyer bits 1..2, IsContentScan bits 2..3.
    pub Bits_IsBuildSlowdown: u32,
}
impl DifficultyClass {
    #[inline]
    pub fn get_IsBuildSlowdown(&self) -> u32 {
        (((self.Bits_IsBuildSlowdown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBuildSlowdown(&mut self, value: u32) {
        self.Bits_IsBuildSlowdown =
            (self.Bits_IsBuildSlowdown & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsWallDestroyer(&self) -> u32 {
        (((self.Bits_IsBuildSlowdown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsWallDestroyer(&mut self, value: u32) {
        self.Bits_IsBuildSlowdown =
            (self.Bits_IsBuildSlowdown & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsContentScan(&self) -> u32 {
        (((self.Bits_IsBuildSlowdown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsContentScan(&mut self, value: u32) {
        self.Bits_IsBuildSlowdown =
            (self.Bits_IsBuildSlowdown & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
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

pub struct RulesClass {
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
    pub ConditionGreen: fixed,
    pub ConditionYellow: fixed,
    pub ConditionRed: fixed,
    pub SurvivorFraction: fixed,
    pub ReloadRate: fixed,
    pub RepairRate: fixed,
    pub GapRegenInterval: fixed,
    pub GapShroudRadius: i32,
    pub IQGuardArea: i32,
    pub IQRepairSell: i32,
    pub IQSellBack: i32,
    pub RepairThreshhold: i32,
    pub RadarJamRadius: u16,
    /// Packed bitfields: IsSeparate bits 0..1, IsSmartDefense bits 1..2.
    pub Bits_IsSeparate: u32,
    pub Diff: [DifficultyClass; 3],
}
impl RulesClass {
    #[inline]
    pub fn get_IsSeparate(&self) -> u32 {
        (((self.Bits_IsSeparate >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSeparate(&mut self, value: u32) {
        self.Bits_IsSeparate =
            (self.Bits_IsSeparate & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsSmartDefense(&self) -> u32 {
        (((self.Bits_IsSeparate >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSmartDefense(&mut self, value: u32) {
        self.Bits_IsSeparate =
            (self.Bits_IsSeparate & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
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
#[derive(Copy, Clone, Default)]
pub struct anon_55 {
    pub ID: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SessionClass_PlayerEntry {
    pub Player: anon_55,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SessionClass_PlayerList {}
impl SessionClass_PlayerList {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (0);
    }
    pub unsafe fn operator_index(this: *mut Self, mut i: i32) -> *mut SessionClass_PlayerEntry {
        return std::ptr::null_mut();
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionClass {
    pub Type: GameEnum,
    pub Players: SessionClass_PlayerList,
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
    pub FadeTimer: i32,
    pub Waypoint: [i32; 26],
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
    /// Packed bitfields: IsMCVDeploy bits 0..1, IsJurassic bits 1..2, IsCaptureTheFlag bits 2..3, IsVisceroids bits 3..4, IsEarlyWin bits 4..5.
    pub Bits_IsMCVDeploy: u32,
}
impl SpecialClass {
    #[inline]
    pub fn get_IsMCVDeploy(&self) -> u32 {
        (((self.Bits_IsMCVDeploy >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMCVDeploy(&mut self, value: u32) {
        self.Bits_IsMCVDeploy =
            (self.Bits_IsMCVDeploy & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsJurassic(&self) -> u32 {
        (((self.Bits_IsMCVDeploy >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsJurassic(&mut self, value: u32) {
        self.Bits_IsMCVDeploy =
            (self.Bits_IsMCVDeploy & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsCaptureTheFlag(&self) -> u32 {
        (((self.Bits_IsMCVDeploy >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCaptureTheFlag(&mut self, value: u32) {
        self.Bits_IsMCVDeploy =
            (self.Bits_IsMCVDeploy & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsVisceroids(&self) -> u32 {
        (((self.Bits_IsMCVDeploy >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsVisceroids(&mut self, value: u32) {
        self.Bits_IsMCVDeploy =
            (self.Bits_IsMCVDeploy & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsEarlyWin(&self) -> u32 {
        (((self.Bits_IsMCVDeploy >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsEarlyWin(&mut self, value: u32) {
        self.Bits_IsMCVDeploy =
            (self.Bits_IsMCVDeploy & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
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
    pub Cell: i16,
}
impl BaseNodeClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: StructType, mut cell: i16) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).Cell).write(cell);
    }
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
#[derive(Copy, Clone)]
pub struct BaseClass {
    pub House: HousesType,
    pub Nodes: DynamicVectorClass_BaseNodeClass_,
}
impl BaseClass {
    pub unsafe fn Next_Buildable_3(this: *mut Self, mut type_: StructType) -> *mut BaseNodeClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Get_Node(this: *mut Self, mut techno: *mut TechnoClass) -> *mut BaseNodeClass {
        return std::ptr::null_mut();
    }
}
impl Default for BaseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BaseClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MessagesClass {}
pub unsafe fn Coord_X_115(mut coord: u32) -> i32 {
    return ((((coord) >> (16)) & (65535_u32)) as i32);
}
pub unsafe fn Coord_Y_116(mut coord: u32) -> i32 {
    return ((((coord) >> (0)) & (65535_u32)) as i32);
}
pub unsafe fn Cell_X_117(mut cell: i16) -> i32 {
    return (((cell as u16) as i32) & (63));
}
pub unsafe fn Cell_Y_118(mut cell: i16) -> i32 {
    return ((((cell as u16) as i32) >> (6)) & (63));
}
pub unsafe fn XY_Cell_119(mut x: i32, mut y: i32) -> i16 {
    return (((((y) & (63)) << (6)) | ((x) & (63))) as i16);
}
pub unsafe fn XY_Coord_54(mut x: i32, mut y: i32) -> u32 {
    return (((((x) & (65535)) as u32) << (16)) | (((y) & (65535)) as u32));
}
pub unsafe fn Cell_Coord_120(mut cell: i16) -> u32 {
    return (unsafe {
        let _x: i32 = (unsafe { Cell_X_117(cell) });
        let _y: i32 = (unsafe { Cell_Y_118(cell) });
        XY_Coord_54(_x, _y)
    });
}
pub unsafe fn Coord_Cell_53(mut coord: u32) -> i16 {
    let mut value: u32 = coord;
    return (((((value) >> (8)) & (255_u32)) | (((value) >> (26)) & (63_u32))) as i16);
}
pub unsafe fn Coord_Move_121(mut coord: u32, mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        let _x: i32 = ((unsafe { Coord_X_115(coord) }) + (x));
        let _y: i32 = ((unsafe { Coord_Y_116(coord) }) + (y));
        XY_Coord_54(_x, _y)
    });
}
pub unsafe fn Cell_To_Lepton_122(mut cell: i16) -> i32 {
    return (cell as i32);
}
pub unsafe fn Random_Pick_123(mut low: SmudgeType, mut high: SmudgeType) -> SmudgeType {
    return (low);
}
pub unsafe fn Random_Pick_124(mut low: DirType, mut high: DirType) -> DirType {
    return (low);
}
pub unsafe fn Random_Pick_125(mut low: i32, mut high: i32) -> i32 {
    return (low);
}
pub unsafe fn Saturate_Int_126(mut v: i32, mut cap: i32) -> i32 {
    return (if ((v) > (cap)) { cap } else { v });
}
pub unsafe fn operator_bitor_127(mut a: ThreatType, mut b: ThreatType) -> ThreatType {
    return (((a as i32) | (b as i32)) as ThreatType);
}
pub unsafe fn operator_bitnot_128(mut a: ThreatType) -> ThreatType {
    return ((!((a as u16) as i32)) as ThreatType);
}
pub unsafe fn operator_bitand_129(mut a: ThreatType, mut b: ThreatType) -> ThreatType {
    return (((a as i32) & (b as i32)) as ThreatType);
}
pub unsafe fn Saturate_130(mut v: i32, mut cap: i32) -> i32 {
    return (if ((v) > (cap)) { cap } else { v });
}
pub unsafe fn ABS_131(mut v: i32) -> i32 {
    return (if ((v) < (0)) { -v } else { v });
}

impl UnitTypeClass {
    pub unsafe fn As_Reference(mut type_: UnitType) -> *const UnitTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypes_110))
            [(type_ as i32) as usize]);
    }
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut type_: InfantryType) -> *const InfantryTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_111))
            [(type_ as i32) as usize]);
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut type_: AircraftType) -> *const AircraftTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypes_112))
            [(type_ as i32) as usize]);
    }
}
impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: HousesType) -> *const HouseTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_108))
            [(house as i32) as usize]);
    }
}

#[repr(C)]
#[derive(Clone)]
pub struct BuildingClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub ID: i32,
    pub Coord_ObjectClass: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub RTTI_ObjectClass: RTTIType,
    pub Id_ObjectClass: i32,
    pub ID_ObjectClass: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: CCPtr_TriggerClass_,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Coord_MissionClass: u32,
    pub IsActive_MissionClass: u32,
    pub IsRecentlyCreated_MissionClass: u32,
    pub RTTI_MissionClass: RTTIType,
    pub Id_MissionClass: i32,
    pub ID_MissionClass: i32,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask_MissionClass: u16,
    pub IsAnimAttached: u32,
    pub Next_MissionClass: *mut ObjectClass,
    pub Trigger_MissionClass: CCPtr_TriggerClass_,
    pub Strength_MissionClass: i16,
    pub SaveLoadPadding_MissionClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LParam: i32,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub LParam_TechnoClass: i32,
    pub Bits_IsUseless: u32,
    pub ClassOf: *const TechnoTypeClass,
    pub Bits_IsTickedOff: u32,
    pub ArchiveTarget: u16,
    pub House: *mut HouseClass,
    pub Cloak: CloakType,
    pub CloakingDevice: StageClass,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub PrimaryFacing: FacingClass,
    pub Arm: u8,
    pub Ammo: i32,
    pub Lines: [[i32; 5]; 3],
    pub LineCount: i32,
    pub LineFrame: i32,
    pub LineMaxFrames: i32,
    pub PurchasePrice: i32,
    pub IsDiscoveredByPlayerMask: u32,
    pub SpiedBy: u32,
    pub CargoQuantity: u8,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 20],
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub LastMessage_BuildingClass: RadioMessageType,
    pub Radio_BuildingClass: *mut RadioClass,
    pub LParam_BuildingClass: i32,
    pub IsUseless: u32,
    pub ClassOf_BuildingClass: *const TechnoTypeClass,
    pub IsTickedOff: u32,
    pub IsCloakable: u32,
    pub IsLeader: u32,
    pub IsALoaner: u32,
    pub IsLocked: u32,
    pub IsInRecoilState: u32,
    pub IsTethered: u32,
    pub IsOwnedByPlayer: u32,
    pub IsDiscoveredByPlayer: u32,
    pub IsDiscoveredByComputer: u32,
    pub IsALemon: u32,
    pub IsSecondShot: u32,
    pub ArchiveTarget_BuildingClass: u16,
    pub House_BuildingClass: *mut HouseClass,
    pub Cloak_BuildingClass: CloakType,
    pub CloakingDevice_BuildingClass: StageClass,
    pub TarCom_BuildingClass: u16,
    pub SuspendedTarCom_BuildingClass: u16,
    pub PrimaryFacing_BuildingClass: FacingClass,
    pub Arm_BuildingClass: u8,
    pub Ammo_BuildingClass: i32,
    pub Lines_BuildingClass: [[i32; 5]; 3],
    pub LineCount_BuildingClass: i32,
    pub LineFrame_BuildingClass: i32,
    pub LineMaxFrames_BuildingClass: i32,
    pub PurchasePrice_BuildingClass: i32,
    pub IsDiscoveredByPlayerMask_BuildingClass: u32,
    pub SpiedBy_BuildingClass: u32,
    pub CargoQuantity_BuildingClass: u8,
    pub FlashCount: u32,
    pub IsBlushing: u32,
    pub FlashCountPerPlayer_BuildingClass: [u32; 20],
    pub Class: CCPtr_BuildingTypeClass_,
    pub Factory: CCPtr_FactoryClass_,
    pub ActLike: HousesType,
    pub Bits: u32,
    pub CountDown: CDTimerClass_FrameTimerClass_,
    pub BState: BStateType,
    pub QueueBState: BStateType,
    pub WhoLastHurtMe: HousesType,
    pub WhomToRepay: u16,
    pub LastStrength: i32,
    pub AnimToTrack: u16,
    pub PlacementDelay: CDTimerClass_FrameTimerClass_,
    pub SaveLoadPadding_BuildingClass: [u8; 32],
}
impl BuildingClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive =
            (self.Bits_IsActive & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }
}

impl BuildingClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached =
            (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }
}

impl BuildingClass {
    #[inline]
    pub fn get_IsUseless(&self) -> u32 {
        (((self.Bits_IsUseless >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits_IsUseless =
            (self.Bits_IsUseless & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 9)) | (((value & 0x1u32) as u32) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 10)) | (((value & 0x1u32) as u32) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsTickedOff =
            (self.Bits_IsTickedOff & !((0x1u32) << 11)) | (((value & 0x1u32) as u32) << 11);
    }

    #[inline]
    pub fn get_FlashCount(&self) -> u32 {
        (((self.Bits_FlashCount >> 0) & 0x7fu32) as u32)
    }

    #[inline]
    pub fn set_FlashCount(&mut self, value: u32) {
        self.Bits_FlashCount =
            (self.Bits_FlashCount & !((0x7fu32) << 0)) | (((value & 0x7fu32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsBlushing(&self) -> u32 {
        (((self.Bits_FlashCount >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlushing(&mut self, value: u32) {
        self.Bits_FlashCount =
            (self.Bits_FlashCount & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }
}

impl BuildingClass {
    #[inline]
    pub fn get_IsToRebuild(&self) -> u32 {
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRebuild(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | (((value & 0x1u32) as u32) << 0);
    }

    #[inline]
    pub fn get_IsToRepair(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRepair(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | (((value & 0x1u32) as u32) << 1);
    }

    #[inline]
    pub fn get_IsAllowedToSell(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAllowedToSell(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | (((value & 0x1u32) as u32) << 2);
    }

    #[inline]
    pub fn get_IsReadyToCommence(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsReadyToCommence(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | (((value & 0x1u32) as u32) << 3);
    }

    #[inline]
    pub fn get_IsRepairing(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairing(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | (((value & 0x1u32) as u32) << 4);
    }

    #[inline]
    pub fn get_IsWrenchVisible(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsWrenchVisible(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | (((value & 0x1u32) as u32) << 5);
    }

    #[inline]
    pub fn get_IsGoingToBlow(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsGoingToBlow(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | (((value & 0x1u32) as u32) << 6);
    }

    #[inline]
    pub fn get_IsSurvivorless(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSurvivorless(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | (((value & 0x1u32) as u32) << 7);
    }

    #[inline]
    pub fn get_IsCharging(&self) -> u32 {
        (((self.Bits >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCharging(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 8)) | (((value & 0x1u32) as u32) << 8);
    }

    #[inline]
    pub fn get_IsCharged(&self) -> u32 {
        (((self.Bits >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCharged(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 9)) | (((value & 0x1u32) as u32) << 9);
    }

    #[inline]
    pub fn get_IsCaptured(&self) -> u32 {
        (((self.Bits >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCaptured(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 10)) | (((value & 0x1u32) as u32) << 10);
    }

    #[inline]
    pub fn get_IsJamming(&self) -> u32 {
        (((self.Bits >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsJamming(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 11)) | (((value & 0x1u32) as u32) << 11);
    }

    #[inline]
    pub fn get_IsJammed(&self) -> u32 {
        (((self.Bits >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsJammed(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 12)) | (((value & 0x1u32) as u32) << 12);
    }

    #[inline]
    pub fn get_HasFired(&self) -> u32 {
        (((self.Bits >> 13) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_HasFired(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 13)) | (((value & 0x1u32) as u32) << 13);
    }

    #[inline]
    pub fn get_HasOpened(&self) -> u32 {
        (((self.Bits >> 14) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_HasOpened(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 14)) | (((value & 0x1u32) as u32) << 14);
    }
}

impl BuildingClass {
    pub unsafe fn operator_new_2(mut _a0: usize, mut ptr: *mut c_void) -> *mut c_void {
        return (ptr);
    }
    pub unsafe fn construct_2(this: *mut Self, mut type_: StructType, mut house: HousesType) {
        CCPtr_BuildingTypeClass_::construct_2(
            &raw mut (*this).Class,
            (*(unsafe {
                DynamicVectorClass_BuildingTypeClass_ptr_::Ptr_6(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_109)),
                    (type_ as i32),
                )
            })),
        );
        CCPtr_FactoryClass_::construct_1(&raw mut (*this).Factory, std::ptr::null_mut());
        (&raw mut (*this).ActLike).write((*(*this).House).ActLike);
        (*this).set_IsToRebuild((false as u32));
        (*this).set_IsToRepair((false as u32));
        (*this).set_IsAllowedToSell((true as u32));
        (*this).set_IsReadyToCommence((false as u32));
        (*this).set_IsRepairing((false as u32));
        (*this).set_IsWrenchVisible((false as u32));
        (*this).set_IsGoingToBlow((false as u32));
        (*this).set_IsSurvivorless((false as u32));
        (*this).set_IsCharging((false as u32));
        (*this).set_IsCharged((false as u32));
        (*this).set_IsCaptured((false as u32));
        (*this).set_IsJamming((false as u32));
        (*this).set_IsJammed((false as u32));
        (*this).set_HasFired((false as u32));
        (*this).set_HasOpened((false as u32));
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).CountDown, 0_u32);
        (&raw mut (*this).BState).write(BStateType_BSTATE_NONE);
        (&raw mut (*this).QueueBState).write(BStateType_BSTATE_NONE);
        (&raw mut (*this).WhoLastHurtMe).write(house);
        (&raw mut (*this).WhomToRepay).write((0_u16));
        (&raw mut (*this).LastStrength).write(0);
        (&raw mut (*this).AnimToTrack).write((0_u16));
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).PlacementDelay, 0_u32);
        (&raw mut (*this).SaveLoadPadding_BuildingClass).write([0_u8; 32]);
        (unsafe {
            let _techno: *mut TechnoClass = (this as *mut TechnoClass);
            HouseClass::Tracking_Add(&raw mut (*(*this).House), _techno)
        });
        (*this).set_IsSecondShot(
            (!(unsafe {
                TechnoTypeClass::Is_Two_Shooter(
                    &raw const (*(unsafe {
                        CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class)
                    } as *const TechnoTypeClass)),
                )
            }) as u32),
        );
        (*this).Strength =
            ((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .MaxStrength as i16);
        (*this).Ammo =
            (*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .MaxAmmo;
        if !((unsafe {
            BuildingTypeClass::Get_Buildup_Data(
                &raw const (*(unsafe {
                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class)
                })
                .cast_const()),
            )
        })
        .is_null())
        {
            (*this).set_IsAllowedToSell((false as u32));
        }
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        CCPtr_BuildingTypeClass_::construct_1(&raw mut (*this).Class, x);

        (&raw mut (*this).ActLike).write((0 as c_char));
        (*this).set_IsToRebuild(0_u32);
        (*this).set_IsToRepair(0_u32);
        (*this).set_IsAllowedToSell(0_u32);
        (*this).set_IsReadyToCommence(0_u32);
        (*this).set_IsRepairing(0_u32);
        (*this).set_IsWrenchVisible(0_u32);
        (*this).set_IsGoingToBlow(0_u32);
        (*this).set_IsSurvivorless(0_u32);
        (*this).set_IsCharging(0_u32);
        (*this).set_IsCharged(0_u32);
        (*this).set_IsCaptured(0_u32);
        (*this).set_IsJamming(0_u32);
        (*this).set_IsJammed(0_u32);
        (*this).set_HasFired(0_u32);
        (*this).set_HasOpened(0_u32);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).CountDown, x);
        (&raw mut (*this).BState).write((0 as c_char));
        (&raw mut (*this).QueueBState).write((0 as c_char));
        (&raw mut (*this).WhoLastHurtMe).write((0 as c_char));
        (&raw mut (*this).WhomToRepay).write(0_u16);
        (&raw mut (*this).LastStrength).write(0_i32);
        (&raw mut (*this).AnimToTrack).write(0_u16);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).PlacementDelay, x);
        (&raw mut (*this).SaveLoadPadding_BuildingClass).write([0_u8; 32]);
    }
    pub unsafe fn to_StructType(this: *const Self) -> StructType {
        return (*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .Type;
    }
    pub unsafe fn Fetch_Anim_Control(this: *mut Self) -> *const BuildingTypeClass_AnimControlType {
        return (&mut (*(unsafe {
            CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class)
        }))
        .Anims[((*this).BState) as usize]
            as *mut BuildingTypeClass_AnimControlType)
            .cast_const();
    }
    pub unsafe fn INI_Name() -> *mut c_char {
        return (c"STRUCTURES".as_ptr()).cast_mut();
    }
    unsafe fn Receive_Message(
        &mut self,
        from: *mut RadioClass,
        message: RadioMessageType,
        param: *mut i32,
    ) -> RadioMessageType {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        'switch: {
            match { (message as i32) } {
                __v if __v == (RadioMessageType_RADIO_CAN_LOAD as i32) => {
                    (unsafe {
                        RadioClass::Receive_Message(
                            ((self as *mut BuildingClass) as *mut RadioClass),
                            from,
                            message,
                            param,
                        )
                    });
                    if !(unsafe {
                        HouseClass::Is_Ally_14(
                            &raw const (*(self.House).cast_const()),
                            (from as *const ObjectClass),
                        )
                    }) {
                        return (RadioMessageType_RADIO_STATIC);
                    }
                    if ((((self.Mission as i32) == (MissionType_MISSION_CONSTRUCTION as i32))
                        || ((self.Mission as i32) == (MissionType_MISSION_DECONSTRUCTION as i32)))
                        || ((self.BState as i32) == (BStateType_BSTATE_CONSTRUCTION as i32)))
                        || (((!((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut ScenarioInit_60,
                        )) != 0))
                            && (((*(unsafe {
                                CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .Type as i32)
                                != (StructType_STRUCT_REFINERY as i32)))
                            && (unsafe {
                                RadioClass::In_Radio_Contact(
                                    ((self as *mut BuildingClass) as *mut RadioClass),
                                )
                            }))
                    {
                        return (RadioMessageType_RADIO_NEGATIVE);
                    }
                    'switch_2: {
                        match {
                            ((*(unsafe {
                                CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .Type as i32)
                        } {
                            __v if __v == (StructType_STRUCT_AIRSTRIP as i32) => {
                                if (((unsafe {
                                    AbstractClass::What_Am_I(
                                        &raw const (*(from as *const AbstractClass)),
                                    )
                                }) as i32)
                                    == (RTTIType_RTTI_AIRCRAFT as i32))
                                    && ((*(*(from as *const AircraftClass)).Class)
                                        .get_IsFixedWing()
                                        != 0)
                                {
                                    return (RadioMessageType_RADIO_ROGER);
                                }
                                break 'switch_2;
                            }
                            __v if __v == (StructType_STRUCT_HELIPAD as i32) => {
                                if (((unsafe {
                                    AbstractClass::What_Am_I(
                                        &raw const (*(from as *const AbstractClass)),
                                    )
                                }) as i32)
                                    == (RTTIType_RTTI_AIRCRAFT as i32))
                                    && (!((*(*(from as *const AircraftClass)).Class)
                                        .get_IsFixedWing()
                                        != 0))
                                {
                                    return (RadioMessageType_RADIO_ROGER);
                                }
                                break 'switch_2;
                            }
                            __v if __v == (StructType_STRUCT_REPAIR as i32) => {
                                if (((unsafe {
                                    AbstractClass::What_Am_I(
                                        &raw const (*(from as *const AbstractClass)),
                                    )
                                }) as i32)
                                    == (RTTIType_RTTI_UNIT as i32))
                                    || (((unsafe {
                                        AbstractClass::What_Am_I(
                                            &raw const (*(from as *const AbstractClass)),
                                        )
                                    }) as i32)
                                        == (RTTIType_RTTI_AIRCRAFT as i32))
                                {
                                    if (((unsafe {
                                        RadioClass::Transmit_Message_8(
                                            ((self as *mut BuildingClass) as *mut RadioClass),
                                            RadioMessageType_RADIO_ON_DEPOT,
                                            (from as *mut RadioClass),
                                        )
                                    }) as i32)
                                        != (RadioMessageType_RADIO_ROGER as i32))
                                    {
                                        return (RadioMessageType_RADIO_ROGER);
                                    }
                                }
                                return (RadioMessageType_RADIO_NEGATIVE);
                            }
                            __v if __v == (StructType_STRUCT_REFINERY as i32) => {
                                if ((((unsafe {
                                    AbstractClass::What_Am_I(
                                        &raw const (*(from as *const AbstractClass)),
                                    )
                                }) as i32)
                                    == (RTTIType_RTTI_UNIT as i32))
                                    && (unsafe {
                                        UnitClass::operator_eq(
                                            &raw const (*(from as *mut UnitClass)),
                                            UnitType_UNIT_HARVESTER,
                                        )
                                    }))
                                    && (((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_60,
                                    )) != 0)
                                        || (!(unsafe {
                                            TechnoClass::Is_Something_Attached(
                                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                            )
                                        })))
                                {
                                    return (if ((unsafe {
                                        RadioClass::Contact_With_Whom(
                                            ((self as *mut BuildingClass) as *mut RadioClass),
                                        )
                                    }) != (from as *mut TechnoClass))
                                    {
                                        RadioMessageType_RADIO_ROGER
                                    } else {
                                        RadioMessageType_RADIO_NEGATIVE
                                    });
                                }
                                break 'switch_2;
                            }
                            _ => {
                                break 'switch_2;
                            }
                        }
                    };
                    return (RadioMessageType_RADIO_STATIC);
                }
                __v if __v == (RadioMessageType_RADIO_IM_IN as i32) => {
                    if ((self.Mission as i32) == (MissionType_MISSION_DECONSTRUCTION as i32)) {
                        return (RadioMessageType_RADIO_NEGATIVE);
                    }
                    'switch_3: {
                        match {
                            ((*(unsafe {
                                CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .Type as i32)
                        } {
                            __v if __v == (StructType_STRUCT_REPAIR as i32) => {
                                self.set_IsReadyToCommence((true as u32));
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        ((self as *mut BuildingClass) as *mut MissionClass),
                                        MissionType_MISSION_REPAIR,
                                    )
                                });
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*(from as *mut MissionClass)),
                                        MissionType_MISSION_SLEEP,
                                    )
                                });
                                return (RadioMessageType_RADIO_ROGER);
                            }
                            __v if __v == (StructType_STRUCT_AIRSTRIP as i32)
                                || __v == (StructType_STRUCT_HELIPAD as i32) =>
                            {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        ((self as *mut BuildingClass) as *mut MissionClass),
                                        MissionType_MISSION_REPAIR,
                                    )
                                });
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*(from as *mut MissionClass)),
                                        MissionType_MISSION_SLEEP,
                                    )
                                });
                                return (RadioMessageType_RADIO_ROGER);
                            }
                            __v if __v == (StructType_STRUCT_REFINERY as i32) => {
                                (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*(from as *mut MissionClass)),
                                        MissionType_MISSION_UNLOAD,
                                    )
                                });
                                return (RadioMessageType_RADIO_ROGER);
                            }
                            _ => {
                                break 'switch_3;
                            }
                        }
                    };
                    break 'switch;
                }
                __v if __v == (RadioMessageType_RADIO_DOCKING as i32) => {
                    (unsafe {
                        RadioClass::Receive_Message(
                            ((self as *mut BuildingClass) as *mut RadioClass),
                            from,
                            message,
                            param,
                        )
                    });
                    if (((unsafe {
                        BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                    }) as i32)
                        == (StructType_STRUCT_REFINERY as i32))
                        && ((self.BState as i32) != (BStateType_BSTATE_FULL as i32))
                    {
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_FULL,
                            )
                        });
                    }
                    if (((unsafe {
                        BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                    }) as i32)
                        == (StructType_STRUCT_REPAIR as i32))
                    {
                        if ((unsafe {
                            RadioClass::Contact_With_Whom(
                                ((self as *mut BuildingClass) as *mut RadioClass),
                            )
                        }) != (from as *mut TechnoClass))
                        {
                            if (((unsafe {
                                RadioClass::Transmit_Message_7(
                                    ((self as *mut BuildingClass) as *mut RadioClass),
                                    RadioMessageType_RADIO_ON_DEPOT,
                                )
                            }) as i32)
                                == (RadioMessageType_RADIO_ROGER as i32))
                            {
                                if (((unsafe {
                                    RadioClass::Transmit_Message_7(
                                        ((self as *mut BuildingClass) as *mut RadioClass),
                                        RadioMessageType_RADIO_NEED_REPAIR,
                                    )
                                }) as i32)
                                    == (RadioMessageType_RADIO_NEGATIVE as i32))
                                {
                                    (unsafe {
                                        RadioClass::Transmit_Message_7(
                                            ((self as *mut BuildingClass) as *mut RadioClass),
                                            RadioMessageType_RADIO_RUN_AWAY,
                                        )
                                    });
                                    (unsafe {
                                        RadioClass::Transmit_Message_7(
                                            ((self as *mut BuildingClass) as *mut RadioClass),
                                            RadioMessageType_RADIO_OVER_OUT,
                                        )
                                    });
                                    return (RadioMessageType_RADIO_ROGER);
                                }
                            }
                        }
                    }
                    if !(unsafe {
                        RadioClass::In_Radio_Contact(
                            ((self as *mut BuildingClass) as *mut RadioClass),
                        )
                    }) {
                        (unsafe {
                            RadioClass::Transmit_Message_8(
                                ((self as *mut BuildingClass) as *mut RadioClass),
                                RadioMessageType_RADIO_HELLO,
                                (from as *mut RadioClass),
                            )
                        });
                    }
                    if (((unsafe {
                        RadioClass::Transmit_Message_7(
                            ((self as *mut BuildingClass) as *mut RadioClass),
                            RadioMessageType_RADIO_NEED_TO_MOVE,
                        )
                    }) as i32)
                        == (RadioMessageType_RADIO_ROGER as i32))
                    {
                        'switch_4: {
                            match {
                                ((*(unsafe {
                                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                                }))
                                .Type as i32)
                            } {
                                __v if __v == (StructType_STRUCT_AIRSTRIP as i32) => {
                                    (*param) = ((unsafe {
                                        ObjectClass::As_Target(
                                            ((self as *mut BuildingClass) as *mut ObjectClass),
                                        )
                                    }) as i32);
                                    break 'switch_4;
                                }
                                __v if __v == (StructType_STRUCT_HELIPAD as i32) => {
                                    (*param) = ((unsafe {
                                        ObjectClass::As_Target(
                                            ((self as *mut BuildingClass) as *mut ObjectClass),
                                        )
                                    }) as i32);
                                    break 'switch_4;
                                }
                                __v if __v == (StructType_STRUCT_REPAIR as i32) => {
                                    (unsafe {
                                        RadioClass::Transmit_Message_7(
                                            ((self as *mut BuildingClass) as *mut RadioClass),
                                            RadioMessageType_RADIO_TETHER,
                                        )
                                    });
                                    (*param) = ((unsafe {
                                        As_Target_152(
                                            (unsafe {
                                                Coord_Cell_53((unsafe { self.Center_Coord() }))
                                            }),
                                        )
                                    }) as i32);
                                    break 'switch_4;
                                }
                                __v if __v == (StructType_STRUCT_REFINERY as i32) => {
                                    (*param) = ((unsafe {
                                        As_Target_152(
                                            (unsafe {
                                                Coord_Cell_53(
                                                    (unsafe {
                                                        Adjacent_Cell_150(
                                                            (unsafe { self.Center_Coord() }),
                                                            DirType_DIR_S,
                                                        )
                                                    }),
                                                )
                                            }),
                                        )
                                    }) as i32);
                                    break 'switch_4;
                                }
                                _ => {}
                            }
                        };
                        if (((unsafe {
                            RadioClass::Transmit_Message_6(
                                ((self as *mut BuildingClass) as *mut RadioClass),
                                RadioMessageType_RADIO_MOVE_HERE,
                                param,
                                std::ptr::null_mut(),
                            )
                        }) as i32)
                            == (RadioMessageType_RADIO_YEA_NOW_WHAT as i32))
                        {
                            (unsafe {
                                RadioClass::Transmit_Message_7(
                                    ((self as *mut BuildingClass) as *mut RadioClass),
                                    RadioMessageType_RADIO_TETHER,
                                )
                            });
                            if (((unsafe {
                                BuildingClass::to_StructType(
                                    &raw const (*(self as *mut BuildingClass)),
                                )
                            }) as i32)
                                == (StructType_STRUCT_REFINERY as i32))
                                && (((unsafe {
                                    RadioClass::Transmit_Message_8(
                                        ((self as *mut BuildingClass) as *mut RadioClass),
                                        RadioMessageType_RADIO_BACKUP_NOW,
                                        from,
                                    )
                                }) as i32)
                                    != (RadioMessageType_RADIO_ROGER as i32))
                            {
                                (unsafe { (*from).Scatter((0_u32), true, true) });
                            }
                        }
                    }
                    return (RadioMessageType_RADIO_ROGER);
                }
                __v if __v == (RadioMessageType_RADIO_ARE_REFINERY as i32) => {
                    if ((((unsafe {
                        TechnoClass::Is_Something_Attached(
                            ((self as *mut BuildingClass) as *mut TechnoClass),
                        )
                    }) || (unsafe {
                        RadioClass::In_Radio_Contact(
                            ((self as *mut BuildingClass) as *mut RadioClass),
                        )
                    })) || (self.get_IsInLimbo() != 0))
                        || (((*(unsafe {
                            CCPtr_HouseTypeClass_::operator_arrow(&raw const (*self.House).Class)
                        }))
                        .House as i32)
                            != ((unsafe { (*from).Owner() }) as i32)))
                        || (((unsafe {
                            BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                        }) as i32)
                            != (StructType_STRUCT_REFINERY as i32))
                    {
                        return (RadioMessageType_RADIO_NEGATIVE);
                    }
                    return (RadioMessageType_RADIO_ROGER);
                }
                __v if __v == (RadioMessageType_RADIO_BUILDING as i32) => {
                    (unsafe {
                        MissionClass::Assign_Mission(
                            ((self as *mut BuildingClass) as *mut MissionClass),
                            MissionType_MISSION_REPAIR,
                        )
                    });
                    (unsafe {
                        RadioClass::Receive_Message(
                            ((self as *mut BuildingClass) as *mut RadioClass),
                            from,
                            message,
                            param,
                        )
                    });
                    return (RadioMessageType_RADIO_ROGER);
                }
                __v if __v == (RadioMessageType_RADIO_COMPLETE as i32) => {
                    if ((self.Mission as i32) != (MissionType_MISSION_DECONSTRUCTION as i32)) {
                        (unsafe {
                            MissionClass::Assign_Mission(
                                ((self as *mut BuildingClass) as *mut MissionClass),
                                MissionType_MISSION_GUARD,
                            )
                        });
                    }
                    (unsafe {
                        RadioClass::Receive_Message(
                            ((self as *mut BuildingClass) as *mut RadioClass),
                            from,
                            message,
                            param,
                        )
                    });
                    return (RadioMessageType_RADIO_ROGER);
                }
                __v if __v == (RadioMessageType_RADIO_OVER_OUT as i32) => {
                    (unsafe {
                        BuildingClass::Begin_Mode(
                            (self as *mut BuildingClass),
                            BStateType_BSTATE_IDLE,
                        )
                    });
                    if (((unsafe {
                        BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                    }) as i32)
                        == (StructType_STRUCT_REPAIR as i32))
                    {
                        (unsafe {
                            MissionClass::Assign_Mission(
                                ((self as *mut BuildingClass) as *mut MissionClass),
                                MissionType_MISSION_GUARD,
                            )
                        });
                    }
                    (unsafe {
                        RadioClass::Receive_Message(
                            ((self as *mut BuildingClass) as *mut RadioClass),
                            from,
                            message,
                            param,
                        )
                    });
                    return (RadioMessageType_RADIO_ROGER);
                }
                __v if __v == (RadioMessageType_RADIO_UNLOADED as i32) => {
                    if (((unsafe {
                        BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                    }) as i32)
                        == (StructType_STRUCT_REPAIR as i32))
                    {
                        if ((unsafe {
                            TechnoClass::Distance_65(
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                (from as *const TechnoClass),
                            )
                        }) < (384))
                        {
                            return (RadioMessageType_RADIO_ROGER);
                        }
                    }
                    (unsafe {
                        RadioClass::Receive_Message(
                            ((self as *mut BuildingClass) as *mut RadioClass),
                            from,
                            message,
                            param,
                        )
                    });
                    if ((((unsafe {
                        BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                    }) as i32)
                        == (StructType_STRUCT_WEAP as i32))
                        || (((unsafe {
                            BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                        }) as i32)
                            == (StructType_STRUCT_AIRSTRIP as i32)))
                        || (((unsafe {
                            BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                        }) as i32)
                            == (StructType_STRUCT_REPAIR as i32))
                    {
                        return (RadioMessageType_RADIO_RUN_AWAY);
                    }
                    return (RadioMessageType_RADIO_ROGER);
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return (unsafe {
            RadioClass::Receive_Message(
                ((self as *mut BuildingClass) as *mut RadioClass),
                from,
                message,
                param,
            )
        });
    }
    unsafe fn Debug_Dump(&self, mono: *mut MonoClass) {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *const BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 0, 0) });
        (unsafe {
            MonoClass::Print(
                &raw mut (*mono),
                (unsafe { Text_String_209(0) }),
                Box::new([]),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                66,
                13,
                12,
                1,
                (if (self.get_IsRepairing() != 0) {
                    MonoClass_MonoType_INVERSE
                } else {
                    MonoClass_MonoType_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                66,
                14,
                12,
                1,
                (if (self.get_IsToRebuild() != 0) {
                    MonoClass_MonoType_INVERSE
                } else {
                    MonoClass_MonoType_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                66,
                15,
                12,
                1,
                (if (self.get_IsAllowedToSell() != 0) {
                    MonoClass_MonoType_INVERSE
                } else {
                    MonoClass_MonoType_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                66,
                16,
                12,
                1,
                (if (self.get_IsCharging() != 0) {
                    MonoClass_MonoType_INVERSE
                } else {
                    MonoClass_MonoType_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                66,
                17,
                12,
                1,
                (if (self.get_IsCharged() != 0) {
                    MonoClass_MonoType_INVERSE
                } else {
                    MonoClass_MonoType_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                66,
                18,
                12,
                1,
                (if (self.get_IsJamming() != 0) {
                    MonoClass_MonoType_INVERSE
                } else {
                    MonoClass_MonoType_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                66,
                19,
                12,
                1,
                (if (self.get_IsJammed() != 0) {
                    MonoClass_MonoType_INVERSE
                } else {
                    MonoClass_MonoType_NORMAL
                } as i32),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 1, 11) });
        if !(unsafe { CCPtr_FactoryClass_::to_pmutFactoryClass(&raw const self.Factory) }).is_null()
        {
            (unsafe {
                MonoClass::Printf(
                    &raw mut (*mono),
                    c"%s %d%%".as_ptr(),
                    Box::new([
                        CrtArg::Str(
                            ((*(unsafe {
                                TechnoClass::Class_Of(
                                    &raw const (*(unsafe {
                                        FactoryClass::Get_Object(
                                            &raw const (*(unsafe {
                                                CCPtr_FactoryClass_::operator_arrow(
                                                    &raw const self.Factory,
                                                )
                                            })
                                            .cast_const()),
                                        )
                                    })
                                    .cast_const()),
                                )
                            }))
                            .IniName
                            .as_ptr()) as *const c_char,
                        ),
                        (((100)
                            * (unsafe {
                                FactoryClass::Completion(
                                    &raw mut (*(unsafe {
                                        CCPtr_FactoryClass_::operator_arrow(&raw const self.Factory)
                                    })),
                                )
                            }))
                            / (anon_49_STEP_COUNT as i32))
                            .into(),
                    ]),
                )
            });
        }
        (unsafe {
            TechnoClass::Debug_Dump(
                ((self as *const BuildingClass) as *const TechnoClass).cast_const(),
                mono,
            )
        });
    }
    unsafe fn Draw_It(&self, x: i32, y: i32, window: WindowNumberType) {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *const BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        let shapefile: *const c_void = (unsafe { self.Get_Image_Data() });
        if (shapefile).is_null() {
            return;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_134)) =
            ((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
                .get_IsTheater() as i32);
        (unsafe {
            Techno_Draw_Object_153(
                shapefile,
                (unsafe { BuildingClass::Shape_Number((self as *const BuildingClass)) }),
                x,
                y,
                window,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_134)) = (false as i32);
        if ((self.BState as i32) != (BStateType_BSTATE_CONSTRUCTION as i32)) {
            if ((((((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_WEAP as i32))
                && (self.get_IsTethered() != 0))
                && (unsafe {
                    RadioClass::In_Radio_Contact(
                        ((self as *const BuildingClass) as *const RadioClass),
                    )
                }))
                && (!((*(unsafe {
                    RadioClass::Contact_With_Whom(
                        ((self as *const BuildingClass) as *const RadioClass),
                    )
                }))
                .get_IsInLimbo()
                    != 0)))
                && (((unsafe {
                    AbstractClass::What_Am_I(
                        &raw const (*(unsafe {
                            RadioClass::Contact_With_Whom(
                                ((self as *const BuildingClass) as *const RadioClass),
                            )
                        } as *const AbstractClass)),
                    )
                }) as i32)
                    != (RTTIType_RTTI_BUILDING as i32))
            {
                let contact: *mut TechnoClass = (unsafe {
                    RadioClass::Contact_With_Whom(
                        ((self as *const BuildingClass) as *const RadioClass),
                    )
                });
                assert!(((*contact).get_IsActive() != 0));
                let xxx: i32 = ((x)
                    + ((unsafe {
                        Lepton_To_Pixel_154(
                            (unsafe {
                                Coord_X_115(
                                    (unsafe {
                                        TechnoClass::Render_Coord(
                                            &raw const (*(contact).cast_const()),
                                        )
                                    }),
                                )
                            }),
                        )
                    }) - (unsafe {
                        Lepton_To_Pixel_154(
                            (unsafe {
                                Coord_X_115(
                                    (unsafe {
                                        TechnoClass::Render_Coord(
                                            ((self as *const BuildingClass) as *const TechnoClass),
                                        )
                                    }),
                                )
                            }),
                        )
                    })));
                let yyy: i32 = ((y)
                    + ((unsafe {
                        Lepton_To_Pixel_154(
                            (unsafe {
                                Coord_Y_116(
                                    (unsafe {
                                        TechnoClass::Render_Coord(
                                            &raw const (*(contact).cast_const()),
                                        )
                                    }),
                                )
                            }),
                        )
                    }) - (unsafe {
                        Lepton_To_Pixel_154(
                            (unsafe {
                                Coord_Y_116(
                                    (unsafe {
                                        TechnoClass::Render_Coord(
                                            ((self as *const BuildingClass) as *const TechnoClass),
                                        )
                                    }),
                                )
                            }),
                        )
                    })));
                (unsafe {
                    TechnoClass::Draw_It(&raw const (*(contact).cast_const()), xxx, yyy, window)
                });
                (*contact).set_IsToDisplay((false as u32));
            }
            if ((((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_WEAP as i32))
                || (((unsafe {
                    BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
                }) as i32)
                    == (StructType_STRUCT_FAKEWEAP as i32)))
            {
                let mut shapenum: i32 = (unsafe {
                    TechnoClass::Door_Stage(((self as *const BuildingClass) as *const TechnoClass))
                });
                if {
                    let mut __tmp_31: fixed = std::mem::zeroed();
                    (unsafe {
                        (*{
                            (unsafe { self.Health_Ratio(&raw mut __tmp_31) });
                            &mut __tmp_31
                        }) <= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_61))
                            .ConditionYellow)
                    })
                } {
                    shapenum += 4;
                }
                (unsafe {
                    Techno_Draw_Object_Virtual_155(
                        (*(unsafe {
                            CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .WarFactoryOverlay,
                        shapenum,
                        x,
                        y,
                        window,
                        DirType_DIR_N,
                        256,
                        c"WEAP2".as_ptr(),
                    )
                });
            }
            if (self.get_IsRepairing() != 0) && (self.get_IsWrenchVisible() != 0) {
                (unsafe {
                    CC_Draw_Shape_156(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SelectShapes_50)),
                        0,
                        x,
                        y,
                        window,
                        ((2) | (1)),
                    )
                });
            }
        }
        (unsafe {
            TechnoClass::Draw_It(
                ((self as *const BuildingClass) as *const TechnoClass).cast_const(),
                x,
                y,
                window,
            )
        });
        if ((((unsafe { self.Spied_By() })
            & (((1)
                << (((*(unsafe {
                    CCPtr_HouseTypeClass_::operator_arrow(
                        &raw const (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut PlayerPtr_58,
                        )))
                        .Class,
                    )
                }))
                .House) as i32)) as u32))
            != 0)
            && (unsafe {
                TechnoClass::Is_Selected_By_Player(
                    ((self as *const BuildingClass) as *const TechnoClass),
                )
            }))
            || (((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_62)).Type as i32)
                    != (GameEnum_GAME_NORMAL as i32)))
        {
            let mut factory: *mut FactoryClass = std::ptr::null_mut();
            if ((*self.House).get_IsHuman() != 0) {
                factory = (unsafe {
                    let _type_: RTTIType = (*(unsafe {
                        CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                    }))
                    .ToBuild;
                    HouseClass::Fetch_Factory(&raw mut (*self.House), _type_)
                });
            } else {
                factory =
                    (unsafe { CCPtr_FactoryClass_::to_pmutFactoryClass(&raw const self.Factory) });
            }
            if !((factory).is_null()) {
                let obj: *mut TechnoClass =
                    (unsafe { FactoryClass::Get_Object(&raw const (*(factory).cast_const())) });
                if !((obj).is_null()) {
                    let remapper: *const c_void = (unsafe {
                        let _remap: RemapType = (*(unsafe {
                            TechnoClass::Techno_Type_Class(&raw const (*(obj).cast_const()))
                        }))
                        .Remap;
                        HouseClass::Remap_Table(
                            &raw const (*((*obj).House).cast_const()),
                            false,
                            _remap,
                        )
                    });
                    (unsafe {
                        let _flags: i32 =
                            (((2) | (1)) | (if (!((remapper).is_null())) { 4 } else { 0 }));
                        let _remapper: *const c_void = remapper;
                        CC_Draw_Shape_157(
                            (unsafe {
                                TechnoTypeClass::Get_Cameo_Data(
                                    &raw const (*(unsafe {
                                        TechnoClass::Techno_Type_Class(
                                            &raw const (*(obj).cast_const()),
                                        )
                                    })),
                                )
                            }),
                            0,
                            x,
                            y,
                            window,
                            _flags,
                            _remapper,
                        )
                    });
                }
            }
        }
    }
    pub unsafe fn Shape_Number(this: *const Self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        assert!(((*this).get_IsActive() != 0));
        let mut shapenum: i32 = (unsafe { TechnoClass::Fetch_Stage((this as *mut TechnoClass)) });
        if (((*this).BState as i32) == (BStateType_BSTATE_CONSTRUCTION as i32)) {
            if (((*this).Mission as i32) == (MissionType_MISSION_DECONSTRUCTION as i32)) {
                shapenum = (((((*(unsafe {
                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class)
                }))
                .Anims[((*this).BState) as usize]
                    .Start)
                    + ((*(unsafe {
                        CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class)
                    }))
                    .Anims[((*this).BState) as usize]
                        .Count))
                    - (1))
                    - (shapenum));
            }
        } else {
            if (!((*this).get_IsOwnedByPlayer() != 0))
                && (((unsafe {
                    BuildingClass::to_StructType(&raw const (*(this as *const BuildingClass)))
                }) as i32)
                    == (StructType_STRUCT_CAMOPILLBOX as i32))
            {
                shapenum += 1;
            }
            if (((unsafe {
                BuildingClass::to_StructType(&raw const (*(this as *const BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_TESLA as i32))
            {
                if ((*this).get_IsCharged() != 0) {
                    shapenum = 3;
                } else {
                    if ((*this).get_IsCharging() != 0) {
                        shapenum =
                            (unsafe { TechnoClass::Fetch_Stage((this as *mut TechnoClass)) });
                    } else {
                        shapenum = 0;
                    }
                }
            }
            if ((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .get_IsTurretEquipped()
                != 0)
            {
                shapenum = (*std::cell::LazyCell::force_mut(&mut *&raw mut BodyShape_48))[(unsafe {
                    Dir_To_32_210(
                        (unsafe { FacingClass::Current(&raw const (*this).PrimaryFacing) }),
                    )
                })
                    as usize];
                if (((unsafe {
                    BuildingClass::to_StructType(&raw const (*(this as *const BuildingClass)))
                }) as i32)
                    == (StructType_STRUCT_SAM as i32))
                {
                    if {
                        let mut __tmp_37: fixed = std::mem::zeroed();
                        (unsafe {
                            (*{
                                (unsafe { (*this).Health_Ratio(&raw mut __tmp_37) });
                                &mut __tmp_37
                            }) <= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_61))
                                .ConditionYellow)
                        })
                    } {
                        shapenum += 35;
                    }
                } else {
                    if ((*this).get_IsInRecoilState() != 0) {
                        shapenum += 32;
                    }
                    if {
                        let mut __tmp_38: fixed = std::mem::zeroed();
                        (unsafe {
                            (*{
                                (unsafe { (*this).Health_Ratio(&raw mut __tmp_38) });
                                &mut __tmp_38
                            }) <= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_61))
                                .ConditionYellow)
                        })
                    } {
                        shapenum += 64;
                    }
                }
            } else {
                if (((unsafe {
                    BuildingClass::to_StructType(&raw const (*(this as *const BuildingClass)))
                }) as i32)
                    == (StructType_STRUCT_WEAP as i32))
                    || (((unsafe {
                        BuildingClass::to_StructType(&raw const (*(this as *const BuildingClass)))
                    }) as i32)
                        == (StructType_STRUCT_FAKEWEAP as i32))
                {
                    shapenum = 0;
                    if {
                        let mut __tmp_39: fixed = std::mem::zeroed();
                        (unsafe {
                            (*{
                                (unsafe { (*this).Health_Ratio(&raw mut __tmp_39) });
                                &mut __tmp_39
                            }) <= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_61))
                                .ConditionYellow)
                        })
                    } {
                        shapenum = 1;
                    }
                } else {
                    if (((unsafe {
                        BuildingClass::to_StructType(&raw const (*(this as *const BuildingClass)))
                    }) as i32)
                        == (StructType_STRUCT_STORAGE as i32))
                    {
                        let mut level: i32 = 0;
                        if ((*(*this).House).Capacity != 0) {
                            level =
                                ((((*(*this).House).Tiberium) * (5)) / ((*(*this).House).Capacity));
                        }
                        shapenum += (unsafe { Bound_140(level, 0, 4) });
                        if {
                            let mut __tmp_40: fixed = std::mem::zeroed();
                            (unsafe {
                                (*{
                                    (unsafe { (*this).Health_Ratio(&raw mut __tmp_40) });
                                    &mut __tmp_40
                                }) <= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_61))
                                    .ConditionYellow)
                            })
                        } {
                            shapenum += 5;
                        }
                    } else {
                        if {
                            let mut __tmp_41: fixed = std::mem::zeroed();
                            (unsafe {
                                (*{
                                    (unsafe { (*this).Health_Ratio(&raw mut __tmp_41) });
                                    &mut __tmp_41
                                }) <= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_61))
                                    .ConditionYellow)
                            })
                        } {
                            if (((unsafe {
                                BuildingClass::to_StructType(
                                    &raw const (*(this as *const BuildingClass)),
                                )
                            }) as i32)
                                == (StructType_STRUCT_CHRONOSPHERE as i32))
                            {
                                shapenum += 29;
                            } else {
                                let mut last1: i32 = (((*(unsafe {
                                    CCPtr_BuildingTypeClass_::operator_arrow(
                                        &raw const (*this).Class,
                                    )
                                }))
                                .Anims[(BStateType_BSTATE_IDLE) as usize]
                                    .Start)
                                    + ((*(unsafe {
                                        CCPtr_BuildingTypeClass_::operator_arrow(
                                            &raw const (*this).Class,
                                        )
                                    }))
                                    .Anims
                                        [(BStateType_BSTATE_IDLE) as usize]
                                        .Count));
                                let mut last2: i32 = (((*(unsafe {
                                    CCPtr_BuildingTypeClass_::operator_arrow(
                                        &raw const (*this).Class,
                                    )
                                }))
                                .Anims[(BStateType_BSTATE_ACTIVE) as usize]
                                    .Start)
                                    + ((*(unsafe {
                                        CCPtr_BuildingTypeClass_::operator_arrow(
                                            &raw const (*this).Class,
                                        )
                                    }))
                                    .Anims
                                        [(BStateType_BSTATE_ACTIVE) as usize]
                                        .Count));
                                let mut largest: i32 = (if ((last1) > (last2)) {
                                    (last1)
                                } else {
                                    (last2)
                                });
                                last2 = (((*(unsafe {
                                    CCPtr_BuildingTypeClass_::operator_arrow(
                                        &raw const (*this).Class,
                                    )
                                }))
                                .Anims[(BStateType_BSTATE_AUX1) as usize]
                                    .Start)
                                    + ((*(unsafe {
                                        CCPtr_BuildingTypeClass_::operator_arrow(
                                            &raw const (*this).Class,
                                        )
                                    }))
                                    .Anims
                                        [(BStateType_BSTATE_AUX1) as usize]
                                        .Count));
                                largest = (if ((largest) > (last2)) {
                                    (largest)
                                } else {
                                    (last2)
                                });
                                last2 = (((*(unsafe {
                                    CCPtr_BuildingTypeClass_::operator_arrow(
                                        &raw const (*this).Class,
                                    )
                                }))
                                .Anims[(BStateType_BSTATE_AUX2) as usize]
                                    .Start)
                                    + ((*(unsafe {
                                        CCPtr_BuildingTypeClass_::operator_arrow(
                                            &raw const (*this).Class,
                                        )
                                    }))
                                    .Anims
                                        [(BStateType_BSTATE_AUX2) as usize]
                                        .Count));
                                largest = (if ((largest) > (last2)) {
                                    (largest)
                                } else {
                                    (last2)
                                });
                                shapenum += largest;
                            }
                        }
                    }
                }
            }
        }
        return (shapenum);
    }
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (unsafe { TechnoClass::Mark(((self as *mut BuildingClass) as *mut TechnoClass), mark) })
        {
            let mut offset: *const i16 = (unsafe { self.Overlap_List(false) });
            let occupy: *const i16 = (unsafe {
                TechnoClass::Occupy_List(((self as *mut BuildingClass) as *mut TechnoClass), true)
            });
            let mut cell: i16 = (unsafe { Coord_Cell_53(self.Coord) });
            let mut bib: SmudgeType = (0 as c_char);
            'switch: {
                match { (mark as i32) } {
                    __v if __v == (MarkType_MARK_UP as i32) => {
                        (unsafe {
                            MapClass::Pick_Up(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                                cell,
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                            )
                        });
                        if (unsafe {
                            BuildingTypeClass::Bib_And_Offset(
                                &raw const (*(unsafe {
                                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                                })
                                .cast_const()),
                                &mut bib,
                                &mut cell,
                            )
                        }) {
                            let smudge: *mut SmudgeClass = {
                                let mut __p: *mut SmudgeClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                SmudgeClass::construct_1(__p, bib);
                                __p
                            };
                            if !((smudge).is_null()) {
                                (unsafe {
                                    SmudgeClass::Disown(
                                        &raw mut (*(smudge as *mut SmudgeClass)),
                                        cell,
                                    )
                                });
                                {
                                    let mut __p = smudge;
                                    if !__p.is_null() {
                                        ::std::mem::drop(Box::from_raw(__p))
                                    }
                                };
                            }
                        }
                        break 'switch;
                    }
                    __v if __v == (MarkType_MARK_DOWN as i32) => {
                        if ((*(unsafe {
                            CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .get_IsWall()
                            != 0)
                        {
                            'switch_5: {
                                match {
                                    ((*(unsafe {
                                        CCPtr_BuildingTypeClass_::operator_arrow(
                                            &raw const self.Class,
                                        )
                                    }))
                                    .Type as i32)
                                } {
                                    __v if __v == (StructType_STRUCT_BRICK_WALL as i32) => {
                                        {
                                            let mut __p: *mut OverlayClass =
                                                Box::leak(Box::new(std::mem::zeroed()));
                                            OverlayClass::construct_1(
                                                __p,
                                                OverlayType_OVERLAY_BRICK_WALL,
                                                cell,
                                                (*(unsafe {
                                                    CCPtr_HouseTypeClass_::operator_arrow(
                                                        &raw const (*self.House).Class,
                                                    )
                                                }))
                                                .House,
                                            );
                                            __p
                                        };
                                        break 'switch_5;
                                    }
                                    __v if __v == (StructType_STRUCT_BARBWIRE_WALL as i32) => {
                                        {
                                            let mut __p: *mut OverlayClass =
                                                Box::leak(Box::new(std::mem::zeroed()));
                                            OverlayClass::construct_1(
                                                __p,
                                                OverlayType_OVERLAY_BARBWIRE_WALL,
                                                cell,
                                                (*(unsafe {
                                                    CCPtr_HouseTypeClass_::operator_arrow(
                                                        &raw const (*self.House).Class,
                                                    )
                                                }))
                                                .House,
                                            );
                                            __p
                                        };
                                        break 'switch_5;
                                    }
                                    __v if __v == (StructType_STRUCT_SANDBAG_WALL as i32) => {
                                        {
                                            let mut __p: *mut OverlayClass =
                                                Box::leak(Box::new(std::mem::zeroed()));
                                            OverlayClass::construct_1(
                                                __p,
                                                OverlayType_OVERLAY_SANDBAG_WALL,
                                                cell,
                                                (*(unsafe {
                                                    CCPtr_HouseTypeClass_::operator_arrow(
                                                        &raw const (*self.House).Class,
                                                    )
                                                }))
                                                .House,
                                            );
                                            __p
                                        };
                                        break 'switch_5;
                                    }
                                    __v if __v == (StructType_STRUCT_WOOD_WALL as i32) => {
                                        {
                                            let mut __p: *mut OverlayClass =
                                                Box::leak(Box::new(std::mem::zeroed()));
                                            OverlayClass::construct_1(
                                                __p,
                                                OverlayType_OVERLAY_WOOD_WALL,
                                                cell,
                                                (*(unsafe {
                                                    CCPtr_HouseTypeClass_::operator_arrow(
                                                        &raw const (*self.House).Class,
                                                    )
                                                }))
                                                .House,
                                            );
                                            __p
                                        };
                                        break 'switch_5;
                                    }
                                    __v if __v == (StructType_STRUCT_CYCLONE_WALL as i32) => {
                                        {
                                            let mut __p: *mut OverlayClass =
                                                Box::leak(Box::new(std::mem::zeroed()));
                                            OverlayClass::construct_1(
                                                __p,
                                                OverlayType_OVERLAY_CYCLONE_WALL,
                                                cell,
                                                (*(unsafe {
                                                    CCPtr_HouseTypeClass_::operator_arrow(
                                                        &raw const (*self.House).Class,
                                                    )
                                                }))
                                                .House,
                                            );
                                            __p
                                        };
                                        break 'switch_5;
                                    }
                                    __v if __v == (StructType_STRUCT_FENCE as i32) => {
                                        {
                                            let mut __p: *mut OverlayClass =
                                                Box::leak(Box::new(std::mem::zeroed()));
                                            OverlayClass::construct_1(
                                                __p,
                                                OverlayType_OVERLAY_FENCE,
                                                cell,
                                                (*(unsafe {
                                                    CCPtr_HouseTypeClass_::operator_arrow(
                                                        &raw const (*self.House).Class,
                                                    )
                                                }))
                                                .House,
                                            );
                                            __p
                                        };
                                        break 'switch_5;
                                    }
                                    _ => {
                                        break 'switch_5;
                                    }
                                }
                            };
                            (unsafe {
                                RadioClass::Transmit_Message_7(
                                    ((self as *mut BuildingClass) as *mut RadioClass),
                                    RadioMessageType_RADIO_OVER_OUT,
                                )
                            });
                            {
                                let mut __p = (self as *mut BuildingClass);
                                if !__p.is_null() {
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                        } else {
                            if (((unsafe { self.Can_Enter_Cell(cell, FacingType_FACING_NONE) })
                                as i32)
                                == (MoveType_MOVE_OK as i32))
                            {
                                let mut newcell: i16 = cell;
                                if (unsafe {
                                    BuildingTypeClass::Bib_And_Offset(
                                        &raw const (*(unsafe {
                                            CCPtr_BuildingTypeClass_::operator_arrow(
                                                &raw const self.Class,
                                            )
                                        })
                                        .cast_const()),
                                        &mut bib,
                                        &mut newcell,
                                    )
                                }) {
                                    {
                                        let mut __p: *mut SmudgeClass =
                                            Box::leak(Box::new(std::mem::zeroed()));
                                        SmudgeClass::construct_3(
                                            __p,
                                            bib,
                                            (unsafe { Cell_Coord_120(newcell) }),
                                            if ((*(unsafe {
                                                CCPtr_BuildingTypeClass_::operator_arrow(
                                                    &raw const self.Class,
                                                )
                                            }))
                                            .get_IsBase()
                                                != 0)
                                            {
                                                (*(unsafe {
                                                    CCPtr_HouseTypeClass_::operator_arrow(
                                                        &raw const (*self.House).Class,
                                                    )
                                                }))
                                                .House
                                            } else {
                                                HousesType_HOUSE_NONE
                                            },
                                        );
                                        __p
                                    };
                                }
                                (unsafe {
                                    MapClass::Place_Down(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_56,
                                        )),
                                        cell,
                                        ((self as *mut BuildingClass) as *mut TechnoClass),
                                    )
                                });
                            } else {
                                return (false);
                            }
                        }
                        break 'switch;
                    }
                    __v if __v == 3 => {
                        (unsafe {
                            MapClass::Refresh_Cells(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                                cell,
                                (unsafe { self.Overlap_List(true) }),
                            )
                        });
                        break 'switch;
                    }
                    _ => {
                        (unsafe {
                            MapClass::Refresh_Cells(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                                cell,
                                (unsafe { self.Overlap_List(false) }),
                            )
                        });
                        (unsafe {
                            MapClass::Refresh_Cells(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                                cell,
                                occupy,
                            )
                        });
                        break 'switch;
                    }
                }
            };
            return (true);
        }
        return (false);
    }
    unsafe fn AI(&mut self) {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        (unsafe { BuildingClass::Animation_AI((self as *mut BuildingClass)) });
        if (self.get_IsReadyToCommence() != 0)
            && ((self.BState as i32) != (BStateType_BSTATE_CONSTRUCTION as i32))
        {
            if (unsafe { self.Commence() }) {
                self.set_IsReadyToCommence((false as u32));
            }
        }
        (unsafe { TechnoClass::AI(((self as *mut BuildingClass) as *mut TechnoClass)) });
        if !(self.get_IsActive() != 0) {
            return;
        }
        if !(self.Ammo != 0) {
            self.Ammo =
                (*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
                    .MaxAmmo;
        }
        if (self.get_IsReadyToCommence() != 0) {
            if (unsafe { self.Commence() }) {
                self.set_IsReadyToCommence((false as u32));
            }
        }
        if ((self.QueueBState as i32) != (BStateType_BSTATE_NONE as i32)) {
            if ((self.BState as i32) != (self.QueueBState as i32)) {
                self.BState = self.QueueBState;
                let ctrl: *const BuildingTypeClass_AnimControlType =
                    (unsafe { BuildingClass::Fetch_Anim_Control((self as *mut BuildingClass)) });
                if ((self.BState as i32) == (BStateType_BSTATE_CONSTRUCTION as i32))
                    || ((self.BState as i32) == (BStateType_BSTATE_IDLE as i32))
                {
                    (unsafe {
                        TechnoClass::Set_Rate(
                            ((self as *mut BuildingClass) as *mut TechnoClass),
                            (unsafe {
                                GameOptionsClass::Normalize_Delay(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Options_94,
                                    )),
                                    (*ctrl).Rate,
                                )
                            }),
                        )
                    });
                } else {
                    (unsafe {
                        TechnoClass::Set_Rate(
                            ((self as *mut BuildingClass) as *mut TechnoClass),
                            (*ctrl).Rate,
                        )
                    });
                }
                (unsafe {
                    TechnoClass::Set_Stage(
                        ((self as *mut BuildingClass) as *mut TechnoClass),
                        (*ctrl).Start,
                    )
                });
            }
            self.QueueBState = BStateType_BSTATE_NONE;
        }
        if ((self.Strength as i32) != (self.LastStrength)) {
            let oldpower: i32 =
                (unsafe { BuildingClass::Power_Output((self as *mut BuildingClass).cast_const()) });
            self.LastStrength = (self.Strength as i32);
            let newpower: i32 =
                (unsafe { BuildingClass::Power_Output((self as *mut BuildingClass).cast_const()) });
            (unsafe {
                HouseClass::Adjust_Power(&raw mut (*self.House), ((newpower) - (oldpower)))
            });
        }
        if ((self.Strength as i32) == (0)) {
            if ((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const self.CountDown) })
                == (0_u32))
            {
                (unsafe { self.Limbo() });
                (unsafe {
                    let _source: u16 = self.WhomToRepay;
                    BuildingClass::Drop_Debris((self as *mut BuildingClass), _source)
                });
                {
                    let mut __p = (self as *mut BuildingClass);
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            };
            return;
        }
        (unsafe { BuildingClass::Charging_AI((self as *mut BuildingClass)) });
        (unsafe { BuildingClass::Repair_AI((self as *mut BuildingClass)) });
        (unsafe { BuildingClass::Factory_AI((self as *mut BuildingClass)) });
        if (self.get_IsGoingToBlow() != 0)
            && ((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const self.CountDown) })
                == (0_u32))
        {
            let object_type: *const TechnoTypeClass = (unsafe {
                TechnoClass::Techno_Type_Class(((self as *mut BuildingClass) as *mut TechnoClass))
            });
            if !(object_type).is_null() {
                let saboteur: *mut TechnoClass =
                    (unsafe { TechnoClass::As_Techno_4(self.WhomToRepay) });
                if (((!(saboteur).is_null()) && ((*saboteur).get_IsActive() != 0))
                    && (!((*saboteur).House).is_null()))
                    && ((*(*saboteur).House).get_IsHuman() != 0)
                {
                    (unsafe {
                        On_Achievement_Event_167(
                            (*saboteur).House,
                            c"BUILDING_DESTROYED_C4".as_ptr(),
                            (*object_type).IniName.as_ptr(),
                        )
                    });
                }
            }
            let mut damage: i32 = (self.Strength as i32);
            (unsafe {
                let _source: *mut TechnoClass =
                    (unsafe { TechnoClass::As_Techno_4(self.WhomToRepay) });
                self.Take_Damage(&mut damage, 0, WarheadType_WARHEAD_FIRE, _source, true)
            });
            if !(self.get_IsActive() != 0) {
                return;
            }
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
        }
        (unsafe { BuildingClass::Rotation_AI((self as *mut BuildingClass)) });
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_GAP as i32))
        {
            if ((self.Arm as i32) == (0)) {
                self.set_IsJamming((false as u32));
                self.Arm = (((unsafe {
                    operator_mul_16(
                        ((15) * (60)),
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_61)).GapRegenInterval,
                    )
                }) + (unsafe { Random_Pick_125(1, 15) })) as u8);
            }
            if !(self.get_IsJamming() != 0) {
                if ((unsafe {
                    HouseClass::Power_Fraction(&raw const (*(self.House).cast_const()))
                }) >= (1))
                {
                    (unsafe {
                        let _cell: i16 =
                            (unsafe { Coord_Cell_53((unsafe { self.Center_Coord() })) });
                        let _house: *mut HouseClass = self.House;
                        MapClass::Jam_From(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                            _cell,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_61))
                                .GapShroudRadius,
                            _house,
                        )
                    });
                    self.set_IsJamming((true as u32));
                }
            } else {
                if ((unsafe {
                    HouseClass::Power_Fraction(&raw const (*(self.House).cast_const()))
                }) < (1))
                {
                    self.set_IsJamming((false as u32));
                    (unsafe {
                        let _cell: i16 =
                            (unsafe { Coord_Cell_53((unsafe { self.Center_Coord() })) });
                        let _house: *mut HouseClass = self.House;
                        MapClass::UnJam_From(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                            _cell,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_61))
                                .GapShroudRadius,
                            _house,
                        )
                    });
                }
            }
        }
        if ((((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_RADAR as i32))
            || (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_SAM as i32)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0)) % (15)) == (0))
        {
            self.set_IsJammed((false as u32));
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_UnitClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_67)),
                        )
                    }))
                {
                    'for_body: {
                        let obj: *mut UnitClass = (*(unsafe {
                            DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_67)),
                                index,
                            )
                        }));
                        if ((((!((obj).is_null())) && (!((*obj).get_IsInLimbo() != 0)))
                            && (!(unsafe {
                                let _house: *const HouseClass = (self.House).cast_const();
                                HouseClass::Is_Ally_12(
                                    &raw const (*((*obj).House).cast_const()),
                                    _house,
                                )
                            })))
                            && ((*(*obj).Class).get_IsJammer() != 0))
                            && ((unsafe {
                                TechnoClass::Distance_65(
                                    ((self as *mut BuildingClass) as *mut TechnoClass),
                                    (obj as *const TechnoClass),
                                )
                            }) <= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_61))
                                .RadarJamRadius as i32))
                        {
                            self.set_IsJammed((true as u32));
                            break 'loop_;
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        if (((((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_CHRONOSPHERE as i32))
            && ((self.BState as i32) == (BStateType_BSTATE_ACTIVE as i32)))
            && ((self.QueueBState as i32) == (BStateType_BSTATE_NONE as i32)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_63)).FadeTimer) == (0))
        {
            (unsafe {
                BuildingClass::Begin_Mode((self as *mut BuildingClass), BStateType_BSTATE_IDLE)
            });
        }
    }
    unsafe fn Unlimbo(&mut self, mut coord: u32, dir: DirType) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if ((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
            .get_IsWall()
            != 0)
        {
            if (((unsafe {
                self.Can_Enter_Cell((unsafe { Coord_Cell_53(coord) }), FacingType_FACING_NONE)
            }) as i32)
                == (MoveType_MOVE_OK as i32))
            {
                let mut otype: OverlayType = OverlayType_OVERLAY_NONE;
                'switch: {
                    match {
                        ((*(unsafe {
                            CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .Type as i32)
                    } {
                        __v if __v == (StructType_STRUCT_SANDBAG_WALL as i32) => {
                            otype = OverlayType_OVERLAY_SANDBAG_WALL;
                            break 'switch;
                        }
                        __v if __v == (StructType_STRUCT_CYCLONE_WALL as i32) => {
                            otype = OverlayType_OVERLAY_CYCLONE_WALL;
                            break 'switch;
                        }
                        __v if __v == (StructType_STRUCT_BRICK_WALL as i32) => {
                            otype = OverlayType_OVERLAY_BRICK_WALL;
                            break 'switch;
                        }
                        __v if __v == (StructType_STRUCT_BARBWIRE_WALL as i32) => {
                            otype = OverlayType_OVERLAY_BARBWIRE_WALL;
                            break 'switch;
                        }
                        __v if __v == (StructType_STRUCT_WOOD_WALL as i32) => {
                            otype = OverlayType_OVERLAY_WOOD_WALL;
                            break 'switch;
                        }
                        __v if __v == (StructType_STRUCT_FENCE as i32) => {
                            otype = OverlayType_OVERLAY_FENCE;
                            break 'switch;
                        }
                        _ => {
                            otype = OverlayType_OVERLAY_NONE;
                            break 'switch;
                        }
                    }
                };
                if ((otype as i32) != (OverlayType_OVERLAY_NONE as i32)) {
                    let o: *mut ObjectClass = (unsafe {
                        OverlayTypeClass::Create_One_Of(
                            &raw const (*(unsafe { OverlayTypeClass::As_Reference(otype) })),
                            self.House,
                        )
                    });
                    if (!(o).is_null())
                        && (unsafe {
                            ObjectClass::Unlimbo_6(&raw mut (*(o as *mut ObjectClass)), coord)
                        })
                    {
                        (*(unsafe {
                            MapClass::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                                coord,
                            )
                        }))
                        .Owner = (*(unsafe {
                            CCPtr_HouseTypeClass_::operator_arrow(&raw const (*self.House).Class)
                        }))
                        .House;
                        (unsafe {
                            RadioClass::Transmit_Message_7(
                                ((self as *mut BuildingClass) as *mut RadioClass),
                                RadioMessageType_RADIO_OVER_OUT,
                            )
                        });
                        (unsafe {
                            let _range: i32 = (*(unsafe {
                                CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .SightRange;
                            let _house: *mut HouseClass = self.House;
                            MapClass::Sight_From(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                                (unsafe { Coord_Cell_53(coord) }),
                                _range,
                                _house,
                            )
                        });
                        {
                            let mut __p = (self as *mut BuildingClass);
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                        return (true);
                    }
                }
            }
            return (false);
        }
        if (unsafe {
            ObjectClass::Unlimbo_7(
                ((self as *mut BuildingClass) as *mut ObjectClass),
                coord,
                dir,
            )
        }) {
            {
                let mut __tmp_29 = ((1_i64)
                    << ((*(unsafe {
                        CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                    }))
                    .Type as i32));
                (*self.House).BScan = (((*self.House).BScan as i64) | __tmp_29) as u32
            };
            {
                let mut __tmp_30 = ((1_i64)
                    << ((*(unsafe {
                        CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                    }))
                    .Type as i32));
                (*self.House).ActiveBScan = (((*self.House).ActiveBScan as i64) | __tmp_30) as u32
            };
            (unsafe { HouseClass::Recalc_Center(&raw mut (*self.House)) });
            (unsafe {
                let _techno: *mut TechnoClass = ((self as *mut BuildingClass) as *mut TechnoClass);
                HouseClass::Active_Add(&raw mut (*self.House), _techno)
            });
            (*self.House).set_IsRecalcNeeded((true as u32));
            self.LastStrength = 0;
            if ((!(unsafe {
                let _player: *mut HouseClass = self.House;
                TechnoClass::Is_Discovered_By_Player_27(
                    ((self as *mut BuildingClass) as *mut TechnoClass),
                    _player,
                )
            })) && (unsafe {
                CellClass::Is_Visible_6(
                    &raw const (*(unsafe {
                        MapClass::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                            coord,
                        )
                    })),
                    self.House,
                )
            })) || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_62)).Type as i32)
                != (GameEnum_GAME_NORMAL as i32))
            {
                if ((*self.House).get_IsHuman() != 0) {
                    (unsafe {
                        let _house: *mut HouseClass = self.House;
                        self.Revealed(_house)
                    });
                }
            }
            if !((*self.House).get_IsHuman() != 0) {
                (unsafe {
                    let _house: *mut HouseClass = self.House;
                    self.Revealed(_house)
                });
            }
            if (unsafe {
                TechnoClass::Is_Owned_By_Player(((self as *mut BuildingClass) as *mut TechnoClass))
            }) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)).set_IsToRedraw(1);
                (unsafe {
                    MapClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                        false,
                    )
                });
            }
            if ((((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
                .Ownable as i64)
                & (((1_i64) << (HousesType_HOUSE_GOOD as i32))
                    | ((1_i64) << (HousesType_HOUSE_BAD as i32))))
                != (((1_i64) << (HousesType_HOUSE_GOOD as i32))
                    | ((1_i64) << (HousesType_HOUSE_BAD as i32))))
            {
                if ((((*(unsafe {
                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                }))
                .Ownable as i64)
                    & ((1_i64) << (HousesType_HOUSE_GOOD as i32)))
                    != 0)
                {
                    self.ActLike = HousesType_HOUSE_GREECE;
                } else {
                    self.ActLike = HousesType_HOUSE_USSR;
                }
            }
            return (true);
        }
        return (false);
    }
    unsafe fn Take_Damage(
        &mut self,
        damage: *mut i32,
        mut distance: i32,
        warhead: WarheadType,
        source: *mut TechnoClass,
        forced: bool,
    ) -> ResultType {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        let mut res: ResultType = ResultType_RESULT_NONE;
        let mut shakes: i32 = 0_i32;
        if ((self as *mut BuildingClass) != (source as *mut BuildingClass)) {
            if !(source).is_null() {
                (*self.House).LATime = (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0));
                (*self.House).LAType = (unsafe {
                    AbstractClass::What_Am_I(&raw const (*(source as *const AbstractClass)))
                });
                (*self.House).LAZone = (unsafe {
                    let _techno: *mut TechnoClass =
                        ((self as *mut BuildingClass) as *mut TechnoClass);
                    HouseClass::Which_Zone(&raw mut (*self.House), _techno)
                });
                (*self.House).LAEnemy = (unsafe { (*(source).cast_const()).Owner() });
                if !(unsafe {
                    HouseClass::Is_Ally_13(
                        &raw const (*(self.House).cast_const()),
                        (source).cast_const(),
                    )
                }) {
                    (*self.House).Enemy = (unsafe { (*(source).cast_const()).Owner() });
                }
                (unsafe { Base_Is_Attacked_162(source) });
            }
            let mut offset: *const i16 = (unsafe {
                TechnoClass::Occupy_List(((self as *mut BuildingClass) as *mut TechnoClass), true)
            });
            let mut tech: *mut TechnoClass = (unsafe {
                RadioClass::Contact_With_Whom(((self as *mut BuildingClass) as *mut RadioClass))
            });
            res = (unsafe {
                TechnoClass::Take_Damage(
                    ((self as *mut BuildingClass) as *mut TechnoClass),
                    damage,
                    distance,
                    warhead,
                    source,
                    forced,
                )
            });
            switch!(match (res as i32) {
                __v if __v == (ResultType_RESULT_DESTROYED as i32) => {
                    if (((self.get_IsToRebuild() != 0)
                        && (((*(unsafe {
                            CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .Level as i32)
                            != (-1_i32)))
                        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Base_104)).House
                            as i32)
                            == ((*(unsafe {
                                CCPtr_HouseTypeClass_::operator_arrow(
                                    &raw const (*self.House).Class,
                                )
                            }))
                            .House as i32)))
                        && ((unsafe {
                            BaseClass::Get_Node(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_104)),
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                            )
                        })
                        .is_null())
                    {
                        (unsafe {
                            let mut _object: BaseNodeClass = std::mem::zeroed();
                            BaseNodeClass::construct_1(
                                &raw mut _object,
                                (*(unsafe {
                                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                                }))
                                .Type,
                                (unsafe { Coord_Cell_53(self.Coord) }),
                            );
                            DynamicVectorClass_BaseNodeClass_::Add(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_104))
                                    .Nodes,
                                &mut _object,
                            )
                        });
                    }
                    'loop_: while !(unsafe {
                        TechnoClass::Attached_Object(
                            ((self as *mut BuildingClass) as *mut TechnoClass),
                        )
                    })
                    .is_null()
                    {
                        let obj: *mut FootClass = (unsafe {
                            TechnoClass::Detach_Object(
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                            )
                        });
                        (unsafe { self.Detach_All(true) });
                        {
                            let mut __p = obj;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                    if ((((!(tech).is_null()) && ((*tech).get_IsActive() != 0))
                        && (((unsafe {
                            AbstractClass::What_Am_I(&raw const (*(tech as *const AbstractClass)))
                        }) as i32)
                            == (RTTIType_RTTI_AIRCRAFT as i32)))
                        && ((*(*(tech as *mut AircraftClass)).Class).get_IsFixedWing() != 0))
                        && (((unsafe {
                            AircraftClass::In_Which_Layer(
                                &raw const (*(tech as *mut AircraftClass).cast_const()),
                            )
                        }) as i32)
                            == (LayerType_LAYER_GROUND as i32))
                    {
                        let mut damage: i32 = 500;
                        (unsafe {
                            TechnoClass::Take_Damage(
                                &raw mut (*(tech as *mut TechnoClass)),
                                &mut damage,
                                0,
                                WarheadType_WARHEAD_AP,
                                source,
                                forced,
                            )
                        });
                    }
                    (unsafe { Sound_Effect_163((((0) as VocType) as i32), self.Coord) });
                    'loop_: while (((*offset) as i32) != (32767)) {
                        let mut cell: i16 = ((((unsafe { Coord_Cell_53(self.Coord) }) as i32)
                            + ((*offset.postfix_inc()) as i32))
                            as i16);
                        {
                            let mut __p: *mut SmudgeClass = Box::leak(Box::new(std::mem::zeroed()));
                            SmudgeClass::construct_2(
                                __p,
                                (unsafe {
                                    Random_Pick_123(
                                        SmudgeType_SMUDGE_CRATER1,
                                        SmudgeType_SMUDGE_CRATER6,
                                    )
                                }),
                                (unsafe { Cell_Coord_120(cell) }),
                            );
                            __p
                        };
                        if (unsafe { Percent_Chance_144(50) }) {
                            {
                                let mut __p: *mut AnimClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                AnimClass::construct_2(
                                    __p,
                                    AnimType_ANIM_FIRE_SMALL,
                                    (unsafe {
                                        Coord_Scatter_164(
                                            (unsafe { Cell_Coord_120(cell) }),
                                            128_u32,
                                            false,
                                        )
                                    }),
                                    ((unsafe { Random_Pick_125(0, 7) }) as u8),
                                    ((unsafe { Random_Pick_125(1, 3) }) as c_char),
                                );
                                __p
                            };
                            if (unsafe { Percent_Chance_144(50) }) {
                                {
                                    let mut __p: *mut AnimClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    AnimClass::construct_2(
                                        __p,
                                        AnimType_ANIM_FIRE_MED,
                                        (unsafe {
                                            Coord_Scatter_164(
                                                (unsafe { Cell_Coord_120(cell) }),
                                                64_u32,
                                                false,
                                            )
                                        }),
                                        ((unsafe { Random_Pick_125(0, 7) }) as u8),
                                        ((unsafe { Random_Pick_125(1, 3) }) as c_char),
                                    );
                                    __p
                                };
                            }
                        }
                        {
                            let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                            AnimClass::construct_3(
                                __p,
                                AnimType_ANIM_FBALL1,
                                (unsafe {
                                    Coord_Scatter_164(
                                        (unsafe { Cell_Coord_120(cell) }),
                                        64_u32,
                                        false,
                                    )
                                }),
                                ((unsafe { Random_Pick_125(0, 3) }) as u8),
                            );
                            __p
                        };
                    }
                    shakes = ((unsafe {
                        TechnoTypeClass::Cost_Of(
                            &raw const (*((unsafe {
                                CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                            })
                                as *const TechnoTypeClass)),
                        )
                    }) / (400));
                    if (shakes != 0) {
                        (unsafe { Shake_The_Screen_165(shakes, (unsafe { self.Owner() })) });
                        if (!(source).is_null())
                            && (((unsafe { self.Owner() }) as i32)
                                != ((unsafe { (*(source).cast_const()).Owner() }) as i32))
                        {
                            (unsafe {
                                Shake_The_Screen_165(
                                    shakes,
                                    (unsafe { (*(source).cast_const()).Owner() }),
                                )
                            });
                        }
                    }
                    (unsafe { Sound_Effect_163((VocType_VOC_CRUMBLE as i32), self.Coord) });
                    if ((self.Mission as i32) == (MissionType_MISSION_DECONSTRUCTION as i32)) {
                        self.CountDown = {
                            let mut __v: CDTimerClass_FrameTimerClass_ = std::mem::zeroed();
                            CDTimerClass_FrameTimerClass_::construct_1(&raw mut __v, 0_u32);
                            __v
                        };
                        (unsafe {
                            TechnoClass::Set_Rate(
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                0,
                            )
                        });
                    } else {
                        self.CountDown = {
                            let mut __v: CDTimerClass_FrameTimerClass_ = std::mem::zeroed();
                            CDTimerClass_FrameTimerClass_::construct_1(&raw mut __v, 8_u32);
                            __v
                        };
                    }
                    if (unsafe {
                        RadioClass::In_Radio_Contact(
                            ((self as *mut BuildingClass) as *mut RadioClass),
                        )
                    }) && (((unsafe {
                        RadioClass::Transmit_Message_7(
                            ((self as *mut BuildingClass) as *mut RadioClass),
                            RadioMessageType_RADIO_NEED_TO_MOVE,
                        )
                    }) as i32)
                        == (RadioMessageType_RADIO_ROGER as i32))
                    {
                        (unsafe {
                            RadioClass::Transmit_Message_7(
                                ((self as *mut BuildingClass) as *mut RadioClass),
                                RadioMessageType_RADIO_RUN_AWAY,
                            )
                        });
                    }
                    if (forced)
                        || (((unsafe {
                            BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                        }) as i32)
                            == (StructType_STRUCT_KENNEL as i32))
                    {
                        self.set_IsSurvivorless((true as u32));
                    }
                    if (self.SpiedBy != 0) {
                        self.SpiedBy = 0_u32;
                        let struc: StructType = (unsafe {
                            BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                        });
                        if ((struc as i32) == (StructType_STRUCT_RADAR as i32)) {
                            (unsafe {
                                BuildingClass::Update_Radar_Spied((self as *mut BuildingClass))
                            });
                        }
                    }
                    if (((unsafe {
                        BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                    }) as i32)
                        == (StructType_STRUCT_GAP as i32))
                    {
                        (unsafe { BuildingClass::Remove_Gap_Effect((self as *mut BuildingClass)) });
                    }
                    if (((unsafe {
                        BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                    }) as i32)
                        == (StructType_STRUCT_SHIP_YARD as i32))
                        || (((unsafe {
                            BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                        }) as i32)
                            == (StructType_STRUCT_SUB_PEN as i32))
                    {
                        {
                            let mut index: i32 = 0;
                            'loop_: while ((index)
                                < (unsafe {
                                    DynamicVectorClass_VesselClass_ptr_::Count(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Vessels_135,
                                        )),
                                    )
                                }))
                            {
                                'for_body: {
                                    let obj: *mut VesselClass = (*(unsafe {
                                        DynamicVectorClass_VesselClass_ptr_::Ptr_6(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Vessels_135,
                                            )),
                                            index,
                                        )
                                    }));
                                    if ((!(obj).is_null()) && (!((*obj).get_IsInLimbo() != 0)))
                                        && (((*obj).House) == (self.House))
                                    {
                                        if ((*obj).get_IsSelfRepairing() != 0) {
                                            if ((unsafe {
                                                Distance_166(
                                                    (unsafe { self.Center_Coord() }),
                                                    (unsafe {
                                                        ObjectClass::Center_Coord(
                                                            &raw const (*(obj
                                                                as *const ObjectClass)),
                                                        )
                                                    }),
                                                )
                                            }) < (512))
                                            {
                                                (*obj).set_IsSelfRepairing((false as u32));
                                                (*obj).set_IsToSelfRepair((false as u32));
                                            }
                                        }
                                    }
                                }
                                index.postfix_inc();
                            }
                        }
                    }
                    if (((unsafe {
                        BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                    }) as i32)
                        == (StructType_STRUCT_BARREL as i32))
                        || (((unsafe {
                            BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                        }) as i32)
                            == (StructType_STRUCT_BARREL3 as i32))
                    {
                        let center: u32 = (unsafe { self.Center_Coord() });
                        let cellcenter: i16 = (unsafe { Coord_Cell_53(center) });
                        let mut bullet: *mut BulletClass = std::ptr::null_mut();
                        bullet = {
                            let mut __p: *mut BulletClass = Box::leak(Box::new(std::mem::zeroed()));
                            BulletClass::construct_2(
                                __p,
                                ((-1_i32) as BulletType),
                                (unsafe {
                                    As_Target_152(
                                        (unsafe {
                                            Adjacent_Cell_148(cellcenter, FacingType_FACING_N)
                                        }),
                                    )
                                }),
                                std::ptr::null_mut(),
                                200,
                                WarheadType_WARHEAD_FIRE,
                                (MPHType_MPH_MEDIUM_FAST as i32),
                            );
                            __p
                        };
                        if !(bullet).is_null() {
                            (unsafe {
                                ObjectClass::Unlimbo_7(
                                    &raw mut (*(bullet as *mut ObjectClass)),
                                    center,
                                    DirType_DIR_N,
                                )
                            });
                        }
                        bullet = {
                            let mut __p: *mut BulletClass = Box::leak(Box::new(std::mem::zeroed()));
                            BulletClass::construct_2(
                                __p,
                                ((-1_i32) as BulletType),
                                (unsafe {
                                    As_Target_152(
                                        (unsafe {
                                            Adjacent_Cell_148(cellcenter, FacingType_FACING_E)
                                        }),
                                    )
                                }),
                                std::ptr::null_mut(),
                                200,
                                WarheadType_WARHEAD_FIRE,
                                (MPHType_MPH_MEDIUM_FAST as i32),
                            );
                            __p
                        };
                        if !(bullet).is_null() {
                            (unsafe {
                                ObjectClass::Unlimbo_7(
                                    &raw mut (*(bullet as *mut ObjectClass)),
                                    center,
                                    DirType_DIR_E,
                                )
                            });
                        }
                        bullet = {
                            let mut __p: *mut BulletClass = Box::leak(Box::new(std::mem::zeroed()));
                            BulletClass::construct_2(
                                __p,
                                ((-1_i32) as BulletType),
                                (unsafe {
                                    As_Target_152(
                                        (unsafe {
                                            Adjacent_Cell_148(cellcenter, FacingType_FACING_S)
                                        }),
                                    )
                                }),
                                std::ptr::null_mut(),
                                200,
                                WarheadType_WARHEAD_FIRE,
                                (MPHType_MPH_MEDIUM_FAST as i32),
                            );
                            __p
                        };
                        if !(bullet).is_null() {
                            (unsafe {
                                ObjectClass::Unlimbo_7(
                                    &raw mut (*(bullet as *mut ObjectClass)),
                                    center,
                                    DirType_DIR_S,
                                )
                            });
                        }
                        bullet = {
                            let mut __p: *mut BulletClass = Box::leak(Box::new(std::mem::zeroed()));
                            BulletClass::construct_2(
                                __p,
                                ((-1_i32) as BulletType),
                                (unsafe {
                                    As_Target_152(
                                        (unsafe {
                                            Adjacent_Cell_148(cellcenter, FacingType_FACING_W)
                                        }),
                                    )
                                }),
                                std::ptr::null_mut(),
                                200,
                                WarheadType_WARHEAD_FIRE,
                                (MPHType_MPH_MEDIUM_FAST as i32),
                            );
                            __p
                        };
                        if !(bullet).is_null() {
                            (unsafe {
                                ObjectClass::Unlimbo_7(
                                    &raw mut (*(bullet as *mut ObjectClass)),
                                    center,
                                    DirType_DIR_W,
                                )
                            });
                        }
                    }
                    if !(self.House).is_null() {
                        (unsafe { HouseClass::Check_Pertinent_Structures(&raw mut (*self.House)) });
                    }
                }
                __v if __v == (ResultType_RESULT_HALF as i32) => {
                    if (((unsafe {
                        BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                    }) as i32)
                        == (StructType_STRUCT_PUMP as i32))
                    {
                        let mut anim: *mut AnimClass = {
                            let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                            AnimClass::construct_3(
                                __p,
                                AnimType_ANIM_OILFIELD_BURN,
                                (unsafe { Coord_Add_149(self.Coord, 4194608_u32) }),
                                1_u8,
                            );
                            __p
                        };
                        if !(anim).is_null() {
                            (unsafe {
                                AnimClass::Attach_To(
                                    &raw mut (*(anim as *mut AnimClass)),
                                    ((self as *mut BuildingClass) as *mut TechnoClass),
                                )
                            });
                        }
                    }
                }
                __v if __v == (ResultType_RESULT_MAJOR as i32) => {
                    (unsafe { Sound_Effect_163((((0) as VocType) as i32), self.Coord) });
                    'loop_: while (((*offset) as i32) != (32767)) {
                        let mut cell: i16 = ((((unsafe { Coord_Cell_53(self.Coord) }) as i32)
                            + ((*offset.postfix_inc()) as i32))
                            as i16);
                        let mut anim: *mut AnimClass = std::ptr::null_mut();
                        if ((warhead as i32) == (WarheadType_WARHEAD_FIRE as i32)) {
                            'switch: {
                                match {
                                    (unsafe {
                                        Random_Pick_125(
                                            0,
                                            (((5)
                                                + (unsafe {
                                                    BuildingTypeClass :: Width ( &raw const ( * ( ( unsafe { CCPtr_BuildingTypeClass_ :: operator_arrow ( &raw const self . Class , ) } ) ) .cast_const() ) , )
                                                }))
                                                + (unsafe {
                                                    BuildingTypeClass :: Height ( &raw const ( * ( ( unsafe { CCPtr_BuildingTypeClass_ :: operator_arrow ( &raw const self . Class , ) } ) ) .cast_const() ) , )
                                                })),
                                        )
                                    })
                                } {
                                    __v if __v == 0 => {
                                        break 'switch;
                                    }
                                    __v if __v == 1
                                        || __v == 2
                                        || __v == 3
                                        || __v == 4
                                        || __v == 5 =>
                                    {
                                        anim = {
                                            let mut __p: *mut AnimClass =
                                                Box::leak(Box::new(std::mem::zeroed()));
                                            AnimClass::construct_2(
                                                __p,
                                                AnimType_ANIM_ON_FIRE_SMALL,
                                                (unsafe {
                                                    Coord_Scatter_164(
                                                        (unsafe { Cell_Coord_120(cell) }),
                                                        96_u32,
                                                        false,
                                                    )
                                                }),
                                                0_u8,
                                                ((unsafe { Random_Pick_125(1, 3) }) as c_char),
                                            );
                                            __p
                                        };
                                        break 'switch;
                                    }
                                    __v if __v == 6 || __v == 7 || __v == 8 => {
                                        anim = {
                                            let mut __p: *mut AnimClass =
                                                Box::leak(Box::new(std::mem::zeroed()));
                                            AnimClass::construct_2(
                                                __p,
                                                AnimType_ANIM_ON_FIRE_MED,
                                                (unsafe {
                                                    Coord_Scatter_164(
                                                        (unsafe { Cell_Coord_120(cell) }),
                                                        96_u32,
                                                        false,
                                                    )
                                                }),
                                                0_u8,
                                                ((unsafe { Random_Pick_125(1, 3) }) as c_char),
                                            );
                                            __p
                                        };
                                        break 'switch;
                                    }
                                    __v if __v == 9 => {
                                        anim = {
                                            let mut __p: *mut AnimClass =
                                                Box::leak(Box::new(std::mem::zeroed()));
                                            AnimClass::construct_2(
                                                __p,
                                                AnimType_ANIM_ON_FIRE_BIG,
                                                (unsafe {
                                                    Coord_Scatter_164(
                                                        (unsafe { Cell_Coord_120(cell) }),
                                                        96_u32,
                                                        false,
                                                    )
                                                }),
                                                0_u8,
                                                (1 as c_char),
                                            );
                                            __p
                                        };
                                        break 'switch;
                                    }
                                    _ => {
                                        break 'switch;
                                    }
                                }
                            };
                        } else {
                            if (unsafe { Percent_Chance_144(50) }) {
                                if (((source).is_null())
                                    || (((unsafe {
                                        AbstractClass::What_Am_I(
                                            &raw const (*(source as *const AbstractClass)),
                                        )
                                    }) as i32)
                                        != (RTTIType_RTTI_INFANTRY as i32)))
                                    || (unsafe {
                                        InfantryClass::operator_ne(
                                            &raw const (*(source as *mut InfantryClass)),
                                            InfantryType_INFANTRY_RENOVATOR,
                                        )
                                    })
                                {
                                    anim = {
                                        let mut __p: *mut AnimClass =
                                            Box::leak(Box::new(std::mem::zeroed()));
                                        AnimClass::construct_2(
                                            __p,
                                            AnimType_ANIM_FIRE_SMALL,
                                            (unsafe {
                                                Coord_Scatter_164(
                                                    (unsafe { Cell_Coord_120(cell) }),
                                                    96_u32,
                                                    false,
                                                )
                                            }),
                                            ((unsafe { Random_Pick_125(0, 7) }) as u8),
                                            ((unsafe { Random_Pick_125(1, 3) }) as c_char),
                                        );
                                        __p
                                    };
                                }
                            }
                        }
                        if !(anim).is_null() {
                            (unsafe {
                                AnimClass::Attach_To(
                                    &raw mut (*(anim as *mut AnimClass)),
                                    ((self as *mut BuildingClass) as *mut TechnoClass),
                                )
                            });
                        }
                    }
                }
                __v if __v == (ResultType_RESULT_NONE as i32) => {}
                __v if __v == (ResultType_RESULT_LIGHT as i32) => {}
                _ => {}
            });
            if (!(source).is_null()) && ((res as i32) != (ResultType_RESULT_NONE as i32)) {
                if !((*(unsafe {
                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                }))
                .get_IsInsignificant()
                    != 0)
                {
                    (unsafe {
                        let _techno: *mut TechnoClass =
                            ((self as *mut BuildingClass) as *mut TechnoClass);
                        HouseClass::Attacked(&raw mut (*self.House), _techno)
                    });
                }
                self.WhoLastHurtMe = (unsafe { (*(source).cast_const()).Owner() });
                if ((((((unsafe {
                    BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                }) as i32)
                    != (StructType_STRUCT_SAM as i32))
                    && (((unsafe {
                        BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                    }) as i32)
                        != (StructType_STRUCT_AAGUN as i32)))
                    && (!(unsafe {
                        HouseClass::Is_Ally_13(
                            &raw const (*(self.House).cast_const()),
                            (source).cast_const(),
                        )
                    })))
                    && (!(((*(unsafe {
                        CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                    }))
                    .PrimaryWeapon)
                        .is_null())))
                    && ((!(unsafe { Target_Legal_141(self.TarCom) }))
                        || (!(unsafe {
                            let _target: u16 = self.TarCom;
                            TechnoClass::In_Range_58(
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                _target,
                                0,
                            )
                        })))
                {
                    if (((unsafe {
                        AbstractClass::What_Am_I(&raw const (*(source as *const AbstractClass)))
                    }) as i32)
                        != (RTTIType_RTTI_AIRCRAFT as i32))
                        && ((!((*self.House).get_IsHuman() != 0))
                            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_61))
                                .get_IsSmartDefense()
                                != 0))
                    {
                        (unsafe {
                            self.Assign_Target(
                                (unsafe {
                                    ObjectClass::As_Target(
                                        &raw const (*(source as *const ObjectClass)),
                                    )
                                }),
                            )
                        });
                    } else {
                        if !((unsafe { FacingClass::Is_Rotating(&raw const self.PrimaryFacing) })
                            != 0)
                        {
                            (unsafe {
                                FacingClass::Set_Desired(
                                    &raw mut self.PrimaryFacing,
                                    (unsafe { Random_Pick_124(DirType_DIR_N, DirType_DIR_MAX) }),
                                )
                            });
                        }
                    }
                }
            }
        }
        return (res);
    }
    pub unsafe fn operator_new_1(mut _a0: usize) -> *mut c_void {
        let mut ptr: *mut c_void = ((unsafe {
            DynamicVectorClass_BuildingClass_ptr_::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
            )
        }) as *mut c_void);
        if !(ptr).is_null() {
            (unsafe { TechnoClass::Set_Active(&raw mut (*(ptr as *mut TechnoClass))) });
        }
        return (ptr);
    }
    pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut BuildingClass)).set_IsActive((false as u32));
        }
        (unsafe {
            DynamicVectorClass_BuildingClass_ptr_::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                (ptr as *mut BuildingClass),
            )
        });
    }
    unsafe fn Drop_Debris(this: *mut Self, mut source: u16) {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        assert!(((*this).get_IsActive() != 0));
        let mut offset: *const i16 = std::ptr::null();
        let mut cell: i16 = 0_i16;
        cell = (unsafe { Coord_Cell_53((*this).Coord) });
        offset = (unsafe { TechnoClass::Occupy_List((this as *mut TechnoClass), true) });
        let mut odds: i32 = 2;
        if (unsafe { Target_Legal_141((*this).WhomToRepay) }) {
            odds -= 1;
        }
        if ((*this).get_IsCaptured() != 0) {
            odds += 6;
        }
        let mut count: i32 = (unsafe { (*(this).cast_const()).How_Many_Survivors() });
        'loop_: while (((*offset) as i32) != (32767)) {
            let mut newcell: i16 = 0_i16;
            newcell = (((cell as i32) + ((*offset.postfix_inc()) as i32)) as i16);
            let mut cellptr: *const CellClass = (&mut (*(unsafe {
                MapClass::operator_index_2(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                    newcell,
                )
            })) as *mut CellClass)
                .cast_const();
            if (!((*(*this).House).get_IsToDie() != 0)) && ((count) > (0)) {
                let mut i: *mut InfantryClass = std::ptr::null_mut();
                if ((unsafe { Random_Pick_125(0, odds) }) == (1)) {
                    i = std::ptr::null_mut();
                    let mut typ: InfantryType = (unsafe { (*(this).cast_const()).Crew_Type() });
                    if ((typ as i32) != (InfantryType_INFANTRY_NONE as i32)) {
                        i = {
                            let mut __p: *mut InfantryClass =
                                Box::leak(Box::new(std::mem::zeroed()));
                            InfantryClass::construct_1(
                                __p,
                                typ,
                                (*(unsafe {
                                    CCPtr_HouseTypeClass_::operator_arrow(
                                        &raw const (*(*this).House).Class,
                                    )
                                }))
                                .House,
                            );
                            __p
                        };
                    }
                    if !((i).is_null()) {
                        if (!((unsafe {
                            BuildingTypeClass::Get_Buildup_Data(
                                &raw const (*(unsafe {
                                    CCPtr_BuildingTypeClass_::operator_arrow(
                                        &raw const (*this).Class,
                                    )
                                })
                                .cast_const()),
                            )
                        })
                        .is_null()))
                            && ((*(*i).Class).get_IsNominal() != 0)
                        {
                            (*i).set_IsTechnician((true as u32));
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_60))
                            .postfix_inc();
                        if (unsafe {
                            ObjectClass::Unlimbo_7(
                                &raw mut (*(i as *mut ObjectClass)),
                                (unsafe { Cell_Coord_120(newcell) }),
                                DirType_DIR_N,
                            )
                        }) {
                            count.postfix_dec();
                            (*i).Strength = ((unsafe {
                                Random_Pick_125(5, ((*(*i).Class).MaxStrength as i32))
                            }) as i16);
                            (unsafe { (*i).Scatter(0_u32, true, false) });
                            if ((source as i32) != ((0_u16) as i32))
                                && (!(unsafe {
                                    HouseClass::Is_Ally_14(
                                        &raw const (*((*this).House).cast_const()),
                                        (unsafe { As_Object_211(source) }).cast_const(),
                                    )
                                }))
                            {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*(i as *mut MissionClass)),
                                        MissionType_MISSION_ATTACK,
                                    )
                                });
                                (unsafe {
                                    TechnoClass::Assign_Target(
                                        &raw mut (*(i as *mut TechnoClass)),
                                        source,
                                    )
                                });
                            } else {
                                if ((*(*this).House).get_IsHuman() != 0) {
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            &raw mut (*(i as *mut MissionClass)),
                                            MissionType_MISSION_GUARD,
                                        )
                                    });
                                } else {
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            &raw mut (*(i as *mut MissionClass)),
                                            MissionType_MISSION_HUNT,
                                        )
                                    });
                                }
                            }
                        } else {
                            {
                                let mut __p = i;
                                if !__p.is_null() {
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_60))
                            .postfix_dec();
                    }
                }
            }
            if (unsafe {
                CellClass::Is_Clear_To_Move(
                    &raw const (*cellptr),
                    SpeedType_SPEED_TRACK,
                    true,
                    true,
                )
            }) {
                'switch: {
                    match { (unsafe { Random_Pick_125(0, 5) }) } {
                        __v if __v == 0 || __v == 1 || __v == 2 => {
                            {
                                let mut __p: *mut AnimClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                AnimClass::construct_2(
                                    __p,
                                    AnimType_ANIM_SMOKE_M,
                                    (unsafe {
                                        Coord_Scatter_212(
                                            (unsafe { Cell_Coord_120(newcell) }),
                                            80,
                                            false,
                                        )
                                    }),
                                    ((unsafe { Random_Pick_125(0, 5) }) as u8),
                                    ((unsafe { Random_Pick_125(1, 2) }) as c_char),
                                );
                                __p
                            };
                            break 'switch;
                        }
                        _ => {
                            break 'switch;
                        }
                    }
                };
                if (unsafe { Percent_Chance_144(25) }) {
                    {
                        let mut __p: *mut SmudgeClass = Box::leak(Box::new(std::mem::zeroed()));
                        SmudgeClass::construct_2(
                            __p,
                            (unsafe {
                                Random_Pick_123(
                                    SmudgeType_SMUDGE_SCORCH1,
                                    SmudgeType_SMUDGE_SCORCH6,
                                )
                            }),
                            (unsafe { Cell_Coord_120(newcell) }),
                        );
                        __p
                    };
                } else {
                    {
                        let mut __p: *mut SmudgeClass = Box::leak(Box::new(std::mem::zeroed()));
                        SmudgeClass::construct_2(
                            __p,
                            (unsafe {
                                Random_Pick_123(
                                    SmudgeType_SMUDGE_CRATER1,
                                    SmudgeType_SMUDGE_CRATER6,
                                )
                            }),
                            (unsafe {
                                Coord_Scatter_212((unsafe { Cell_Coord_120(newcell) }), 128, false)
                            }),
                        );
                        __p
                    };
                }
            }
        }
    }
    unsafe fn Active_Click_With_48(&mut self, mut action: ActionType, object: *mut ObjectClass) {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if ((action as i32) == (ActionType_ACTION_ATTACK as i32)) && (!((object).is_null())) {
            (unsafe {
                Player_Assign_Mission_158(
                    MissionType_MISSION_ATTACK,
                    (unsafe { ObjectClass::As_Target(&raw const (*(object).cast_const())) }),
                )
            });
        }
        if ((action as i32) == (ActionType_ACTION_TOGGLE_PRIMARY as i32))
            && (unsafe {
                BuildingTypeClass::Is_Factory(
                    &raw const (*(unsafe {
                        CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                    })
                    .cast_const()),
                )
            })
        {
            (unsafe {
                let mut _object: EventClass = std::mem::zeroed();
                EventClass::construct_1(&raw mut _object, (EventClass_EventType_PRIMARY as i32), {
                    let mut __v: TargetClass = std::mem::zeroed();
                    TargetClass::construct_2(
                        &raw mut __v,
                        ((self as *mut BuildingClass) as *mut TechnoClass),
                    );
                    __v
                });
                DynamicVectorClass_EventClass_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_136)),
                    &mut _object,
                )
            });
        }
    }
    unsafe fn Active_Click_With_49(&mut self, mut action: ActionType, mut cell: i16) {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if ((action as i32) == (ActionType_ACTION_ATTACK as i32)) {
            (unsafe {
                Player_Assign_Mission_158(
                    MissionType_MISSION_ATTACK,
                    (unsafe { As_Target_152(cell) }),
                )
            });
        }
        if ((action as i32) == (ActionType_ACTION_MOVE as i32))
            && (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_CONST as i32))
        {
            (unsafe {
                let mut _object: EventClass = std::mem::zeroed();
                EventClass::construct_2(
                    &raw mut _object,
                    (EventClass_EventType_ARCHIVE as i32),
                    {
                        let mut __v: TargetClass = std::mem::zeroed();
                        TargetClass::construct_2(
                            &raw mut __v,
                            ((self as *mut BuildingClass) as *mut TechnoClass),
                        );
                        __v
                    },
                    {
                        let mut __v: TargetClass = std::mem::zeroed();
                        TargetClass::construct_1(&raw mut __v, (unsafe { As_Target_152(cell) }));
                        __v
                    },
                );
                DynamicVectorClass_EventClass_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_136)),
                    &mut _object,
                )
            });
            (unsafe {
                let mut _object: EventClass = std::mem::zeroed();
                EventClass::construct_1(&raw mut _object, (EventClass_EventType_SELL as i32), {
                    let mut __v: TargetClass = std::mem::zeroed();
                    TargetClass::construct_2(
                        &raw mut __v,
                        ((self as *mut BuildingClass) as *mut TechnoClass),
                    );
                    __v
                });
                DynamicVectorClass_EventClass_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_136)),
                    &mut _object,
                )
            });
            let mut coord: u32 = (unsafe {
                MapClass::Pixel_To_Coord(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                    (unsafe { Get_Mouse_X_159() }),
                    (unsafe { Get_Mouse_Y_160() }),
                )
            });
            (unsafe {
                let mut _object: EventClass = std::mem::zeroed();
                EventClass::construct_3(
                    &raw mut _object,
                    (AnimType_ANIM_MOVE_FLASH as i32),
                    (*(unsafe {
                        CCPtr_HouseTypeClass_::operator_arrow(
                            &raw const (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_58,
                            )))
                            .Class,
                        )
                    }))
                    .House,
                    coord,
                    (((1)
                        << ((*(unsafe {
                            CCPtr_HouseTypeClass_::operator_arrow(
                                &raw const (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_58,
                                )))
                                .Class,
                            )
                        }))
                        .House as i32)) as u32),
                );
                DynamicVectorClass_EventClass_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_136)),
                    &mut _object,
                )
            });
        }
    }
    unsafe fn Assign_Target(&mut self, mut target: u16) {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if ((((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            != (StructType_STRUCT_SAM as i32))
            && (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
            }) as i32)
                != (StructType_STRUCT_AAGUN as i32)))
            && (!(unsafe {
                TechnoClass::In_Range_58(
                    ((self as *mut BuildingClass) as *mut TechnoClass),
                    target,
                    0,
                )
            }))
        {
            target = (0_u16);
        }
        (unsafe {
            TechnoClass::Assign_Target(((self as *mut BuildingClass) as *mut TechnoClass), target)
        });
    }
    pub unsafe fn Init() {
        (unsafe {
            DynamicVectorClass_BuildingClass_ptr_::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
            )
        });
    }
    unsafe fn Exit_Object(&mut self, base: *mut TechnoClass) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if !(!(base).is_null()) {
            return (0);
        }
        let ttype: *const TechnoTypeClass =
            ((unsafe { TechnoClass::Class_Of(&raw const (*(base).cast_const())) })
                as *const TechnoTypeClass);
        (*base).set_IsLocked((true as u32));
        let mut cell: i16 = 0_i16;
        'switch: {
            match {
                ((unsafe { AbstractClass::What_Am_I(&raw const (*(base as *const AbstractClass))) })
                    as i32)
            } {
                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                    if !(unsafe {
                        RadioClass::In_Radio_Contact(
                            ((self as *mut BuildingClass) as *mut RadioClass),
                        )
                    }) {
                        let mut air: *mut AircraftClass = (base as *mut AircraftClass);
                        (*air).Height = 0;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_60))
                            .postfix_inc();
                        if (unsafe {
                            let _dir: DirType = (unsafe {
                                AircraftClass::Pose_Dir(&raw const (*(air).cast_const()))
                            });
                            ObjectClass::Unlimbo_7(
                                &raw mut (*(air as *mut ObjectClass)),
                                (unsafe { self.Docking_Coord() }),
                                _dir,
                            )
                        }) {
                            (unsafe {
                                RadioClass::Transmit_Message_8(
                                    ((self as *mut BuildingClass) as *mut RadioClass),
                                    RadioMessageType_RADIO_HELLO,
                                    (air as *mut RadioClass),
                                )
                            });
                            (unsafe {
                                RadioClass::Transmit_Message_7(
                                    ((self as *mut BuildingClass) as *mut RadioClass),
                                    RadioMessageType_RADIO_TETHER,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_60))
                                .postfix_dec();
                            return (2);
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_60))
                            .postfix_dec();
                    } else {
                        let mut air: *mut AircraftClass = (base as *mut AircraftClass);
                        if (((unsafe {
                            Cell_X_117((unsafe { Coord_Cell_53((unsafe { self.Center_Coord() })) }))
                        }) - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56))
                            .MapCellX))
                            < (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56))
                                .MapCellWidth)
                                / (2)))
                        {
                            cell = (unsafe {
                                let _x: i32 =
                                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56))
                                        .MapCellX)
                                        - (1));
                                let _y: i32 = ((unsafe {
                                    Random_Pick_125(
                                        0,
                                        (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_56,
                                        ))
                                        .MapCellHeight)
                                            - (1)),
                                    )
                                }) + ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Map_56,
                                ))
                                .MapCellY));
                                XY_Cell_119(_x, _y)
                            });
                        } else {
                            cell = (unsafe {
                                let _x: i32 =
                                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56))
                                        .MapCellX)
                                        + ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_56,
                                        ))
                                        .MapCellWidth));
                                let _y: i32 = ((unsafe {
                                    Random_Pick_125(
                                        0,
                                        (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_56,
                                        ))
                                        .MapCellHeight)
                                            - (1)),
                                    )
                                }) + ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Map_56,
                                ))
                                .MapCellY));
                                XY_Cell_119(_x, _y)
                            });
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_60))
                            .postfix_inc();
                        if (unsafe {
                            ObjectClass::Unlimbo_7(
                                &raw mut (*(air as *mut ObjectClass)),
                                (unsafe { Cell_Coord_120(cell) }),
                                DirType_DIR_N,
                            )
                        }) {
                            (unsafe {
                                let _target: u16 = (unsafe {
                                    As_Target_152(
                                        ((unsafe {
                                            AircraftClass::Nearby_Location(
                                                &raw mut (*(air as *mut AircraftClass)),
                                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                            )
                                        }) as i16),
                                    )
                                });
                                TechnoClass::Assign_Destination(
                                    &raw mut (*(air as *mut TechnoClass)),
                                    _target,
                                )
                            });
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    &raw mut (*(air as *mut MissionClass)),
                                    MissionType_MISSION_MOVE,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_60))
                                .postfix_dec();
                            return (2);
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_60))
                            .postfix_dec();
                    }
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_VESSEL as i32) => {
                    'switch_6: {
                        match {
                            ((*(unsafe {
                                CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .Type as i32)
                        } {
                            __v if __v == (StructType_STRUCT_SUB_PEN as i32)
                                || __v == (StructType_STRUCT_SHIP_YARD as i32) =>
                            {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_60))
                                    .postfix_inc();
                                cell = (unsafe { self.Find_Exit_Cell((base).cast_const()) });
                                if ((cell as i32) != (0))
                                    && (unsafe {
                                        let _coord: u32 = (unsafe { Cell_Coord_120(cell) });
                                        let _dir: DirType = (unsafe {
                                            TechnoClass::Direction_60(
                                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                                (unsafe { Cell_Coord_120(cell) }),
                                            )
                                        });
                                        ObjectClass::Unlimbo_7(
                                            &raw mut (*(base as *mut ObjectClass)),
                                            _coord,
                                            _dir,
                                        )
                                    })
                                {
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            &raw mut (*(base as *mut MissionClass)),
                                            MissionType_MISSION_GUARD,
                                        )
                                    });
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_60,
                                    ))
                                    .postfix_dec();
                                    return (2);
                                }
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_60))
                                    .postfix_dec();
                                break 'switch_6;
                            }
                            _ => {
                                break 'switch_6;
                            }
                        }
                    };
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_INFANTRY as i32)
                    || __v == (RTTIType_RTTI_UNIT as i32) =>
                {
                    'switch_7: {
                        match {
                            ((*(unsafe {
                                CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .Type as i32)
                        } {
                            __v if __v == (StructType_STRUCT_REFINERY as i32) => {
                                if (((unsafe {
                                    AbstractClass::What_Am_I(
                                        &raw const (*(base as *const AbstractClass)),
                                    )
                                }) as i32)
                                    == (RTTIType_RTTI_UNIT as i32))
                                {
                                    cell = (unsafe {
                                        Coord_Cell_53((unsafe { self.Center_Coord() }))
                                    });
                                    let mut unit: *mut UnitClass = (base as *mut UnitClass);
                                    cell =
                                        (unsafe { Adjacent_Cell_148(cell, FacingType_FACING_SW) });
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_60,
                                    ))
                                    .postfix_inc();
                                    if (unsafe {
                                        ObjectClass::Unlimbo_7(
                                            &raw mut (*(unit as *mut ObjectClass)),
                                            (unsafe {
                                                Cell_Coord_120(
                                                    ((unsafe {
                                                        Adjacent_Cell_150(
                                                            (cell as u32),
                                                            DirType_DIR_S,
                                                        )
                                                    })
                                                        as i16),
                                                )
                                            }),
                                            DirType_DIR_SW_X2,
                                        )
                                    }) {
                                        (*unit).PrimaryFacing = {
                                            let mut __v: FacingClass = std::mem::zeroed();
                                            FacingClass::construct_1(&raw mut __v, DirType_DIR_S);
                                            __v
                                        };
                                        (unsafe {
                                            MissionClass::Assign_Mission(
                                                &raw mut (*(unit as *mut MissionClass)),
                                                MissionType_MISSION_HARVEST,
                                            )
                                        });
                                    }
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_60,
                                    ))
                                    .postfix_dec();
                                } else {
                                    (unsafe { (*base).Scatter(0_u32, true, false) });
                                }
                                break 'switch_7;
                            }
                            __v if __v == (StructType_STRUCT_WEAP as i32) => {
                                if ((self.Mission as i32) == (MissionType_MISSION_UNLOAD as i32)) {
                                    {
                                        let mut index: i32 = 0;
                                        'loop_: while ((index)
                                            < (unsafe {
                                                DynamicVectorClass_BuildingClass_ptr_::Count(
                                                    &raw const (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Buildings_66,
                                                    )),
                                                )
                                            }))
                                        {
                                            'for_body: {
                                                let bldg: *mut BuildingClass = (*(unsafe {
                                                    DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Buildings_66,
                                                        )),
                                                        index,
                                                    )
                                                }));
                                                if ((((((unsafe { (*bldg).Owner() }) as i32)
                                                    == ((unsafe { self.Owner() }) as i32))
                                                    && (((unsafe {
                                                        BuildingClass::to_StructType(
                                                            &raw const (*(bldg
                                                                as *const BuildingClass)),
                                                        )
                                                    })
                                                        as i32)
                                                        == (StructType_STRUCT_WEAP as i32)))
                                                    && ((bldg) != (self as *mut BuildingClass)))
                                                    && (((*bldg).Mission as i32)
                                                        == (MissionType_MISSION_GUARD as i32)))
                                                    && (!(!(unsafe {
                                                        CCPtr_FactoryClass_::to_pmutFactoryClass(
                                                            &raw const (*bldg).Factory,
                                                        )
                                                    })
                                                    .is_null()))
                                                {
                                                    let temp: *mut FactoryClass = (unsafe {
                                                        CCPtr_FactoryClass_::to_pmutFactoryClass(
                                                            &raw const self.Factory,
                                                        )
                                                    });
                                                    (*bldg).Factory = self.Factory;
                                                    self.Factory = {
                                                        let mut __v: CCPtr_FactoryClass_ =
                                                            std::mem::zeroed();
                                                        CCPtr_FactoryClass_::construct_1(
                                                            &raw mut __v,
                                                            std::ptr::null_mut(),
                                                        );
                                                        __v
                                                    };
                                                    let retval: i32 =
                                                        (unsafe { (*bldg).Exit_Object(base) });
                                                    (*bldg).Factory = {
                                                        let mut __v: CCPtr_FactoryClass_ =
                                                            std::mem::zeroed();
                                                        CCPtr_FactoryClass_::construct_1(
                                                            &raw mut __v,
                                                            std::ptr::null_mut(),
                                                        );
                                                        __v
                                                    };
                                                    self.Factory = {
                                                        let mut __v: CCPtr_FactoryClass_ =
                                                            std::mem::zeroed();
                                                        CCPtr_FactoryClass_::construct_1(
                                                            &raw mut __v,
                                                            temp,
                                                        );
                                                        __v
                                                    };
                                                    return (retval);
                                                }
                                            }
                                            index.postfix_inc();
                                        }
                                    }
                                    return (1);
                                }
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_60))
                                    .postfix_inc();
                                if (unsafe {
                                    ObjectClass::Unlimbo_7(
                                        &raw mut (*(base as *mut ObjectClass)),
                                        (unsafe { self.Exit_Coord() }),
                                        DirType_DIR_S,
                                    )
                                }) {
                                    (unsafe {
                                        TechnoClass::Mark(
                                            &raw mut (*(base as *mut TechnoClass)),
                                            MarkType_MARK_UP,
                                        )
                                    });
                                    (*base).Coord = (unsafe { self.Exit_Coord() });
                                    (unsafe {
                                        TechnoClass::Mark(
                                            &raw mut (*(base as *mut TechnoClass)),
                                            MarkType_MARK_DOWN,
                                        )
                                    });
                                    (unsafe {
                                        RadioClass::Transmit_Message_8(
                                            ((self as *mut BuildingClass) as *mut RadioClass),
                                            RadioMessageType_RADIO_HELLO,
                                            (base as *mut RadioClass),
                                        )
                                    });
                                    (unsafe {
                                        RadioClass::Transmit_Message_7(
                                            ((self as *mut BuildingClass) as *mut RadioClass),
                                            RadioMessageType_RADIO_TETHER,
                                        )
                                    });
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            ((self as *mut BuildingClass) as *mut MissionClass),
                                            MissionType_MISSION_UNLOAD,
                                        )
                                    });
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_60,
                                    ))
                                    .postfix_dec();
                                    return (2);
                                }
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_60))
                                    .postfix_dec();
                                break 'switch_7;
                            }
                            __v if __v == (StructType_STRUCT_BARRACKS as i32)
                                || __v == (StructType_STRUCT_TENT as i32)
                                || __v == (StructType_STRUCT_KENNEL as i32) =>
                            {
                                cell = (unsafe { self.Find_Exit_Cell((base).cast_const()) });
                                if ((cell as i32) != (0)) {
                                    let dir: DirType = (unsafe {
                                        TechnoClass::Direction_62(
                                            ((self as *mut BuildingClass) as *mut TechnoClass),
                                            cell,
                                        )
                                    });
                                    let start: u32 = (unsafe { self.Exit_Coord() });
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_60,
                                    ))
                                    .postfix_inc();
                                    if (unsafe {
                                        ObjectClass::Unlimbo_7(
                                            &raw mut (*(base as *mut ObjectClass)),
                                            start,
                                            dir,
                                        )
                                    }) {
                                        (unsafe {
                                            MissionClass::Assign_Mission(
                                                &raw mut (*(base as *mut MissionClass)),
                                                MissionType_MISSION_MOVE,
                                            )
                                        });
                                        (unsafe {
                                            TechnoClass::Assign_Destination(
                                                &raw mut (*(base as *mut TechnoClass)),
                                                (unsafe { As_Target_152(cell) }),
                                            )
                                        });
                                        if (((*self.House).IQ)
                                            >= ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Rule_61,
                                            ))
                                            .IQGuardArea))
                                        {
                                            (unsafe {
                                                MissionClass::Assign_Mission(
                                                    &raw mut (*(base as *mut MissionClass)),
                                                    MissionType_MISSION_GUARD_AREA,
                                                )
                                            });
                                            (*base).ArchiveTarget = (unsafe {
                                                As_Target_152(
                                                    ((unsafe {
                                                        HouseClass::Where_To_Go(
                                                            &raw mut (*self.House),
                                                            (base as *mut FootClass),
                                                        )
                                                    })
                                                        as i16),
                                                )
                                            });
                                        }
                                        if (((unsafe {
                                            RadioClass::Transmit_Message_8(
                                                ((self as *mut BuildingClass) as *mut RadioClass),
                                                RadioMessageType_RADIO_HELLO,
                                                (base as *mut RadioClass),
                                            )
                                        }) as i32)
                                            == (RadioMessageType_RADIO_ROGER as i32))
                                        {
                                            (unsafe {
                                                RadioClass::Transmit_Message_7(
                                                    ((self as *mut BuildingClass)
                                                        as *mut RadioClass),
                                                    RadioMessageType_RADIO_UNLOAD,
                                                )
                                            });
                                        }
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ScenarioInit_60,
                                        ))
                                        .postfix_dec();
                                        return (2);
                                    }
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_60,
                                    ))
                                    .postfix_dec();
                                }
                                break 'switch_7;
                            }
                            _ => {
                                cell = (unsafe { self.Find_Exit_Cell((base).cast_const()) });
                                if ((cell as i32) != (0)) {
                                    let dir: DirType = (unsafe {
                                        TechnoClass::Direction_62(
                                            ((self as *mut BuildingClass) as *mut TechnoClass),
                                            cell,
                                        )
                                    });
                                    let start: u32 = (unsafe { self.Exit_Coord() });
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_60,
                                    ))
                                    .postfix_inc();
                                    if (unsafe {
                                        ObjectClass::Unlimbo_7(
                                            &raw mut (*(base as *mut ObjectClass)),
                                            start,
                                            dir,
                                        )
                                    }) {
                                        (unsafe {
                                            MissionClass::Assign_Mission(
                                                &raw mut (*(base as *mut MissionClass)),
                                                MissionType_MISSION_MOVE,
                                            )
                                        });
                                        (unsafe {
                                            TechnoClass::Assign_Destination(
                                                &raw mut (*(base as *mut TechnoClass)),
                                                (unsafe { As_Target_152(cell) }),
                                            )
                                        });
                                        if (((*self.House).IQ)
                                            >= ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Rule_61,
                                            ))
                                            .IQGuardArea))
                                        {
                                            (unsafe {
                                                MissionClass::Assign_Mission(
                                                    &raw mut (*(base as *mut MissionClass)),
                                                    MissionType_MISSION_GUARD_AREA,
                                                )
                                            });
                                            (*base).ArchiveTarget = (unsafe {
                                                As_Target_152(
                                                    ((unsafe {
                                                        HouseClass::Where_To_Go(
                                                            &raw mut (*self.House),
                                                            (base as *mut FootClass),
                                                        )
                                                    })
                                                        as i16),
                                                )
                                            });
                                        }
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ScenarioInit_60,
                                        ))
                                        .postfix_dec();
                                        return (2);
                                    }
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_60,
                                    ))
                                    .postfix_dec();
                                }
                                break 'switch_7;
                            }
                        }
                    };
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                    if !((*self.House).get_IsHuman() != 0) {
                        let node: *mut BaseNodeClass = (unsafe {
                            BaseClass::Next_Buildable_3(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_104)),
                                (*(unsafe {
                                    CCPtr_BuildingTypeClass_::operator_arrow(
                                        &raw const (*(base as *mut BuildingClass)).Class,
                                    )
                                }))
                                .Type,
                            )
                        });
                        let mut coord: u32 = 0_u32;
                        if !(node).is_null() {
                            coord = (unsafe { Cell_Coord_120((*node).Cell) });
                        } else {
                            coord = (unsafe {
                                HouseClass::Find_Build_Location(
                                    &raw mut (*self.House),
                                    (base as *mut BuildingClass),
                                )
                            });
                        }
                        if (coord != 0) {
                            if (unsafe {
                                BuildingClass::Flush_For_Placement(
                                    (self as *mut BuildingClass),
                                    base,
                                    (unsafe { Coord_Cell_53(coord) }),
                                )
                            }) {
                                return (1);
                            }
                            if (unsafe {
                                ObjectClass::Unlimbo_6(
                                    &raw mut (*(base as *mut ObjectClass)),
                                    coord,
                                )
                            }) {
                                if (!(node).is_null())
                                    && (((*(unsafe {
                                        CCPtr_BuildingTypeClass_::operator_arrow(
                                            &raw const (*(base as *mut BuildingClass)).Class,
                                        )
                                    }))
                                    .Type as i32)
                                        == ((*self.House).BuildStructure as i32))
                                {
                                    (*self.House).BuildStructure = StructType_STRUCT_NONE;
                                }
                                return (2);
                            }
                        }
                    }
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return (0);
    }
    unsafe fn Update_Buildables(&mut self) {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_58)) != (self.House)) {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_62)).Type as i32)
                != (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                || (((*self.House).get_IsHuman() as i32) == (false as i32))
            {
                return;
            }
        }
        let buildable_via_capture: bool = if ((self.get_IsCaptured() != 0)
            && ((self.ActLike as i32) != ((*self.House).ActLike as i32)))
        {
            true
        } else {
            false
        };
        let mut v: i32 = 0;
        let mut i: i32 = 0;
        let mut u: i32 = 0;
        let mut f: i32 = 0;
        let mut a: i32 = 0;
        if (!(self.get_IsInLimbo() != 0))
            && (unsafe {
                TechnoClass::Is_Discovered_By_Player_26(
                    ((self as *mut BuildingClass) as *mut TechnoClass),
                )
            })
        {
            'switch: {
                match {
                    ((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
                        .ToBuild as i32)
                } {
                    __v if __v == (RTTIType_RTTI_VESSELTYPE as i32) => {
                        v = (VesselType_VESSEL_FIRST as i32);
                        'loop_: while ((v) < (VesselType_VESSEL_COUNT as i32)) {
                            'for_body: {
                                if (unsafe {
                                    HouseClass::Can_Build(
                                        &raw const (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_58,
                                        ))
                                        .cast_const()),
                                        ((unsafe {
                                            VesselTypeClass::As_Reference(((v) as VesselType))
                                        })
                                            as *const TechnoTypeClass),
                                        self.ActLike,
                                    )
                                }) {
                                    if (((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_62,
                                    ))
                                    .Type as i32)
                                        == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                                    {
                                        (unsafe {
                                            Sidebar_Glyphx_Add_151(
                                                RTTIType_RTTI_VESSELTYPE,
                                                v,
                                                self.House,
                                                buildable_via_capture,
                                            )
                                        });
                                    } else {
                                        (unsafe {
                                            MapClass::Add_25(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_56,
                                                )),
                                                RTTIType_RTTI_VESSELTYPE,
                                                v,
                                                buildable_via_capture,
                                            )
                                        });
                                    }
                                }
                            }
                            v.postfix_inc();
                        }
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_BUILDINGTYPE as i32) => {
                        i = (StructType_STRUCT_FIRST as i32);
                        'loop_: while ((i) < (StructType_STRUCT_COUNT as i32)) {
                            'for_body: {
                                if (unsafe {
                                    HouseClass::Can_Build(
                                        &raw const (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_58,
                                        ))
                                        .cast_const()),
                                        ((unsafe {
                                            BuildingTypeClass::As_Reference(((i) as StructType))
                                        })
                                            as *const TechnoTypeClass),
                                        self.ActLike,
                                    )
                                }) {
                                    if (((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_62,
                                    ))
                                    .Type as i32)
                                        == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                                    {
                                        (unsafe {
                                            Sidebar_Glyphx_Add_151(
                                                RTTIType_RTTI_BUILDINGTYPE,
                                                i,
                                                self.House,
                                                buildable_via_capture,
                                            )
                                        });
                                    } else {
                                        (unsafe {
                                            MapClass::Add_25(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_56,
                                                )),
                                                RTTIType_RTTI_BUILDINGTYPE,
                                                i,
                                                buildable_via_capture,
                                            )
                                        });
                                    }
                                }
                            }
                            i.postfix_inc();
                        }
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                        u = (UnitType_UNIT_FIRST as i32);
                        'loop_: while ((u) < (UnitType_UNIT_COUNT as i32)) {
                            'for_body: {
                                if (unsafe {
                                    HouseClass::Can_Build(
                                        &raw const (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_58,
                                        ))
                                        .cast_const()),
                                        ((unsafe { UnitTypeClass::As_Reference(((u) as UnitType)) })
                                            as *const TechnoTypeClass),
                                        self.ActLike,
                                    )
                                }) {
                                    if (((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_62,
                                    ))
                                    .Type as i32)
                                        == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                                    {
                                        (unsafe {
                                            Sidebar_Glyphx_Add_151(
                                                RTTIType_RTTI_UNITTYPE,
                                                u,
                                                self.House,
                                                buildable_via_capture,
                                            )
                                        });
                                    } else {
                                        (unsafe {
                                            MapClass::Add_25(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_56,
                                                )),
                                                RTTIType_RTTI_UNITTYPE,
                                                u,
                                                buildable_via_capture,
                                            )
                                        });
                                    }
                                }
                            }
                            u.postfix_inc();
                        }
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32) => {
                        f = (InfantryType_INFANTRY_FIRST as i32);
                        'loop_: while ((f) < (InfantryType_INFANTRY_COUNT as i32)) {
                            'for_body: {
                                if (unsafe {
                                    HouseClass::Can_Build(
                                        &raw const (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_58,
                                        ))
                                        .cast_const()),
                                        ((unsafe {
                                            InfantryTypeClass::As_Reference(((f) as InfantryType))
                                        })
                                            as *const TechnoTypeClass),
                                        self.ActLike,
                                    )
                                }) {
                                    if ((*(unsafe {
                                        InfantryTypeClass::As_Reference(((f) as InfantryType))
                                    }))
                                    .get_IsDog()
                                        != 0)
                                    {
                                        if (((unsafe {
                                            BuildingClass::to_StructType(
                                                &raw const (*(self as *mut BuildingClass)),
                                            )
                                        }) as i32)
                                            == (StructType_STRUCT_KENNEL as i32))
                                        {
                                            if (((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Session_62,
                                            ))
                                            .Type
                                                as i32)
                                                == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                                            {
                                                (unsafe {
                                                    Sidebar_Glyphx_Add_151(
                                                        RTTIType_RTTI_INFANTRYTYPE,
                                                        f,
                                                        self.House,
                                                        buildable_via_capture,
                                                    )
                                                });
                                            } else {
                                                (unsafe {
                                                    MapClass::Add_25(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Map_56,
                                                        )),
                                                        RTTIType_RTTI_INFANTRYTYPE,
                                                        f,
                                                        buildable_via_capture,
                                                    )
                                                });
                                            }
                                        }
                                    } else {
                                        if (((unsafe {
                                            BuildingClass::to_StructType(
                                                &raw const (*(self as *mut BuildingClass)),
                                            )
                                        }) as i32)
                                            != (StructType_STRUCT_KENNEL as i32))
                                        {
                                            if (((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Session_62,
                                            ))
                                            .Type
                                                as i32)
                                                == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                                            {
                                                (unsafe {
                                                    Sidebar_Glyphx_Add_151(
                                                        RTTIType_RTTI_INFANTRYTYPE,
                                                        f,
                                                        self.House,
                                                        buildable_via_capture,
                                                    )
                                                });
                                            } else {
                                                (unsafe {
                                                    MapClass::Add_25(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Map_56,
                                                        )),
                                                        RTTIType_RTTI_INFANTRYTYPE,
                                                        f,
                                                        buildable_via_capture,
                                                    )
                                                });
                                            }
                                        }
                                    }
                                }
                            }
                            f.postfix_inc();
                        }
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32) => {
                        a = (AircraftType_AIRCRAFT_FIRST as i32);
                        'loop_: while ((a) < (AircraftType_AIRCRAFT_COUNT as i32)) {
                            'for_body: {
                                if (unsafe {
                                    HouseClass::Can_Build(
                                        &raw const (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_58,
                                        ))
                                        .cast_const()),
                                        ((unsafe {
                                            AircraftTypeClass::As_Reference(((a) as AircraftType))
                                        })
                                            as *const TechnoTypeClass),
                                        self.ActLike,
                                    )
                                }) {
                                    if (((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_62,
                                    ))
                                    .Type as i32)
                                        == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                                    {
                                        (unsafe {
                                            Sidebar_Glyphx_Add_151(
                                                RTTIType_RTTI_AIRCRAFTTYPE,
                                                a,
                                                self.House,
                                                buildable_via_capture,
                                            )
                                        });
                                    } else {
                                        (unsafe {
                                            MapClass::Add_25(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_56,
                                                )),
                                                RTTIType_RTTI_AIRCRAFTTYPE,
                                                a,
                                                buildable_via_capture,
                                            )
                                        });
                                    }
                                }
                            }
                            a.postfix_inc();
                        }
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
        }
    }
    unsafe fn Fire_Out(&mut self) {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
    }
    unsafe fn Limbo(&mut self) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if !(self.get_IsInLimbo() != 0) {
            (unsafe {
                let _techno: *mut TechnoClass = ((self as *mut BuildingClass) as *mut TechnoClass);
                HouseClass::Active_Remove(&raw mut (*self.House), _techno)
            });
            (*self.House).set_IsRecalcNeeded((true as u32));
            (unsafe { HouseClass::Recalc_Center(&raw mut (*self.House)) });
            (unsafe {
                let _adjust: i32 = -(unsafe {
                    BuildingClass::Power_Output((self as *mut BuildingClass).cast_const())
                });
                HouseClass::Adjust_Power(&raw mut (*self.House), _adjust)
            });
            (unsafe {
                let _adjust: i32 = -(*(unsafe {
                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                }))
                .Drain;
                HouseClass::Adjust_Drain(&raw mut (*self.House), _adjust)
            });
            (unsafe {
                let _adjust: i32 = (((*(unsafe {
                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                }))
                .Capacity)
                    .wrapping_neg() as i32);
                HouseClass::Adjust_Capacity(&raw mut (*self.House), _adjust, true)
            });
            if ((self.House) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_58))) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)).set_IsToRedraw(1);
                (unsafe {
                    MapClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                        false,
                    )
                });
            }
        }
        return (unsafe { TechnoClass::Limbo(((self as *mut BuildingClass) as *mut TechnoClass)) });
    }
    unsafe fn Turret_Facing(&self) -> DirType {
        if (!((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
            .get_IsTurretEquipped()
            != 0))
            && (unsafe { Target_Legal_141(self.TarCom) })
        {
            return (unsafe {
                let _coord1: u32 = (unsafe { self.Center_Coord() });
                let _coord2: u32 = (unsafe { As_Coord_142(self.TarCom) });
                Direction_143(_coord1, _coord2)
            });
        }
        return (unsafe { FacingClass::Current(&raw const self.PrimaryFacing) });
    }
    unsafe fn Greatest_Threat(&self, mut threat: ThreatType) -> u16 {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *const BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if !(((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
            .PrimaryWeapon)
            .is_null())
        {
            threat = (unsafe {
                let _a: ThreatType = threat;
                operator_bitor_127(
                    _a,
                    (unsafe {
                        WeaponTypeClass::Allowed_Threats(
                            &raw const (*(*(unsafe {
                                CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .PrimaryWeapon),
                        )
                    }),
                )
            });
        }
        if !(((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
            .SecondaryWeapon)
            .is_null())
        {
            threat = (unsafe {
                let _a: ThreatType = threat;
                operator_bitor_127(
                    _a,
                    (unsafe {
                        WeaponTypeClass::Allowed_Threats(
                            &raw const (*(*(unsafe {
                                CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .SecondaryWeapon),
                        )
                    }),
                )
            });
        }
        if ((*self.House).get_IsHuman() != 0) {
            threat = (unsafe {
                let _a: ThreatType = threat;
                operator_bitand_129(
                    _a,
                    (unsafe { operator_bitnot_128(ThreatType_THREAT_BUILDINGS) }),
                )
            });
        }
        threat = (unsafe {
            let _a: ThreatType = threat;
            operator_bitor_127(_a, ThreatType_THREAT_RANGE)
        });
        return (unsafe {
            TechnoClass::Greatest_Threat(
                ((self as *const BuildingClass) as *const TechnoClass).cast_const(),
                threat,
            )
        });
    }
    unsafe fn Grand_Opening(&mut self, captured: bool) {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (!(self.get_HasOpened() != 0)) || (captured) {
            self.set_HasOpened((true as u32));
            (unsafe {
                let _adjust: i32 =
                    (*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
                        .Drain;
                HouseClass::Adjust_Drain(&raw mut (*self.House), _adjust)
            });
            (unsafe {
                let _adjust: i32 = ((*(unsafe {
                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                }))
                .Capacity as i32);
                HouseClass::Adjust_Capacity(&raw mut (*self.House), _adjust, false)
            });
            (*self.House).set_IsRecalcNeeded((true as u32));
            if ((((((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_REFINERY as i32))
                && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_60)) != 0)))
                && (!(captured)))
                && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_133))))
                && (((!((*self.House).get_IsHuman() != 0)) || ((self.PurchasePrice) == (0)))
                    || ((self.PurchasePrice)
                        > (unsafe {
                            TechnoTypeClass::Raw_Cost(
                                &raw const (*((unsafe {
                                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                                })
                                    as *const TechnoTypeClass)),
                            )
                        })))
            {
                let mut cell: i16 = (unsafe {
                    Coord_Cell_53(
                        (unsafe {
                            Adjacent_Cell_150((unsafe { self.Center_Coord() }), DirType_DIR_S)
                        }),
                    )
                });
                let mut unit: *mut UnitClass = {
                    let mut __p: *mut UnitClass = Box::leak(Box::new(std::mem::zeroed()));
                    UnitClass::construct_1(
                        __p,
                        UnitType_UNIT_HARVESTER,
                        (*(unsafe {
                            CCPtr_HouseTypeClass_::operator_arrow(&raw const (*self.House).Class)
                        }))
                        .House,
                    );
                    __p
                };
                if !((unit).is_null()) {
                    if !(unsafe {
                        ObjectClass::Unlimbo_7(
                            &raw mut (*(unit as *mut ObjectClass)),
                            (unsafe { Cell_Coord_120(cell) }),
                            DirType_DIR_W,
                        )
                    }) {
                        {
                            let mut i: i32 = 0;
                            'loop_: while ((i) < (10)) {
                                'for_body: {
                                    cell = (unsafe {
                                        UnitClass::Nearby_Location(
                                            &raw mut (*(unit as *mut UnitClass)),
                                            ((self as *mut BuildingClass) as *mut TechnoClass),
                                            i,
                                        )
                                    });
                                    if (unsafe {
                                        ObjectClass::Unlimbo_7(
                                            &raw mut (*(unit as *mut ObjectClass)),
                                            (unsafe { Cell_Coord_120(cell) }),
                                            DirType_DIR_SW,
                                        )
                                    }) {
                                        break 'loop_;
                                    }
                                }
                                i.postfix_inc();
                            }
                        }
                        if ((*unit).get_IsInLimbo() != 0) {
                            (unsafe {
                                HouseClass::Refund_Money(
                                    &raw mut (*self.House),
                                    ((unsafe {
                                        TechnoTypeClass::Cost_Of(
                                            ((*unit).Class as *const TechnoTypeClass),
                                        )
                                    }) as u32),
                                )
                            });
                            {
                                let mut __p = unit;
                                if !__p.is_null() {
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                        }
                    }
                } else {
                    (unsafe {
                        HouseClass::Refund_Money(
                            &raw mut (*self.House),
                            ((unsafe {
                                TechnoTypeClass::Cost_Of(
                                    &raw const (*(unsafe {
                                        UnitTypeClass::As_Reference(UnitType_UNIT_HARVESTER)
                                    }
                                        as *const TechnoTypeClass)),
                                )
                            }) as u32),
                        )
                    });
                }
            }
            if ((!((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_61)).get_IsSeparate()
                != 0))
                && (((unsafe {
                    BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                }) as i32)
                    == (StructType_STRUCT_HELIPAD as i32)))
                && (!(captured))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_60)).postfix_inc();
                let mut air: *mut AircraftClass = std::ptr::null_mut();
                if ((((*self.House).ActLike as i32) == (HousesType_HOUSE_USSR as i32))
                    || (((*self.House).ActLike as i32) == (HousesType_HOUSE_BAD as i32)))
                    || (((*self.House).ActLike as i32) == (HousesType_HOUSE_UKRAINE as i32))
                {
                    air = {
                        let mut __p: *mut AircraftClass = Box::leak(Box::new(std::mem::zeroed()));
                        AircraftClass::construct_1(
                            __p,
                            AircraftType_AIRCRAFT_HIND,
                            (*(unsafe {
                                CCPtr_HouseTypeClass_::operator_arrow(
                                    &raw const (*self.House).Class,
                                )
                            }))
                            .House,
                        );
                        __p
                    };
                } else {
                    air = {
                        let mut __p: *mut AircraftClass = Box::leak(Box::new(std::mem::zeroed()));
                        AircraftClass::construct_1(
                            __p,
                            AircraftType_AIRCRAFT_LONGBOW,
                            (*(unsafe {
                                CCPtr_HouseTypeClass_::operator_arrow(
                                    &raw const (*self.House).Class,
                                )
                            }))
                            .House,
                        );
                        __p
                    };
                }
                if !(air).is_null() {
                    (*air).Height = 0;
                    if (unsafe {
                        let _dir: DirType =
                            (unsafe { AircraftClass::Pose_Dir(&raw const (*(air).cast_const())) });
                        ObjectClass::Unlimbo_7(
                            &raw mut (*(air as *mut ObjectClass)),
                            (unsafe { self.Docking_Coord() }),
                            _dir,
                        )
                    }) {
                        (unsafe {
                            MissionClass::Assign_Mission(
                                &raw mut (*(air as *mut MissionClass)),
                                MissionType_MISSION_GUARD,
                            )
                        });
                        (unsafe {
                            RadioClass::Transmit_Message_8(
                                &raw mut (*(air as *mut RadioClass)),
                                RadioMessageType_RADIO_HELLO,
                                ((self as *mut BuildingClass) as *mut RadioClass),
                            )
                        });
                        (unsafe {
                            RadioClass::Transmit_Message_7(
                                ((self as *mut BuildingClass) as *mut RadioClass),
                                RadioMessageType_RADIO_TETHER,
                            )
                        });
                    }
                }
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_60)).postfix_dec();
            }
        }
    }
    unsafe fn Repair(&mut self, control: i32) {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        'switch: {
            match { control } {
                __v if __v == -1_i32 => {
                    self.set_IsRepairing(
                        (((self.get_IsRepairing() as i32) == (false as i32)) as u32),
                    );
                    break 'switch;
                }
                __v if __v == 1 => {
                    if (self.get_IsRepairing() != 0) {
                        return;
                    }
                    self.set_IsRepairing((true as u32));
                    break 'switch;
                }
                __v if __v == 0 => {
                    if !(self.get_IsRepairing() != 0) {
                        return;
                    }
                    self.set_IsRepairing((false as u32));
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        let mut soundid: VocType = VocType_VOC_NONE;
        if (self.get_IsRepairing() != 0) {
            if ((self.Strength as i32)
                == ((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
                    .MaxStrength as i32))
            {
                soundid = VocType_VOC_SCOLD;
            } else {
                soundid = ((0) as VocType);
                if ((*self.House).get_IsPlayerControl() != 0) {
                    (unsafe {
                        TechnoClass::Clicked_As_Target(
                            ((self as *mut BuildingClass) as *mut TechnoClass),
                            (*(unsafe {
                                CCPtr_HouseTypeClass_::operator_arrow(
                                    &raw const (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PlayerPtr_58,
                                    )))
                                    .Class,
                                )
                            }))
                            .House,
                        )
                    });
                }
                self.set_IsWrenchVisible((true as u32));
            }
        } else {
            soundid = ((0) as VocType);
        }
        if ((*self.House).get_IsPlayerControl() != 0) {
            (unsafe { Sound_Effect_163((soundid as i32), self.Coord) });
        }
    }
    unsafe fn Sell_Back(&mut self, control: i32) {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if !(unsafe {
            BuildingTypeClass::Get_Buildup_Data(
                &raw const (*(unsafe {
                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                })
                .cast_const()),
            )
        })
        .is_null()
        {
            let mut decon: bool = false;
            'switch: {
                match { control } {
                    __v if __v == -1_i32 => {
                        decon =
                            ((self.Mission as i32) != (MissionType_MISSION_DECONSTRUCTION as i32));
                        break 'switch;
                    }
                    __v if __v == 1 => {
                        if ((self.Mission as i32) == (MissionType_MISSION_DECONSTRUCTION as i32)) {
                            return;
                        }
                        if (self.get_IsGoingToBlow() != 0) {
                            return;
                        }
                        decon = true;
                        break 'switch;
                    }
                    __v if __v == 0 => {
                        if ((self.Mission as i32) != (MissionType_MISSION_DECONSTRUCTION as i32)) {
                            return;
                        }
                        decon = false;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            if decon {
                (unsafe {
                    MissionClass::Assign_Mission(
                        ((self as *mut BuildingClass) as *mut MissionClass),
                        MissionType_MISSION_DECONSTRUCTION,
                    )
                });
                (unsafe { self.Commence() });
                if ((*self.House).get_IsPlayerControl() != 0) {
                    (unsafe {
                        TechnoClass::Clicked_As_Target(
                            ((self as *mut BuildingClass) as *mut TechnoClass),
                            (*(unsafe {
                                CCPtr_HouseTypeClass_::operator_arrow(
                                    &raw const (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PlayerPtr_58,
                                    )))
                                    .Class,
                                )
                            }))
                            .House,
                        )
                    });
                }
            }
            if ((*self.House).get_IsPlayerControl() != 0) {
                (unsafe { Sound_Effect_168((((0) as VocType) as i32)) });
            }
        }
    }
    unsafe fn What_Action_19(&self, object: *const ObjectClass) -> ActionType {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *const BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        let mut action: ActionType = (unsafe {
            TechnoClass::What_Action_79(
                ((self as *const BuildingClass) as *const TechnoClass).cast_const(),
                object,
            )
        });
        if ((action as i32) == (ActionType_ACTION_SELF as i32)) {
            let mut index: i32 = 0_i32;
            if ((unsafe {
                BuildingTypeClass::Is_Factory(
                    &raw const (*(unsafe {
                        CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                    })
                    .cast_const()),
                )
            }) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_58))
                == (self.House)))
                && ((*(unsafe {
                    let _type_: RTTIType = (*(unsafe {
                        CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                    }))
                    .ToBuild;
                    HouseClass::Factory_Counter(&raw mut (*self.House), _type_)
                })) > (1))
            {
                'switch: {
                    match {
                        ((*(unsafe {
                            CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .ToBuild as i32)
                    } {
                        __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32)
                            || __v == (RTTIType_RTTI_INFANTRY as i32) =>
                        {
                            action = ActionType_ACTION_NONE;
                            if (((unsafe {
                                BuildingClass::to_StructType(
                                    &raw const (*(self as *const BuildingClass)),
                                )
                            }) as i32)
                                == (StructType_STRUCT_KENNEL as i32))
                            {
                                index = 0;
                                'loop_: while ((index)
                                    < (unsafe {
                                        DynamicVectorClass_BuildingClass_ptr_::Count(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Buildings_66,
                                            )),
                                        )
                                    }))
                                {
                                    'for_body: {
                                        let bldg: *mut BuildingClass = (*(unsafe {
                                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Buildings_66,
                                                )),
                                                index,
                                            )
                                        }));
                                        if ((((bldg).cast_const())
                                            != (self as *const BuildingClass))
                                            && (((unsafe { (*bldg).Owner() }) as i32)
                                                == ((unsafe { self.Owner() }) as i32)))
                                            && (((unsafe {
                                                BuildingClass::to_StructType(
                                                    &raw const (*(bldg as *const BuildingClass)),
                                                )
                                            })
                                                as i32)
                                                == (StructType_STRUCT_KENNEL as i32))
                                        {
                                            action = ActionType_ACTION_TOGGLE_PRIMARY;
                                            break 'loop_;
                                        }
                                    }
                                    index.postfix_inc();
                                }
                            } else {
                                index = 0;
                                'loop_: while ((index)
                                    < (unsafe {
                                        DynamicVectorClass_BuildingClass_ptr_::Count(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Buildings_66,
                                            )),
                                        )
                                    }))
                                {
                                    'for_body: {
                                        let bldg: *mut BuildingClass = (*(unsafe {
                                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Buildings_66,
                                                )),
                                                index,
                                            )
                                        }));
                                        if (((((bldg).cast_const())
                                            != (self as *const BuildingClass))
                                            && (((unsafe { (*bldg).Owner() }) as i32)
                                                == ((unsafe { self.Owner() }) as i32)))
                                            && (((*(unsafe {
                                                CCPtr_BuildingTypeClass_::operator_arrow(
                                                    &raw const (*bldg).Class,
                                                )
                                            }))
                                            .ToBuild
                                                as i32)
                                                == (RTTIType_RTTI_INFANTRYTYPE as i32)))
                                            && (((unsafe {
                                                BuildingClass::to_StructType(
                                                    &raw const (*(bldg as *const BuildingClass)),
                                                )
                                            })
                                                as i32)
                                                != (StructType_STRUCT_KENNEL as i32))
                                        {
                                            action = ActionType_ACTION_TOGGLE_PRIMARY;
                                            break 'loop_;
                                        }
                                    }
                                    index.postfix_inc();
                                }
                            }
                            break 'switch;
                        }
                        __v if __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32)
                            || __v == (RTTIType_RTTI_AIRCRAFT as i32) =>
                        {
                            action = ActionType_ACTION_NONE;
                            if (((unsafe {
                                BuildingClass::to_StructType(
                                    &raw const (*(self as *const BuildingClass)),
                                )
                            }) as i32)
                                == (StructType_STRUCT_AIRSTRIP as i32))
                            {
                                index = 0;
                                'loop_: while ((index)
                                    < (unsafe {
                                        DynamicVectorClass_BuildingClass_ptr_::Count(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Buildings_66,
                                            )),
                                        )
                                    }))
                                {
                                    'for_body: {
                                        let bldg: *mut BuildingClass = (*(unsafe {
                                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Buildings_66,
                                                )),
                                                index,
                                            )
                                        }));
                                        if ((((bldg).cast_const())
                                            != (self as *const BuildingClass))
                                            && (((unsafe { (*bldg).Owner() }) as i32)
                                                == ((unsafe { self.Owner() }) as i32)))
                                            && (((unsafe {
                                                BuildingClass::to_StructType(
                                                    &raw const (*(bldg as *const BuildingClass)),
                                                )
                                            })
                                                as i32)
                                                == (StructType_STRUCT_AIRSTRIP as i32))
                                        {
                                            action = ActionType_ACTION_TOGGLE_PRIMARY;
                                            break 'loop_;
                                        }
                                    }
                                    index.postfix_inc();
                                }
                            } else {
                                index = 0;
                                'loop_: while ((index)
                                    < (unsafe {
                                        DynamicVectorClass_BuildingClass_ptr_::Count(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Buildings_66,
                                            )),
                                        )
                                    }))
                                {
                                    'for_body: {
                                        let bldg: *mut BuildingClass = (*(unsafe {
                                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Buildings_66,
                                                )),
                                                index,
                                            )
                                        }));
                                        if (((((bldg).cast_const())
                                            != (self as *const BuildingClass))
                                            && (((unsafe { (*bldg).Owner() }) as i32)
                                                == ((unsafe { self.Owner() }) as i32)))
                                            && (((*(unsafe {
                                                CCPtr_BuildingTypeClass_::operator_arrow(
                                                    &raw const (*bldg).Class,
                                                )
                                            }))
                                            .ToBuild
                                                as i32)
                                                == (RTTIType_RTTI_AIRCRAFTTYPE as i32)))
                                            && (((unsafe {
                                                BuildingClass::to_StructType(
                                                    &raw const (*(bldg as *const BuildingClass)),
                                                )
                                            })
                                                as i32)
                                                != (StructType_STRUCT_AIRSTRIP as i32))
                                        {
                                            action = ActionType_ACTION_TOGGLE_PRIMARY;
                                            break 'loop_;
                                        }
                                    }
                                    index.postfix_inc();
                                }
                            }
                            break 'switch;
                        }
                        __v if __v == (RTTIType_RTTI_UNITTYPE as i32)
                            || __v == (RTTIType_RTTI_UNIT as i32)
                            || __v == (RTTIType_RTTI_VESSELTYPE as i32)
                            || __v == (RTTIType_RTTI_VESSEL as i32) =>
                        {
                            action = ActionType_ACTION_TOGGLE_PRIMARY;
                            break 'switch;
                        }
                        __v if __v == (RTTIType_RTTI_NONE as i32) => {
                            action = ActionType_ACTION_NONE;
                            break 'switch;
                        }
                        _ => {
                            break 'switch;
                        }
                    }
                };
            } else {
                action = ActionType_ACTION_NONE;
            }
        }
        if ((action as i32) == (ActionType_ACTION_ATTACK as i32))
            && (((((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_SAM as i32))
                || (((unsafe {
                    BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
                }) as i32)
                    == (StructType_STRUCT_AAGUN as i32)))
                || (!(unsafe {
                    TechnoClass::In_Range_59(
                        ((self as *const BuildingClass) as *const TechnoClass),
                        object,
                        0,
                    )
                })))
        {
            action = ActionType_ACTION_NONE;
        }
        if ((action as i32) == (ActionType_ACTION_MOVE as i32)) {
            action = ActionType_ACTION_NONE;
        }
        return (action);
    }
    unsafe fn What_Action_20(&self, mut cell: i16) -> ActionType {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *const BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        let mut action: ActionType = (unsafe {
            TechnoClass::What_Action_80(
                ((self as *const BuildingClass) as *const TechnoClass).cast_const(),
                cell,
            )
        });
        if ((action as i32) == (ActionType_ACTION_MOVE as i32))
            && ((((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
            }) as i32)
                != (StructType_STRUCT_CONST as i32))
                || (!(unsafe { Is_MCV_Deploy_145() })))
        {
            action = ActionType_ACTION_NONE;
        }
        if (((action as i32) == (ActionType_ACTION_ATTACK as i32))
            && (!(((*(unsafe {
                CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
            }))
            .PrimaryWeapon)
                .is_null())))
            && (!((*(*(*(unsafe {
                CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
            }))
            .PrimaryWeapon)
                .Bullet)
                .get_IsAntiGround()
                != 0))
        {
            action = ActionType_ACTION_NONE;
        }
        return (action);
    }
    pub unsafe fn Begin_Mode(this: *mut Self, mut bstate: BStateType) {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        assert!(((*this).get_IsActive() != 0));
        (*this).QueueBState = bstate;
        if ((((*this).BState as i32) == (BStateType_BSTATE_NONE as i32))
            || ((bstate as i32) == (BStateType_BSTATE_CONSTRUCTION as i32)))
            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_60)) != 0)
        {
            (*this).BState = bstate;
            (*this).QueueBState = BStateType_BSTATE_NONE;
            let mut ctrl: *const BuildingTypeClass_AnimControlType =
                (unsafe { BuildingClass::Fetch_Anim_Control((this as *mut BuildingClass)) });
            let mut rate: i32 = (*ctrl).Rate;
            if ((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .get_IsRegulated()
                != 0)
                && ((bstate as i32) != (BStateType_BSTATE_CONSTRUCTION as i32))
            {
                rate = (unsafe {
                    GameOptionsClass::Normalize_Delay(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_94)),
                        rate,
                    )
                });
            }
            (unsafe { TechnoClass::Set_Rate((this as *mut TechnoClass), rate) });
            (unsafe { TechnoClass::Set_Stage((this as *mut TechnoClass), (*ctrl).Start) });
        }
    }
    pub unsafe fn Center_Coord(&self) -> u32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *const BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        return (unsafe {
            let _a: u32 = self.Coord;
            let _b: u32 = (*CenterOffset_139_get_mut())[((*(unsafe {
                CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
            }))
            .Size) as usize];
            Coord_Add_149(_a, _b)
        });
    }
    unsafe fn Docking_Coord(&self) -> u32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *const BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass))) })
            as i32)
            == (StructType_STRUCT_HELIPAD as i32))
        {
            return (unsafe { Coord_Add_149(self.Coord, (unsafe { XY_Coord_54((24), (18)) })) });
        }
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass))) })
            as i32)
            == (StructType_STRUCT_AIRSTRIP as i32))
        {
            return (unsafe {
                Coord_Add_149(
                    self.Coord,
                    (unsafe { XY_Coord_54(((24) + ((24) / (2))), (28)) }),
                )
            });
        }
        return (unsafe {
            TechnoClass::Docking_Coord(
                ((self as *const BuildingClass) as *const TechnoClass).cast_const(),
            )
        });
    }
    unsafe fn Can_Fire(&self, mut target: u16, which: i32) -> FireErrorType {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *const BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        let canfire: FireErrorType = (unsafe {
            TechnoClass::Can_Fire(
                ((self as *const BuildingClass) as *const TechnoClass).cast_const(),
                target,
                which,
            )
        });
        if ((canfire as i32) == (FireErrorType_FIRE_OK as i32)) {
            if ((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
                .get_IsTurretEquipped()
                != 0)
            {
                let mut diff: i32 = (unsafe {
                    let _facing: DirType = (unsafe {
                        let _target: u16 = self.TarCom;
                        TechnoClass::Direction_61(
                            ((self as *const BuildingClass) as *const TechnoClass),
                            _target,
                        )
                    });
                    FacingClass::Difference_12(&raw const self.PrimaryFacing, _facing)
                });
                diff = diff.abs();
                if ((unsafe { ABS_131(diff) })
                    > (if (((unsafe {
                        BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
                    }) as i32)
                        == (StructType_STRUCT_SAM as i32))
                    {
                        64
                    } else {
                        8
                    }))
                {
                    return (FireErrorType_FIRE_FACING);
                }
            }
            if ((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
                .get_IsPowered()
                != 0)
                && ((unsafe {
                    HouseClass::Power_Fraction(&raw const (*(self.House).cast_const()))
                }) < (1))
            {
                return (FireErrorType_FIRE_BUSY);
            }
            if ((!(((*(unsafe {
                CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
            }))
            .PrimaryWeapon)
                .is_null()))
                && ((*(*(unsafe {
                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                }))
                .PrimaryWeapon)
                    .get_IsElectric()
                    != 0))
                && (!(self.get_IsCharged() != 0))
            {
                return (FireErrorType_FIRE_BUSY);
            }
        }
        return (canfire);
    }
    unsafe fn Toggle_Primary(&mut self) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (self.get_IsLeader() != 0) {
            self.set_IsLeader((false as u32));
        } else {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_66,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let building: *mut BuildingClass = (*(unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_66,
                                )),
                                index,
                            )
                        }));
                        if ((!((*building).get_IsInLimbo() != 0))
                            && (((unsafe { (*building).Owner() }) as i32)
                                == ((unsafe { self.Owner() }) as i32)))
                            && (((*(unsafe {
                                CCPtr_BuildingTypeClass_::operator_arrow(
                                    &raw const (*building).Class,
                                )
                            }))
                            .ToBuild as i32)
                                == ((*(unsafe {
                                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                                }))
                                .ToBuild as i32))
                        {
                            if (((*(unsafe {
                                CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .ToBuild as i32)
                                == (RTTIType_RTTI_INFANTRYTYPE as i32))
                            {
                                if (((unsafe {
                                    BuildingClass::to_StructType(
                                        &raw const (*(building as *const BuildingClass)),
                                    )
                                }) as i32)
                                    == (StructType_STRUCT_KENNEL as i32))
                                    && (((unsafe {
                                        BuildingClass::to_StructType(
                                            &raw const (*(self as *mut BuildingClass)),
                                        )
                                    }) as i32)
                                        == (StructType_STRUCT_KENNEL as i32))
                                {
                                    (*building).set_IsLeader((false as u32));
                                } else {
                                    if (((unsafe {
                                        BuildingClass::to_StructType(
                                            &raw const (*(building as *const BuildingClass)),
                                        )
                                    }) as i32)
                                        != (StructType_STRUCT_KENNEL as i32))
                                        && (((unsafe {
                                            BuildingClass::to_StructType(
                                                &raw const (*(self as *mut BuildingClass)),
                                            )
                                        }) as i32)
                                            != (StructType_STRUCT_KENNEL as i32))
                                    {
                                        (*building).set_IsLeader((false as u32));
                                    }
                                }
                            } else if (((*(unsafe {
                                CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .ToBuild as i32)
                                == (RTTIType_RTTI_AIRCRAFTTYPE as i32))
                            {
                                if (((unsafe {
                                    BuildingClass::to_StructType(
                                        &raw const (*(building as *const BuildingClass)),
                                    )
                                }) as i32)
                                    == (StructType_STRUCT_AIRSTRIP as i32))
                                    && (((unsafe {
                                        BuildingClass::to_StructType(
                                            &raw const (*(self as *mut BuildingClass)),
                                        )
                                    }) as i32)
                                        == (StructType_STRUCT_AIRSTRIP as i32))
                                {
                                    (*building).set_IsLeader((false as u32));
                                } else {
                                    if (((unsafe {
                                        BuildingClass::to_StructType(
                                            &raw const (*(building as *const BuildingClass)),
                                        )
                                    }) as i32)
                                        != (StructType_STRUCT_AIRSTRIP as i32))
                                        && (((unsafe {
                                            BuildingClass::to_StructType(
                                                &raw const (*(self as *mut BuildingClass)),
                                            )
                                        }) as i32)
                                            != (StructType_STRUCT_AIRSTRIP as i32))
                                    {
                                        (*building).set_IsLeader((false as u32));
                                    }
                                }
                            } else {
                                (*building).set_IsLeader((false as u32));
                            }
                        }
                    }
                    index.postfix_inc();
                }
            }
            self.set_IsLeader((true as u32));
            if !((*self.House).get_IsHuman() as *mut HouseClass).is_null() {
                (unsafe { Speak_169(VoxType_VOX_PRIMARY_SELECTED, self.House) });
            }
        }
        (unsafe { self.Mark(MarkType_MARK_CHANGE) });
        return ((self.get_IsLeader()) != 0);
    }
    unsafe fn Captured(&mut self, newowner: *mut HouseClass) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (unsafe { self.Can_Capture() }) && ((newowner) != (self.House)) {
            if ((*newowner).get_IsHuman() != 0) {
                let object_type: *const TechnoTypeClass = (unsafe {
                    TechnoClass::Techno_Type_Class(
                        ((self as *mut BuildingClass) as *mut TechnoClass),
                    )
                });
                if !(object_type).is_null() {
                    if (((*newowner).ActLike as i32) != ((*self.House).ActLike as i32)) {
                        (unsafe {
                            On_Achievement_Event_167(
                                newowner,
                                c"OPPOSING_BUILDING_CAPTURED".as_ptr(),
                                (*object_type).IniName.as_ptr(),
                            )
                        });
                    } else {
                        (unsafe {
                            On_Achievement_Event_167(
                                newowner,
                                c"BUILDING_CAPTURED".as_ptr(),
                                (*object_type).IniName.as_ptr(),
                            )
                        });
                    }
                }
            }
            if (((self.SpiedBy)
                & (((1)
                    << (((*(unsafe {
                        CCPtr_HouseTypeClass_::operator_arrow(&raw const (*newowner).Class)
                    }))
                    .House) as i32)) as u32))
                != 0)
            {
                {
                    let mut __tmp_32 = (((1)
                        << (((*(unsafe {
                            CCPtr_HouseTypeClass_::operator_arrow(&raw const (*newowner).Class)
                        }))
                        .House) as i32)) as u32);
                    self.SpiedBy = self.SpiedBy.wrapping_sub(__tmp_32)
                };
                if (((unsafe {
                    BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                }) as i32)
                    == (StructType_STRUCT_RADAR as i32))
                {
                    (unsafe { BuildingClass::Update_Radar_Spied((self as *mut BuildingClass)) });
                }
            }
            if ((self.House) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_58))) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)).set_IsToRedraw(1);
                (unsafe {
                    MapClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                        false,
                    )
                });
            }
            if (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_GAP as i32))
            {
                (unsafe { BuildingClass::Remove_Gap_Effect((self as *mut BuildingClass)) });
                self.set_IsJamming((false as u32));
                self.Arm = 0_u8;
            }
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_62)).Type as i32)
                == (GameEnum_GAME_INTERNET as i32))
            {
                (unsafe {
                    UnitTrackerClass::Increment_Unit_Total_4(
                        &raw mut (*(*newowner).CapturedBuildings),
                        ((*(unsafe {
                            CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .Type as i32),
                    )
                });
            }
            (unsafe {
                let _adjust: i32 = -(unsafe {
                    BuildingClass::Power_Output((self as *mut BuildingClass).cast_const())
                });
                HouseClass::Adjust_Power(&raw mut (*self.House), _adjust)
            });
            self.LastStrength = 0;
            (unsafe {
                let _adjust: i32 = -(*(unsafe {
                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                }))
                .Drain;
                HouseClass::Adjust_Drain(&raw mut (*self.House), _adjust)
            });
            let booty: i32 = (unsafe {
                let _adjust: i32 = (((*(unsafe {
                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                }))
                .Capacity)
                    .wrapping_neg() as i32);
                HouseClass::Adjust_Capacity(&raw mut (*self.House), _adjust, true)
            });
            let mut tech: *mut TechnoClass = (unsafe {
                TechnoClass::Attached_Object(((self as *mut BuildingClass) as *mut TechnoClass))
            } as *mut TechnoClass);
            if !(tech).is_null() {
                (unsafe {
                    TechnoClass::Captured(&raw mut (*(tech as *mut TechnoClass)), newowner)
                });
            }
            tech = (unsafe {
                RadioClass::Contact_With_Whom(((self as *mut BuildingClass) as *mut RadioClass))
            });
            if !(tech).is_null() {
                if (((unsafe {
                    RadioClass::Transmit_Message_7(
                        ((self as *mut BuildingClass) as *mut RadioClass),
                        RadioMessageType_RADIO_NEED_TO_MOVE,
                    )
                }) as i32)
                    == (RadioMessageType_RADIO_ROGER as i32))
                    && (((unsafe {
                        Distance_166(
                            (unsafe {
                                ObjectClass::Center_Coord(
                                    &raw const (*(tech as *const ObjectClass)),
                                )
                            }),
                            (unsafe { self.Docking_Coord() }),
                        )
                    }) < (64))
                        || (((((unsafe {
                            AbstractClass::What_Am_I(&raw const (*(tech as *const AbstractClass)))
                        }) as i32)
                            == (RTTIType_RTTI_AIRCRAFT as i32))
                            && ((*(*(tech as *mut AircraftClass)).Class).get_IsFixedWing() != 0))
                            && (((unsafe {
                                AircraftClass::In_Which_Layer(
                                    &raw const (*(tech as *mut AircraftClass).cast_const()),
                                )
                            }) as i32)
                                == (LayerType_LAYER_GROUND as i32))))
                {
                    (unsafe {
                        TechnoClass::Captured(&raw mut (*(tech as *mut TechnoClass)), newowner)
                    });
                } else {
                    (unsafe {
                        RadioClass::Transmit_Message_7(
                            ((self as *mut BuildingClass) as *mut RadioClass),
                            RadioMessageType_RADIO_RUN_AWAY,
                        )
                    });
                    (unsafe {
                        RadioClass::Transmit_Message_7(
                            ((self as *mut BuildingClass) as *mut RadioClass),
                            RadioMessageType_RADIO_OVER_OUT,
                        )
                    });
                }
            }
            if !(unsafe { CCPtr_FactoryClass_::to_pmutFactoryClass(&raw const self.Factory) })
                .is_null()
            {
                {
                    let mut __p = ((unsafe {
                        CCPtr_FactoryClass_::to_pmutFactoryClass(&raw const self.Factory)
                    }) as *mut FactoryClass);
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                self.Factory = {
                    let mut __v: CCPtr_FactoryClass_ = std::mem::zeroed();
                    CCPtr_FactoryClass_::construct_1(&raw mut __v, std::ptr::null_mut());
                    __v
                };
            }
            (unsafe {
                let _techno: *mut TechnoClass = ((self as *mut BuildingClass) as *mut TechnoClass);
                HouseClass::Active_Remove(&raw mut (*self.House), _techno)
            });
            (*self.House).set_IsRecalcNeeded((true as u32));
            (*newowner).set_IsRecalcNeeded((true as u32));
            let oldowner: *mut HouseClass = self.House;
            let tocap: u16 = (unsafe {
                ObjectClass::As_Target(((self as *mut BuildingClass) as *mut ObjectClass))
            });
            self.set_IsCaptured((true as u32));
            (unsafe {
                TechnoClass::Captured(((self as *mut BuildingClass) as *mut TechnoClass), newowner)
            });
            (*oldowner).ToCapture = tocap;
            (unsafe { HouseClass::Recalc_Center(&raw mut (*oldowner)) });
            (unsafe { HouseClass::Recalc_Center(&raw mut (*self.House)) });
            if (((*self.House).ToCapture as i32)
                == ((unsafe {
                    ObjectClass::As_Target(((self as *mut BuildingClass) as *mut ObjectClass))
                }) as i32))
            {
                (*self.House).ToCapture = (0_u16);
            }
            let mut bib: SmudgeType = (0 as c_char);
            let mut cell: i16 = (unsafe { Coord_Cell_53(self.Coord) });
            if (unsafe {
                BuildingTypeClass::Bib_And_Offset(
                    &raw const (*(unsafe {
                        CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                    })
                    .cast_const()),
                    &mut bib,
                    &mut cell,
                )
            }) {
                let smudge: *mut SmudgeClass = {
                    let mut __p: *mut SmudgeClass = Box::leak(Box::new(std::mem::zeroed()));
                    SmudgeClass::construct_1(__p, bib);
                    __p
                };
                if !(smudge).is_null() {
                    (unsafe {
                        SmudgeClass::Disown(&raw mut (*(smudge as *mut SmudgeClass)), cell)
                    });
                    {
                        let mut __p = smudge;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
                {
                    let mut __p: *mut SmudgeClass = Box::leak(Box::new(std::mem::zeroed()));
                    SmudgeClass::construct_3(
                        __p,
                        bib,
                        (unsafe { Cell_Coord_120(cell) }),
                        (*(unsafe {
                            CCPtr_HouseTypeClass_::operator_arrow(&raw const (*self.House).Class)
                        }))
                        .House,
                    );
                    __p
                };
            }
            (unsafe {
                let _amount: i32 = (unsafe {
                    TechnoClass::Refund_Amount(((self as *mut BuildingClass) as *mut TechnoClass))
                });
                HouseClass::Stole(&raw mut (*self.House), _amount)
            });
            (unsafe {
                let _techno: *mut TechnoClass = ((self as *mut BuildingClass) as *mut TechnoClass);
                HouseClass::Active_Add(&raw mut (*self.House), _techno)
            });
            self.set_IsRepairing((false as u32));
            (unsafe { self.Grand_Opening(true) });
            (unsafe { HouseClass::Harvested(&raw mut (*self.House), (booty as u32)) });
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_62)).Type as i32)
                == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                && ((*self.House).get_IsHuman() != 0)
            {
                (unsafe {
                    TechnoClass::Look(((self as *mut BuildingClass) as *mut TechnoClass), false)
                });
            } else {
                if ((self.House) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_58)))
                {
                    (unsafe {
                        TechnoClass::Look(((self as *mut BuildingClass) as *mut TechnoClass), false)
                    });
                }
            }
            if (((self.SpiedBy)
                & (((1)
                    << (((*(unsafe {
                        CCPtr_HouseTypeClass_::operator_arrow(&raw const (*newowner).Class)
                    }))
                    .House) as i32)) as u32))
                != 0)
            {
                self.SpiedBy &= (!((1)
                    << (((*(unsafe {
                        CCPtr_HouseTypeClass_::operator_arrow(&raw const (*newowner).Class)
                    }))
                    .House) as i32)) as u32);
            }
            let mut offset: *const i16 = (unsafe {
                TechnoClass::Occupy_List(((self as *mut BuildingClass) as *mut TechnoClass), true)
            });
            'loop_: while (((*offset) as i32) != (32767)) {
                let mut cell: i16 = ((((unsafe { Coord_Cell_53(self.Coord) }) as i32)
                    + ((*offset.postfix_inc()) as i32))
                    as i16);
                (unsafe {
                    MapClass::Radar_Pixel(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                        cell,
                    )
                });
            }
            if !(oldowner).is_null() {
                (unsafe { HouseClass::Check_Pertinent_Structures(&raw mut (*oldowner)) });
            }
            return (true);
        }
        return (false);
    }
    unsafe fn Sort_Y(&self) -> u32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *const BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass))) })
            as i32)
            == (StructType_STRUCT_REPAIR as i32))
        {
            return (self.Coord);
        }
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass))) })
            as i32)
            == (StructType_STRUCT_HELIPAD as i32))
        {
            return (unsafe { self.Center_Coord() });
        }
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass))) })
            as i32)
            == (StructType_STRUCT_AIRSTRIP as i32))
        {
            return (unsafe { self.Center_Coord() });
        }
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass))) })
            as i32)
            == (StructType_STRUCT_BARRACKS as i32))
        {
            return (unsafe { self.Center_Coord() });
        }
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass))) })
            as i32)
            == (StructType_STRUCT_REFINERY as i32))
        {
            return (unsafe { self.Center_Coord() });
        }
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass))) })
            as i32)
            == (StructType_STRUCT_AVMINE as i32))
            || (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_APMINE as i32))
        {
            return (unsafe {
                Coord_Move_121(
                    (unsafe { self.Center_Coord() }),
                    (DirType_DIR_N as i32),
                    256,
                )
            });
        }
        return (unsafe {
            let _a: u32 = (unsafe { self.Center_Coord() });
            let _b: u32 = (unsafe {
                XY_Coord_54(
                    0,
                    (((unsafe {
                        BuildingTypeClass::Height(
                            &raw const (*(unsafe {
                                CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                            })
                            .cast_const()),
                        )
                    }) * (256))
                        / (3)),
                )
            });
            Coord_Add_149(_a, _b)
        });
    }
    unsafe fn Can_Enter_Cell(&self, mut cell: i16, _a1: FacingType) -> MoveType {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *const BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass))) })
            as i32)
            == (StructType_STRUCT_CONST as i32))
            && (self.get_IsDown() != 0)
        {
            return (if (unsafe {
                CellClass::Is_Clear_To_Build(
                    &raw const (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                            cell,
                        )
                    })),
                    (*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
                        .Speed,
                )
            }) {
                MoveType_MOVE_OK
            } else {
                MoveType_MOVE_NO
            });
        }
        if ((((!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_133)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_60)) == (0)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_62)).Type as i32)
                == (GameEnum_GAME_NORMAL as i32)))
            && ((*self.House).get_IsPlayerControl() != 0))
            && (!((*(unsafe {
                MapClass::operator_index_2(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                    cell,
                )
            }))
            .get_IsMapped()
                != 0))
        {
            return (MoveType_MOVE_NO);
        }
        return (if (unsafe {
            TechnoTypeClass::Legal_Placement(
                &raw const (*((unsafe {
                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                }) as *const TechnoTypeClass)),
                cell,
            )
        }) {
            MoveType_MOVE_OK
        } else {
            MoveType_MOVE_NO
        });
    }
    pub unsafe fn Can_Demolish(&self) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *const BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if ((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
            .get_IsUnsellable()
            != 0)
        {
            return (false);
        }
        if (((!(unsafe {
            BuildingTypeClass::Get_Buildup_Data(
                &raw const (*(unsafe {
                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                })
                .cast_const()),
            )
        })
        .is_null())
            && ((self.BState as i32) != (BStateType_BSTATE_CONSTRUCTION as i32)))
            && ((self.Mission as i32) != (MissionType_MISSION_DECONSTRUCTION as i32)))
            && ((self.Mission as i32) != (MissionType_MISSION_CONSTRUCTION as i32))
        {
            if (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_REFINERY as i32))
                && (unsafe {
                    TechnoClass::Is_Something_Attached(
                        ((self as *const BuildingClass) as *const TechnoClass),
                    )
                })
            {
                return (false);
            }
            return (true);
        }
        return (false);
    }
    unsafe fn Can_Demolish_Unit(&self) -> bool {
        return ((((((unsafe {
            BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
        }) as i32)
            == (StructType_STRUCT_REPAIR as i32))
            || (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_AIRSTRIP as i32)))
            && (unsafe {
                RadioClass::In_Radio_Contact(((self as *const BuildingClass) as *const RadioClass))
            }))
            && ((unsafe {
                let mut _object: *const AbstractClass = (unsafe {
                    RadioClass::Contact_With_Whom(
                        ((self as *const BuildingClass) as *const RadioClass),
                    )
                } as *const AbstractClass);
                TechnoClass::Distance_65(
                    ((self as *const BuildingClass) as *const TechnoClass),
                    (_object as *const TechnoClass),
                )
            }) < (128)));
    }
    pub unsafe fn Can_Capture(&self) -> bool {
        let mut can_capture: bool =
            ((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
                .get_IsCaptureable()
                != 0)
                && ((self.Mission as i32) != (MissionType_MISSION_DECONSTRUCTION as i32));
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_62)).Type as i32)
            != (GameEnum_GAME_NORMAL as i32))
        {
            if (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_V01 as i32))
            {
                can_capture = false;
            }
        }
        return (can_capture);
    }
    unsafe fn Mission_Guard(&mut self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (unsafe {
            TechnoClass::Is_Weapon_Equipped(((self as *mut BuildingClass) as *mut TechnoClass))
        }) {
            self.set_IsReadyToCommence((true as u32));
            if !(unsafe { Target_Legal_141(self.TarCom) }) {
                let mut threat: ThreatType = ThreatType_THREAT_NORMAL;
                (unsafe {
                    let _target: u16 = (unsafe { self.Greatest_Threat(threat) });
                    self.Assign_Target(_target)
                });
            }
            if (unsafe { Target_Legal_141(self.TarCom) }) {
                (unsafe {
                    MissionClass::Assign_Mission(
                        ((self as *mut BuildingClass) as *mut MissionClass),
                        MissionType_MISSION_ATTACK,
                    )
                });
                (unsafe { self.Commence() });
                return (1);
            }
        } else {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v == (*INITIAL_ENTRY_1_190_get_mut()) => {
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_IDLE,
                            )
                        });
                        self.Status = ((*IDLE_1_191_get_mut()) as c_char);
                        break 'switch;
                    }
                    __v if __v == (*IDLE_1_191_get_mut()) => {
                        if (((((((unsafe {
                            BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                        }) as i32)
                            == (StructType_STRUCT_REPAIR as i32))
                            && (unsafe {
                                RadioClass::In_Radio_Contact(
                                    ((self as *mut BuildingClass) as *mut RadioClass),
                                )
                            }))
                            && (unsafe {
                                TechnoClass::Is_Techno(
                                    &raw const (*(unsafe {
                                        RadioClass::Contact_With_Whom(
                                            ((self as *mut BuildingClass) as *mut RadioClass),
                                        )
                                    })
                                    .cast_const()),
                                )
                            }))
                            && (((*((unsafe {
                                RadioClass::Contact_With_Whom(
                                    ((self as *mut BuildingClass) as *mut RadioClass),
                                )
                            }) as *mut TechnoClass))
                                .Mission as i32)
                                == (MissionType_MISSION_ENTER as i32)))
                            && ((unsafe {
                                let mut _object: *const AbstractClass = (unsafe {
                                    RadioClass::Contact_With_Whom(
                                        ((self as *mut BuildingClass) as *mut RadioClass),
                                    )
                                }
                                    as *const AbstractClass);
                                TechnoClass::Distance_65(
                                    ((self as *mut BuildingClass) as *mut TechnoClass),
                                    (_object as *const TechnoClass),
                                )
                            }) < (64)))
                            && (((unsafe {
                                RadioClass::Transmit_Message_7(
                                    ((self as *mut BuildingClass) as *mut RadioClass),
                                    RadioMessageType_RADIO_NEED_TO_MOVE,
                                )
                            }) as i32)
                                == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    ((self as *mut BuildingClass) as *mut MissionClass),
                                    MissionType_MISSION_REPAIR,
                                )
                            });
                            return (1);
                        }
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            if (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_REPAIR as i32))
            {
                return ((unsafe {
                    MissionControlClass::Normal_Delay(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut MissionControl_137,
                        ))[(self.Mission) as usize],
                    )
                }) + (unsafe { Random_Pick_125(0, 2) }));
            } else {
                return (((unsafe {
                    MissionControlClass::Normal_Delay(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut MissionControl_137,
                        ))[(self.Mission) as usize],
                    )
                }) * (3))
                    + (unsafe { Random_Pick_125(0, 2) }));
            }
        }
        return ((unsafe {
            MissionControlClass::AA_Delay(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_137))
                    [(self.Mission) as usize],
            )
        }) + (unsafe { Random_Pick_125(0, 2) }));
    }
    unsafe fn Mission_Construction(&mut self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*INITIAL_2_192_get_mut()) => {
                    (unsafe {
                        BuildingClass::Begin_Mode(
                            (self as *mut BuildingClass),
                            BStateType_BSTATE_CONSTRUCTION,
                        )
                    });
                    (unsafe {
                        RadioClass::Transmit_Message_7(
                            ((self as *mut BuildingClass) as *mut RadioClass),
                            RadioMessageType_RADIO_BUILDING,
                        )
                    });
                    if ((*self.House).get_IsPlayerControl() != 0) {
                        (unsafe {
                            Sound_Effect_163((VocType_VOC_CONSTRUCTION as i32), self.Coord)
                        });
                    }
                    self.Status = ((*DURING_2_193_get_mut()) as c_char);
                    break 'switch;
                }
                __v if __v == (*DURING_2_193_get_mut()) => {
                    if (self.get_IsReadyToCommence() != 0) {
                        (unsafe {
                            RadioClass::Transmit_Message_7(
                                ((self as *mut BuildingClass) as *mut RadioClass),
                                RadioMessageType_RADIO_COMPLETE,
                            )
                        });
                        (unsafe {
                            RadioClass::Transmit_Message_7(
                                ((self as *mut BuildingClass) as *mut RadioClass),
                                RadioMessageType_RADIO_OVER_OUT,
                            )
                        });
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_IDLE,
                            )
                        });
                        (unsafe { self.Grand_Opening(false) });
                        (unsafe {
                            MissionClass::Assign_Mission(
                                ((self as *mut BuildingClass) as *mut MissionClass),
                                MissionType_MISSION_GUARD,
                            )
                        });
                        self.PrimaryFacing = {
                            let mut __v: FacingClass = std::mem::zeroed();
                            FacingClass::construct_1(
                                &raw mut __v,
                                (*(unsafe {
                                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                                }))
                                .StartFace,
                            );
                            __v
                        };
                    }
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return (1);
    }
    unsafe fn Mission_Deconstruction(&mut self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        (unsafe { self.Repair(0) });
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*INITIAL_3_194_get_mut()) => {
                    if (unsafe { self.Can_Demolish_Unit() })
                        && (((unsafe {
                            RadioClass::Transmit_Message_7(
                                ((self as *mut BuildingClass) as *mut RadioClass),
                                RadioMessageType_RADIO_NEED_TO_MOVE,
                            )
                        }) as i32)
                            == (RadioMessageType_RADIO_ROGER as i32))
                    {
                        let mut tech: *mut TechnoClass = (unsafe {
                            RadioClass::Contact_With_Whom(
                                ((self as *mut BuildingClass) as *mut RadioClass),
                            )
                        });
                        (unsafe {
                            RadioClass::Transmit_Message_7(
                                ((self as *mut BuildingClass) as *mut RadioClass),
                                RadioMessageType_RADIO_OVER_OUT,
                            )
                        });
                        if (self.get_IsOwnedByPlayer() != 0) {
                            (unsafe { Speak_161(((0) as VoxType)) });
                        }
                        (unsafe {
                            TechnoClass::Sell_Back(&raw mut (*(tech as *mut TechnoClass)), 1)
                        });
                        (unsafe {
                            MissionClass::Assign_Mission(
                                ((self as *mut BuildingClass) as *mut MissionClass),
                                MissionType_MISSION_GUARD,
                            )
                        });
                        return (1);
                    }
                    if (((unsafe {
                        BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                    }) as i32)
                        == (StructType_STRUCT_SHIP_YARD as i32))
                        || (((unsafe {
                            BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                        }) as i32)
                            == (StructType_STRUCT_SUB_PEN as i32))
                    {
                        {
                            let mut index: i32 = 0;
                            'loop_: while ((index)
                                < (unsafe {
                                    DynamicVectorClass_VesselClass_ptr_::Count(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Vessels_135,
                                        )),
                                    )
                                }))
                            {
                                'for_body: {
                                    let obj: *mut VesselClass = (*(unsafe {
                                        DynamicVectorClass_VesselClass_ptr_::Ptr_6(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Vessels_135,
                                            )),
                                            index,
                                        )
                                    }));
                                    if ((!(obj).is_null()) && (!((*obj).get_IsInLimbo() != 0)))
                                        && (((*obj).House) == (self.House))
                                    {
                                        if ((*obj).get_IsSelfRepairing() != 0) {
                                            if ((unsafe {
                                                Distance_166(
                                                    (unsafe { self.Center_Coord() }),
                                                    (unsafe {
                                                        ObjectClass::Center_Coord(
                                                            &raw const (*(obj
                                                                as *const ObjectClass)),
                                                        )
                                                    }),
                                                )
                                            }) < (512))
                                            {
                                                (*obj).set_IsSelfRepairing((false as u32));
                                                (*obj).set_IsToSelfRepair((false as u32));
                                            }
                                        }
                                    }
                                }
                                index.postfix_inc();
                            }
                        }
                    }
                    self.set_IsReadyToCommence((false as u32));
                    (unsafe {
                        RadioClass::Transmit_Message_7(
                            ((self as *mut BuildingClass) as *mut RadioClass),
                            RadioMessageType_RADIO_RUN_AWAY,
                        )
                    });
                    self.Status = ((*HOLDING_3_195_get_mut()) as c_char);
                    break 'switch;
                }
                __v if __v == (*HOLDING_3_195_get_mut()) => {
                    if !(self.get_IsTethered() != 0) {
                        if ((!(unsafe { Target_Legal_141(self.ArchiveTarget) }))
                            || (!(unsafe { Is_MCV_Deploy_145() })))
                            || (((unsafe {
                                BuildingClass::to_StructType(
                                    &raw const (*(self as *mut BuildingClass)),
                                )
                            }) as i32)
                                != (StructType_STRUCT_CONST as i32))
                        {
                            let mut count: i32 = (unsafe { self.How_Many_Survivors() });
                            let mut engine: bool = false;
                            'loop_: while (count != 0) {
                                let mut typ: InfantryType = (unsafe { self.Crew_Type() });
                                'loop__2: while ((typ as i32)
                                    == (InfantryType_INFANTRY_RENOVATOR as i32))
                                    && (engine)
                                {
                                    typ = (unsafe { self.Crew_Type() });
                                }
                                if ((typ as i32) == (InfantryType_INFANTRY_RENOVATOR as i32)) {
                                    engine = true;
                                }
                                let mut infantry: *mut InfantryClass = std::ptr::null_mut();
                                if ((typ as i32) != (InfantryType_INFANTRY_NONE as i32)) {
                                    infantry = {
                                        let mut __p: *mut InfantryClass =
                                            Box::leak(Box::new(std::mem::zeroed()));
                                        InfantryClass::construct_1(
                                            __p,
                                            typ,
                                            (*(unsafe {
                                                CCPtr_HouseTypeClass_::operator_arrow(
                                                    &raw const (*self.House).Class,
                                                )
                                            }))
                                            .House,
                                        );
                                        __p
                                    };
                                }
                                if !((infantry).is_null()) {
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_60,
                                    ))
                                    .postfix_inc();
                                    let mut coord: u32 = (unsafe {
                                        Coord_Add_149(
                                            (unsafe { self.Center_Coord() }),
                                            (unsafe { XY_Coord_54((0), (-12_i32)) }),
                                        )
                                    });
                                    coord = (unsafe {
                                        let _coord: u32 = coord;
                                        CellClass::Closest_Free_Spot(
                                            &raw const (*(unsafe {
                                                MapClass::operator_index_3(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Map_56,
                                                    )),
                                                    coord,
                                                )
                                            })),
                                            _coord,
                                            false,
                                        )
                                    });
                                    if (unsafe {
                                        ObjectClass::Unlimbo_7(
                                            &raw mut (*(infantry as *mut ObjectClass)),
                                            coord,
                                            DirType_DIR_N,
                                        )
                                    }) {
                                        (*infantry).set_IsZoneCheat(
                                            ((((unsafe {
                                                let _cell: i16 = (unsafe {
                                                    Coord_Cell_53(
                                                        (unsafe {
                                                            ObjectClass::Center_Coord(
                                                                &raw const (*(infantry
                                                                    as *const ObjectClass)),
                                                            )
                                                        }),
                                                    )
                                                });
                                                FootClass::Can_Enter_Cell(
                                                    &raw const (*(infantry as *const FootClass)),
                                                    _cell,
                                                    FacingType_FACING_NONE,
                                                )
                                            })
                                                as i32)
                                                != (MoveType_MOVE_OK as i32))
                                                as u32),
                                        );
                                        if ((*(*infantry).Class).get_IsNominal() != 0) {
                                            (*infantry).set_IsTechnician((true as u32));
                                        }
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ScenarioInit_60,
                                        ))
                                        .postfix_dec();
                                        (unsafe { (*infantry).Scatter(0_u32, true, false) });
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ScenarioInit_60,
                                        ))
                                        .postfix_inc();
                                        (unsafe {
                                            MissionClass::Assign_Mission(
                                                &raw mut (*(infantry as *mut MissionClass)),
                                                MissionType_MISSION_GUARD_AREA,
                                            )
                                        });
                                    } else {
                                        {
                                            let mut __p = infantry;
                                            if !__p.is_null() {
                                                ::std::mem::drop(Box::from_raw(__p))
                                            }
                                        };
                                    }
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_60,
                                    ))
                                    .postfix_dec();
                                }
                                count.postfix_dec();
                            }
                        }
                        (unsafe { Sound_Effect_163((VocType_VOC_CASHTURN as i32), self.Coord) });
                        'loop_: while !(unsafe {
                            TechnoClass::Attached_Object(
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                            )
                        })
                        .is_null()
                        {
                            let obj: *mut FootClass = (unsafe {
                                TechnoClass::Detach_Object(
                                    ((self as *mut BuildingClass) as *mut TechnoClass),
                                )
                            });
                            (unsafe { self.Detach_All(true) });
                            {
                                let mut __p = obj;
                                if !__p.is_null() {
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                        }
                        (unsafe {
                            RadioClass::Transmit_Message_7(
                                ((self as *mut BuildingClass) as *mut RadioClass),
                                RadioMessageType_RADIO_OVER_OUT,
                            )
                        });
                        self.Status = ((*DURING_3_196_get_mut()) as c_char);
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_CONSTRUCTION,
                            )
                        });
                        self.set_IsReadyToCommence((false as u32));
                        self.set_IsSurvivorless((true as u32));
                        break 'switch;
                    }
                    (unsafe {
                        RadioClass::Transmit_Message_7(
                            ((self as *mut BuildingClass) as *mut RadioClass),
                            RadioMessageType_RADIO_RUN_AWAY,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (*DURING_3_196_get_mut()) => {
                    if (self.get_IsReadyToCommence() != 0) {
                        (*self.House).set_IsRecalcNeeded((true as u32));
                        let mut mcv_redeployed: bool = false;
                        if (((unsafe { Target_Legal_141(self.ArchiveTarget) })
                            && (((unsafe {
                                BuildingClass::to_StructType(
                                    &raw const (*(self as *mut BuildingClass)),
                                )
                            }) as i32)
                                == (StructType_STRUCT_CONST as i32)))
                            && ((*self.House).get_IsHuman() != 0))
                            && ((self.Strength as i32) > (0))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_60))
                                .postfix_inc();
                            let mut unit: *mut UnitClass = {
                                let mut __p: *mut UnitClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                UnitClass::construct_1(
                                    __p,
                                    UnitType_UNIT_MCV,
                                    (*(unsafe {
                                        CCPtr_HouseTypeClass_::operator_arrow(
                                            &raw const (*self.House).Class,
                                        )
                                    }))
                                    .House,
                                );
                                __p
                            };
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_60))
                                .postfix_dec();
                            if !((unit).is_null()) {
                                let ratio: fixed = {
                                    let mut __v: fixed = std::mem::zeroed();
                                    (unsafe { self.Health_Ratio(&raw mut __v) });
                                    __v
                                };
                                let money: i32 = (unsafe {
                                    TechnoClass::Refund_Amount(
                                        ((self as *mut BuildingClass) as *mut TechnoClass),
                                    )
                                });
                                let arch: u16 = self.ArchiveTarget;
                                let place: u32 = (unsafe {
                                    Coord_Snap_197(
                                        (unsafe { Adjacent_Cell_150(self.Coord, DirType_DIR_SE) }),
                                    )
                                });
                                {
                                    let mut __p = (self as *mut BuildingClass);
                                    if !__p.is_null() {
                                        ::std::mem::drop(Box::from_raw(__p))
                                    }
                                };
                                if (unsafe {
                                    ObjectClass::Unlimbo_7(
                                        &raw mut (*(unit as *mut ObjectClass)),
                                        place,
                                        DirType_DIR_SW,
                                    )
                                }) {
                                    (*unit).Strength = ((unsafe {
                                        let _lvalue: i32 = ((*(unsafe {
                                            TechnoClass::Class_Of(
                                                &raw const (*(unit as *const TechnoClass)),
                                            )
                                        }))
                                        .MaxStrength
                                            as i32);
                                        operator_mul_16(_lvalue, &ratio)
                                    })
                                        as i16);
                                    if (unsafe { Target_Legal_141(arch) }) {
                                        (unsafe {
                                            TechnoClass::Assign_Destination(
                                                &raw mut (*(unit as *mut TechnoClass)),
                                                arch,
                                            )
                                        });
                                        (unsafe {
                                            MissionClass::Assign_Mission(
                                                &raw mut (*(unit as *mut MissionClass)),
                                                MissionType_MISSION_MOVE,
                                            )
                                        });
                                    }
                                    mcv_redeployed = true;
                                } else {
                                    (unsafe {
                                        HouseClass::Refund_Money(
                                            &raw mut (*self.House),
                                            (money as u32),
                                        )
                                    });
                                }
                            } else {
                                (unsafe {
                                    let _money: u32 = ((unsafe {
                                        TechnoClass::Refund_Amount(
                                            ((self as *mut BuildingClass) as *mut TechnoClass),
                                        )
                                    })
                                        as u32);
                                    HouseClass::Refund_Money(&raw mut (*self.House), _money)
                                });
                                {
                                    let mut __p = (self as *mut BuildingClass);
                                    if !__p.is_null() {
                                        ::std::mem::drop(Box::from_raw(__p))
                                    }
                                };
                            }
                        } else {
                            if (((unsafe {
                                BuildingClass::to_StructType(
                                    &raw const (*(self as *mut BuildingClass)),
                                )
                            }) as i32)
                                == (StructType_STRUCT_GAP as i32))
                            {
                                (unsafe {
                                    BuildingClass::Remove_Gap_Effect((self as *mut BuildingClass))
                                });
                            }
                            self.WhoLastHurtMe = HousesType_HOUSE_NONE;
                            (unsafe { Record_The_Kill_198(std::ptr::null_mut()) });
                            (unsafe {
                                let _money: u32 = ((unsafe {
                                    TechnoClass::Refund_Amount(
                                        ((self as *mut BuildingClass) as *mut TechnoClass),
                                    )
                                }) as u32);
                                HouseClass::Refund_Money(&raw mut (*self.House), _money)
                            });
                            (unsafe {
                                let _amount: i32 = -(unsafe {
                                    TechnoClass::Refund_Amount(
                                        ((self as *mut BuildingClass) as *mut TechnoClass),
                                    )
                                });
                                HouseClass::Stole(&raw mut (*self.House), _amount)
                            });
                            (unsafe { self.Limbo() });
                            if !(self.House).is_null() {
                                (unsafe {
                                    HouseClass::Check_Pertinent_Structures(&raw mut (*self.House))
                                });
                            }
                            {
                                let mut __p = (self as *mut BuildingClass);
                                if !__p.is_null() {
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                        }
                        if !(mcv_redeployed) {
                            if (self.get_IsOwnedByPlayer() != 0) {
                                if ((self.House)
                                    == (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PlayerPtr_58,
                                    )))
                                {
                                    (unsafe { Speak_161(((0) as VoxType)) });
                                }
                            }
                        }
                    }
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return (1);
    }
    unsafe fn Mission_Attack(&mut self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_SAM as i32))
        {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v == (SAMState_SAM_READY as i32) => {
                        if (((*(unsafe {
                            CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .get_IsPowered()
                            != 0)
                            && ((unsafe {
                                HouseClass::Power_Fraction(&raw const (*(self.House).cast_const()))
                            }) < (1)))
                            || (self.get_IsJammed() != 0)
                        {
                            return (1);
                        }
                        if ((!(unsafe { Target_Legal_141(self.TarCom) }))
                            || (!(unsafe { Is_Target_Aircraft_184(self.TarCom) })))
                            || (((*(unsafe { As_Aircraft_185(self.TarCom) })).Height) == (0))
                        {
                            (unsafe { self.Assign_Target((0_u16)) });
                            self.Status = (SAMState_SAM_READY as c_char);
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    ((self as *mut BuildingClass) as *mut MissionClass),
                                    MissionType_MISSION_GUARD,
                                )
                            });
                            (unsafe { self.Commence() });
                            return (1);
                        } else {
                            if !((unsafe {
                                FacingClass::Is_Rotating(&raw const self.PrimaryFacing)
                            }) != 0)
                            {
                                let mut facing: DirType = (unsafe {
                                    let _target: u16 = self.TarCom;
                                    TechnoClass::Direction_61(
                                        ((self as *mut BuildingClass) as *mut TechnoClass),
                                        _target,
                                    )
                                });
                                if ((unsafe {
                                    FacingClass::Difference_12(
                                        &raw const self.PrimaryFacing,
                                        facing,
                                    )
                                }) != 0)
                                {
                                    (unsafe {
                                        FacingClass::Set_Desired(
                                            &raw mut self.PrimaryFacing,
                                            facing,
                                        )
                                    });
                                } else {
                                    self.Status = (SAMState_SAM_FIRING as c_char);
                                }
                            }
                        }
                        return (1);
                    }
                    __v if __v == (SAMState_SAM_FIRING as i32) => {
                        if ((!(unsafe { Target_Legal_141(self.TarCom) }))
                            || (!(unsafe { Is_Target_Aircraft_184(self.TarCom) })))
                            || (((*(unsafe { As_Aircraft_185(self.TarCom) })).Height) == (0))
                        {
                            (unsafe { self.Assign_Target((0_u16)) });
                            self.Status = (SAMState_SAM_READY as c_char);
                        } else {
                            let error: FireErrorType = (unsafe {
                                let _target: u16 = self.TarCom;
                                self.Can_Fire(_target, 0)
                            });
                            if (((error as i32) == (FireErrorType_FIRE_ILLEGAL as i32))
                                || ((error as i32) == (FireErrorType_FIRE_CANT as i32)))
                                || ((error as i32) == (FireErrorType_FIRE_RANGE as i32))
                            {
                                (unsafe { self.Assign_Target((0_u16)) });
                                self.Status = (SAMState_SAM_READY as c_char);
                            } else {
                                if ((error as i32) == (FireErrorType_FIRE_FACING as i32)) {
                                    self.Status = (SAMState_SAM_READY as c_char);
                                } else {
                                    if ((error as i32) == (FireErrorType_FIRE_OK as i32)) {
                                        (unsafe {
                                            let _target: u16 = self.TarCom;
                                            TechnoClass::Fire_At(
                                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                                _target,
                                                0,
                                            )
                                        });
                                        (unsafe {
                                            let _target: u16 = self.TarCom;
                                            TechnoClass::Fire_At(
                                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                                _target,
                                                1,
                                            )
                                        });
                                        self.Status = (SAMState_SAM_READY as c_char);
                                    }
                                }
                            }
                        }
                        return (1);
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            return ((unsafe {
                MissionControlClass::AA_Delay(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_137))
                        [(self.Mission) as usize],
                )
            }) + (unsafe { Random_Pick_125(0, 2) }));
        }
        if !(unsafe { Target_Legal_141(self.TarCom) }) {
            (unsafe { self.Assign_Target((0_u16)) });
            (unsafe {
                MissionClass::Assign_Mission(
                    ((self as *mut BuildingClass) as *mut MissionClass),
                    MissionType_MISSION_GUARD,
                )
            });
            (unsafe { self.Commence() });
            return (1);
        }
        let primary: i32 = (unsafe {
            let _target: u16 = self.TarCom;
            TechnoClass::What_Weapon_Should_I_Use(
                ((self as *mut BuildingClass) as *mut TechnoClass),
                _target,
            )
        });
        self.set_IsReadyToCommence((true as u32));
        'switch: {
            match {
                ((unsafe {
                    let _target: u16 = self.TarCom;
                    self.Can_Fire(_target, primary)
                }) as i32)
            } {
                __v if __v == (FireErrorType_FIRE_ILLEGAL as i32)
                    || __v == (FireErrorType_FIRE_CANT as i32)
                    || __v == (FireErrorType_FIRE_RANGE as i32)
                    || __v == (FireErrorType_FIRE_AMMO as i32) =>
                {
                    (unsafe { self.Assign_Target((0_u16)) });
                    (unsafe {
                        MissionClass::Assign_Mission(
                            ((self as *mut BuildingClass) as *mut MissionClass),
                            MissionType_MISSION_GUARD,
                        )
                    });
                    (unsafe { self.Commence() });
                    break 'switch;
                }
                __v if __v == (FireErrorType_FIRE_FACING as i32) => {
                    (unsafe {
                        let _facing: DirType = (unsafe {
                            let _target: u16 = self.TarCom;
                            TechnoClass::Direction_61(
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                _target,
                            )
                        });
                        FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
                    });
                    return (2);
                }
                __v if __v == (FireErrorType_FIRE_REARM as i32) => {
                    (unsafe {
                        let _facing: DirType = (unsafe {
                            let _target: u16 = self.TarCom;
                            TechnoClass::Direction_61(
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                _target,
                            )
                        });
                        FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
                    });
                    return ((self.Arm) as i32);
                }
                __v if __v == (FireErrorType_FIRE_BUSY as i32) => {
                    return (1);
                }
                __v if __v == (FireErrorType_FIRE_CLOAKED as i32) => {
                    (unsafe {
                        TechnoClass::Do_Uncloak(((self as *mut BuildingClass) as *mut TechnoClass))
                    });
                    break 'switch;
                }
                __v if __v == (FireErrorType_FIRE_OK as i32) => {
                    (unsafe {
                        let _target: u16 = self.TarCom;
                        TechnoClass::Fire_At(
                            ((self as *mut BuildingClass) as *mut TechnoClass),
                            _target,
                            primary,
                        )
                    });
                    return (1);
                }
                _ => {
                    break 'switch;
                }
            }
        };
        (unsafe {
            let _facing: DirType = (unsafe {
                let _target: u16 = self.TarCom;
                TechnoClass::Direction_61(
                    ((self as *mut BuildingClass) as *mut TechnoClass),
                    _target,
                )
            });
            FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
        });
        return (1);
    }
    unsafe fn Mission_Harvest(&mut self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*INITIAL_4_186_get_mut()) => {
                    self.Status = ((*WAIT_FOR_DOCK_4_187_get_mut()) as c_char);
                    break 'switch;
                }
                __v if __v == (*WAIT_FOR_DOCK_4_187_get_mut()) => {
                    if (self.get_IsReadyToCommence() != 0) {
                        self.set_IsReadyToCommence((false as u32));
                        self.Status = ((*MIDDLE_4_188_get_mut()) as c_char);
                    }
                    break 'switch;
                }
                __v if __v == (*MIDDLE_4_188_get_mut()) => {
                    if (self.get_IsReadyToCommence() != 0) {
                        self.set_IsReadyToCommence((false as u32));
                        (unsafe {
                            CellClass::Incoming(
                                &raw mut (*(unsafe {
                                    MapClass::operator_index_3(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_56,
                                        )),
                                        (unsafe {
                                            Adjacent_Cell_150(
                                                ((unsafe {
                                                    Coord_Cell_53((unsafe { self.Center_Coord() }))
                                                })
                                                    as u32),
                                                DirType_DIR_S,
                                            )
                                        }),
                                    )
                                })),
                                0_u32,
                                true,
                                true,
                            )
                        });
                        let techno: *mut FootClass = (unsafe {
                            TechnoClass::Attached_Object(
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                            )
                        });
                        if !(techno).is_null() {
                            let bail: i32 = (unsafe {
                                FootClass::Offload_Tiberium_Bail(
                                    &raw mut (*(techno as *mut FootClass)),
                                )
                            });
                            if (bail != 0) {
                                (unsafe {
                                    HouseClass::Harvested(&raw mut (*self.House), (bail as u32))
                                });
                                if ((unsafe {
                                    FootClass::Tiberium_Load(&raw mut (*(techno as *mut FootClass)))
                                }) > (0))
                                {
                                    return (1);
                                }
                            }
                        }
                        self.Status = ((*WAIT_FOR_UNDOCK_4_189_get_mut()) as c_char);
                    }
                    break 'switch;
                }
                __v if __v == (*WAIT_FOR_UNDOCK_4_189_get_mut()) => {
                    if (self.get_IsReadyToCommence() != 0) {
                        (unsafe {
                            MissionClass::Assign_Mission(
                                ((self as *mut BuildingClass) as *mut MissionClass),
                                MissionType_MISSION_GUARD,
                            )
                        });
                    }
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return (1);
    }
    unsafe fn Mission_Repair(&mut self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_CONST as i32))
        {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v == (*INITIAL_5_177_get_mut()) => {
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_ACTIVE,
                            )
                        });
                        self.Status = ((*DURING_5_178_get_mut()) as c_char);
                        break 'switch;
                    }
                    __v if __v == (*DURING_5_178_get_mut()) => {
                        if !(unsafe {
                            RadioClass::In_Radio_Contact(
                                ((self as *mut BuildingClass) as *mut RadioClass),
                            )
                        }) {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    ((self as *mut BuildingClass) as *mut MissionClass),
                                    MissionType_MISSION_GUARD,
                                )
                            });
                        }
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            return (1);
        }
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_REPAIR as i32))
        {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v == (*INITIAL_6_179_get_mut()) => {
                        if !(unsafe {
                            RadioClass::In_Radio_Contact(
                                ((self as *mut BuildingClass) as *mut RadioClass),
                            )
                        }) {
                            (unsafe {
                                BuildingClass::Begin_Mode(
                                    (self as *mut BuildingClass),
                                    BStateType_BSTATE_IDLE,
                                )
                            });
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    ((self as *mut BuildingClass) as *mut MissionClass),
                                    MissionType_MISSION_GUARD,
                                )
                            });
                            return (1);
                        }
                        self.set_IsReadyToCommence((false as u32));
                        let mut distance: i32 = 16;
                        let mut tech: *mut TechnoClass = (unsafe {
                            RadioClass::Contact_With_Whom(
                                ((self as *mut BuildingClass) as *mut RadioClass),
                            )
                        });
                        if (((unsafe {
                            AbstractClass::What_Am_I(&raw const (*(tech as *const AbstractClass)))
                        }) as i32)
                            == (RTTIType_RTTI_AIRCRAFT as i32))
                        {
                            if ((*(*(tech as *mut AircraftClass)).Class).get_IsFixedWing() != 0)
                                && (((unsafe {
                                    AircraftClass::In_Which_Layer(
                                        &raw const (*(tech as *mut AircraftClass).cast_const()),
                                    )
                                }) as i32)
                                    == (LayerType_LAYER_GROUND as i32))
                            {
                                distance = 128;
                            }
                        }
                        if (((unsafe {
                            RadioClass::Transmit_Message_7(
                                ((self as *mut BuildingClass) as *mut RadioClass),
                                RadioMessageType_RADIO_NEED_TO_MOVE,
                            )
                        }) as i32)
                            == (RadioMessageType_RADIO_ROGER as i32))
                            && ((unsafe {
                                let mut _object: *const AbstractClass = (unsafe {
                                    RadioClass::Contact_With_Whom(
                                        ((self as *mut BuildingClass) as *mut RadioClass),
                                    )
                                }
                                    as *const AbstractClass);
                                TechnoClass::Distance_65(
                                    ((self as *mut BuildingClass) as *mut TechnoClass),
                                    (_object as *const TechnoClass),
                                )
                            }) < (distance))
                        {
                            self.Status = ((*IDLE_6_180_get_mut()) as c_char);
                            return ((15) / (4));
                        }
                        break 'switch;
                    }
                    __v if __v == (*IDLE_6_180_get_mut()) => {
                        if !(unsafe {
                            RadioClass::In_Radio_Contact(
                                ((self as *mut BuildingClass) as *mut RadioClass),
                            )
                        }) {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    ((self as *mut BuildingClass) as *mut MissionClass),
                                    MissionType_MISSION_GUARD,
                                )
                            });
                            return (1);
                        }
                        if (((unsafe {
                            RadioClass::Transmit_Message_7(
                                ((self as *mut BuildingClass) as *mut RadioClass),
                                RadioMessageType_RADIO_NEED_TO_MOVE,
                            )
                        }) as i32)
                            == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            let radio: *mut TechnoClass = (unsafe {
                                RadioClass::Contact_With_Whom(
                                    ((self as *mut BuildingClass) as *mut RadioClass),
                                )
                            });
                            if (({
                                let mut __tmp_33: fixed = std::mem::zeroed();
                                (unsafe {
                                    (*{
                                        (unsafe {
                                            (*(radio).cast_const()).Health_Ratio(&raw mut __tmp_33)
                                        });
                                        &mut __tmp_33
                                    }) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_61))
                                        .ConditionGreen)
                                })
                            }) || ((((unsafe {
                                AbstractClass::What_Am_I(
                                    &raw const (*(radio as *const AbstractClass)),
                                )
                            }) as i32)
                                == (RTTIType_RTTI_UNIT as i32))
                                && (unsafe {
                                    UnitClass::operator_eq(
                                        &raw const (*(radio as *mut UnitClass)),
                                        UnitType_UNIT_MINELAYER,
                                    )
                                })))
                                && (((unsafe {
                                    RadioClass::Transmit_Message_7(
                                        ((self as *mut BuildingClass) as *mut RadioClass),
                                        RadioMessageType_RADIO_REPAIR,
                                    )
                                }) as i32)
                                    == (RadioMessageType_RADIO_ROGER as i32))
                            {
                                if ((*radio).get_IsUseless() != 0) {
                                    if !((*(*radio).House).get_IsHuman() != 0) {
                                        (unsafe {
                                            TechnoClass::Sell_Back(
                                                &raw mut (*(radio as *mut TechnoClass)),
                                                1,
                                            )
                                        });
                                    }
                                    self.Status = ((*INITIAL_6_179_get_mut()) as c_char);
                                    self.set_IsReadyToCommence((true as u32));
                                } else {
                                    if (self.get_IsOwnedByPlayer() != 0) {
                                        (unsafe { Speak_169(VoxType_VOX_REPAIRING, self.House) });
                                    }
                                    self.Status = ((*DURING_6_181_get_mut()) as c_char);
                                    (unsafe {
                                        BuildingClass::Begin_Mode(
                                            (self as *mut BuildingClass),
                                            BStateType_BSTATE_ACTIVE,
                                        )
                                    });
                                    self.set_IsReadyToCommence((false as u32));
                                }
                            } else {
                            }
                        }
                        break 'switch;
                    }
                    __v if __v == (*DURING_6_181_get_mut()) => {
                        if !(unsafe {
                            RadioClass::In_Radio_Contact(
                                ((self as *mut BuildingClass) as *mut RadioClass),
                            )
                        }) {
                            (unsafe {
                                BuildingClass::Begin_Mode(
                                    (self as *mut BuildingClass),
                                    BStateType_BSTATE_IDLE,
                                )
                            });
                            self.Status = ((*IDLE_6_180_get_mut()) as c_char);
                            return (1);
                        }
                        if (self.get_IsReadyToCommence() != 0)
                            && (((unsafe {
                                RadioClass::Transmit_Message_7(
                                    ((self as *mut BuildingClass) as *mut RadioClass),
                                    RadioMessageType_RADIO_NEED_TO_MOVE,
                                )
                            }) as i32)
                                == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            self.set_IsReadyToCommence((false as u32));
                            'switch_8: {
                                match {
                                    ((unsafe {
                                        RadioClass::Transmit_Message_7(
                                            ((self as *mut BuildingClass) as *mut RadioClass),
                                            RadioMessageType_RADIO_REPAIR,
                                        )
                                    }) as i32)
                                } {
                                    __v if __v == (RadioMessageType_RADIO_ROGER as i32) => {
                                        break 'switch_8;
                                    }
                                    __v if __v == (((251) as RadioMessageType) as i32) => {
                                        if (self.get_IsOwnedByPlayer() != 0) {
                                            (unsafe { Speak_161(VoxType_VOX_NO_CASH) });
                                        }
                                        (unsafe {
                                            BuildingClass::Begin_Mode(
                                                (self as *mut BuildingClass),
                                                BStateType_BSTATE_IDLE,
                                            )
                                        });
                                        self.Status = ((*IDLE_6_180_get_mut()) as c_char);
                                        break 'switch_8;
                                    }
                                    __v if __v == (((250) as RadioMessageType) as i32) => {
                                        if (self.get_IsOwnedByPlayer() != 0) {
                                            (unsafe { Speak_169(((0) as VoxType), self.House) });
                                        }
                                        (unsafe {
                                            BuildingClass::Begin_Mode(
                                                (self as *mut BuildingClass),
                                                BStateType_BSTATE_IDLE,
                                            )
                                        });
                                        self.Status = ((*IDLE_6_180_get_mut()) as c_char);
                                        break 'switch_8;
                                    }
                                    _ => {
                                        (unsafe {
                                            BuildingClass::Begin_Mode(
                                                (self as *mut BuildingClass),
                                                BStateType_BSTATE_IDLE,
                                            )
                                        });
                                        self.Status = ((*IDLE_6_180_get_mut()) as c_char);
                                        break 'switch_8;
                                    }
                                }
                            };
                        }
                        return (1);
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            return (unsafe {
                MissionControlClass::Normal_Delay(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_137))
                        [(self.Mission) as usize],
                )
            });
        }
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_HELIPAD as i32))
            || (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_AIRSTRIP as i32))
        {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v == (*INITIAL_7_182_get_mut()) => {
                        if (((unsafe {
                            RadioClass::Transmit_Message_7(
                                ((self as *mut BuildingClass) as *mut RadioClass),
                                RadioMessageType_RADIO_NEED_TO_MOVE,
                            )
                        }) as i32)
                            == (RadioMessageType_RADIO_ROGER as i32))
                            && (((unsafe {
                                RadioClass::Transmit_Message_7(
                                    ((self as *mut BuildingClass) as *mut RadioClass),
                                    RadioMessageType_RADIO_PREPARED,
                                )
                            }) as i32)
                                == (RadioMessageType_RADIO_NEGATIVE as i32))
                        {
                            (unsafe {
                                BuildingClass::Begin_Mode(
                                    (self as *mut BuildingClass),
                                    BStateType_BSTATE_ACTIVE,
                                )
                            });
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    &raw mut (*((unsafe {
                                        RadioClass::Contact_With_Whom(
                                            ((self as *mut BuildingClass) as *mut RadioClass),
                                        )
                                    })
                                        as *mut MissionClass)),
                                    MissionType_MISSION_SLEEP,
                                )
                            });
                            self.Status = ((*DURING_7_183_get_mut()) as c_char);
                            return (1);
                        }
                        (unsafe {
                            MissionClass::Assign_Mission(
                                ((self as *mut BuildingClass) as *mut MissionClass),
                                MissionType_MISSION_GUARD,
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == (*DURING_7_183_get_mut()) => {
                        if (self.get_IsReadyToCommence() != 0) {
                            if (!(unsafe {
                                RadioClass::In_Radio_Contact(
                                    ((self as *mut BuildingClass) as *mut RadioClass),
                                )
                            })) || (((unsafe {
                                RadioClass::Transmit_Message_7(
                                    ((self as *mut BuildingClass) as *mut RadioClass),
                                    RadioMessageType_RADIO_NEED_TO_MOVE,
                                )
                            }) as i32)
                                == (RadioMessageType_RADIO_NEGATIVE as i32))
                            {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        ((self as *mut BuildingClass) as *mut MissionClass),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                                return (1);
                            }
                            if (((unsafe {
                                RadioClass::Transmit_Message_7(
                                    ((self as *mut BuildingClass) as *mut RadioClass),
                                    RadioMessageType_RADIO_PREPARED,
                                )
                            }) as i32)
                                == (RadioMessageType_RADIO_ROGER as i32))
                            {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*((unsafe {
                                            RadioClass::Contact_With_Whom(
                                                ((self as *mut BuildingClass) as *mut RadioClass),
                                            )
                                        })
                                            as *mut MissionClass)),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        ((self as *mut BuildingClass) as *mut MissionClass),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                                return (1);
                            }
                            if (((unsafe {
                                RadioClass::Transmit_Message_7(
                                    ((self as *mut BuildingClass) as *mut RadioClass),
                                    RadioMessageType_RADIO_RELOAD,
                                )
                            }) as i32)
                                != (RadioMessageType_RADIO_ROGER as i32))
                            {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        ((self as *mut BuildingClass) as *mut MissionClass),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*((unsafe {
                                            RadioClass::Contact_With_Whom(
                                                ((self as *mut BuildingClass) as *mut RadioClass),
                                            )
                                        })
                                            as *mut MissionClass)),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                                return (1);
                            } else {
                                let mut pfrac: fixed = {
                                    let mut __v: fixed = std::mem::zeroed();
                                    fixed::construct_1(
                                        &raw mut __v,
                                        (unsafe {
                                            Saturate_130(
                                                (unsafe {
                                                    HouseClass::Power_Fraction(
                                                        &raw const (*(self.House).cast_const()),
                                                    )
                                                }),
                                                1,
                                            )
                                        }),
                                    );
                                    __v
                                };
                                if (unsafe {
                                    (pfrac)
                                        < (*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_38))
                                }) {
                                    pfrac =
                                        (*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_38));
                                }
                                let time: i32 = {
                                    let mut __tmp_35: fixed = std::mem::zeroed();
                                    let mut __tmp_34: fixed = std::mem::zeroed();
                                    (unsafe {
                                        fixed::operator_mul_16(
                                            &(*{
                                                (unsafe {
                                                    fixed::operator_mul_15(
                                                        &(*{
                                                            (unsafe {
                                                                Inverse_37(
                                                                    &raw mut __tmp_35,
                                                                    &pfrac,
                                                                )
                                                            });
                                                            &mut __tmp_35
                                                        }),
                                                        &raw mut __tmp_34,
                                                        &(*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Rule_61,
                                                        ))
                                                        .ReloadRate,
                                                    )
                                                });
                                                &mut __tmp_34
                                            }),
                                            ((15) * (60)),
                                        )
                                    })
                                };
                                self.set_IsReadyToCommence((false as u32));
                                return (time);
                            }
                        }
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            return (3);
        }
        return (15);
    }
    unsafe fn Mission_Missile(&mut self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_ADVANCED_TECH as i32))
        {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v == (*DOOR_OPENING_8_199_get_mut()) => {
                        self.set_IsReadyToCommence((false as u32));
                        let door: u32 = (unsafe {
                            Coord_Move_121(
                                (unsafe { self.Center_Coord() }),
                                (((192) as DirType) as i32),
                                48,
                            )
                        });
                        let sput: *mut AnimClass = {
                            let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                            AnimClass::construct_4(__p, ((0) as AnimType), door);
                            __p
                        };
                        self.Status = ((*LAUNCH_UP_8_200_get_mut()) as c_char);
                        self.AnimToTrack = (unsafe {
                            ObjectClass::As_Target(&raw const (*(sput as *const ObjectClass)))
                        });
                        return (1);
                    }
                    __v if __v == (*LAUNCH_UP_8_200_get_mut()) => {
                        {
                            let sput: *mut AnimClass =
                                (unsafe { As_Animation_203(self.AnimToTrack) });
                            if !(sput).is_null() {
                                if ((unsafe {
                                    AnimClass::Fetch_Stage(&raw const (*(sput).cast_const()))
                                }) >= (19))
                                {
                                    let center: i16 = (unsafe {
                                        Coord_Cell_53((unsafe { self.Center_Coord() }))
                                    });
                                    let mut cell: i16 = (unsafe {
                                        XY_Cell_119((unsafe { Cell_X_117(center) }), 1)
                                    });
                                    let targ: u16 = (unsafe { As_Target_152(cell) });
                                    let mut bullet: *mut BulletClass = {
                                        let mut __p: *mut BulletClass =
                                            Box::leak(Box::new(std::mem::zeroed()));
                                        BulletClass::construct_2(
                                            __p,
                                            ((0) as BulletType),
                                            targ,
                                            ((self as *mut BuildingClass) as *mut TechnoClass),
                                            200,
                                            WarheadType_WARHEAD_FIRE,
                                            (MPHType_MPH_ROCKET as i32),
                                        );
                                        __p
                                    };
                                    if !(bullet).is_null() {
                                        let launch: u32 = (unsafe {
                                            Coord_Move_121(
                                                (unsafe { self.Center_Coord() }),
                                                (((192) as DirType) as i32),
                                                48,
                                            )
                                        });
                                        if !(unsafe {
                                            ObjectClass::Unlimbo_7(
                                                &raw mut (*(bullet as *mut ObjectClass)),
                                                launch,
                                                DirType_DIR_N,
                                            )
                                        }) {
                                            {
                                                let mut __p = bullet;
                                                if !__p.is_null() {
                                                    ::std::mem::drop(Box::from_raw(__p))
                                                }
                                            };
                                            bullet = std::ptr::null_mut();
                                        }
                                    }
                                    if !(bullet).is_null() {
                                        (unsafe {
                                            MissionClass::Assign_Mission(
                                                ((self as *mut BuildingClass) as *mut MissionClass),
                                                MissionType_MISSION_GUARD,
                                            )
                                        });
                                    }
                                }
                            }
                        }
                        return (1);
                    }
                    _ => {}
                }
            };
        }
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_MSLO as i32))
        {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v == (*INITIAL_9_204_get_mut()) => {
                        self.set_IsReadyToCommence((false as u32));
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_ACTIVE,
                            )
                        });
                        self.Status = ((*DOOR_OPENING_9_205_get_mut()) as c_char);
                        return (1);
                    }
                    __v if __v == (*DOOR_OPENING_9_205_get_mut()) => {
                        if (self.get_IsReadyToCommence() != 0) {
                            (unsafe {
                                BuildingClass::Begin_Mode(
                                    (self as *mut BuildingClass),
                                    BStateType_BSTATE_AUX1,
                                )
                            });
                            self.Status = ((*LAUNCH_UP_9_206_get_mut()) as c_char);
                            return (14);
                        }
                        return (1);
                    }
                    __v if __v == (*LAUNCH_UP_9_206_get_mut()) => {
                        {
                            let center: i16 =
                                (unsafe { Coord_Cell_53((unsafe { self.Center_Coord() })) });
                            let mut cell: i16 =
                                (unsafe { XY_Cell_119((unsafe { Cell_X_117(center) }), 1) });
                            let targ: u16 = (unsafe { As_Target_152(cell) });
                            let mut bullet: *mut BulletClass = {
                                let mut __p: *mut BulletClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                BulletClass::construct_2(
                                    __p,
                                    BulletType_BULLET_NUKE_UP,
                                    targ,
                                    ((self as *mut BuildingClass) as *mut TechnoClass),
                                    200,
                                    WarheadType_WARHEAD_HE,
                                    (MPHType_MPH_VERY_FAST as i32),
                                );
                                __p
                            };
                            if !(bullet).is_null() {
                                let launch: u32 = (unsafe {
                                    Coord_Move_121(
                                        (unsafe { self.Center_Coord() }),
                                        (((28) as DirType) as i32),
                                        160,
                                    )
                                });
                                if !(unsafe {
                                    ObjectClass::Unlimbo_7(
                                        &raw mut (*(bullet as *mut ObjectClass)),
                                        launch,
                                        DirType_DIR_N,
                                    )
                                }) {
                                    {
                                        let mut __p = bullet;
                                        if !__p.is_null() {
                                            ::std::mem::drop(Box::from_raw(__p))
                                        }
                                    };
                                    bullet = std::ptr::null_mut();
                                }
                            }
                            if !(bullet).is_null() {
                                (unsafe { Speak_161(((0) as VoxType)) });
                                self.Status = ((*LAUNCH_DOWN_9_207_get_mut()) as c_char);
                                if (((*self.House).Control.TechLevel) <= (10)) {
                                    return (6);
                                }
                                bullet = {
                                    let mut __p: *mut BulletClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    BulletClass::construct_2(
                                        __p,
                                        BulletType_BULLET_NUKE_DOWN,
                                        (unsafe { As_Target_152((*self.House).NukeDest) }),
                                        ((self as *mut BuildingClass) as *mut TechnoClass),
                                        200,
                                        ((0) as WarheadType),
                                        (MPHType_MPH_VERY_FAST as i32),
                                    );
                                    __p
                                };
                                if !(bullet).is_null() {
                                    let mut celly: i32 =
                                        (unsafe { Cell_Y_118((*self.House).NukeDest) });
                                    celly -= 64;
                                    if ((celly) < (1)) {
                                        celly = 1;
                                    }
                                    let start: u32 = (unsafe {
                                        Cell_Coord_120(
                                            (unsafe {
                                                XY_Cell_119(
                                                    (unsafe { Cell_X_117((*self.House).NukeDest) }),
                                                    celly,
                                                )
                                            }),
                                        )
                                    });
                                    if !(unsafe {
                                        ObjectClass::Unlimbo_7(
                                            &raw mut (*(bullet as *mut ObjectClass)),
                                            start,
                                            DirType_DIR_S,
                                        )
                                    }) {
                                        {
                                            let mut __p = bullet;
                                            if !__p.is_null() {
                                                ::std::mem::drop(Box::from_raw(__p))
                                            }
                                        };
                                    }
                                }
                                return ((8) * (15));
                            }
                        }
                        return (1);
                    }
                    __v if __v == (*LAUNCH_DOWN_9_207_get_mut()) => {
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_AUX2,
                            )
                        });
                        self.Status = ((*DONE_LAUNCH_9_208_get_mut()) as c_char);
                        return (6);
                    }
                    __v if __v == (*DONE_LAUNCH_9_208_get_mut()) => {
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_IDLE,
                            )
                        });
                        (unsafe {
                            MissionClass::Assign_Mission(
                                ((self as *mut BuildingClass) as *mut MissionClass),
                                MissionType_MISSION_GUARD,
                            )
                        });
                        return (60);
                    }
                    _ => {}
                }
            };
        }
        return (unsafe {
            MissionControlClass::Normal_Delay(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_137))
                    [(self.Mission) as usize],
            )
        });
    }
    unsafe fn Revealed(&mut self, house: *mut HouseClass) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (unsafe {
            TechnoClass::Revealed(((self as *mut BuildingClass) as *mut TechnoClass), house)
        }) {
            if !((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_60)) != 0) {
                (*self.House).JustBuiltStructure =
                    (*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
                        .Type;
                (*self.House).set_IsBuiltSomething((true as u32));
            }
            (*self.House).set_IsRecalcNeeded((true as u32));
            if ((!(unsafe {
                RadioClass::In_Radio_Contact(((self as *mut BuildingClass) as *mut RadioClass))
            })) && ((*self.House).get_IsHuman() != 0))
                && ((self.Mission as i32) != (MissionType_MISSION_CONSTRUCTION as i32))
            {
                (unsafe { self.Grand_Opening(false) });
            } else {
                if (((!(unsafe {
                    RadioClass::In_Radio_Contact(((self as *mut BuildingClass) as *mut RadioClass))
                })) && (!((*self.House).get_IsHuman() != 0)))
                    && ((house) == (self.House)))
                    && ((self.Mission as i32) != (MissionType_MISSION_CONSTRUCTION as i32))
                {
                    (unsafe { self.Grand_Opening(false) });
                }
            }
            return (true);
        }
        return (false);
    }
    unsafe fn Enter_Idle_Mode(&mut self, initial: bool) {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        let mut mission: MissionType = MissionType_MISSION_GUARD;
        if ((!(initial))
            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_60)) != 0))
            || (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_133))
        {
            (unsafe {
                BuildingClass::Begin_Mode((self as *mut BuildingClass), BStateType_BSTATE_IDLE)
            });
            mission = MissionType_MISSION_GUARD;
        } else {
            (unsafe {
                BuildingClass::Begin_Mode(
                    (self as *mut BuildingClass),
                    BStateType_BSTATE_CONSTRUCTION,
                )
            });
            mission = MissionType_MISSION_CONSTRUCTION;
        }
        (unsafe {
            MissionClass::Assign_Mission(
                ((self as *mut BuildingClass) as *mut MissionClass),
                mission,
            )
        });
    }
    pub unsafe fn Pip_Count(&self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *const BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        return ((unsafe {
            TechnoTypeClass::Max_Pips(
                &raw const (*((unsafe {
                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                }) as *const TechnoTypeClass)),
            )
        }) * (unsafe {
            HouseClass::Tiberium_Fraction(&raw const (*(self.House).cast_const()))
        }));
    }
    unsafe fn Death_Announcement(&self, source: *const TechnoClass) {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *const BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (!((source).is_null())) && ((*self.House).get_IsPlayerControl() != 0) {
            (unsafe { Speak_161(((0) as VoxType)) });
        }
    }
    pub unsafe fn Fire_Direction(&self) -> DirType {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *const BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if ((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
            .get_IsTurretEquipped()
            != 0)
        {
            return (unsafe { FacingClass::Current(&raw const self.PrimaryFacing) });
        }
        return (unsafe {
            let _target: u16 = self.TarCom;
            TechnoClass::Direction_61(
                ((self as *const BuildingClass) as *const TechnoClass),
                _target,
            )
        });
    }
    unsafe fn Remap_Table(&mut self) -> *const c_void {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        return (unsafe {
            let _blush: bool = (self.get_IsBlushing() != 0);
            let _remap: RemapType =
                (*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
                    .Remap;
            HouseClass::Remap_Table(&raw const (*(self.House).cast_const()), _blush, _remap)
        });
    }
    unsafe fn Mission_Unload(&mut self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_WEAP as i32))
        {
            let mut cell: i16 = ((((unsafe { Coord_Cell_53(self.Coord) }) as i32)
                + ((*(*(unsafe {
                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                }))
                .ExitList
                .offset((0) as isize)) as i32)) as i16);
            let mut coord: u32 = (unsafe { Cell_Coord_120(cell) });
            let cellptr: *mut CellClass = (&mut (*(unsafe {
                MapClass::operator_index_2(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                    cell,
                )
            })) as *mut CellClass);
            let mut unit: *mut UnitClass = std::ptr::null_mut();
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v == (*INITIAL_10_170_get_mut()) => {
                        unit = ((unsafe {
                            RadioClass::Contact_With_Whom(
                                ((self as *mut BuildingClass) as *mut RadioClass),
                            )
                        }) as *mut UnitClass);
                        if !(unit).is_null() {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    &raw mut (*(unit as *mut MissionClass)),
                                    MissionType_MISSION_GUARD,
                                )
                            });
                            (unsafe { (*unit).Commence() });
                        }
                        (unsafe {
                            TechnoClass::Open_Door(
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                (*DOOR_RATE_11_176_get_mut()),
                                (*DOOR_STAGES_11_175_get_mut()),
                            )
                        });
                        self.Status = ((*CLEAR_BIB_10_171_get_mut()) as c_char);
                        break 'switch;
                    }
                    __v if __v == (*CLEAR_BIB_10_171_get_mut()) => {
                        if !(unsafe {
                            CellClass::Cell_Techno(&raw const (*(cellptr).cast_const()))
                        })
                        .is_null()
                        {
                            (unsafe {
                                CellClass::Incoming(&raw mut (*cellptr), 0_u32, true, true)
                            });
                            {
                                let mut f: FacingType = FacingType_FACING_FIRST;
                                'loop_: while ((f as i32) < (FacingType_FACING_COUNT as i32)) {
                                    'for_body: {
                                        let cptr: *mut CellClass = (unsafe {
                                            CellClass::Adjacent_Cell(&raw mut (*cellptr), f)
                                        });
                                        if (!(cptr).is_null())
                                            && ((unsafe {
                                                CellClass::Cell_Building(
                                                    &raw const (*(cptr).cast_const()),
                                                )
                                            })
                                            .is_null())
                                        {
                                            (unsafe {
                                                CellClass::Incoming(
                                                    &raw mut (*cptr),
                                                    coord,
                                                    true,
                                                    true,
                                                )
                                            });
                                        }
                                    }
                                    (unsafe {
                                        let _value: *mut FacingType = &mut f;
                                        operator_post_inc_10(_value, 0)
                                    });
                                }
                            }
                        } else {
                            self.Status = ((*OPEN_10_172_get_mut()) as c_char);
                        }
                        break 'switch;
                    }
                    __v if __v == (*OPEN_10_172_get_mut()) => {
                        if (unsafe {
                            TechnoClass::Is_Door_Open(
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                            )
                        }) {
                            unit = ((unsafe {
                                RadioClass::Contact_With_Whom(
                                    ((self as *mut BuildingClass) as *mut RadioClass),
                                )
                            }) as *mut UnitClass);
                            if !(unit).is_null() {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*(unit as *mut MissionClass)),
                                        MissionType_MISSION_MOVE,
                                    )
                                });
                                if (((*self.House).IQ)
                                    >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_61))
                                        .IQGuardArea))
                                {
                                    (unsafe {
                                        MissionClass::Assign_Mission(
                                            &raw mut (*(unit as *mut MissionClass)),
                                            MissionType_MISSION_GUARD_AREA,
                                        )
                                    });
                                    (*unit).ArchiveTarget = (unsafe {
                                        As_Target_152(
                                            ((unsafe {
                                                HouseClass::Where_To_Go(
                                                    &raw mut (*self.House),
                                                    ((unit) as *mut FootClass),
                                                )
                                            }) as i16),
                                        )
                                    });
                                }
                                (unsafe {
                                    UnitClass::Force_Track(
                                        &raw mut (*(unit as *mut UnitClass)),
                                        (anon_47_OUT_OF_WEAPON_FACTORY as i32),
                                        coord,
                                    )
                                });
                                (unsafe {
                                    UnitClass::Set_Speed(&raw mut (*(unit as *mut UnitClass)), 128)
                                });
                                self.Status = ((*LEAVE_10_173_get_mut()) as c_char);
                            } else {
                                (unsafe {
                                    TechnoClass::Close_Door(
                                        ((self as *mut BuildingClass) as *mut TechnoClass),
                                        (*DOOR_RATE_11_176_get_mut()),
                                        (*DOOR_STAGES_11_175_get_mut()),
                                    )
                                });
                                self.Status = ((*CLOSE_10_174_get_mut()) as c_char);
                            }
                        }
                        break 'switch;
                    }
                    __v if __v == (*LEAVE_10_173_get_mut()) => {
                        if !(self.get_IsTethered() != 0) {
                            (unsafe {
                                TechnoClass::Close_Door(
                                    ((self as *mut BuildingClass) as *mut TechnoClass),
                                    (*DOOR_RATE_11_176_get_mut()),
                                    (*DOOR_STAGES_11_175_get_mut()),
                                )
                            });
                            self.Status = ((*CLOSE_10_174_get_mut()) as c_char);
                        } else {
                        }
                        break 'switch;
                    }
                    __v if __v == (*CLOSE_10_174_get_mut()) => {
                        if (unsafe {
                            TechnoClass::Is_Door_Closed(
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                            )
                        }) {
                            (unsafe { self.Enter_Idle_Mode(false) });
                        }
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            return ((unsafe {
                MissionControlClass::Normal_Delay(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_137))
                        [(self.Mission) as usize],
                )
            }) + (unsafe { Random_Pick_125(0, 2) }));
        }
        (unsafe {
            MissionClass::Assign_Mission(
                ((self as *mut BuildingClass) as *mut MissionClass),
                MissionType_MISSION_GUARD,
            )
        });
        return (1);
    }
    pub unsafe fn Power_Output(this: *const Self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        assert!(((*this).get_IsActive() != 0));
        if ((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .Power
            != 0)
        {
            return (unsafe {
                let _lvalue: i32 = (*(unsafe {
                    CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class)
                }))
                .Power;
                let mut _rvalue: fixed = std::mem::zeroed();
                fixed::construct_5(
                    &raw mut _rvalue,
                    (*this).LastStrength,
                    ((*(unsafe {
                        CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class)
                    }))
                    .MaxStrength as i32),
                );
                operator_mul_16(_lvalue, &mut _rvalue)
            });
        }
        return (0);
    }
    unsafe fn Detach(&mut self, mut target: u16, all: bool) {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        (unsafe {
            TechnoClass::Detach(
                ((self as *mut BuildingClass) as *mut TechnoClass),
                target,
                all,
            )
        });
        if ((target as i32) == (self.WhomToRepay as i32)) {
            self.WhomToRepay = (0_u16);
        }
        if ((target as i32) == (self.AnimToTrack as i32)) {
            self.AnimToTrack = (0_u16);
        }
    }
    unsafe fn Crew_Type(&self) -> InfantryType {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *const BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        switch!(match ((*(unsafe {
            CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
        }))
        .Type as i32)
        {
            __v if __v == (StructType_STRUCT_STORAGE as i32) => {
                if (unsafe { Percent_Chance_144(50) }) {
                    return (InfantryType_INFANTRY_C1);
                } else {
                    return (InfantryType_INFANTRY_C7);
                }
            }
            __v if __v == (StructType_STRUCT_CONST as i32) => {
                if ((!(self.get_IsCaptured() != 0)) && ((*self.House).get_IsHuman() != 0))
                    && (unsafe { Percent_Chance_144(25) })
                {
                    return (InfantryType_INFANTRY_RENOVATOR);
                }
            }
            __v if __v == (StructType_STRUCT_KENNEL as i32) => {
                if (unsafe { Percent_Chance_144(50) }) {
                    return (InfantryType_INFANTRY_DOG);
                } else {
                    return (InfantryType_INFANTRY_NONE);
                }
            }
            __v if __v == (StructType_STRUCT_TENT as i32)
                || __v == (StructType_STRUCT_BARRACKS as i32) =>
            {
                return (InfantryType_INFANTRY_E1);
            }
            _ => {}
        });
        return (unsafe {
            TechnoClass::Crew_Type(
                ((self as *const BuildingClass) as *const TechnoClass).cast_const(),
            )
        });
    }
    unsafe fn Detach_All(&mut self, all: bool) {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *mut BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if !(unsafe { CCPtr_FactoryClass_::to_pmutFactoryClass(&raw const self.Factory) }).is_null()
        {
            (unsafe {
                FactoryClass::Abandon(
                    &raw mut (*(unsafe {
                        CCPtr_FactoryClass_::operator_arrow(&raw const self.Factory)
                    })),
                )
            });
            {
                let mut __p =
                    ((unsafe { CCPtr_FactoryClass_::to_pmutFactoryClass(&raw const self.Factory) })
                        as *mut FactoryClass);
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            self.Factory = {
                let mut __v: CCPtr_FactoryClass_ = std::mem::zeroed();
                CCPtr_FactoryClass_::construct_1(&raw mut __v, std::ptr::null_mut());
                __v
            };
        }
        if !(self.House).is_null() {
            let mut factory: *mut FactoryClass = (unsafe {
                let _type_: RTTIType =
                    (*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
                        .ToBuild;
                HouseClass::Fetch_Factory(&raw mut (*self.House), _type_)
            });
            if !(factory).is_null() {
                let object: *mut TechnoClass =
                    (unsafe { FactoryClass::Get_Object(&raw const (*(factory).cast_const())) });
                self.set_IsInLimbo((true as u32));
                if (!(object).is_null())
                    && (!(unsafe {
                        TechnoTypeClass::Who_Can_Build_Me_2(
                            &raw const (*(unsafe {
                                TechnoClass::Techno_Type_Class(&raw const (*(object).cast_const()))
                            })),
                            true,
                            false,
                            (*(unsafe {
                                CCPtr_HouseTypeClass_::operator_arrow(
                                    &raw const (*self.House).Class,
                                )
                            }))
                            .House,
                        )
                    }))
                {
                    (unsafe {
                        let _type_: RTTIType = (*(unsafe {
                            CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .ToBuild;
                        HouseClass::Abandon_Production(&raw mut (*self.House), _type_)
                    });
                }
                self.set_IsInLimbo((false as u32));
            }
        }
        (unsafe {
            TechnoClass::Detach_All(((self as *mut BuildingClass) as *mut TechnoClass), all)
        });
    }
    pub unsafe fn Flush_For_Placement(
        this: *mut Self,
        mut techno: *mut TechnoClass,
        mut cell: i16,
    ) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        assert!(((*this).get_IsActive() != 0));
        if !(techno).is_null() {
            return (unsafe {
                BuildingTypeClass::Flush_For_Placement(
                    &raw const (*(unsafe {
                        TechnoClass::Class_Of(&raw const (*(techno).cast_const()))
                    } as *const BuildingTypeClass)),
                    cell,
                    (*this).House,
                )
            });
        }
        return (false);
    }
    unsafe fn Find_Exit_Cell(&self, techno: *const TechnoClass) -> i16 {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *const BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        let mut ptr: *const i16 = std::ptr::null();
        let origin: i16 = (unsafe { Coord_Cell_53(self.Coord) });
        ptr = (*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
            .ExitList;
        if !((ptr).is_null()) {
            'loop_: while (((*ptr) as i32) != (32767)) {
                let mut cell: i16 = (((origin as i32) + ((*ptr.postfix_inc()) as i32)) as i16);
                if (unsafe {
                    MapClass::In_Radar_19(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                        cell,
                    )
                }) && (((unsafe {
                    TechnoClass::Can_Enter_Cell(
                        &raw const (*(techno as *const TechnoClass)),
                        cell,
                        FacingType_FACING_NONE,
                    )
                }) as i32)
                    == (MoveType_MOVE_OK as i32))
                {
                    return (cell);
                }
            }
        } else {
            let mut x1: i32 = 0_i32;
            let mut x2: i32 = 0_i32;
            let mut y1: i32 = 0_i32;
            let mut y2: i32 = 0_i32;
            let mut cell: i16 = 0_i16;
            y1 = -1_i32;
            y2 = (unsafe {
                BuildingTypeClass::Height(
                    &raw const (*(unsafe {
                        CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                    })
                    .cast_const()),
                )
            });
            x1 = -1_i32;
            'loop_: while ((x1)
                <= (unsafe {
                    BuildingTypeClass::Width(
                        &raw const (*(unsafe {
                            CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                        })
                        .cast_const()),
                    )
                }))
            {
                'for_body: {
                    cell = ((((origin as i32) + (x1)) + ((y1) * ((1) << (6)))) as i16);
                    if (unsafe {
                        MapClass::In_Radar_19(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                            cell,
                        )
                    }) && (((unsafe {
                        TechnoClass::Can_Enter_Cell(
                            &raw const (*(techno as *const TechnoClass)),
                            cell,
                            FacingType_FACING_NONE,
                        )
                    }) as i32)
                        == (MoveType_MOVE_OK as i32))
                    {
                        return (cell);
                    }
                    cell = ((((origin as i32) + (x1)) + ((y2) * ((1) << (6)))) as i16);
                    if (unsafe {
                        MapClass::In_Radar_19(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                            cell,
                        )
                    }) && (((unsafe {
                        TechnoClass::Can_Enter_Cell(
                            &raw const (*(techno as *const TechnoClass)),
                            cell,
                            FacingType_FACING_NONE,
                        )
                    }) as i32)
                        == (MoveType_MOVE_OK as i32))
                    {
                        return (cell);
                    }
                }
                x1.postfix_inc();
            }
            x1 = -1_i32;
            x2 = (unsafe {
                BuildingTypeClass::Width(
                    &raw const (*(unsafe {
                        CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                    })
                    .cast_const()),
                )
            });
            y1 = -1_i32;
            'loop_: while ((y1)
                <= (unsafe {
                    BuildingTypeClass::Height(
                        &raw const (*(unsafe {
                            CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                        })
                        .cast_const()),
                    )
                }))
            {
                'for_body: {
                    cell = ((((origin as i32) + ((y1) * ((1) << (6)))) + (x1)) as i16);
                    if (unsafe {
                        MapClass::In_Radar_19(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                            cell,
                        )
                    }) && (((unsafe {
                        TechnoClass::Can_Enter_Cell(
                            &raw const (*(techno as *const TechnoClass)),
                            cell,
                            FacingType_FACING_NONE,
                        )
                    }) as i32)
                        == (MoveType_MOVE_OK as i32))
                    {
                        return (cell);
                    }
                    cell = ((((origin as i32) + ((y1) * ((1) << (6)))) + (x2)) as i16);
                    if (unsafe {
                        MapClass::In_Radar_19(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                            cell,
                        )
                    }) && (((unsafe {
                        TechnoClass::Can_Enter_Cell(
                            &raw const (*(techno as *const TechnoClass)),
                            cell,
                            FacingType_FACING_NONE,
                        )
                    }) as i32)
                        == (MoveType_MOVE_OK as i32))
                    {
                        return (cell);
                    }
                }
                y1.postfix_inc();
            }
        }
        return ((0) as i16);
    }
    unsafe fn Can_Player_Move(&self) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *const BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        return (((((unsafe {
            BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
        }) as i32)
            == (StructType_STRUCT_CONST as i32))
            && ((self.Mission as i32) == (MissionType_MISSION_GUARD as i32)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_95)).get_IsMCVDeploy()
                != 0));
    }
    unsafe fn Exit_Coord(&self) -> u32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_BuildingClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    ((self as *const BuildingClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if ((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
            .ExitCoordinate
            != 0)
        {
            return (unsafe {
                let _a: u32 = self.Coord;
                let _b: u32 =
                    (*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
                        .ExitCoordinate;
                Coord_Add_149(_a, _b)
            });
        }
        return (unsafe {
            TechnoClass::Exit_Coord(
                ((self as *const BuildingClass) as *const TechnoClass).cast_const(),
            )
        });
    }
    pub unsafe fn Check_Point(this: *const Self, mut cp: CheckPointType) -> i16 {
        let mut xoffset: i16 = 6_i16;
        let mut yoffset: i16 = 5_i16;
        let mut cell: i16 = (unsafe { Coord_Cell_53((unsafe { (*this).Center_Coord() })) });
        'switch: {
            match { (cp as i32) } {
                __v if __v == (CheckPointType_CHECK_STACK as i32) => {
                    xoffset = 0_i16;
                    break 'switch;
                }
                __v if __v == (CheckPointType_CHECK_CROSSWIND as i32) => {
                    yoffset = 0_i16;
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        if (((unsafe { Cell_X_117(cell) })
            - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)).MapCellX))
            > (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)).MapCellWidth) / (2)))
        {
            xoffset = (-(xoffset as i32) as i16);
        }
        if (((unsafe { Cell_Y_118(cell) })
            - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)).MapCellY))
            > (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)).MapCellHeight) / (2)))
        {
            yoffset = (-(yoffset as i32) as i16);
        }
        return (unsafe {
            let _x: i32 = ((unsafe { Cell_X_117(cell) }) + (xoffset as i32));
            let _y: i32 = ((unsafe { Cell_Y_118(cell) }) + (yoffset as i32));
            XY_Cell_119(_x, _y)
        });
    }
    pub unsafe fn Update_Radar_Spied(this: *mut Self) {
        (*(*this).House).RadarSpied = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_BuildingClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    )
                }))
            {
                'for_body: {
                    let mut obj: *mut BuildingClass = (*(unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                            index,
                        )
                    }));
                    if ((!(obj).is_null()) && (!((*obj).get_IsInLimbo() != 0)))
                        && (((*obj).House) == ((*this).House))
                    {
                        if (((unsafe {
                            BuildingClass::to_StructType(
                                &raw const (*(obj as *const BuildingClass)),
                            )
                        }) as i32)
                            == (StructType_STRUCT_RADAR as i32))
                        {
                            {
                                let mut __tmp_48 = (unsafe { (*(obj).cast_const()).Spied_By() });
                                (*(*this).House).RadarSpied =
                                    (((*(*this).House).RadarSpied as u32) | __tmp_48) as i32
                            };
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        (unsafe {
            RadarClass::Flag_To_Redraw(
                &raw mut (*(std::cell::LazyCell::force_mut(&mut *&raw mut Map_56) as *mut MapClass
                    as *mut RadarClass)),
                true,
            )
        });
    }
    pub unsafe fn Read_INI(ini: *mut CCINIClass) {
        let mut b: *mut BuildingClass = std::ptr::null_mut();
        let mut bhouse: HousesType = (0 as c_char);
        let mut classid: StructType = (0 as c_char);
        let mut cell: i16 = 0_i16;
        let mut buf: [c_char; 128] = [(0 as c_char); 128];
        let mut trigname: *mut c_char = std::ptr::null_mut();
        let mut len: i32 = (unsafe {
            CCINIClass::Entry_Count(
                &raw mut (*ini),
                (unsafe { BuildingClass::INI_Name() }).cast_const(),
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (len)) {
                'for_body: {
                    let mut entry: *const c_char = (unsafe {
                        CCINIClass::Get_Entry(
                            &raw mut (*ini),
                            (unsafe { BuildingClass::INI_Name() }).cast_const(),
                            index,
                        )
                    });
                    (unsafe {
                        let _buffer: *mut c_char = buf.as_mut_ptr();
                        let _len: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
                        CCINIClass::Get_String_10(
                            &raw mut (*ini),
                            (unsafe { BuildingClass::INI_Name() }).cast_const(),
                            entry,
                            std::ptr::null(),
                            _buffer,
                            _len,
                        )
                    });
                    bhouse = (unsafe {
                        HouseTypeClass::From_Name(
                            (unsafe { strtok_213(buf.as_mut_ptr(), c",".as_ptr()) }).cast_const(),
                        )
                    });
                    classid = (unsafe {
                        BuildingTypeClass::From_Name(
                            (unsafe { strtok_213(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    });
                    if ((bhouse as i32) != (HousesType_HOUSE_NONE as i32))
                        && ((classid as i32) != (StructType_STRUCT_NONE as i32))
                    {
                        let mut strength: i32 = 0_i32;
                        let mut facing: DirType = 0_u8;
                        strength = (unsafe {
                            cnc_atoi(
                                (unsafe { strtok_213(std::ptr::null_mut(), c",".as_ptr()) })
                                    .cast_const(),
                            )
                        });
                        cell = ((unsafe {
                            cnc_atoi(
                                (unsafe { strtok_213(std::ptr::null_mut(), c",".as_ptr()) })
                                    .cast_const(),
                            )
                        }) as i16);
                        facing = ((unsafe {
                            cnc_atoi(
                                (unsafe { strtok_213(std::ptr::null_mut(), c",".as_ptr()) })
                                    .cast_const(),
                            )
                        }) as DirType);
                        trigname = (unsafe { strtok_213(std::ptr::null_mut(), c",".as_ptr()) });
                        let mut sellable: bool = false;
                        let mut token_pointer: *mut c_char =
                            (unsafe { strtok_213(std::ptr::null_mut(), c",".as_ptr()) });
                        if !(token_pointer).is_null() {
                            sellable = ((unsafe { cnc_atoi((token_pointer).cast_const()) }) != 0);
                        }
                        let mut rebuild: bool = false;
                        token_pointer =
                            (unsafe { strtok_213(std::ptr::null_mut(), c",".as_ptr()) });
                        if !(token_pointer).is_null() {
                            rebuild = ((unsafe { cnc_atoi((token_pointer).cast_const()) }) != 0);
                        }
                        if !((unsafe { HouseClass::As_Pointer_33(bhouse) }).is_null()) {
                            b = {
                                let mut __p: *mut BuildingClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                BuildingClass::construct_3(__p, classid, bhouse);
                                __p
                            };
                            if !(b).is_null() {
                                let mut tp: *mut TriggerTypeClass = (unsafe {
                                    TriggerTypeClass::From_Name((trigname).cast_const())
                                });
                                if !(tp).is_null() {
                                    let mut tt: *mut TriggerClass =
                                        (unsafe { Find_Or_Make_215(tp) });
                                    if !(tt).is_null() {
                                        (*tt).AttachCount.postfix_inc();
                                        (*b).Trigger = {
                                            let mut __v: CCPtr_TriggerClass_ = std::mem::zeroed();
                                            CCPtr_TriggerClass_::construct_1(&raw mut __v, tt);
                                            __v
                                        };
                                    }
                                }
                                (*b).set_IsAllowedToSell((sellable as u32));
                                (*b).set_IsToRebuild((rebuild as u32));
                                (*b).set_IsToRepair(
                                    (((rebuild)
                                        || (((unsafe {
                                            BuildingClass::to_StructType(
                                                &raw const (*(b as *const BuildingClass)),
                                            )
                                        }) as i32)
                                            == (StructType_STRUCT_CONST as i32)))
                                        as u32),
                                );
                                if (unsafe {
                                    (*b).Unlimbo((unsafe { Cell_Coord_120(cell) }), facing)
                                }) {
                                    strength = (if ((strength) < (256)) {
                                        (strength)
                                    } else {
                                        (256)
                                    });
                                    strength = (unsafe {
                                        let _lvalue: i32 = ((*(unsafe {
                                            CCPtr_BuildingTypeClass_::operator_arrow(
                                                &raw const (*b).Class,
                                            )
                                        }))
                                        .MaxStrength
                                            as i32);
                                        let mut _rvalue: fixed = std::mem::zeroed();
                                        fixed::construct_5(&raw mut _rvalue, strength, 256);
                                        operator_mul_16(_lvalue, &mut _rvalue)
                                    });
                                    (*b).Strength = (strength as i16);
                                    if (((*b).Strength as i32)
                                        > (((*(unsafe {
                                            CCPtr_BuildingTypeClass_::operator_arrow(
                                                &raw const (*b).Class,
                                            )
                                        }))
                                        .MaxStrength
                                            as i32)
                                            - (3)))
                                    {
                                        (*b).Strength = ((*(unsafe {
                                            CCPtr_BuildingTypeClass_::operator_arrow(
                                                &raw const (*b).Class,
                                            )
                                        }))
                                        .MaxStrength
                                            as i16);
                                    }
                                    (*b).set_IsALemon((false as u32));
                                } else {
                                    {
                                        let mut __p = b;
                                        if !__p.is_null() {
                                            ::std::mem::drop(Box::from_raw(__p))
                                        }
                                    };
                                }
                            }
                        }
                    }
                }
                index.postfix_inc();
            }
        }
    }
    pub unsafe fn Write_INI(ini: *mut CCINIClass) {
        (unsafe {
            CCINIClass::Clear(
                &raw mut (*ini),
                (unsafe { BuildingClass::INI_Name() }).cast_const(),
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_BuildingClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    )
                }))
            {
                'for_body: {
                    let mut building: *mut BuildingClass = (*(unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                            index,
                        )
                    }));
                    if !((*building).get_IsInLimbo() != 0) {
                        let mut uname: [c_char; 10] = [(0 as c_char); 10];
                        let mut buf: [c_char; 127] = [(0 as c_char); 127];
                        (unsafe {
                            cnc_sprintf(
                                uname.as_mut_ptr(),
                                c"%d".as_ptr(),
                                Box::new([(index).into()]),
                            )
                        });
                        {
                            let mut __tmp_49: fixed = std::mem::zeroed();
                            (unsafe {
                                cnc_sprintf(
                                    buf.as_mut_ptr(),
                                    c"%s,%s,%d,%u,%d,%s,%d,%d".as_ptr(),
                                    Box::new([
                                        CrtArg::Str(
                                            ((*(unsafe {
                                                CCPtr_HouseTypeClass_::operator_arrow(
                                                    &raw const (*(*building).House).Class,
                                                )
                                            }))
                                            .IniName)
                                                as *const c_char,
                                        ),
                                        CrtArg::Str(
                                            ((*(unsafe {
                                                CCPtr_BuildingTypeClass_::operator_arrow(
                                                    &raw const (*building).Class,
                                                )
                                            }))
                                            .IniName
                                            .as_mut_ptr())
                                                as *const c_char,
                                        ),
                                        (unsafe {
                                            fixed::operator_mul_16(
                                                &(*{
                                                    (unsafe {
                                                        (*building).Health_Ratio(&raw mut __tmp_49)
                                                    });
                                                    &mut __tmp_49
                                                }),
                                                256,
                                            )
                                        })
                                        .into(),
                                        ((unsafe { Coord_Cell_53((*building).Coord) }) as i32)
                                            .into(),
                                        ((unsafe {
                                            FacingClass::Current(
                                                &raw const (*building).PrimaryFacing,
                                            )
                                        }) as i32)
                                            .into(),
                                        CrtArg::Str(
                                            (if (unsafe {
                                                CCPtr_TriggerClass_::Is_Valid(
                                                    &raw const (*building).Trigger,
                                                )
                                            }) {
                                                (*(unsafe {
                                                    CCPtr_TriggerTypeClass_::operator_arrow(
                                                        &raw const (*(unsafe {
                                                            CCPtr_TriggerClass_::operator_arrow(
                                                                &raw const (*building).Trigger,
                                                            )
                                                        }))
                                                        .Class,
                                                    )
                                                }))
                                                .IniName
                                            } else {
                                                c"None".as_ptr()
                                            })
                                                as *const c_char,
                                        ),
                                        ((*building).get_IsAllowedToSell() as i32).into(),
                                        ((*building).get_IsToRebuild() as i32).into(),
                                    ]),
                                )
                            })
                        };
                        (unsafe {
                            CCINIClass::Put_String(
                                &raw mut (*ini),
                                (unsafe { BuildingClass::INI_Name() }).cast_const(),
                                (uname.as_mut_ptr()).cast_const(),
                                (buf.as_mut_ptr()).cast_const(),
                            )
                        });
                    }
                }
                index.postfix_inc();
            }
        }
    }
    pub unsafe fn Target_Coord(&self) -> u32 {
        let mut coord: u32 = (unsafe { self.Center_Coord() });
        if (((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
            .FoundationFace as i32)
            != (FacingType_FACING_NONE as i32))
        {
            return ((unsafe {
                Adjacent_Cell_148(
                    (coord as i16),
                    (*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
                        .FoundationFace,
                )
            }) as u32);
        }
        return (coord);
    }
    pub unsafe fn Factory_AI(this: *mut Self) {
        if ((unsafe { CCPtr_FactoryClass_::Is_Valid(&raw const (*this).Factory) })
            && (unsafe {
                FactoryClass::Has_Completed(
                    &raw mut (*(unsafe {
                        CCPtr_FactoryClass_::operator_arrow(&raw const (*this).Factory)
                    })),
                )
            }))
            && ((unsafe {
                CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).PlacementDelay)
            }) == (0_u32))
        {
            let mut product: *mut TechnoClass = (unsafe {
                FactoryClass::Get_Object(
                    &raw const (*(unsafe {
                        CCPtr_FactoryClass_::operator_arrow(&raw const (*this).Factory)
                    })
                    .cast_const()),
                )
            });
            'switch: {
                match { (unsafe { (*this).Exit_Object(product) }) } {
                    __v if __v == 0 => {
                        (unsafe {
                            FactoryClass::Abandon(
                                &raw mut (*(unsafe {
                                    CCPtr_FactoryClass_::operator_arrow(&raw const (*this).Factory)
                                })),
                            )
                        });
                        {
                            let mut __p = ((unsafe {
                                CCPtr_FactoryClass_::to_pmutFactoryClass(&raw const (*this).Factory)
                            }) as *mut FactoryClass);
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                        (*this).Factory = {
                            let mut __v: CCPtr_FactoryClass_ = std::mem::zeroed();
                            CCPtr_FactoryClass_::construct_1(&raw mut __v, std::ptr::null_mut());
                            __v
                        };
                        break 'switch;
                    }
                    __v if __v == 1 => {
                        (*this).PlacementDelay = {
                            let mut __v: CDTimerClass_FrameTimerClass_ = std::mem::zeroed();
                            CDTimerClass_FrameTimerClass_::construct_1(
                                &raw mut __v,
                                (((15) * (3)) as u32),
                            );
                            __v
                        };
                        break 'switch;
                    }
                    __v if __v == 2 => {
                        'switch_9: {
                            match {
                                ((unsafe {
                                    AbstractClass::What_Am_I(
                                        &raw const (*(product as *const AbstractClass)),
                                    )
                                }) as i32)
                            } {
                                __v if __v == (RTTIType_RTTI_VESSEL as i32) => {
                                    (*(*this).House).JustBuiltVessel =
                                        (*(*(product as *mut VesselClass)).Class).Type;
                                    (*(*this).House).set_IsBuiltSomething((true as u32));
                                    break 'switch_9;
                                }
                                __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                                    (*(*this).House).JustBuiltUnit =
                                        (*(*(product as *mut UnitClass)).Class).Type;
                                    (*(*this).House).set_IsBuiltSomething((true as u32));
                                    break 'switch_9;
                                }
                                __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                                    (*(*this).House).JustBuiltInfantry =
                                        (*(*(product as *mut InfantryClass)).Class).Type;
                                    (*(*this).House).set_IsBuiltSomething((true as u32));
                                    break 'switch_9;
                                }
                                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                                    (*(*this).House).JustBuiltStructure = (*(unsafe {
                                        CCPtr_BuildingTypeClass_::operator_arrow(
                                            &raw const (*(product as *mut BuildingClass)).Class,
                                        )
                                    }))
                                    .Type;
                                    (*(*this).House).set_IsBuiltSomething((true as u32));
                                    break 'switch_9;
                                }
                                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                                    (*(*this).House).JustBuiltAircraft =
                                        (*(*(product as *mut AircraftClass)).Class).Type;
                                    (*(*this).House).set_IsBuiltSomething((true as u32));
                                    break 'switch_9;
                                }
                                _ => {
                                    break 'switch_9;
                                }
                            }
                        };
                        (unsafe {
                            FactoryClass::Completed(
                                &raw mut (*(unsafe {
                                    CCPtr_FactoryClass_::operator_arrow(&raw const (*this).Factory)
                                })),
                            )
                        });
                        {
                            let mut __p = ((unsafe {
                                CCPtr_FactoryClass_::to_pmutFactoryClass(&raw const (*this).Factory)
                            }) as *mut FactoryClass);
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                        (*this).Factory = {
                            let mut __v: CCPtr_FactoryClass_ = std::mem::zeroed();
                            CCPtr_FactoryClass_::construct_1(&raw mut __v, std::ptr::null_mut());
                            __v
                        };
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
        }
        if (((*(*this).House).get_IsStarted() != 0)
            && (((*this).Mission as i32) != (MissionType_MISSION_CONSTRUCTION as i32)))
            && (((*this).Mission as i32) != (MissionType_MISSION_DECONSTRUCTION as i32))
        {
            if (((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .ToBuild as i32)
                != (RTTIType_RTTI_NONE as i32))
            {
                if (unsafe { CCPtr_FactoryClass_::Is_Valid(&raw const (*this).Factory) }) {
                    if ((unsafe {
                        CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).PlacementDelay)
                    }) == (0_u32))
                        && (!(unsafe {
                            FactoryClass::Is_Building(
                                &raw const (*(unsafe {
                                    CCPtr_FactoryClass_::operator_arrow(&raw const (*this).Factory)
                                })
                                .cast_const()),
                            )
                        }))
                    {
                        (unsafe {
                            FactoryClass::Abandon(
                                &raw mut (*(unsafe {
                                    CCPtr_FactoryClass_::operator_arrow(&raw const (*this).Factory)
                                })),
                            )
                        });
                        {
                            let mut __p = ((unsafe {
                                CCPtr_FactoryClass_::to_pmutFactoryClass(&raw const (*this).Factory)
                            }) as *mut FactoryClass);
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                        (*this).Factory = {
                            let mut __v: CCPtr_FactoryClass_ = std::mem::zeroed();
                            CCPtr_FactoryClass_::construct_1(&raw mut __v, std::ptr::null_mut());
                            __v
                        };
                    }
                } else {
                    if ((*(*this).House).get_IsStarted() != 0)
                        && ((unsafe {
                            HouseClass::Available_Money(&raw const (*((*this).House).cast_const()))
                        }) > (10))
                    {
                        let mut techno: *const TechnoTypeClass = (unsafe {
                            let _type_: RTTIType = (*(unsafe {
                                CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class)
                            }))
                            .ToBuild;
                            let _kennel: bool = (((unsafe {
                                BuildingClass::to_StructType(
                                    &raw const (*(this as *const BuildingClass)),
                                )
                            }) as i32)
                                == (StructType_STRUCT_KENNEL as i32));
                            HouseClass::Suggest_New_Object(
                                &raw const (*((*this).House).cast_const()),
                                _type_,
                                _kennel,
                            )
                        });
                        if !((techno).is_null()) {
                            (*this).Factory = {
                                let mut __v: CCPtr_FactoryClass_ = std::mem::zeroed();
                                CCPtr_FactoryClass_::construct_1(&raw mut __v, {
                                    let mut __p: *mut FactoryClass =
                                        Box::leak(Box::new(std::mem::zeroed()));

                                    __p
                                });
                                __v
                            };
                            if (unsafe {
                                CCPtr_FactoryClass_::Is_Valid(&raw const (*this).Factory)
                            }) {
                                if !(unsafe {
                                    let _house: *mut HouseClass = &mut (*(*this).House);
                                    FactoryClass::Set_6(
                                        &raw mut (*(unsafe {
                                            CCPtr_FactoryClass_::operator_arrow(
                                                &raw const (*this).Factory,
                                            )
                                        })),
                                        &(*techno),
                                        _house,
                                    )
                                }) {
                                    {
                                        let mut __p = ((unsafe {
                                            CCPtr_FactoryClass_::to_pmutFactoryClass(
                                                &raw const (*this).Factory,
                                            )
                                        })
                                            as *mut FactoryClass);
                                        if !__p.is_null() {
                                            ::std::mem::drop(Box::from_raw(__p))
                                        }
                                    };
                                    (*this).Factory = {
                                        let mut __v: CCPtr_FactoryClass_ = std::mem::zeroed();
                                        CCPtr_FactoryClass_::construct_1(
                                            &raw mut __v,
                                            std::ptr::null_mut(),
                                        );
                                        __v
                                    };
                                } else {
                                    (unsafe {
                                        let _techno: *mut TechnoClass = (unsafe {
                                            FactoryClass::Get_Object(
                                                &raw const (*(unsafe {
                                                    CCPtr_FactoryClass_::operator_arrow(
                                                        &raw const (*this).Factory,
                                                    )
                                                })
                                                .cast_const()),
                                            )
                                        });
                                        HouseClass::Production_Begun(
                                            &raw mut (*(*this).House),
                                            _techno,
                                        )
                                    });
                                    (unsafe {
                                        FactoryClass::Start(
                                            &raw mut (*(unsafe {
                                                CCPtr_FactoryClass_::operator_arrow(
                                                    &raw const (*this).Factory,
                                                )
                                            })),
                                        )
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    pub unsafe fn Rotation_AI(this: *mut Self) {
        if ((((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .get_IsTurretEquipped()
            != 0)
            && (((*this).Mission as i32) != (MissionType_MISSION_CONSTRUCTION as i32)))
            && (((*this).Mission as i32) != (MissionType_MISSION_DECONSTRUCTION as i32)))
            && ((!((*(unsafe {
                CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class)
            }))
            .get_IsPowered()
                != 0))
                || ((unsafe {
                    HouseClass::Power_Fraction(&raw const (*((*this).House).cast_const()))
                }) >= (1)))
        {
            if ((unsafe { FacingClass::Is_Rotating(&raw const (*this).PrimaryFacing) }) != 0) {
                if ((unsafe {
                    let _rate: i32 = (*(unsafe {
                        CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class)
                    }))
                    .ROT;
                    FacingClass::Rotation_Adjust(&raw mut (*this).PrimaryFacing, _rate)
                }) != 0)
                {
                    (unsafe { (*this).Mark(MarkType_MARK_CHANGE) });
                }
            }
        }
    }
    pub unsafe fn Charging_AI(this: *mut Self) {
        if ((!(((*(unsafe {
            CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class)
        }))
        .PrimaryWeapon)
            .is_null()))
            && ((*(*(unsafe {
                CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class)
            }))
            .PrimaryWeapon)
                .get_IsElectric()
                != 0))
            && (((*this).BState as i32) != (BStateType_BSTATE_CONSTRUCTION as i32))
        {
            if (unsafe { Target_Legal_141((*this).TarCom) })
                && ((unsafe {
                    HouseClass::Power_Fraction(&raw const (*((*this).House).cast_const()))
                }) >= (1))
            {
                if !((*this).get_IsCharged() != 0) {
                    if ((*this).get_IsCharging() != 0) {
                        (unsafe { (*this).Mark(MarkType_MARK_CHANGE) });
                        if ((unsafe { TechnoClass::Fetch_Stage((this as *mut TechnoClass)) })
                            >= (9))
                        {
                            (*this).set_IsCharged((true as u32));
                            (*this).set_IsCharging((false as u32));
                            (unsafe { TechnoClass::Set_Rate((this as *mut TechnoClass), 0) });
                        }
                    } else if !((*this).Arm != 0) {
                        (*this).set_IsCharged((false as u32));
                        (*this).set_IsCharging((true as u32));
                        (unsafe { TechnoClass::Set_Stage((this as *mut TechnoClass), 0) });
                        (unsafe { TechnoClass::Set_Rate((this as *mut TechnoClass), 3) });
                        (unsafe { Sound_Effect_163((((0) as VocType) as i32), (*this).Coord) });
                    }
                }
            } else {
                if ((*this).get_IsCharging() != 0) || ((*this).get_IsCharged() != 0) {
                    (unsafe { (*this).Mark(MarkType_MARK_CHANGE) });
                    (*this).set_IsCharging((false as u32));
                    (*this).set_IsCharged((false as u32));
                    (unsafe { TechnoClass::Set_Stage((this as *mut TechnoClass), 0) });
                    (unsafe { TechnoClass::Set_Rate((this as *mut TechnoClass), 0) });
                }
            }
        }
    }
    pub unsafe fn Repair_AI(this: *mut Self) {
        if ((((*(*this).House).IQ)
            >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_61)).IQRepairSell))
            && (((*this).Mission as i32) != (MissionType_MISSION_CONSTRUCTION as i32)))
            && (((*this).Mission as i32) != (MissionType_MISSION_DECONSTRUCTION as i32))
        {
            if (unsafe { TechnoClass::Can_Repair((this as *mut TechnoClass)) }) {
                if ((unsafe {
                    HouseClass::Available_Money(&raw const (*((*this).House).cast_const()))
                }) >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_61))
                    .RepairThreshhold))
                {
                    if !((*(*this).House).get_DidRepair() != 0) {
                        if (!((*this).get_IsRepairing() != 0))
                            && (((((*this).get_IsCaptured() != 0)
                                || ((*this).get_IsToRepair() != 0))
                                || ((*(*this).House).get_IsHuman() != 0))
                                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_62))
                                    .Type as i32)
                                    != (GameEnum_GAME_NORMAL as i32)))
                        {
                            (*(*this).House).set_DidRepair((true as u32));
                            (unsafe { (*this).Repair(1) });
                            if !((*(*this).House).get_IsHuman() != 0) {
                                (*(*this).House).RepairTimer = {
                                    let mut __v: CDTimerClass_FrameTimerClass_ = std::mem::zeroed();
                                    CDTimerClass_FrameTimerClass_::construct_1(
                                        &raw mut __v,
                                        ((unsafe {
                                            let _low: i32 = (unsafe {
                                                fixed::operator_mul_16(
                                                    &raw const (*(*this).House).RepairDelay,
                                                    (((15) * (60)) / (4)),
                                                )
                                            });
                                            let _high: i32 = ((unsafe {
                                                fixed::operator_mul_16(
                                                    &raw const (*(*this).House).RepairDelay,
                                                    ((15) * (60)),
                                                )
                                            }) * (2));
                                            Random_Pick_125(_low, _high)
                                        }) as u32),
                                    );
                                    __v
                                };
                            }
                        }
                    }
                } else {
                    if (((((((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_62)).Type
                        as i32)
                        != (GameEnum_GAME_NORMAL as i32))
                        || ((*this).get_IsAllowedToSell() != 0))
                        && ((*this).get_IsTickedOff() != 0))
                        && (((*(*this).House).Control.TechLevel)
                            >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_61))
                                .IQSellBack)))
                        && ((unsafe { Random_Pick_125(0, 50) })
                            < ((*(*this).House).Control.TechLevel)))
                        && (!(unsafe {
                            CCPtr_TriggerClass_::Is_Valid(&raw const (*this).Trigger)
                        })))
                        && (((unsafe {
                            BuildingClass::to_StructType(
                                &raw const (*(this as *const BuildingClass)),
                            )
                        }) as i32)
                            != (StructType_STRUCT_CONST as i32)))
                        && ({
                            let mut __tmp_50: fixed = std::mem::zeroed();
                            (unsafe {
                                (*{
                                    (unsafe { (*this).Health_Ratio(&raw mut __tmp_50) });
                                    &mut __tmp_50
                                }) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_61))
                                    .ConditionRed)
                            })
                        })
                    {
                        (unsafe { (*this).Sell_Back(1) });
                    }
                }
            }
        }
        if ((*this).get_IsRepairing() != 0)
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0))
                % (unsafe {
                    fixed::operator_mul_16(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_61))
                            .RepairRate,
                        ((15) * (60)),
                    )
                }))
                == (0))
        {
            (*this).set_IsWrenchVisible(
                ((((*this).get_IsWrenchVisible() as i32) == (false as i32)) as u32),
            );
            (unsafe { (*this).Mark(MarkType_MARK_CHANGE) });
            let mut cost: i32 = (unsafe {
                TechnoTypeClass::Repair_Cost(
                    &raw const (*((unsafe {
                        CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class)
                    }) as *const TechnoTypeClass)),
                )
            });
            let mut step: i32 = (unsafe {
                TechnoTypeClass::Repair_Step(
                    &raw const (*((unsafe {
                        CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class)
                    }) as *const TechnoTypeClass)),
                )
            });
            if ((unsafe {
                HouseClass::Available_Money(&raw const (*((*this).House).cast_const()))
            }) >= (cost))
            {
                (unsafe { HouseClass::Spend_Money(&raw mut (*(*this).House), (cost as u32)) });
                (*this).Strength = (((*this).Strength as i32) + step) as i16;
                if (((*this).Strength as i32)
                    >= ((*(unsafe {
                        CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class)
                    }))
                    .MaxStrength as i32))
                {
                    (*this).Strength = ((*(unsafe {
                        CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class)
                    }))
                    .MaxStrength as i16);
                    (*this).set_IsRepairing((false as u32));
                }
            } else {
                (*this).set_IsRepairing((false as u32));
            }
        }
    }
    pub unsafe fn Animation_AI(this: *mut Self) {
        let mut stagechange: bool =
            (unsafe { TechnoClass::Graphic_Logic((this as *mut TechnoClass)) });
        let mut toloop: bool = false;
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(this as *const BuildingClass))) })
            as i32)
            == (StructType_STRUCT_SAM as i32))
            && (stagechange)
        {
            (unsafe { (*this).Mark(MarkType_MARK_CHANGE) });
        }
        if (((!((*(unsafe {
            CCPtr_BuildingTypeClass_::operator_arrow(&raw const (*this).Class)
        }))
        .get_IsTurretEquipped()
            != 0))
            && (((unsafe {
                BuildingClass::to_StructType(&raw const (*(this as *const BuildingClass)))
            }) as i32)
                != (StructType_STRUCT_TESLA as i32)))
            || (((*this).Mission as i32) == (MissionType_MISSION_CONSTRUCTION as i32)))
            || (((*this).Mission as i32) == (MissionType_MISSION_DECONSTRUCTION as i32))
        {
            if stagechange {
                let mut ctrl: *const BuildingTypeClass_AnimControlType =
                    (unsafe { BuildingClass::Fetch_Anim_Control((this as *mut BuildingClass)) });
                if ((unsafe { TechnoClass::Fetch_Stage((this as *mut TechnoClass)) })
                    == ((((*ctrl).Start) + ((*ctrl).Count)) - (1)))
                    || ((((!(unsafe { Target_Legal_141((*this).ArchiveTarget) }))
                        && (((unsafe {
                            BuildingClass::to_StructType(
                                &raw const (*(this as *const BuildingClass)),
                            )
                        }) as i32)
                            == (StructType_STRUCT_CONST as i32)))
                        && (((*this).Mission as i32)
                            == (MissionType_MISSION_DECONSTRUCTION as i32)))
                        && ((unsafe { TechnoClass::Fetch_Stage((this as *mut TechnoClass)) })
                            == ((42) - (19))))
                {
                    (*this).set_IsReadyToCommence((true as u32));
                }
                if ((unsafe { TechnoClass::Fetch_Stage((this as *mut TechnoClass)) })
                    >= (((*ctrl).Start) + ((*ctrl).Count)))
                {
                    toloop = true;
                }
                (unsafe { (*this).Mark(MarkType_MARK_CHANGE) });
            } else {
                if (((*this).BState as i32) == (BStateType_BSTATE_NONE as i32))
                    || ((unsafe { TechnoClass::Fetch_Rate((this as *mut TechnoClass)) }) == (0))
                {
                    (*this).set_IsReadyToCommence((true as u32));
                }
            }
        }
        if (unsafe { TechnoClass::Time_To_Redraw((this as *mut TechnoClass)) }) {
            (unsafe { TechnoClass::Clear_Redraw_Flag((this as *mut TechnoClass)) });
            (unsafe { (*this).Mark(MarkType_MARK_CHANGE) });
        }
        if toloop {
            let mut ctrl: *const BuildingTypeClass_AnimControlType =
                (unsafe { BuildingClass::Fetch_Anim_Control((this as *mut BuildingClass)) });
            if (((*this).BState as i32) == (BStateType_BSTATE_CONSTRUCTION as i32))
                || (((*this).BState as i32) == (BStateType_BSTATE_IDLE as i32))
            {
                (unsafe {
                    TechnoClass::Set_Rate(
                        (this as *mut TechnoClass),
                        (unsafe {
                            GameOptionsClass::Normalize_Delay(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Options_94,
                                )),
                                (*ctrl).Rate,
                            )
                        }),
                    )
                });
            } else {
                (unsafe { TechnoClass::Set_Rate((this as *mut TechnoClass), (*ctrl).Rate) });
            }
            (unsafe { TechnoClass::Set_Stage((this as *mut TechnoClass), (*ctrl).Start) });
            (unsafe { (*this).Mark(MarkType_MARK_CHANGE) });
        }
    }
    unsafe fn How_Many_Survivors(&self) -> i32 {
        if (self.get_IsSurvivorless() != 0)
            || (!((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
                .get_IsCrew()
                != 0))
        {
            return (0);
        }
        let mut divisor: i32 = (unsafe {
            TechnoTypeClass::Raw_Cost(
                &raw const (*(unsafe { InfantryTypeClass::As_Reference(InfantryType_INFANTRY_E1) }
                    as *const TechnoTypeClass)),
            )
        });
        if ((divisor) == (0)) {
            return (0);
        }
        if (self.get_IsCaptured() != 0) {
            divisor *= 2;
        }
        let mut count: i32 = ((unsafe {
            let _lvalue: i32 = (unsafe {
                TechnoTypeClass::Raw_Cost(
                    &raw const (*((unsafe {
                        CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                    }) as *const TechnoTypeClass)),
                )
            });
            operator_mul_16(
                _lvalue,
                &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_61)).SurvivorFraction,
            )
        }) / (divisor));
        return (unsafe { Bound_140(count, 1, 5) });
    }
    unsafe fn Get_Image_Data(&self) -> *const c_void {
        if ((self.BState as i32) == (BStateType_BSTATE_CONSTRUCTION as i32)) {
            return (unsafe {
                BuildingTypeClass::Get_Buildup_Data(
                    &raw const (*(unsafe {
                        CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class)
                    })
                    .cast_const()),
                )
            });
        }
        return (unsafe {
            TechnoClass::Get_Image_Data(
                ((self as *const BuildingClass) as *const TechnoClass).cast_const(),
            )
        });
    }
    unsafe fn Value(&self) -> i32 {
        if ((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
            .get_IsFake()
            != 0)
        {
            'switch: {
                match {
                    ((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
                        .Type as i32)
                } {
                    __v if __v == (StructType_STRUCT_FAKEWEAP as i32) => {
                        return (((*(unsafe {
                            BuildingTypeClass::As_Reference(StructType_STRUCT_WEAP)
                        }))
                        .Reward)
                            + ((*(unsafe {
                                BuildingTypeClass::As_Reference(StructType_STRUCT_WEAP)
                            }))
                            .Risk));
                    }
                    __v if __v == (StructType_STRUCT_FAKECONST as i32) => {
                        return (((*(unsafe {
                            BuildingTypeClass::As_Reference(StructType_STRUCT_CONST)
                        }))
                        .Reward)
                            + ((*(unsafe {
                                BuildingTypeClass::As_Reference(StructType_STRUCT_CONST)
                            }))
                            .Risk));
                    }
                    __v if __v == (StructType_STRUCT_FAKE_YARD as i32) => {
                        return (((*(unsafe {
                            BuildingTypeClass::As_Reference(StructType_STRUCT_SHIP_YARD)
                        }))
                        .Reward)
                            + ((*(unsafe {
                                BuildingTypeClass::As_Reference(StructType_STRUCT_SHIP_YARD)
                            }))
                            .Risk));
                    }
                    __v if __v == (StructType_STRUCT_FAKE_PEN as i32) => {
                        return (((*(unsafe {
                            BuildingTypeClass::As_Reference(StructType_STRUCT_SUB_PEN)
                        }))
                        .Reward)
                            + ((*(unsafe {
                                BuildingTypeClass::As_Reference(StructType_STRUCT_SUB_PEN)
                            }))
                            .Risk));
                    }
                    __v if __v == (StructType_STRUCT_FAKE_RADAR as i32) => {
                        return (((*(unsafe {
                            BuildingTypeClass::As_Reference(StructType_STRUCT_RADAR)
                        }))
                        .Reward)
                            + ((*(unsafe {
                                BuildingTypeClass::As_Reference(StructType_STRUCT_RADAR)
                            }))
                            .Risk));
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
        }
        return (unsafe {
            TechnoClass::Value(((self as *const BuildingClass) as *const TechnoClass).cast_const())
        });
    }
    pub unsafe fn Remove_Gap_Effect(this: *mut Self) {
        (unsafe {
            let _cell: i16 =
                (unsafe { Coord_Cell_53((unsafe { (*(this).cast_const()).Center_Coord() })) });
            let _house: *mut HouseClass = (*this).House;
            MapClass::UnJam_From(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                _cell,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_61)).GapShroudRadius,
                _house,
            )
        });
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_62)).Type as i32)
            != (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            if (!((*(*this).House).get_IsPlayerControl() != 0))
                && ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_58)))
                    .get_IsGPSActive()
                    != 0)
            {
                (unsafe {
                    MapClass::Sight_From(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_56)),
                        (unsafe {
                            Coord_Cell_53((unsafe { (*(this).cast_const()).Center_Coord() }))
                        }),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_61)).GapShroudRadius,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_58)),
                    )
                });
            }
        } else {
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (unsafe {
                        SessionClass_PlayerList::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_62))
                                .Players,
                        )
                    }))
                {
                    'for_body: {
                        let mut player_house: *mut HouseClass = (unsafe {
                            HouseClass::As_Pointer_34(
                                (*(unsafe {
                                    SessionClass_PlayerList::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_62,
                                        ))
                                        .Players,
                                        i,
                                    )
                                }))
                                .Player
                                .ID,
                            )
                        });
                        if ((*player_house).get_IsGPSActive() != 0)
                            && ((player_house) != ((*this).House))
                        {
                            (unsafe {
                                MapClass::Sight_From(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_56,
                                    )),
                                    (unsafe {
                                        Coord_Cell_53(
                                            (unsafe { (*(this).cast_const()).Center_Coord() }),
                                        )
                                    }),
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_61))
                                        .GapShroudRadius,
                                    player_house,
                                )
                            });
                        }
                    }
                    i.postfix_inc();
                }
            }
        }
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_BuildingClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                    )
                }))
            {
                'for_body: {
                    let mut obj: *mut BuildingClass = (*(unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_66)),
                            index,
                        )
                    }));
                    if ((((!(obj).is_null()) && (!((*obj).get_IsInLimbo() != 0)))
                        && (((*obj).House) == ((*this).House)))
                        && (((unsafe {
                            BuildingClass::to_StructType(
                                &raw const (*(obj as *const BuildingClass)),
                            )
                        }) as i32)
                            == (StructType_STRUCT_GAP as i32)))
                        && ((obj) != (this))
                    {
                        (*obj).set_IsJamming((false as u32));
                        (*obj).Arm = 0_u8;
                    }
                }
                index.postfix_inc();
            }
        }
    }
    unsafe fn Overlap_List(&self, redraw: bool) -> *const i16 {
        if (((unsafe { self.Spied_By() })
            & (((1)
                << ((*(unsafe {
                    CCPtr_HouseTypeClass_::operator_arrow(
                        &raw const (*(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut PlayerPtr_58,
                        )))
                        .Class,
                    )
                }))
                .House as i32)) as u32))
            != (0_u32))
            && (unsafe {
                TechnoClass::Is_Selected_By_Player(
                    ((self as *const BuildingClass) as *const TechnoClass),
                )
            })
        {
            if (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_BARRACKS as i32))
                || (((unsafe {
                    BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
                }) as i32)
                    == (StructType_STRUCT_TENT as i32))
            {
                return (*_list_146_get_mut()).as_ptr();
            } else if (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_REFINERY as i32))
            {
                return (*_list_147_get_mut()).as_ptr();
            }
        }
        return (unsafe {
            TechnoClass::Overlap_List(
                ((self as *const BuildingClass) as *const TechnoClass).cast_const(),
                redraw,
            )
        });
    }
    unsafe fn Spied_By(&self) -> u32 {
        let mut spiedby: u32 = (unsafe {
            TechnoClass::Spied_By(
                ((self as *const BuildingClass) as *const TechnoClass).cast_const(),
            )
        });
        if ((*(unsafe { CCPtr_BuildingTypeClass_::operator_arrow(&raw const self.Class) }))
            .Capacity
            != 0)
        {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_66,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let building: *mut BuildingClass = (*(unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_66,
                                )),
                                index,
                            )
                        }));
                        if (((*building).House) == (self.House))
                            && ((*(unsafe {
                                CCPtr_BuildingTypeClass_::operator_arrow(
                                    &raw const (*building).Class,
                                )
                            }))
                            .Capacity
                                != 0)
                        {
                            spiedby |= (*building).SpiedBy;
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        return spiedby;
    }
    unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return (&(*(unsafe { CCPtr_BuildingTypeClass_::operator_deref(&raw const self.Class) }))
            as *const BuildingTypeClass) as *const ObjectTypeClass;
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _list_146_SyncCell<T>(T);
impl<T> std::ops::Deref for _list_146_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for _list_146_SyncCell<T> {}
unsafe impl<T> Send for _list_146_SyncCell<T> {}

unsafe fn __static_init__list_146() -> _list_146_SyncCell<[i16; 5]> {
    _list_146_SyncCell(unsafe {
        [
            (-1_i32 as i16),
            2_i16,
            (((((1) << (6)) * (1)) - (1)) as i16),
            (((((1) << (6)) * (1)) + (2)) as i16),
            32767_i16,
        ]
    })
}

/// The static, initialised exactly once.
pub static _list_146: std::sync::OnceLock<_list_146_SyncCell<[i16; 5]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _list_146_get() -> &'static [i16; 5] {
    &_list_146
        .get_or_init(|| unsafe { __static_init__list_146() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _list_146_get_mut() -> &'static mut [i16; 5] {
    let cell = _list_146.get_or_init(|| unsafe { __static_init__list_146() });
    &mut (*(cell as *const _list_146_SyncCell<[i16; 5]> as *mut _list_146_SyncCell<[i16; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _list_147_SyncCell<T>(T);
impl<T> std::ops::Deref for _list_147_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for _list_147_SyncCell<T> {}
unsafe impl<T> Send for _list_147_SyncCell<T> {}

unsafe fn __static_init__list_147() -> _list_147_SyncCell<[i16; 6]> {
    _list_147_SyncCell(unsafe {
        [
            0_i16,
            2_i16,
            (((((1) << (6)) * (2)) + (0)) as i16),
            (((((1) << (6)) * (2)) + (1)) as i16),
            (((((1) << (6)) * (2)) + (2)) as i16),
            32767_i16,
        ]
    })
}

/// The static, initialised exactly once.
pub static _list_147: std::sync::OnceLock<_list_147_SyncCell<[i16; 6]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _list_147_get() -> &'static [i16; 6] {
    &_list_147
        .get_or_init(|| unsafe { __static_init__list_147() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _list_147_get_mut() -> &'static mut [i16; 6] {
    let cell = _list_147.get_or_init(|| unsafe { __static_init__list_147() });
    &mut (*(cell as *const _list_147_SyncCell<[i16; 6]> as *mut _list_147_SyncCell<[i16; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INITIAL_10_170_SyncCell<T>(T);
impl<T> std::ops::Deref for INITIAL_10_170_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for INITIAL_10_170_SyncCell<T> {}
unsafe impl<T> Send for INITIAL_10_170_SyncCell<T> {}

unsafe fn __static_init_INITIAL_10_170() -> INITIAL_10_170_SyncCell<i32> {
    INITIAL_10_170_SyncCell(unsafe { 0 })
}

/// The static, initialised exactly once.
pub static INITIAL_10_170: std::sync::OnceLock<INITIAL_10_170_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_10_170_get() -> &'static i32 {
    &INITIAL_10_170
        .get_or_init(|| unsafe { __static_init_INITIAL_10_170() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_10_170_get_mut() -> &'static mut i32 {
    let cell = INITIAL_10_170.get_or_init(|| unsafe { __static_init_INITIAL_10_170() });
    &mut (*(cell as *const INITIAL_10_170_SyncCell<i32> as *mut INITIAL_10_170_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CLEAR_BIB_10_171_SyncCell<T>(T);
impl<T> std::ops::Deref for CLEAR_BIB_10_171_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for CLEAR_BIB_10_171_SyncCell<T> {}
unsafe impl<T> Send for CLEAR_BIB_10_171_SyncCell<T> {}

unsafe fn __static_init_CLEAR_BIB_10_171() -> CLEAR_BIB_10_171_SyncCell<i32> {
    CLEAR_BIB_10_171_SyncCell(unsafe { 1 })
}

/// The static, initialised exactly once.
pub static CLEAR_BIB_10_171: std::sync::OnceLock<CLEAR_BIB_10_171_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CLEAR_BIB_10_171_get() -> &'static i32 {
    &CLEAR_BIB_10_171
        .get_or_init(|| unsafe { __static_init_CLEAR_BIB_10_171() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CLEAR_BIB_10_171_get_mut() -> &'static mut i32 {
    let cell = CLEAR_BIB_10_171.get_or_init(|| unsafe { __static_init_CLEAR_BIB_10_171() });
    &mut (*(cell as *const CLEAR_BIB_10_171_SyncCell<i32> as *mut CLEAR_BIB_10_171_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OPEN_10_172_SyncCell<T>(T);
impl<T> std::ops::Deref for OPEN_10_172_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for OPEN_10_172_SyncCell<T> {}
unsafe impl<T> Send for OPEN_10_172_SyncCell<T> {}

unsafe fn __static_init_OPEN_10_172() -> OPEN_10_172_SyncCell<i32> {
    OPEN_10_172_SyncCell(unsafe { 2 })
}

/// The static, initialised exactly once.
pub static OPEN_10_172: std::sync::OnceLock<OPEN_10_172_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OPEN_10_172_get() -> &'static i32 {
    &OPEN_10_172
        .get_or_init(|| unsafe { __static_init_OPEN_10_172() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OPEN_10_172_get_mut() -> &'static mut i32 {
    let cell = OPEN_10_172.get_or_init(|| unsafe { __static_init_OPEN_10_172() });
    &mut (*(cell as *const OPEN_10_172_SyncCell<i32> as *mut OPEN_10_172_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LEAVE_10_173_SyncCell<T>(T);
impl<T> std::ops::Deref for LEAVE_10_173_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for LEAVE_10_173_SyncCell<T> {}
unsafe impl<T> Send for LEAVE_10_173_SyncCell<T> {}

unsafe fn __static_init_LEAVE_10_173() -> LEAVE_10_173_SyncCell<i32> {
    LEAVE_10_173_SyncCell(unsafe { 3 })
}

/// The static, initialised exactly once.
pub static LEAVE_10_173: std::sync::OnceLock<LEAVE_10_173_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LEAVE_10_173_get() -> &'static i32 {
    &LEAVE_10_173
        .get_or_init(|| unsafe { __static_init_LEAVE_10_173() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LEAVE_10_173_get_mut() -> &'static mut i32 {
    let cell = LEAVE_10_173.get_or_init(|| unsafe { __static_init_LEAVE_10_173() });
    &mut (*(cell as *const LEAVE_10_173_SyncCell<i32> as *mut LEAVE_10_173_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CLOSE_10_174_SyncCell<T>(T);
impl<T> std::ops::Deref for CLOSE_10_174_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for CLOSE_10_174_SyncCell<T> {}
unsafe impl<T> Send for CLOSE_10_174_SyncCell<T> {}

unsafe fn __static_init_CLOSE_10_174() -> CLOSE_10_174_SyncCell<i32> {
    CLOSE_10_174_SyncCell(unsafe { 4 })
}

/// The static, initialised exactly once.
pub static CLOSE_10_174: std::sync::OnceLock<CLOSE_10_174_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CLOSE_10_174_get() -> &'static i32 {
    &CLOSE_10_174
        .get_or_init(|| unsafe { __static_init_CLOSE_10_174() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CLOSE_10_174_get_mut() -> &'static mut i32 {
    let cell = CLOSE_10_174.get_or_init(|| unsafe { __static_init_CLOSE_10_174() });
    &mut (*(cell as *const CLOSE_10_174_SyncCell<i32> as *mut CLOSE_10_174_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DOOR_STAGES_11_175_SyncCell<T>(T);
impl<T> std::ops::Deref for DOOR_STAGES_11_175_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for DOOR_STAGES_11_175_SyncCell<T> {}
unsafe impl<T> Send for DOOR_STAGES_11_175_SyncCell<T> {}

unsafe fn __static_init_DOOR_STAGES_11_175() -> DOOR_STAGES_11_175_SyncCell<i32> {
    DOOR_STAGES_11_175_SyncCell(unsafe { 5 })
}

/// The static, initialised exactly once.
pub static DOOR_STAGES_11_175: std::sync::OnceLock<DOOR_STAGES_11_175_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DOOR_STAGES_11_175_get() -> &'static i32 {
    &DOOR_STAGES_11_175
        .get_or_init(|| unsafe { __static_init_DOOR_STAGES_11_175() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DOOR_STAGES_11_175_get_mut() -> &'static mut i32 {
    let cell = DOOR_STAGES_11_175.get_or_init(|| unsafe { __static_init_DOOR_STAGES_11_175() });
    &mut (*(cell as *const DOOR_STAGES_11_175_SyncCell<i32>
        as *mut DOOR_STAGES_11_175_SyncCell<i32>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DOOR_RATE_11_176_SyncCell<T>(T);
impl<T> std::ops::Deref for DOOR_RATE_11_176_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for DOOR_RATE_11_176_SyncCell<T> {}
unsafe impl<T> Send for DOOR_RATE_11_176_SyncCell<T> {}

unsafe fn __static_init_DOOR_RATE_11_176() -> DOOR_RATE_11_176_SyncCell<i32> {
    DOOR_RATE_11_176_SyncCell(unsafe { 8 })
}

/// The static, initialised exactly once.
pub static DOOR_RATE_11_176: std::sync::OnceLock<DOOR_RATE_11_176_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DOOR_RATE_11_176_get() -> &'static i32 {
    &DOOR_RATE_11_176
        .get_or_init(|| unsafe { __static_init_DOOR_RATE_11_176() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DOOR_RATE_11_176_get_mut() -> &'static mut i32 {
    let cell = DOOR_RATE_11_176.get_or_init(|| unsafe { __static_init_DOOR_RATE_11_176() });
    &mut (*(cell as *const DOOR_RATE_11_176_SyncCell<i32> as *mut DOOR_RATE_11_176_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INITIAL_5_177_SyncCell<T>(T);
impl<T> std::ops::Deref for INITIAL_5_177_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for INITIAL_5_177_SyncCell<T> {}
unsafe impl<T> Send for INITIAL_5_177_SyncCell<T> {}

unsafe fn __static_init_INITIAL_5_177() -> INITIAL_5_177_SyncCell<i32> {
    INITIAL_5_177_SyncCell(unsafe { 0 })
}

/// The static, initialised exactly once.
pub static INITIAL_5_177: std::sync::OnceLock<INITIAL_5_177_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_5_177_get() -> &'static i32 {
    &INITIAL_5_177
        .get_or_init(|| unsafe { __static_init_INITIAL_5_177() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_5_177_get_mut() -> &'static mut i32 {
    let cell = INITIAL_5_177.get_or_init(|| unsafe { __static_init_INITIAL_5_177() });
    &mut (*(cell as *const INITIAL_5_177_SyncCell<i32> as *mut INITIAL_5_177_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DURING_5_178_SyncCell<T>(T);
impl<T> std::ops::Deref for DURING_5_178_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for DURING_5_178_SyncCell<T> {}
unsafe impl<T> Send for DURING_5_178_SyncCell<T> {}

unsafe fn __static_init_DURING_5_178() -> DURING_5_178_SyncCell<i32> {
    DURING_5_178_SyncCell(unsafe { 1 })
}

/// The static, initialised exactly once.
pub static DURING_5_178: std::sync::OnceLock<DURING_5_178_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DURING_5_178_get() -> &'static i32 {
    &DURING_5_178
        .get_or_init(|| unsafe { __static_init_DURING_5_178() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DURING_5_178_get_mut() -> &'static mut i32 {
    let cell = DURING_5_178.get_or_init(|| unsafe { __static_init_DURING_5_178() });
    &mut (*(cell as *const DURING_5_178_SyncCell<i32> as *mut DURING_5_178_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INITIAL_6_179_SyncCell<T>(T);
impl<T> std::ops::Deref for INITIAL_6_179_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for INITIAL_6_179_SyncCell<T> {}
unsafe impl<T> Send for INITIAL_6_179_SyncCell<T> {}

unsafe fn __static_init_INITIAL_6_179() -> INITIAL_6_179_SyncCell<i32> {
    INITIAL_6_179_SyncCell(unsafe { 0 })
}

/// The static, initialised exactly once.
pub static INITIAL_6_179: std::sync::OnceLock<INITIAL_6_179_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_6_179_get() -> &'static i32 {
    &INITIAL_6_179
        .get_or_init(|| unsafe { __static_init_INITIAL_6_179() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_6_179_get_mut() -> &'static mut i32 {
    let cell = INITIAL_6_179.get_or_init(|| unsafe { __static_init_INITIAL_6_179() });
    &mut (*(cell as *const INITIAL_6_179_SyncCell<i32> as *mut INITIAL_6_179_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IDLE_6_180_SyncCell<T>(T);
impl<T> std::ops::Deref for IDLE_6_180_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for IDLE_6_180_SyncCell<T> {}
unsafe impl<T> Send for IDLE_6_180_SyncCell<T> {}

unsafe fn __static_init_IDLE_6_180() -> IDLE_6_180_SyncCell<i32> {
    IDLE_6_180_SyncCell(unsafe { 1 })
}

/// The static, initialised exactly once.
pub static IDLE_6_180: std::sync::OnceLock<IDLE_6_180_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IDLE_6_180_get() -> &'static i32 {
    &IDLE_6_180
        .get_or_init(|| unsafe { __static_init_IDLE_6_180() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IDLE_6_180_get_mut() -> &'static mut i32 {
    let cell = IDLE_6_180.get_or_init(|| unsafe { __static_init_IDLE_6_180() });
    &mut (*(cell as *const IDLE_6_180_SyncCell<i32> as *mut IDLE_6_180_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DURING_6_181_SyncCell<T>(T);
impl<T> std::ops::Deref for DURING_6_181_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for DURING_6_181_SyncCell<T> {}
unsafe impl<T> Send for DURING_6_181_SyncCell<T> {}

unsafe fn __static_init_DURING_6_181() -> DURING_6_181_SyncCell<i32> {
    DURING_6_181_SyncCell(unsafe { 2 })
}

/// The static, initialised exactly once.
pub static DURING_6_181: std::sync::OnceLock<DURING_6_181_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DURING_6_181_get() -> &'static i32 {
    &DURING_6_181
        .get_or_init(|| unsafe { __static_init_DURING_6_181() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DURING_6_181_get_mut() -> &'static mut i32 {
    let cell = DURING_6_181.get_or_init(|| unsafe { __static_init_DURING_6_181() });
    &mut (*(cell as *const DURING_6_181_SyncCell<i32> as *mut DURING_6_181_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INITIAL_7_182_SyncCell<T>(T);
impl<T> std::ops::Deref for INITIAL_7_182_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for INITIAL_7_182_SyncCell<T> {}
unsafe impl<T> Send for INITIAL_7_182_SyncCell<T> {}

unsafe fn __static_init_INITIAL_7_182() -> INITIAL_7_182_SyncCell<i32> {
    INITIAL_7_182_SyncCell(unsafe { 0 })
}

/// The static, initialised exactly once.
pub static INITIAL_7_182: std::sync::OnceLock<INITIAL_7_182_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_7_182_get() -> &'static i32 {
    &INITIAL_7_182
        .get_or_init(|| unsafe { __static_init_INITIAL_7_182() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_7_182_get_mut() -> &'static mut i32 {
    let cell = INITIAL_7_182.get_or_init(|| unsafe { __static_init_INITIAL_7_182() });
    &mut (*(cell as *const INITIAL_7_182_SyncCell<i32> as *mut INITIAL_7_182_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DURING_7_183_SyncCell<T>(T);
impl<T> std::ops::Deref for DURING_7_183_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for DURING_7_183_SyncCell<T> {}
unsafe impl<T> Send for DURING_7_183_SyncCell<T> {}

unsafe fn __static_init_DURING_7_183() -> DURING_7_183_SyncCell<i32> {
    DURING_7_183_SyncCell(unsafe { 1 })
}

/// The static, initialised exactly once.
pub static DURING_7_183: std::sync::OnceLock<DURING_7_183_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DURING_7_183_get() -> &'static i32 {
    &DURING_7_183
        .get_or_init(|| unsafe { __static_init_DURING_7_183() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DURING_7_183_get_mut() -> &'static mut i32 {
    let cell = DURING_7_183.get_or_init(|| unsafe { __static_init_DURING_7_183() });
    &mut (*(cell as *const DURING_7_183_SyncCell<i32> as *mut DURING_7_183_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INITIAL_4_186_SyncCell<T>(T);
impl<T> std::ops::Deref for INITIAL_4_186_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for INITIAL_4_186_SyncCell<T> {}
unsafe impl<T> Send for INITIAL_4_186_SyncCell<T> {}

unsafe fn __static_init_INITIAL_4_186() -> INITIAL_4_186_SyncCell<i32> {
    INITIAL_4_186_SyncCell(unsafe { 0 })
}

/// The static, initialised exactly once.
pub static INITIAL_4_186: std::sync::OnceLock<INITIAL_4_186_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_4_186_get() -> &'static i32 {
    &INITIAL_4_186
        .get_or_init(|| unsafe { __static_init_INITIAL_4_186() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_4_186_get_mut() -> &'static mut i32 {
    let cell = INITIAL_4_186.get_or_init(|| unsafe { __static_init_INITIAL_4_186() });
    &mut (*(cell as *const INITIAL_4_186_SyncCell<i32> as *mut INITIAL_4_186_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WAIT_FOR_DOCK_4_187_SyncCell<T>(T);
impl<T> std::ops::Deref for WAIT_FOR_DOCK_4_187_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for WAIT_FOR_DOCK_4_187_SyncCell<T> {}
unsafe impl<T> Send for WAIT_FOR_DOCK_4_187_SyncCell<T> {}

unsafe fn __static_init_WAIT_FOR_DOCK_4_187() -> WAIT_FOR_DOCK_4_187_SyncCell<i32> {
    WAIT_FOR_DOCK_4_187_SyncCell(unsafe { 1 })
}

/// The static, initialised exactly once.
pub static WAIT_FOR_DOCK_4_187: std::sync::OnceLock<WAIT_FOR_DOCK_4_187_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WAIT_FOR_DOCK_4_187_get() -> &'static i32 {
    &WAIT_FOR_DOCK_4_187
        .get_or_init(|| unsafe { __static_init_WAIT_FOR_DOCK_4_187() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WAIT_FOR_DOCK_4_187_get_mut() -> &'static mut i32 {
    let cell = WAIT_FOR_DOCK_4_187.get_or_init(|| unsafe { __static_init_WAIT_FOR_DOCK_4_187() });
    &mut (*(cell as *const WAIT_FOR_DOCK_4_187_SyncCell<i32>
        as *mut WAIT_FOR_DOCK_4_187_SyncCell<i32>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MIDDLE_4_188_SyncCell<T>(T);
impl<T> std::ops::Deref for MIDDLE_4_188_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for MIDDLE_4_188_SyncCell<T> {}
unsafe impl<T> Send for MIDDLE_4_188_SyncCell<T> {}

unsafe fn __static_init_MIDDLE_4_188() -> MIDDLE_4_188_SyncCell<i32> {
    MIDDLE_4_188_SyncCell(unsafe { 2 })
}

/// The static, initialised exactly once.
pub static MIDDLE_4_188: std::sync::OnceLock<MIDDLE_4_188_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MIDDLE_4_188_get() -> &'static i32 {
    &MIDDLE_4_188
        .get_or_init(|| unsafe { __static_init_MIDDLE_4_188() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MIDDLE_4_188_get_mut() -> &'static mut i32 {
    let cell = MIDDLE_4_188.get_or_init(|| unsafe { __static_init_MIDDLE_4_188() });
    &mut (*(cell as *const MIDDLE_4_188_SyncCell<i32> as *mut MIDDLE_4_188_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WAIT_FOR_UNDOCK_4_189_SyncCell<T>(T);
impl<T> std::ops::Deref for WAIT_FOR_UNDOCK_4_189_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for WAIT_FOR_UNDOCK_4_189_SyncCell<T> {}
unsafe impl<T> Send for WAIT_FOR_UNDOCK_4_189_SyncCell<T> {}

unsafe fn __static_init_WAIT_FOR_UNDOCK_4_189() -> WAIT_FOR_UNDOCK_4_189_SyncCell<i32> {
    WAIT_FOR_UNDOCK_4_189_SyncCell(unsafe { 3 })
}

/// The static, initialised exactly once.
pub static WAIT_FOR_UNDOCK_4_189: std::sync::OnceLock<WAIT_FOR_UNDOCK_4_189_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WAIT_FOR_UNDOCK_4_189_get() -> &'static i32 {
    &WAIT_FOR_UNDOCK_4_189
        .get_or_init(|| unsafe { __static_init_WAIT_FOR_UNDOCK_4_189() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WAIT_FOR_UNDOCK_4_189_get_mut() -> &'static mut i32 {
    let cell =
        WAIT_FOR_UNDOCK_4_189.get_or_init(|| unsafe { __static_init_WAIT_FOR_UNDOCK_4_189() });
    &mut (*(cell as *const WAIT_FOR_UNDOCK_4_189_SyncCell<i32>
        as *mut WAIT_FOR_UNDOCK_4_189_SyncCell<i32>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INITIAL_ENTRY_1_190_SyncCell<T>(T);
impl<T> std::ops::Deref for INITIAL_ENTRY_1_190_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for INITIAL_ENTRY_1_190_SyncCell<T> {}
unsafe impl<T> Send for INITIAL_ENTRY_1_190_SyncCell<T> {}

unsafe fn __static_init_INITIAL_ENTRY_1_190() -> INITIAL_ENTRY_1_190_SyncCell<i32> {
    INITIAL_ENTRY_1_190_SyncCell(unsafe { 0 })
}

/// The static, initialised exactly once.
pub static INITIAL_ENTRY_1_190: std::sync::OnceLock<INITIAL_ENTRY_1_190_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_ENTRY_1_190_get() -> &'static i32 {
    &INITIAL_ENTRY_1_190
        .get_or_init(|| unsafe { __static_init_INITIAL_ENTRY_1_190() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_ENTRY_1_190_get_mut() -> &'static mut i32 {
    let cell = INITIAL_ENTRY_1_190.get_or_init(|| unsafe { __static_init_INITIAL_ENTRY_1_190() });
    &mut (*(cell as *const INITIAL_ENTRY_1_190_SyncCell<i32>
        as *mut INITIAL_ENTRY_1_190_SyncCell<i32>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IDLE_1_191_SyncCell<T>(T);
impl<T> std::ops::Deref for IDLE_1_191_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for IDLE_1_191_SyncCell<T> {}
unsafe impl<T> Send for IDLE_1_191_SyncCell<T> {}

unsafe fn __static_init_IDLE_1_191() -> IDLE_1_191_SyncCell<i32> {
    IDLE_1_191_SyncCell(unsafe { 1 })
}

/// The static, initialised exactly once.
pub static IDLE_1_191: std::sync::OnceLock<IDLE_1_191_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IDLE_1_191_get() -> &'static i32 {
    &IDLE_1_191
        .get_or_init(|| unsafe { __static_init_IDLE_1_191() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IDLE_1_191_get_mut() -> &'static mut i32 {
    let cell = IDLE_1_191.get_or_init(|| unsafe { __static_init_IDLE_1_191() });
    &mut (*(cell as *const IDLE_1_191_SyncCell<i32> as *mut IDLE_1_191_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INITIAL_2_192_SyncCell<T>(T);
impl<T> std::ops::Deref for INITIAL_2_192_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for INITIAL_2_192_SyncCell<T> {}
unsafe impl<T> Send for INITIAL_2_192_SyncCell<T> {}

unsafe fn __static_init_INITIAL_2_192() -> INITIAL_2_192_SyncCell<i32> {
    INITIAL_2_192_SyncCell(unsafe { 0 })
}

/// The static, initialised exactly once.
pub static INITIAL_2_192: std::sync::OnceLock<INITIAL_2_192_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_2_192_get() -> &'static i32 {
    &INITIAL_2_192
        .get_or_init(|| unsafe { __static_init_INITIAL_2_192() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_2_192_get_mut() -> &'static mut i32 {
    let cell = INITIAL_2_192.get_or_init(|| unsafe { __static_init_INITIAL_2_192() });
    &mut (*(cell as *const INITIAL_2_192_SyncCell<i32> as *mut INITIAL_2_192_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DURING_2_193_SyncCell<T>(T);
impl<T> std::ops::Deref for DURING_2_193_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for DURING_2_193_SyncCell<T> {}
unsafe impl<T> Send for DURING_2_193_SyncCell<T> {}

unsafe fn __static_init_DURING_2_193() -> DURING_2_193_SyncCell<i32> {
    DURING_2_193_SyncCell(unsafe { 1 })
}

/// The static, initialised exactly once.
pub static DURING_2_193: std::sync::OnceLock<DURING_2_193_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DURING_2_193_get() -> &'static i32 {
    &DURING_2_193
        .get_or_init(|| unsafe { __static_init_DURING_2_193() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DURING_2_193_get_mut() -> &'static mut i32 {
    let cell = DURING_2_193.get_or_init(|| unsafe { __static_init_DURING_2_193() });
    &mut (*(cell as *const DURING_2_193_SyncCell<i32> as *mut DURING_2_193_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INITIAL_3_194_SyncCell<T>(T);
impl<T> std::ops::Deref for INITIAL_3_194_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for INITIAL_3_194_SyncCell<T> {}
unsafe impl<T> Send for INITIAL_3_194_SyncCell<T> {}

unsafe fn __static_init_INITIAL_3_194() -> INITIAL_3_194_SyncCell<i32> {
    INITIAL_3_194_SyncCell(unsafe { 0 })
}

/// The static, initialised exactly once.
pub static INITIAL_3_194: std::sync::OnceLock<INITIAL_3_194_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_3_194_get() -> &'static i32 {
    &INITIAL_3_194
        .get_or_init(|| unsafe { __static_init_INITIAL_3_194() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_3_194_get_mut() -> &'static mut i32 {
    let cell = INITIAL_3_194.get_or_init(|| unsafe { __static_init_INITIAL_3_194() });
    &mut (*(cell as *const INITIAL_3_194_SyncCell<i32> as *mut INITIAL_3_194_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HOLDING_3_195_SyncCell<T>(T);
impl<T> std::ops::Deref for HOLDING_3_195_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for HOLDING_3_195_SyncCell<T> {}
unsafe impl<T> Send for HOLDING_3_195_SyncCell<T> {}

unsafe fn __static_init_HOLDING_3_195() -> HOLDING_3_195_SyncCell<i32> {
    HOLDING_3_195_SyncCell(unsafe { 1 })
}

/// The static, initialised exactly once.
pub static HOLDING_3_195: std::sync::OnceLock<HOLDING_3_195_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HOLDING_3_195_get() -> &'static i32 {
    &HOLDING_3_195
        .get_or_init(|| unsafe { __static_init_HOLDING_3_195() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HOLDING_3_195_get_mut() -> &'static mut i32 {
    let cell = HOLDING_3_195.get_or_init(|| unsafe { __static_init_HOLDING_3_195() });
    &mut (*(cell as *const HOLDING_3_195_SyncCell<i32> as *mut HOLDING_3_195_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DURING_3_196_SyncCell<T>(T);
impl<T> std::ops::Deref for DURING_3_196_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for DURING_3_196_SyncCell<T> {}
unsafe impl<T> Send for DURING_3_196_SyncCell<T> {}

unsafe fn __static_init_DURING_3_196() -> DURING_3_196_SyncCell<i32> {
    DURING_3_196_SyncCell(unsafe { 2 })
}

/// The static, initialised exactly once.
pub static DURING_3_196: std::sync::OnceLock<DURING_3_196_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DURING_3_196_get() -> &'static i32 {
    &DURING_3_196
        .get_or_init(|| unsafe { __static_init_DURING_3_196() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DURING_3_196_get_mut() -> &'static mut i32 {
    let cell = DURING_3_196.get_or_init(|| unsafe { __static_init_DURING_3_196() });
    &mut (*(cell as *const DURING_3_196_SyncCell<i32> as *mut DURING_3_196_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DOOR_OPENING_8_199_SyncCell<T>(T);
impl<T> std::ops::Deref for DOOR_OPENING_8_199_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for DOOR_OPENING_8_199_SyncCell<T> {}
unsafe impl<T> Send for DOOR_OPENING_8_199_SyncCell<T> {}

unsafe fn __static_init_DOOR_OPENING_8_199() -> DOOR_OPENING_8_199_SyncCell<i32> {
    DOOR_OPENING_8_199_SyncCell(unsafe { 0 })
}

/// The static, initialised exactly once.
pub static DOOR_OPENING_8_199: std::sync::OnceLock<DOOR_OPENING_8_199_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DOOR_OPENING_8_199_get() -> &'static i32 {
    &DOOR_OPENING_8_199
        .get_or_init(|| unsafe { __static_init_DOOR_OPENING_8_199() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DOOR_OPENING_8_199_get_mut() -> &'static mut i32 {
    let cell = DOOR_OPENING_8_199.get_or_init(|| unsafe { __static_init_DOOR_OPENING_8_199() });
    &mut (*(cell as *const DOOR_OPENING_8_199_SyncCell<i32>
        as *mut DOOR_OPENING_8_199_SyncCell<i32>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LAUNCH_UP_8_200_SyncCell<T>(T);
impl<T> std::ops::Deref for LAUNCH_UP_8_200_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for LAUNCH_UP_8_200_SyncCell<T> {}
unsafe impl<T> Send for LAUNCH_UP_8_200_SyncCell<T> {}

unsafe fn __static_init_LAUNCH_UP_8_200() -> LAUNCH_UP_8_200_SyncCell<i32> {
    LAUNCH_UP_8_200_SyncCell(unsafe { 1 })
}

/// The static, initialised exactly once.
pub static LAUNCH_UP_8_200: std::sync::OnceLock<LAUNCH_UP_8_200_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LAUNCH_UP_8_200_get() -> &'static i32 {
    &LAUNCH_UP_8_200
        .get_or_init(|| unsafe { __static_init_LAUNCH_UP_8_200() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LAUNCH_UP_8_200_get_mut() -> &'static mut i32 {
    let cell = LAUNCH_UP_8_200.get_or_init(|| unsafe { __static_init_LAUNCH_UP_8_200() });
    &mut (*(cell as *const LAUNCH_UP_8_200_SyncCell<i32> as *mut LAUNCH_UP_8_200_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SATELLITE_DEPLOY_8_201_SyncCell<T>(T);
impl<T> std::ops::Deref for SATELLITE_DEPLOY_8_201_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for SATELLITE_DEPLOY_8_201_SyncCell<T> {}
unsafe impl<T> Send for SATELLITE_DEPLOY_8_201_SyncCell<T> {}

unsafe fn __static_init_SATELLITE_DEPLOY_8_201() -> SATELLITE_DEPLOY_8_201_SyncCell<i32> {
    SATELLITE_DEPLOY_8_201_SyncCell(unsafe { 2 })
}

/// The static, initialised exactly once.
pub static SATELLITE_DEPLOY_8_201: std::sync::OnceLock<SATELLITE_DEPLOY_8_201_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SATELLITE_DEPLOY_8_201_get() -> &'static i32 {
    &SATELLITE_DEPLOY_8_201
        .get_or_init(|| unsafe { __static_init_SATELLITE_DEPLOY_8_201() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SATELLITE_DEPLOY_8_201_get_mut() -> &'static mut i32 {
    let cell =
        SATELLITE_DEPLOY_8_201.get_or_init(|| unsafe { __static_init_SATELLITE_DEPLOY_8_201() });
    &mut (*(cell as *const SATELLITE_DEPLOY_8_201_SyncCell<i32>
        as *mut SATELLITE_DEPLOY_8_201_SyncCell<i32>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DONE_LAUNCH_8_202_SyncCell<T>(T);
impl<T> std::ops::Deref for DONE_LAUNCH_8_202_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for DONE_LAUNCH_8_202_SyncCell<T> {}
unsafe impl<T> Send for DONE_LAUNCH_8_202_SyncCell<T> {}

unsafe fn __static_init_DONE_LAUNCH_8_202() -> DONE_LAUNCH_8_202_SyncCell<i32> {
    DONE_LAUNCH_8_202_SyncCell(unsafe { 3 })
}

/// The static, initialised exactly once.
pub static DONE_LAUNCH_8_202: std::sync::OnceLock<DONE_LAUNCH_8_202_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DONE_LAUNCH_8_202_get() -> &'static i32 {
    &DONE_LAUNCH_8_202
        .get_or_init(|| unsafe { __static_init_DONE_LAUNCH_8_202() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DONE_LAUNCH_8_202_get_mut() -> &'static mut i32 {
    let cell = DONE_LAUNCH_8_202.get_or_init(|| unsafe { __static_init_DONE_LAUNCH_8_202() });
    &mut (*(cell as *const DONE_LAUNCH_8_202_SyncCell<i32> as *mut DONE_LAUNCH_8_202_SyncCell<i32>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INITIAL_9_204_SyncCell<T>(T);
impl<T> std::ops::Deref for INITIAL_9_204_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for INITIAL_9_204_SyncCell<T> {}
unsafe impl<T> Send for INITIAL_9_204_SyncCell<T> {}

unsafe fn __static_init_INITIAL_9_204() -> INITIAL_9_204_SyncCell<i32> {
    INITIAL_9_204_SyncCell(unsafe { 0 })
}

/// The static, initialised exactly once.
pub static INITIAL_9_204: std::sync::OnceLock<INITIAL_9_204_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_9_204_get() -> &'static i32 {
    &INITIAL_9_204
        .get_or_init(|| unsafe { __static_init_INITIAL_9_204() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_9_204_get_mut() -> &'static mut i32 {
    let cell = INITIAL_9_204.get_or_init(|| unsafe { __static_init_INITIAL_9_204() });
    &mut (*(cell as *const INITIAL_9_204_SyncCell<i32> as *mut INITIAL_9_204_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DOOR_OPENING_9_205_SyncCell<T>(T);
impl<T> std::ops::Deref for DOOR_OPENING_9_205_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for DOOR_OPENING_9_205_SyncCell<T> {}
unsafe impl<T> Send for DOOR_OPENING_9_205_SyncCell<T> {}

unsafe fn __static_init_DOOR_OPENING_9_205() -> DOOR_OPENING_9_205_SyncCell<i32> {
    DOOR_OPENING_9_205_SyncCell(unsafe { 1 })
}

/// The static, initialised exactly once.
pub static DOOR_OPENING_9_205: std::sync::OnceLock<DOOR_OPENING_9_205_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DOOR_OPENING_9_205_get() -> &'static i32 {
    &DOOR_OPENING_9_205
        .get_or_init(|| unsafe { __static_init_DOOR_OPENING_9_205() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DOOR_OPENING_9_205_get_mut() -> &'static mut i32 {
    let cell = DOOR_OPENING_9_205.get_or_init(|| unsafe { __static_init_DOOR_OPENING_9_205() });
    &mut (*(cell as *const DOOR_OPENING_9_205_SyncCell<i32>
        as *mut DOOR_OPENING_9_205_SyncCell<i32>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LAUNCH_UP_9_206_SyncCell<T>(T);
impl<T> std::ops::Deref for LAUNCH_UP_9_206_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for LAUNCH_UP_9_206_SyncCell<T> {}
unsafe impl<T> Send for LAUNCH_UP_9_206_SyncCell<T> {}

unsafe fn __static_init_LAUNCH_UP_9_206() -> LAUNCH_UP_9_206_SyncCell<i32> {
    LAUNCH_UP_9_206_SyncCell(unsafe { 2 })
}

/// The static, initialised exactly once.
pub static LAUNCH_UP_9_206: std::sync::OnceLock<LAUNCH_UP_9_206_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LAUNCH_UP_9_206_get() -> &'static i32 {
    &LAUNCH_UP_9_206
        .get_or_init(|| unsafe { __static_init_LAUNCH_UP_9_206() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LAUNCH_UP_9_206_get_mut() -> &'static mut i32 {
    let cell = LAUNCH_UP_9_206.get_or_init(|| unsafe { __static_init_LAUNCH_UP_9_206() });
    &mut (*(cell as *const LAUNCH_UP_9_206_SyncCell<i32> as *mut LAUNCH_UP_9_206_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LAUNCH_DOWN_9_207_SyncCell<T>(T);
impl<T> std::ops::Deref for LAUNCH_DOWN_9_207_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for LAUNCH_DOWN_9_207_SyncCell<T> {}
unsafe impl<T> Send for LAUNCH_DOWN_9_207_SyncCell<T> {}

unsafe fn __static_init_LAUNCH_DOWN_9_207() -> LAUNCH_DOWN_9_207_SyncCell<i32> {
    LAUNCH_DOWN_9_207_SyncCell(unsafe { 3 })
}

/// The static, initialised exactly once.
pub static LAUNCH_DOWN_9_207: std::sync::OnceLock<LAUNCH_DOWN_9_207_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LAUNCH_DOWN_9_207_get() -> &'static i32 {
    &LAUNCH_DOWN_9_207
        .get_or_init(|| unsafe { __static_init_LAUNCH_DOWN_9_207() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LAUNCH_DOWN_9_207_get_mut() -> &'static mut i32 {
    let cell = LAUNCH_DOWN_9_207.get_or_init(|| unsafe { __static_init_LAUNCH_DOWN_9_207() });
    &mut (*(cell as *const LAUNCH_DOWN_9_207_SyncCell<i32> as *mut LAUNCH_DOWN_9_207_SyncCell<i32>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DONE_LAUNCH_9_208_SyncCell<T>(T);
impl<T> std::ops::Deref for DONE_LAUNCH_9_208_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for DONE_LAUNCH_9_208_SyncCell<T> {}
unsafe impl<T> Send for DONE_LAUNCH_9_208_SyncCell<T> {}

unsafe fn __static_init_DONE_LAUNCH_9_208() -> DONE_LAUNCH_9_208_SyncCell<i32> {
    DONE_LAUNCH_9_208_SyncCell(unsafe { 4 })
}

/// The static, initialised exactly once.
pub static DONE_LAUNCH_9_208: std::sync::OnceLock<DONE_LAUNCH_9_208_SyncCell<i32>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DONE_LAUNCH_9_208_get() -> &'static i32 {
    &DONE_LAUNCH_9_208
        .get_or_init(|| unsafe { __static_init_DONE_LAUNCH_9_208() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DONE_LAUNCH_9_208_get_mut() -> &'static mut i32 {
    let cell = DONE_LAUNCH_9_208.get_or_init(|| unsafe { __static_init_DONE_LAUNCH_9_208() });
    &mut (*(cell as *const DONE_LAUNCH_9_208_SyncCell<i32> as *mut DONE_LAUNCH_9_208_SyncCell<i32>))
        .0
}
pub type SAMState = u32;
pub const SAMState_SAM_READY: SAMState = 0;
pub const SAMState_SAM_FIRING: SAMState = 1;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CenterOffset_139_SyncCell<T>(T);
impl<T> std::ops::Deref for CenterOffset_139_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for CenterOffset_139_SyncCell<T> {}
unsafe impl<T> Send for CenterOffset_139_SyncCell<T> {}

unsafe fn __static_init_CenterOffset_139() -> CenterOffset_139_SyncCell<[u32; 9]> {
    CenterOffset_139_SyncCell(unsafe {
        [
            8388736_u32,
            8388863_u32,
            16711808_u32,
            16711935_u32,
            25166079_u32,
            16712064_u32,
            25166208_u32,
            16712192_u32,
            41943680_u32,
        ]
    })
}

/// The static, initialised exactly once.
pub static CenterOffset_139: std::sync::OnceLock<CenterOffset_139_SyncCell<[u32; 9]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CenterOffset_139_get() -> &'static [u32; 9] {
    &CenterOffset_139
        .get_or_init(|| unsafe { __static_init_CenterOffset_139() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CenterOffset_139_get_mut() -> &'static mut [u32; 9] {
    let cell = CenterOffset_139.get_or_init(|| unsafe { __static_init_CenterOffset_139() });
    &mut (*(cell as *const CenterOffset_139_SyncCell<[u32; 9]>
        as *mut CenterOffset_139_SyncCell<[u32; 9]>))
        .0
}

pub unsafe fn __cpp2rust_init_globals() {
    *PRECISION_15_get();
    *CenterOffset_139_get();
}
