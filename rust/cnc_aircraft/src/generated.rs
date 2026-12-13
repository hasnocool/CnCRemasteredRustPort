use std::ffi::{c_char, c_void};

// The object-model state the translation reaches but could not define.
// ---------------------------------------------------------------------------

pub static mut Frame_53: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut BodyShape_79: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| [0; 32]);
pub static mut LRotorData_70: std::cell::LazyCell<*const c_void> =
    std::cell::LazyCell::new(|| std::ptr::null());
pub static mut RRotorData_71: std::cell::LazyCell<*const c_void> =
    std::cell::LazyCell::new(|| std::ptr::null());
pub static mut IsToRedraw_75: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| 0);
pub static mut FadingShade_76: std::cell::LazyCell<*const c_void> =
    std::cell::LazyCell::new(|| std::ptr::null());
pub static mut UnitShadow_77: std::cell::LazyCell<*const c_void> =
    std::cell::LazyCell::new(|| std::ptr::null());
pub static mut MissionControl_84: std::cell::LazyCell<[MissionControlEntry; 64]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Map_129: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PlayerPtr_131: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut ScenarioInit_133: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Rule_134: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Session_135: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Scen_136: std::cell::LazyCell<ScenarioClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Buildings_139: std::cell::LazyCell<DynamicVectorClass_BuildingClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AllowVoice_51: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut HouseTypes_180: std::cell::LazyCell<[HouseTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_181: std::cell::LazyCell<[BuildingTypeClass; 87]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_182: std::cell::LazyCell<TFixedIHeapClass_UnitTypeClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_183: std::cell::LazyCell<[InfantryTypeClass; 26]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_184: std::cell::LazyCell<TFixedIHeapClass_AircraftTypeClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Aircraft_185: std::cell::LazyCell<TFixedIHeapClass_AircraftClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_188: std::cell::LazyCell<[OverlayTypeClass; 25]> =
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
pub const TEventType_TEVENT_COUNT: TEventType = 4;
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
        (unsafe { TCountDownTimerClass::Set(this, set) });
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (unsafe { TCountDownTimerClass::Time(this) });
    }
    pub unsafe fn Set(this: *mut Self, mut set: i32) {
        (*this).Started = (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53));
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
            - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53)) - ((*this).Started)));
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
    pub unsafe fn construct_2(this: *mut Self, mut ptr: *mut HouseClass) {
        (&raw mut (*this).Ptr).write(ptr);
    }
    pub unsafe fn to_pmutHouseClass(this: *const Self) -> *mut HouseClass {
        return ((*this).Ptr);
    }
    pub unsafe fn operator_arrow(this: *const Self) -> *mut HouseClass {
        return ((*this).Ptr);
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
    pub unsafe fn construct_2(this: *mut Self, mut ptr: *mut TeamClass) {
        (&raw mut (*this).Ptr).write(ptr);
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
    pub unsafe fn operator_assign_12(
        this: *mut Self,
        mut ptr: *mut TeamClass,
    ) -> *mut CCPtr_TeamClass_ {
        (*this).Ptr = ptr;
        return &mut (*this);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_VesselTypeClass_ {
    pub Ptr: *mut VesselTypeClass,
}
impl CCPtr_VesselTypeClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut ptr: *mut VesselTypeClass) {
        (&raw mut (*this).Ptr).write(ptr);
    }
    pub unsafe fn to_pmutVesselTypeClass(this: *const Self) -> *mut VesselTypeClass {
        return ((*this).Ptr);
    }
    pub unsafe fn operator_arrow(this: *const Self) -> *mut VesselTypeClass {
        return ((*this).Ptr);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_UnitTypeClass_ {
    pub Ptr: *mut UnitTypeClass,
}
impl CCPtr_UnitTypeClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut ptr: *mut UnitTypeClass) {
        (&raw mut (*this).Ptr).write(ptr);
    }
    pub unsafe fn operator_arrow(this: *const Self) -> *mut UnitTypeClass {
        return ((*this).Ptr);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_AircraftTypeClass_ {
    pub Ptr: *mut AircraftTypeClass,
}
impl CCPtr_AircraftTypeClass_ {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Ptr).write(std::ptr::null_mut());
    }
    pub unsafe fn construct_2(this: *mut Self, mut ptr: *mut AircraftTypeClass) {
        (&raw mut (*this).Ptr).write(ptr);
    }
    pub unsafe fn to_pmutAircraftTypeClass(this: *const Self) -> *mut AircraftTypeClass {
        return ((*this).Ptr);
    }
    pub unsafe fn operator_deref(this: *const Self) -> *mut AircraftTypeClass {
        return &mut (*(*this).Ptr);
    }
    pub unsafe fn operator_arrow(this: *const Self) -> *mut AircraftTypeClass {
        return ((*this).Ptr);
    }
    pub unsafe fn operator_assign_12(
        this: *mut Self,
        mut ptr: *mut AircraftTypeClass,
    ) -> *mut CCPtr_AircraftTypeClass_ {
        (*this).Ptr = ptr;
        return &mut (*this);
    }
}
pub unsafe fn operator_eq_54(
    mut lvalue: *mut HouseClass,
    rvalue: *const CCPtr_HouseClass_,
) -> bool {
    return ((lvalue)
        == ((unsafe { CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*rvalue)) })
            as *mut HouseClass));
}
pub type anon_55 = u32;
pub const anon_55_ANIMATION_STAGES: anon_55 = 102;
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
        (unsafe { FacingClass::Set_Current(this, facing) });
        (unsafe { FacingClass::Set_Desired(this, facing) });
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
    pub ID: i32,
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
    pub unsafe fn Set_Active(this: *mut Self) {
        (*this).set_IsActive( 1_u32);
        (*this).set_IsRecentlyCreated( 1_u32);
    }
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Coord).write(0_u32);
        (*this).set_IsActive(0_u32);
        (*this).set_IsRecentlyCreated(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        (&raw mut (*this).RTTI).write(rtti);
        (&raw mut (*this).Id).write(id);
    }
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).ID).write(0);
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
pub const LayerType_LAYER_TOP: LayerType = 2;
pub const LayerType_LAYER_COUNT: LayerType = 3;
pub type CheckPointType = u8;
pub const CheckPointType_CHECK_STACK: CheckPointType = 0;
pub const CheckPointType_CHECK_DOWNWIND: CheckPointType = 1;
pub const CheckPointType_CHECK_CROSSWIND: CheckPointType = 2;
pub type anon_56 = u32;
pub const anon_56_FLIGHT_LEVEL: anon_56 = 256;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectClass {
    pub ID: i32,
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
        (&raw mut (*this).Riser).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (*this).set_IsAnimAttached(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        CCPtr_TriggerClass_::construct_1(&raw mut (*this).Trigger, std::ptr::null_mut());
        (&raw mut (*this).Strength).write(0_i16);
        (&raw mut (*this).SaveLoadPadding_ObjectClass).write([0_u8; 16]);
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).StoredType).write(std::ptr::null());
        (*this).set_IsDown(0_u32);
        (*this).set_IsToDamage(0_u32);
        (*this).set_IsToDisplay(0_u32);
        (*this).set_IsInLimbo(0_u32);
        (*this).set_IsSelected(0_u32);
        (&raw mut (*this).IsSelectedMask).write(0_u32);
        (*this).set_IsFalling(0_u32);
        (&raw mut (*this).Riser).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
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
    pub ID: i32,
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
        if (unsafe { StageClass::About_To_Change((this).cast_const()) }) {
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
    pub ID: i32,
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
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Timer_MissionClass, 0_u32);
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Mission).write((0 as c_char));
        (&raw mut (*this).SuspendedMission).write((0 as c_char));
        (&raw mut (*this).MissionQueue).write((0 as c_char));
        (&raw mut (*this).Status).write((0 as c_char));
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Timer_MissionClass, 0_u32);
    }
    pub unsafe fn Shorten_Mission_Timer(this: *mut Self) {
        (unsafe {
            CDTimerClass_FrameTimerClass_::operator_assign_6(&raw mut (*this).Timer_MissionClass, 0_u32)
        });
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
    pub ID: i32,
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
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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
    pub ID: i32,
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
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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
pub type anon_57 = u32;
pub const anon_57_IS_CLOSED: anon_57 = 0;
pub const anon_57_IS_OPENING: anon_57 = 1;
pub const anon_57_IS_OPEN: anon_57 = 2;
pub const anon_57_IS_CLOSING: anon_57 = 3;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DoorClass {
    pub ID: i32,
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
    pub State: anon_57,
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
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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
        return (((*this).State as i32) == (anon_57_IS_OPEN as i32));
    }
    pub unsafe fn Is_Door_Closed(this: *const Self) -> bool {
        return (((*this).State as i32) == (anon_57_IS_CLOSED as i32));
    }
    pub unsafe fn Is_Door_Opening(this: *const Self) -> bool {
        return (((*this).State as i32) == (anon_57_IS_OPENING as i32));
    }
    pub unsafe fn Is_Door_Closing(this: *const Self) -> bool {
        return (((*this).State as i32) == (anon_57_IS_CLOSING as i32));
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
    pub ID: i32,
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
    pub State: anon_57,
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
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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
pub struct Straw {}
impl Straw {
    pub unsafe fn Get(this: *mut Self, mut ptr: *mut c_void, mut size: i32) {}
    pub unsafe fn Read(this: *mut Self, mut ptr: *mut c_void, mut size: i32) -> i32 {
        return (size);
    }
}
impl Default for Straw {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Straw = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Pipe {}
impl Pipe {
    pub unsafe fn Put(this: *mut Self, mut ptr: *const c_void, mut size: i32) {}
    pub unsafe fn Write(this: *mut Self, mut ptr: *const c_void, mut size: i32) -> i32 {
        return (size);
    }
}
impl Default for Pipe {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Pipe = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PathType {
    pub Coord: u32,
    pub Data: i32,
}
impl Default for PathType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PathType = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]

pub struct TechnoClass {
    pub ID: i32,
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
    pub State: anon_57,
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
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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


        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).IdleTimer, x);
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
    pub unsafe fn Made_A_Kill(this: *mut Self) -> i32 {
        return (unsafe { CrewClass::Made_A_Kill(&raw mut (*this).Crew) });
    }
    pub unsafe fn Random_Animate(this: *mut Self) -> bool {
        return (false);
    }
    pub unsafe fn As_Techno_110(this: *const Self) -> *mut TechnoClass {
        return (this as *mut TechnoClass);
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
pub type ImpactType = u8;
pub const ImpactType_IMPACT_NONE: ImpactType = 0;
pub const ImpactType_IMPACT_NORMAL: ImpactType = 1;
pub const ImpactType_IMPACT_EDGE: ImpactType = 2;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FlyClass {
    pub SpeedAccum: u32,
    pub SpeedAdd: MPHType,
}
impl FlyClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).SpeedAccum).write(0_u32);
        (&raw mut (*this).SpeedAdd).write(MPHType_MPH_IMMOBILE);
    }
    pub unsafe fn Get_Speed(this: *const Self) -> MPHType {
        return ((*this).SpeedAdd);
    }
}
impl Default for FlyClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FlyClass = std::mem::zeroed();

                __v
            }
        }
    }
}
pub type anon_59 = u32;
pub const anon_59_PATH_RETRY: anon_59 = 10;
#[repr(C)]

pub struct FootClass {
    pub ID: i32,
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
    pub State: anon_57,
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
    pub SaveLoadPadding_FootClass: [u8; 16],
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
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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
    pub unsafe fn Fixup_Path(this: *mut Self, mut path: *mut PathType) {}
}
impl Default for FootClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FootClass = std::mem::zeroed();

                __v
            }
        }
    }
}
pub type DriveClass_DriveClassEnum = u32;
pub const DriveClass_DriveClassEnum_BACKUP_INTO_REFINERY: DriveClass_DriveClassEnum = 64;
pub const DriveClass_DriveClassEnum_OUT_OF_REFINERY: DriveClass_DriveClassEnum = 65;
pub const DriveClass_DriveClassEnum_OUT_OF_WEAPON_FACTORY: DriveClass_DriveClassEnum = 66;
#[repr(C)]

pub struct DriveClass {
    pub ID: i32,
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
    pub State: anon_57,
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
    pub SaveLoadPadding_FootClass: [u8; 16],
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
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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
    pub unsafe fn Overrun_Square(this: *mut Self, mut cell: i16, mut threaten: bool) {}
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

pub struct InfantryClass {
    pub ID: i32,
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
    pub State: anon_57,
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
    pub SaveLoadPadding_FootClass: [u8; 16],
    pub Class: *const InfantryTypeClass,
    pub Doing: DoType,
    pub Comment: CDTimerClass_FrameTimerClass_,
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

impl Default for InfantryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]

pub struct BuildingClass {
    pub ID: i32,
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
    pub State: anon_57,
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
    pub Bits_IsToRebuild: u32,
    pub Class: *const BuildingTypeClass,
    pub Factory: *mut FactoryClass,
    pub ActLike: HousesType,
    pub Bits_IsReadyToCommence: u32,
    pub CountDown: CDTimerClass_FrameTimerClass_,
    pub BState: i32,
    pub QueueBState: i32,
    pub WhoLastHurtMe: HousesType,
    pub WhomToRepay: u16,
    pub LastStrength: i32,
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
    pub fn get_IsToRebuild(&self) -> u32 {
        (((self.Bits_IsToRebuild >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRebuild(&mut self, value: u32) {
        self.Bits_IsToRebuild = (self.Bits_IsToRebuild & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToRepair(&self) -> u32 {
        (((self.Bits_IsToRebuild >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRepair(&mut self, value: u32) {
        self.Bits_IsToRebuild = (self.Bits_IsToRebuild & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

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
    pub unsafe fn Is_Building(this: *const Self) -> bool {
        return (true);
    }
}
impl Default for BuildingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct OverlayClass {
    pub ID: i32,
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
    pub Type: OverlayType,
}
impl OverlayClass {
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

impl OverlayClass {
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

impl OverlayClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut type_: OverlayType,
        mut cell: i16,
        mut house: HousesType,
    ) {
        (&raw mut (*this).Type).write(type_);
    }
    pub unsafe fn construct_2(this: *mut Self, mut type_: OverlayType, mut cell: i16) {
        (&raw mut (*this).Type).write(type_);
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
pub struct AnimClass {
    pub ID: i32,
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
    pub ID: i32,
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
    pub fn get_IsParachuted(&self) -> u32 {
        (((self.Bits_IsInaccurate >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsParachuted(&mut self, value: u32) {
        self.Bits_IsInaccurate = (self.Bits_IsInaccurate & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToAnimate(&self) -> u32 {
        (((self.Bits_IsInaccurate >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToAnimate(&mut self, value: u32) {
        self.Bits_IsInaccurate = (self.Bits_IsInaccurate & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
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
    pub ID: i32,
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub Bits_IsLeaveMap: u32,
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
    pub fn get_IsLeaveMap(&self) -> u32 {
        (((self.Bits_IsLeaveMap >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeaveMap(&mut self, value: u32) {
        self.Bits_IsLeaveMap = (self.Bits_IsLeaveMap & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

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
    pub IniName: [c_char; 24],
    pub AttachCount: i32,
    pub Class: *const TriggerTypeClass,
    pub House: HousesType,
    pub Event: EventType,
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
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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
        return (unsafe { AbstractTypeClass::Name((this as *const AbstractTypeClass)) });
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
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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
    pub Bits_IsGapper: u32,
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
    pub fn get_IsGapper(&self) -> u32 {
        (((self.Bits_IsGapper >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsGapper(&mut self, value: u32) {
        self.Bits_IsGapper = (self.Bits_IsGapper & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsNoFireWhileMoving(&self) -> u32 {
        (((self.Bits_IsGapper >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNoFireWhileMoving(&mut self, value: u32) {
        self.Bits_IsGapper = (self.Bits_IsGapper & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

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
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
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
    pub Building: StructType,
    pub LandingSpeed: i32,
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
    pub Type: VesselType,
    /// Packed bitfields: IsSub bits 0..1.
    pub Bits_IsSub: u32,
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

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AnimTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub Bits_IsCrushable: u32,
    pub GraphicName: [c_char; 16],
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub DimensionData: *mut c_void,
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

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BulletTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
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

    #[inline]
    pub fn get_IsParachuted(&self) -> u32 {
        (((self.Bits_IsAntiGround >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsParachuted(&mut self, value: u32) {
        self.Bits_IsAntiGround = (self.Bits_IsAntiGround & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OverlayTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub Bits_IsCrushable: u32,
    pub GraphicName: [c_char; 16],
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub DimensionData: *mut c_void,
    pub RadarIcon: *const c_void,
    pub Bits_IsCrate: u32,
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
    pub fn get_IsCrate(&self) -> u32 {
        (((self.Bits_IsCrate >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrate(&mut self, value: u32) {
        self.Bits_IsCrate = (self.Bits_IsCrate & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsWall(&self) -> u32 {
        (((self.Bits_IsCrate >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsWall(&mut self, value: u32) {
        self.Bits_IsCrate = (self.Bits_IsCrate & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsWooden(&self) -> u32 {
        (((self.Bits_IsCrate >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsWooden(&mut self, value: u32) {
        self.Bits_IsCrate = (self.Bits_IsCrate & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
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
    /// Packed bitfields: IsActive bits 0..1, IsRoundAbout bits 1..2.
    pub Bits_IsActive: u32,
    pub Origin: i32,
    /// Packed bitfields: IsLearning bits 0..1, IsSuicide bits 1..2, IsAutocreate bits 2..3, IsMercenary bits 3..4, IsPrebuilt bits 4..5, IsReinforcable bits 5..6, IsTransient bits 6..7.
    pub Bits_IsLearning: u32,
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
        (((self.Bits_IsLearning >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLearning(&mut self, value: u32) {
        self.Bits_IsLearning = (self.Bits_IsLearning & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsSuicide(&self) -> u32 {
        (((self.Bits_IsLearning >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSuicide(&mut self, value: u32) {
        self.Bits_IsLearning = (self.Bits_IsLearning & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsAutocreate(&self) -> u32 {
        (((self.Bits_IsLearning >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAutocreate(&mut self, value: u32) {
        self.Bits_IsLearning = (self.Bits_IsLearning & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsMercenary(&self) -> u32 {
        (((self.Bits_IsLearning >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMercenary(&mut self, value: u32) {
        self.Bits_IsLearning = (self.Bits_IsLearning & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsPrebuilt(&self) -> u32 {
        (((self.Bits_IsLearning >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPrebuilt(&mut self, value: u32) {
        self.Bits_IsLearning = (self.Bits_IsLearning & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsReinforcable(&self) -> u32 {
        (((self.Bits_IsLearning >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsReinforcable(&mut self, value: u32) {
        self.Bits_IsLearning = (self.Bits_IsLearning & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTransient(&self) -> u32 {
        (((self.Bits_IsLearning >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTransient(&mut self, value: u32) {
        self.Bits_IsLearning = (self.Bits_IsLearning & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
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
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_SessionClass_SessionPlayerRecorder_ptr_ {
    Items: [*mut SessionClass_SessionPlayerRecorder; 1024],
    ActiveCount: i32,
}
impl DynamicVectorClass_SessionClass_SessionPlayerRecorder_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn operator_index_14(
        this: *mut Self,
        mut index: i32,
    ) -> *mut *mut SessionClass_SessionPlayerRecorder {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl Default for DynamicVectorClass_SessionClass_SessionPlayerRecorder_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_SessionClass_SessionPlayerRecorder_ptr_ =
                    std::mem::zeroed();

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
    pub unsafe fn Ptr_6(this: *mut Self, mut index: i32) -> *mut *mut BuildingClass {
        return &mut ((*this).Items[(index) as usize]);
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
#[repr(align(8))]
pub struct TFixedIHeapClass_UnitTypeClass_ {
    Storage: [u8; 32768],
    ActiveCount: i32,
}
impl TFixedIHeapClass_UnitTypeClass_ {
    pub unsafe fn operator_index_8(this: *mut Self, mut index: i32) -> *mut UnitTypeClass {
        return &mut (*(((*this).Storage.as_mut_ptr().offset(
            ((index as usize).wrapping_mul((::std::mem::size_of::<UnitTypeClass>() as usize)))
                as isize,
        )) as *mut UnitTypeClass));
    }
}
impl Default for TFixedIHeapClass_UnitTypeClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_UnitTypeClass_ {
                Storage: [0_u8; 32768],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
#[repr(align(8))]
pub struct TFixedIHeapClass_AircraftTypeClass_ {
    Storage: [u8; 32768],
    ActiveCount: i32,
}
impl TFixedIHeapClass_AircraftTypeClass_ {
    pub unsafe fn operator_index_8(this: *mut Self, mut index: i32) -> *mut AircraftTypeClass {
        return &mut (*(((*this).Storage.as_mut_ptr().offset(
            ((index as usize).wrapping_mul((::std::mem::size_of::<AircraftTypeClass>() as usize)))
                as isize,
        )) as *mut AircraftTypeClass));
    }
    pub unsafe fn Ptr_10(this: *mut Self, mut index: i32) -> *mut AircraftTypeClass {
        return (((*this).Storage.as_mut_ptr().offset(
            ((index as usize).wrapping_mul((::std::mem::size_of::<AircraftTypeClass>() as usize)))
                as isize,
        )) as *mut AircraftTypeClass);
    }
}
impl Default for TFixedIHeapClass_AircraftTypeClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_AircraftTypeClass_ {
                Storage: [0_u8; 32768],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
#[repr(align(8))]
pub struct TFixedIHeapClass_AircraftClass_ {
    Storage: [u8; 32768],
    ActiveCount: i32,
}
impl TFixedIHeapClass_AircraftClass_ {
    pub unsafe fn Alloc(this: *mut Self) -> *mut AircraftClass {
        if (((*this).ActiveCount) >= (64)) {
            return std::ptr::null_mut();
        }
        let mut slot: *mut AircraftClass = (((*this).Storage.as_mut_ptr().offset(
            (((*this).ActiveCount as usize)
                .wrapping_mul((::std::mem::size_of::<AircraftClass>() as usize)))
                as isize,
        )) as *mut AircraftClass);
        (*this).ActiveCount.postfix_inc();
        return (slot);
    }
    pub unsafe fn Free(this: *mut Self, mut ptr: *mut AircraftClass) {}
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Free_All(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
    pub unsafe fn Ptr_10(this: *mut Self, mut index: i32) -> *mut AircraftClass {
        return (((*this).Storage.as_mut_ptr().offset(
            ((index as usize).wrapping_mul((::std::mem::size_of::<AircraftClass>() as usize)))
                as isize,
        )) as *mut AircraftClass);
    }
    pub unsafe fn Allocate(this: *mut Self) -> *mut AircraftClass {
        return (unsafe { TFixedIHeapClass_AircraftClass_::Alloc(this) });
    }
    pub unsafe fn ID_12(this: *const Self, mut ptr: *mut AircraftClass) -> i32 {
        if !(!(ptr).is_null()) {
            return (-1_i32);
        }
        let mut off: i32 = (((((ptr as *mut c_char) as usize
            - ((*this).Storage.as_ptr() as *mut c_char) as usize)
            / ::std::mem::size_of::<c_char>()) as i64) as i32);
        if ((off) < (0)) || ((off) >= (::std::mem::size_of::<[u8; 32768]>() as i32)) {
            return (-1_i32);
        }
        return (((off) / (::std::mem::size_of::<AircraftClass>() as i32)) as i32);
    }
    pub unsafe fn ID_13(this: *const Self, mut ptr: *const AircraftClass) -> i32 {
        if !(!(ptr).is_null()) {
            return (-1_i32);
        }
        let mut off: i32 = (((((ptr as *const c_char) as usize
            - ((*this).Storage.as_ptr() as *const c_char) as usize)
            / ::std::mem::size_of::<c_char>()) as i64) as i32);
        if ((off) < (0)) || ((off) >= (::std::mem::size_of::<[u8; 32768]>() as i32)) {
            return (-1_i32);
        }
        return (((off) / (::std::mem::size_of::<AircraftClass>() as i32)) as i32);
    }
}
impl Default for TFixedIHeapClass_AircraftClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_AircraftClass_ {
                Storage: [0_u8; 32768],
                ActiveCount: 0_i32,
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
pub struct anon_73 {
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
pub union anon_72 {
    pub Occupy: anon_73,
    pub Composite: u8,
}
impl Default for anon_72 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
    pub Zones: [u8; 8],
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
    pub Flag: anon_72,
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
pub struct RadarClass {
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
}
impl RadarClass {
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

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DisplayClass {}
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
    pub unsafe fn operator_index_6(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*this).Cells[(cell as u16) as usize]);
    }
    pub unsafe fn operator_index_7(this: *const Self, mut cell: i16) -> *const CellClass {
        return &((*this).Cells[(cell as u16) as usize]);
    }
    pub unsafe fn operator_index_8(this: *mut Self, mut cell: i32) -> *mut CellClass {
        return &mut ((*this).Cells[(cell) as usize]);
    }
    pub unsafe fn operator_index_9(this: *mut Self, mut coord: u32) -> *mut CellClass {
        return &mut ((*this).Cells[((unsafe { Coord_Cell_78(coord) }) as u16) as usize]);
    }
    pub unsafe fn operator_index_10(this: *const Self, mut coord: u32) -> *const CellClass {
        return &((*this).Cells[((unsafe { Coord_Cell_78(coord) }) as u16) as usize]);
    }
    pub unsafe fn operator_index_17(this: *const Self, mut cell: i32) -> *const CellClass {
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
    /// Packed bitfields: IsSupressed bits 0..1, IsTurboBoosted bits 1..2, IsElectric bits 2..3, IsCamera bits 3..4.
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

    #[inline]
    pub fn get_IsCamera(&self) -> u32 {
        (((self.Bits_IsSupressed >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCamera(&mut self, value: u32) {
        self.Bits_IsSupressed = (self.Bits_IsSupressed & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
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

pub struct VesselClass {
    pub ID: i32,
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
    pub State: anon_57,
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
    pub SaveLoadPadding_FootClass: [u8; 16],
    pub Bits_IsHarvesting: u32,
    pub MoebiusCountDown: CDTimerClass_FrameTimerClass_,
    pub MoebiusCell: i16,
    pub Bits_IsTurretLockedDown: u32,
    pub SpeedAccum: i32,
    pub TrackNumber: i32,
    pub TrackIndex: i32,
    pub Class: CCPtr_VesselTypeClass_,
    pub Bits_IsToSelfRepair: u32,
    pub DoorShutCountDown: CDTimerClass_FrameTimerClass_,
    pub PulseCountDown: CDTimerClass_FrameTimerClass_,
    pub SecondaryFacing: FacingClass,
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

impl VesselClass {
    #[inline]
    pub fn get_IsToSelfRepair(&self) -> u32 {
        (((self.Bits_IsToSelfRepair >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToSelfRepair(&mut self, value: u32) {
        self.Bits_IsToSelfRepair = (self.Bits_IsToSelfRepair & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsSelfRepairing(&self) -> u32 {
        (((self.Bits_IsToSelfRepair >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelfRepairing(&mut self, value: u32) {
        self.Bits_IsToSelfRepair = (self.Bits_IsToSelfRepair & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl VesselClass {
    pub unsafe fn to_VesselType(this: *const Self) -> VesselType {
        return (*(unsafe { CCPtr_VesselTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .Type;
    }
    pub unsafe fn operator_eq(this: *const Self, mut type_: VesselType) -> bool {
        return (!(unsafe {
            CCPtr_VesselTypeClass_::to_pmutVesselTypeClass(&raw const (*this).Class)
        })
        .is_null())
            && (((*(unsafe { CCPtr_VesselTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .Type as i32)
                == (type_ as i32));
    }
    pub unsafe fn operator_ne(this: *const Self, mut type_: VesselType) -> bool {
        return !(unsafe { VesselClass::operator_eq(&raw const (*this), type_) });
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

pub struct UnitClass {
    pub ID: i32,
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
    pub State: anon_57,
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
    pub SaveLoadPadding_FootClass: [u8; 16],
    pub Bits_IsHarvesting: u32,
    pub MoebiusCountDown: CDTimerClass_FrameTimerClass_,
    pub MoebiusCell: i16,
    pub Bits_IsTurretLockedDown: u32,
    pub SpeedAccum: i32,
    pub TrackNumber: i32,
    pub TrackIndex: i32,
    pub Class: CCPtr_UnitTypeClass_,
    pub Flagged: HousesType,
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
    pub unsafe fn to_UnitType(this: *const Self) -> UnitType {
        return (*(unsafe { CCPtr_UnitTypeClass_::operator_arrow(&raw const (*this).Class) })).Type;
    }
}
impl Default for UnitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseClass_HouseControl {
    pub TechLevel: i32,
    pub Edge: i32,
}
#[repr(C)]

pub struct HouseClass {
    pub AScan: u32,
    pub ActiveAScan: u32,
    pub ActiveBScan: u32,
    pub ActiveUScan: u32,
    pub UScan: u32,
    pub Capacity: i32,
    pub Tiberium: i32,
    pub FlagHome: i16,
    /// Packed bitfields: IsStarted bits 0..1, IsTiberiumShort bits 1..2, IsBaseBuilding bits 2..3.
    pub Bits_IsStarted: u32,
    pub HarvestedCredits: u32,
    pub State: StateType,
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
    pub AircraftTotals: *mut UnitTrackerClass,
    pub IsCivEvacuated: bool,
    pub UnitToTeleport: u16,
    pub WhoLastHurtMe: HousesType,
    pub BScan: i32,
    pub Power: i32,
    pub Drain: i32,
    pub Control: HouseClass_HouseControl,
}
impl HouseClass {
    #[inline]
    pub fn get_IsStarted(&self) -> u32 {
        (((self.Bits_IsStarted >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStarted(&mut self, value: u32) {
        self.Bits_IsStarted = (self.Bits_IsStarted & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTiberiumShort(&self) -> u32 {
        (((self.Bits_IsStarted >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTiberiumShort(&mut self, value: u32) {
        self.Bits_IsStarted = (self.Bits_IsStarted & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsBaseBuilding(&self) -> u32 {
        (((self.Bits_IsStarted >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBaseBuilding(&mut self, value: u32) {
        self.Bits_IsStarted = (self.Bits_IsStarted & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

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
    pub AVMineDamage: i32,
    pub CrushDistance: i32,
    pub GemValue: i32,
    pub GoldValue: i32,
    pub IQCrush: i32,
    pub IQGuardArea: i32,
    pub OreDumpRate: i32,
    pub TiberiumLongScan: i32,
    pub TiberiumShortScan: i32,
    /// Packed bitfields: IsAutoCrush bits 0..1, IsExplosiveHarvester bits 1..2, IsMineAware bits 2..3.
    pub Bits_IsAutoCrush: u32,
    pub IsCurleyShuffle: bool,
    pub LZScanRadius: i32,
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
    pub fn get_IsAutoCrush(&self) -> u32 {
        (((self.Bits_IsAutoCrush >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAutoCrush(&mut self, value: u32) {
        self.Bits_IsAutoCrush = (self.Bits_IsAutoCrush & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsExplosiveHarvester(&self) -> u32 {
        (((self.Bits_IsAutoCrush >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsExplosiveHarvester(&mut self, value: u32) {
        self.Bits_IsAutoCrush = (self.Bits_IsAutoCrush & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsMineAware(&self) -> u32 {
        (((self.Bits_IsAutoCrush >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMineAware(&mut self, value: u32) {
        self.Bits_IsAutoCrush = (self.Bits_IsAutoCrush & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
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
pub struct SessionClass_SessionPlayerRecorder_Inner {
    pub ID: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SessionClass_SessionPlayerRecorder {
    pub Player: SessionClass_SessionPlayerRecorder_Inner,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionClass {
    pub Players: DynamicVectorClass_SessionClass_SessionPlayerRecorder_ptr_,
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
    /// Packed bitfields: IsTruckCrate bits 0..1.
    pub Bits_IsTruckCrate: u32,
    pub Scenario: i32,
    pub IsTanyaEvac: bool,
    pub Waypoint: [i16; 128],
    pub FadeTimer: i32,
    pub IsFadingColor: bool,
    pub IsFadingBW: bool,
}
impl ScenarioClass {
    #[inline]
    pub fn get_IsTruckCrate(&self) -> u32 {
        (((self.Bits_IsTruckCrate >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTruckCrate(&mut self, value: u32) {
        self.Bits_IsTruckCrate = (self.Bits_IsTruckCrate & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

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
pub unsafe fn BStart_82(mut bench: i32) {}
pub unsafe fn BEnd_83(mut bench: i32) {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MissionControlEntry {
    /// Packed bitfields: IsNoThreat bits 0..1, IsZombie bits 1..2, IsRecruitable bits 2..3, IsRetaliate bits 3..4, IsParalyzed bits 4..5, IsScatter bits 5..6.
    pub Bits_IsNoThreat: u32,
    pub Rate: i32,
}
impl MissionControlEntry {
    #[inline]
    pub fn get_IsNoThreat(&self) -> u32 {
        (((self.Bits_IsNoThreat >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNoThreat(&mut self, value: u32) {
        self.Bits_IsNoThreat = (self.Bits_IsNoThreat & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsZombie(&self) -> u32 {
        (((self.Bits_IsNoThreat >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsZombie(&mut self, value: u32) {
        self.Bits_IsNoThreat = (self.Bits_IsNoThreat & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsRecruitable(&self) -> u32 {
        (((self.Bits_IsNoThreat >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecruitable(&mut self, value: u32) {
        self.Bits_IsNoThreat = (self.Bits_IsNoThreat & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsRetaliate(&self) -> u32 {
        (((self.Bits_IsNoThreat >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRetaliate(&mut self, value: u32) {
        self.Bits_IsNoThreat = (self.Bits_IsNoThreat & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsParalyzed(&self) -> u32 {
        (((self.Bits_IsNoThreat >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsParalyzed(&mut self, value: u32) {
        self.Bits_IsNoThreat = (self.Bits_IsNoThreat & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsScatter(&self) -> u32 {
        (((self.Bits_IsNoThreat >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScatter(&mut self, value: u32) {
        self.Bits_IsNoThreat = (self.Bits_IsNoThreat & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

}

impl MissionControlEntry {
    pub unsafe fn Normal_Delay(this: *const Self) -> i32 {
        return (((15) * (60)) * ((*this).Rate));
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
pub struct ColorRemapEntry {
    pub RemapTable: *const c_void,
}
pub unsafe fn Lepton_To_Pixel_93(mut lepton: i32) -> i32 {
    return (lepton);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Facing32__97_SyncCell<T>(T);
impl<T> std::ops::Deref for Facing32__97_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Facing32__97_SyncCell<T> {}
unsafe impl<T> Send for Facing32__97_SyncCell<T> {}

unsafe fn __static_init_Facing32__97() -> Facing32__97_SyncCell<[u8; 256]> {
    Facing32__97_SyncCell(unsafe {
    [
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 2_u8,
        2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8,
        3_u8, 3_u8, 3_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8,
        5_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8,
        8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 10_u8,
        10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8,
        12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8,
        13_u8, 13_u8, 13_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 15_u8,
        15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8,
        16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8,
        17_u8, 17_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 19_u8, 19_u8,
        19_u8, 19_u8, 19_u8, 19_u8, 19_u8, 19_u8, 19_u8, 19_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8,
        20_u8, 21_u8, 21_u8, 21_u8, 21_u8, 21_u8, 21_u8, 21_u8, 22_u8, 22_u8, 22_u8, 22_u8, 22_u8,
        22_u8, 22_u8, 23_u8, 23_u8, 23_u8, 23_u8, 23_u8, 23_u8, 23_u8, 24_u8, 24_u8, 24_u8, 24_u8,
        24_u8, 24_u8, 24_u8, 25_u8, 25_u8, 25_u8, 25_u8, 25_u8, 25_u8, 25_u8, 26_u8, 26_u8, 26_u8,
        26_u8, 26_u8, 26_u8, 26_u8, 27_u8, 27_u8, 27_u8, 27_u8, 27_u8, 27_u8, 27_u8, 28_u8, 28_u8,
        28_u8, 28_u8, 28_u8, 28_u8, 28_u8, 28_u8, 29_u8, 29_u8, 29_u8, 29_u8, 29_u8, 29_u8, 29_u8,
        29_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 31_u8, 31_u8, 31_u8,
        31_u8, 31_u8, 31_u8, 31_u8, 31_u8, 31_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static Facing32__97: std::sync::OnceLock<Facing32__97_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Facing32__97_get() -> &'static [u8; 256] {
    &Facing32__97.get_or_init(|| unsafe { __static_init_Facing32__97() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Facing32__97_get_mut() -> &'static mut [u8; 256] {
    let cell = Facing32__97.get_or_init(|| unsafe { __static_init_Facing32__97() });
    &mut (*(cell as *const Facing32__97_SyncCell<[u8; 256]> as *mut Facing32__97_SyncCell<[u8; 256]>)).0
}
pub unsafe fn Dir_To_32_98(mut facing: DirType) -> i32 {
    return ((*Facing32__97_get_mut())[(facing as u8) as usize]
        as i32);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rotation16_99_SyncCell<T>(T);
impl<T> std::ops::Deref for Rotation16_99_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rotation16_99_SyncCell<T> {}
unsafe impl<T> Send for Rotation16_99_SyncCell<T> {}

unsafe fn __static_init_Rotation16_99() -> Rotation16_99_SyncCell<[u8; 256]> {
    Rotation16_99_SyncCell(unsafe {  [0_u8; 256]
    })
}

/// The static, initialised exactly once.
pub static Rotation16_99: std::sync::OnceLock<Rotation16_99_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rotation16_99_get() -> &'static [u8; 256] {
    &Rotation16_99.get_or_init(|| unsafe { __static_init_Rotation16_99() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rotation16_99_get_mut() -> &'static mut [u8; 256] {
    let cell = Rotation16_99.get_or_init(|| unsafe { __static_init_Rotation16_99() });
    &mut (*(cell as *const Rotation16_99_SyncCell<[u8; 256]> as *mut Rotation16_99_SyncCell<[u8; 256]>)).0
}
pub unsafe fn Dir_To_16_100(mut facing: DirType) -> i32 {
    return (((*Facing32__97_get_mut())[(facing as u8) as usize]
        as i32)
        / (2));
}
pub unsafe fn Dir_To_8_101(mut facing: DirType) -> i32 {
    return (((*Facing32__97_get_mut())[(facing as u8) as usize]
        as i32)
        / (4));
}
pub type WaypointEnum = u8;
pub const WaypointEnum_WAYPT_HOME: WaypointEnum = 98;
pub const WaypointEnum_WAYPT_REINF: WaypointEnum = 99;
pub const WaypointEnum_WAYPT_SPECIAL: WaypointEnum = 100;
pub const WaypointEnum_WAYPT_COUNT: WaypointEnum = 101;
pub unsafe fn Pixel_To_Lepton_102(mut pixel: i32) -> u16 {
    return ((((((pixel) * (256)) + ((256) / (2)))
        - (if ((pixel) < (0)) { ((256) - (1)) } else { 0 }))
        / (256)) as u16);
}
pub unsafe fn Coord_Add_103(mut coord1: u32, mut coord2: u32) -> u32 {
    let mut x: i32 = ((((((coord1) >> (16)) & (65535_u32)) as i16) as i32)
        + (((((coord2) >> (16)) & (65535_u32)) as i16) as i32));
    let mut y: i32 =
        (((((coord1) & (65535_u32)) as i16) as i32) + ((((coord2) & (65535_u32)) as i16) as i32));
    return (((((x as u16) as i32) << (16)) | ((y as u16) as i32)) as u32);
}
pub unsafe fn Coord_Snap_104(mut coord: u32) -> u32 {
    return (((coord) & (4278255360_u32)) | (8388736_u32));
}
pub unsafe fn Coord_Sub_105(mut coord1: u32, mut coord2: u32) -> u32 {
    let mut x: i32 = ((((((coord1) >> (16)) & (65535_u32)) as i16) as i32)
        - (((((coord2) >> (16)) & (65535_u32)) as i16) as i32));
    let mut y: i32 =
        (((((coord1) & (65535_u32)) as i16) as i32) - ((((coord2) & (65535_u32)) as i16) as i32));
    return (((((x as u16) as i32) << (16)) | ((y as u16) as i32)) as u32);
}
pub unsafe fn XYP_Coord_106(mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        let _x: i32 = ((unsafe { Pixel_To_Lepton_102(x) }) as i32);
        let _y: i32 = ((unsafe { Pixel_To_Lepton_102(y) }) as i32);
        XY_Coord_107(_x, _y)
    });
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AdjacentCoord__108_SyncCell<T>(T);
impl<T> std::ops::Deref for AdjacentCoord__108_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AdjacentCoord__108_SyncCell<T> {}
unsafe impl<T> Send for AdjacentCoord__108_SyncCell<T> {}

unsafe fn __static_init_AdjacentCoord__108() -> AdjacentCoord__108_SyncCell<[u32; 8]> {
    AdjacentCoord__108_SyncCell(unsafe {
        [
            4278190080_u32,
            4278190336_u32,
            256_u32,
            16777472_u32,
            16777216_u32,
            16842496_u32,
            65280_u32,
            4278255360_u32,
        ]

    })
}

/// The static, initialised exactly once.
pub static AdjacentCoord__108: std::sync::OnceLock<AdjacentCoord__108_SyncCell<[u32; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCoord__108_get() -> &'static [u32; 8] {
    &AdjacentCoord__108.get_or_init(|| unsafe { __static_init_AdjacentCoord__108() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCoord__108_get_mut() -> &'static mut [u32; 8] {
    let cell = AdjacentCoord__108.get_or_init(|| unsafe { __static_init_AdjacentCoord__108() });
    &mut (*(cell as *const AdjacentCoord__108_SyncCell<[u32; 8]> as *mut AdjacentCoord__108_SyncCell<[u32; 8]>)).0
}
pub unsafe fn Adjacent_Cell_109(mut coord: u32, mut dir: FacingType) -> u32 {
    return (unsafe {
        Coord_Snap_104(
            (unsafe {
                Coord_Add_103(
                    (*AdjacentCoord__108_get_mut())
                        [((dir as i32) & (7)) as usize],
                    coord,
                )
            }),
        )
    });
}
pub unsafe fn Direction256_110(mut coord1: u32, mut coord2: u32) -> DirType {
    let mut dx: i32 = ((unsafe { Coord_X_111(coord2) }) - (unsafe { Coord_X_111(coord1) }));
    let mut dy: i32 = ((unsafe { Coord_Y_112(coord2) }) - (unsafe { Coord_Y_112(coord1) }));
    if ((dx) == (0)) && ((dy) == (0)) {
        return ((0) as DirType);
    }
    if ((dx) >= (0)) && ((dy) >= (0)) {
        return ((if ((dx) >= (dy)) { 64 } else { 32 }) as DirType);
    }
    if ((dx) < (0)) && ((dy) >= (0)) {
        return ((if ((dx) <= (-dy)) { 96 } else { 32 }) as DirType);
    }
    if ((dx) < (0)) && ((dy) < (0)) {
        return ((if ((dx) <= (dy)) { 96 } else { 160 }) as DirType);
    }
    return ((if ((dx) >= (-dy)) { 64 } else { 160 }) as DirType);
}
pub unsafe fn Direction_113(mut coord1: u32, mut coord2: u32) -> DirType {
    return (unsafe { Direction256_110(coord1, coord2) });
}
pub unsafe fn Direction_114(mut cell1: i16, mut cell2: i16) -> DirType {
    return (unsafe {
        let _coord1: u32 = (unsafe { Coord_Cell_115(cell1) });
        let _coord2: u32 = (unsafe { Coord_Cell_115(cell2) });
        Direction256_110(_coord1, _coord2)
    });
}
pub unsafe fn Direction_116(mut target: u16) -> DirType {
    let mut t: *mut TechnoClass = (unsafe { As_Techno_117(target) });
    return if !(t).is_null() {
        (unsafe { Direction256_110(0_u32, (*t).Coord) })
    } else {
        ((0) as DirType)
    };
}
pub unsafe fn Direction_118(mut object: *const ObjectClass) -> DirType {
    return if !(object).is_null() {
        (unsafe { Direction256_110(0_u32, (*object).Coord) })
    } else {
        ((0) as DirType)
    };
}
pub unsafe fn Adjacent_Cell_119(mut cell: i16, mut dir: DirType) -> i16 {
    return (unsafe {
        Coord_Cell_78(
            (unsafe {
                Adjacent_Cell_109(
                    (unsafe { Coord_Cell_115(cell) }),
                    ((((dir as i32) >> (5)) & (7)) as FacingType),
                )
            }),
        )
    });
}
pub unsafe fn Fixed_To_Cardinal_120(mut base: u32, mut fixed: u32) -> u32 {
    return ((0) as u32);
}
pub unsafe fn operator_add_121(mut a: DirType, mut b: DirType) -> DirType {
    return ((((a as i32) + (b as i32)) & (255)) as DirType);
}
pub unsafe fn ABS_122(mut v: i32) -> i32 {
    return if ((v) < (0)) { -v } else { v };
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GroundTypeRecorder_GroundEntry {
    pub Cost: [i32; 16],
}
impl Default for GroundTypeRecorder_GroundEntry {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GroundTypeRecorder_GroundEntry =
                    std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GroundTypeRecorder {
    pub Entries: [GroundTypeRecorder_GroundEntry; 16],
}
impl GroundTypeRecorder {
    pub unsafe fn operator_index_1(
        this: *mut Self,
        mut index: i32,
    ) -> *mut GroundTypeRecorder_GroundEntry {
        return &mut ((*this).Entries[(index) as usize]);
    }
    pub unsafe fn operator_index_2(
        this: *const Self,
        mut index: i32,
    ) -> *const GroundTypeRecorder_GroundEntry {
        return &((*this).Entries[(index) as usize]);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MFCD {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerTypeClass {
    pub Type: i32,
    pub IniName: [c_char; 24],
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
pub struct SmudgeTypeClass {
    pub Type: i32,
    /// Packed bitfields: IsBib bits 0..1.
    pub Bits_IsBib: u32,
}
impl SmudgeTypeClass {
    #[inline]
    pub fn get_IsBib(&self) -> u32 {
        (((self.Bits_IsBib >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBib(&mut self, value: u32) {
        self.Bits_IsBib = (self.Bits_IsBib & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl Default for SmudgeTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeTypeClass = std::mem::zeroed();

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
    /// Packed bitfields: IsJurassic bits 0..1, IsCaptureTheFlag bits 1..2, IsVisceroids bits 2..3, IsEarlyWin bits 3..4.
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
pub unsafe fn Coord_X_111(mut coord: u32) -> i32 {
    return ((((coord) >> (16)) & (65535_u32)) as i32);
}
pub unsafe fn Coord_Y_112(mut coord: u32) -> i32 {
    return ((((coord) >> (0)) & (65535_u32)) as i32);
}
pub unsafe fn Cell_X_189(mut cell: i16) -> i32 {
    return (((cell as u16) as i32) & (63));
}
pub unsafe fn Cell_Y_190(mut cell: i16) -> i32 {
    return ((((cell as u16) as i32) >> (6)) & (63));
}
pub unsafe fn XY_Cell_191(mut x: i32, mut y: i32) -> i16 {
    return (((((y) & (63)) << (6)) | ((x) & (63))) as i16);
}
pub unsafe fn XY_Coord_107(mut x: i32, mut y: i32) -> u32 {
    return (((((x) & (65535)) as u32) << (16)) | (((y) & (65535)) as u32));
}
pub unsafe fn Cell_Coord_192(mut cell: i16) -> u32 {
    return (unsafe {
        let _x: i32 = (unsafe { Cell_X_189(cell) });
        let _y: i32 = (unsafe { Cell_Y_190(cell) });
        XY_Coord_107(_x, _y)
    });
}
pub unsafe fn Coord_Cell_78(mut coord: u32) -> i16 {
    let mut value: u32 = coord;
    return (((((value) >> (8)) & (255_u32)) | (((value) >> (26)) & (63_u32))) as i16);
}
pub unsafe fn Coord_Move_193(mut coord: u32, mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        let _x: i32 = ((unsafe { Coord_X_111(coord) }) + (x));
        let _y: i32 = ((unsafe { Coord_Y_112(coord) }) + (y));
        XY_Coord_107(_x, _y)
    });
}
pub unsafe fn Cell_To_Lepton_194(mut cell: i16) -> i32 {
    return (cell as i32);
}
pub unsafe fn Random_Pick_195(mut low: FacingType, mut high: FacingType) -> FacingType {
    return (low);
}
pub unsafe fn Random_Pick_196(mut low: i32, mut high: i32) -> i32 {
    return (low);
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut type_: StructType) -> *const BuildingTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_181))
            [(type_ as i32) as usize]);
    }
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut type_: UnitType) -> *const UnitTypeClass {
        return &(*(unsafe {
            TFixedIHeapClass_UnitTypeClass_::operator_index_8(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypes_182)),
                (type_ as i32),
            )
        }));
    }
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut type_: InfantryType) -> *const InfantryTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_183))
            [(type_ as i32) as usize]);
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut type_: AircraftType) -> *const AircraftTypeClass {
        return &(*(unsafe {
            TFixedIHeapClass_AircraftTypeClass_::operator_index_8(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypes_184)),
                (type_ as i32),
            )
        }));
    }
}
impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: HousesType) -> *const HouseTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_180))
            [(house as i32) as usize]);
    }
}
impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_188))
            [(type_ as i32) as usize]);
    }
}
#[repr(C)]

pub struct AircraftClass {
    pub ID: i32,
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
    pub State: anon_57,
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
    pub SaveLoadPadding_FootClass: [u8; 16],
    pub Speed_AircraftClass: i32,
    pub SpeedBias_AircraftClass: fixed,
    pub XFormOffset_AircraftClass: i32,
    pub YFormOffset_AircraftClass: i32,
    pub NavCom_AircraftClass: u16,
    pub SuspendedNavCom_AircraftClass: u16,
    pub NavQueue_AircraftClass: [u16; 10],
    pub Team_AircraftClass: CCPtr_TeamClass_,
    pub Group_AircraftClass: u8,
    pub Member_AircraftClass: *mut FootClass,
    pub Path_AircraftClass: [FacingType; 9],
    pub PathThreshhold_AircraftClass: MoveType,
    pub PathDelay_AircraftClass: CDTimerClass_FrameTimerClass_,
    pub TryTryAgain_AircraftClass: i32,
    pub BaseAttackTimer_AircraftClass: CDTimerClass_FrameTimerClass_,
    pub FormationSpeed_AircraftClass: SpeedType,
    pub FormationMaxSpeed_AircraftClass: MPHType,
    pub HeadToCoord_AircraftClass: u32,
    pub Class: CCPtr_AircraftTypeClass_,
    pub SecondaryFacing: FacingClass,
    pub Passenger: bool,
    Bits: u32,
    Jitter: u8,
    SightTimer: CDTimerClass_FrameTimerClass_,
    AttacksRemaining: c_char,
    SaveLoadPadding_AircraftClass: [u8; 32],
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
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLanding(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTakingOff(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTakingOff(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsHoming(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHoming(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsHovering(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHovering(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

}

impl AircraftClass {
pub unsafe fn operator_new_2(
        mut _a0: usize,
        mut ptr: *mut c_void,
    ) -> *mut c_void {
        return (ptr);
    }
pub unsafe fn to_AircraftType(this: *const Self) -> AircraftType {
        return (*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .Type;
    }
pub unsafe fn construct_3(this: *mut Self, mut classid: AircraftType, mut house: HousesType) {
        (*this).RTTI = RTTIType_RTTI_AIRCRAFT;
        CCPtr_AircraftTypeClass_::construct_2(
            &raw mut (*this).Class,
            (unsafe {
                TFixedIHeapClass_AircraftTypeClass_::Ptr_10(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypes_184)),
                    (classid as i32),
                )
            }),
        );
        (&raw mut (*this).SecondaryFacing).write((*this).PrimaryFacing);
        (&raw mut (*this).Passenger).write(false);
        (*this).set_IsLanding((false as u32));
        (*this).set_IsTakingOff((false as u32));
        (*this).set_IsHoming(0_u32);
        (*this).set_IsHovering((false as u32));
        (&raw mut (*this).Jitter).write(0_u8);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).SightTimer, 0_u32);
        (&raw mut (*this).AttacksRemaining).write((1 as c_char));
        (&raw mut (*this).SaveLoadPadding_AircraftClass).write([0_u8; 32]);
        (*this).set_IsSecondShot( (!(unsafe {
            TechnoTypeClass::Is_Two_Shooter(
                &raw const (*((unsafe {
                    CCPtr_AircraftTypeClass_::operator_arrow(&raw const (*this).Class)
                } as *const TechnoTypeClass))),
            )
        }) as u32));
        (unsafe {
            let _techno: *mut TechnoClass = (this as *mut TechnoClass);
            HouseClass::Tracking_Add(
                &raw mut (*(unsafe {
                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                })),
                _techno,
            )
        });
        (*this).Ammo =
            (*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .MaxAmmo;
        (*this).Height = (anon_56_FLIGHT_LEVEL as i32);
        (*this).Strength =
            ((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .MaxStrength as i16);
        (*this).NavCom = (0_u16);
    }
pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        CCPtr_AircraftTypeClass_::construct_1(&raw mut (*this).Class, x);
        FacingClass::construct_1(&raw mut (*this).SecondaryFacing, x);
        (&raw mut (*this).Passenger).write(false);
        (*this).set_IsLanding(0_u32);
        (*this).set_IsTakingOff(0_u32);
        (*this).set_IsHoming(0_u32);
        (*this).set_IsHovering(0_u32);
        (&raw mut (*this).Jitter).write(0_u8);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).SightTimer, x);
        (&raw mut (*this).AttacksRemaining).write((0 as c_char));
        (&raw mut (*this).SaveLoadPadding_AircraftClass).write([0_u8; 32]);
    }
pub unsafe fn INI_Name() -> *mut c_char {
        return (c"AIRCRAFT".as_ptr()).cast_mut();
    }
pub unsafe fn operator_new_1(mut _a0: usize) -> *mut c_void {
        let mut ptr: *mut c_void = ((unsafe {
            TFixedIHeapClass_AircraftClass_::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
            )
        }) as *mut c_void);
        if !(ptr).is_null() {
            (unsafe { AbstractClass::Set_Active(&raw mut (*(ptr as *mut AircraftClass as *mut AbstractClass))) });
        }
        return (ptr);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut AircraftClass)).set_IsActive( (false as u32));
        }
        (unsafe {
            TFixedIHeapClass_AircraftClass_::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                (ptr as *mut AircraftClass),
            )
        });
    }
unsafe fn Unlimbo(&mut self, mut coord: u32, mut dir: DirType) -> bool {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *mut AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (unsafe { FootClass::Unlimbo((self as *mut AircraftClass as *mut FootClass), coord, dir) }) {
            if (((unsafe {
                AircraftClass::to_AircraftType(&raw const (*(self as *mut AircraftClass)))
            }) as i32)
                == (AircraftType_AIRCRAFT_BADGER as i32))
                || ((!(((*(unsafe {
                    CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                }))
                .PrimaryWeapon)
                    .is_null()))
                    && ((*(*(unsafe {
                        CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                    }))
                    .PrimaryWeapon).get_IsCamera()
                        != 0))
            {self.set_IsALoaner( (true as u32));
            }
            match (
                {
                    ((1_i64)
                        << ((*(unsafe {
                            CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .Type as i32))
                },
                &mut ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                    .AScan),
            ) {
                (__tmp_30, __tmp_31) => {
                    (*__tmp_31) = (((*__tmp_31) as i64) | __tmp_30) as u32;
                }
            };
            match (
                {
                    ((1_i64)
                        << ((*(unsafe {
                            CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .Type as i32))
                },
                &mut ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                    .ActiveAScan),
            ) {
                (__tmp_32, __tmp_33) => {
                    (*__tmp_33) = (((*__tmp_33) as i64) | __tmp_32) as u32;
                }
            };
            if (unsafe { CargoClass::Is_Something_Attached((self as *mut AircraftClass as *mut CargoClass)) }) {
                self.Ammo = 0;
                self.Passenger = true;
            }
            self.SecondaryFacing = {
                let mut __v: FacingClass = std::mem::zeroed();
                FacingClass::construct_2(&raw mut __v, dir);
                __v
            };
            if !((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFixedWing()
                != 0)
            {
                (unsafe { StageClass::Set_Rate((self as *mut AircraftClass as *mut StageClass), 1) });
                (unsafe { StageClass::Set_Stage((self as *mut AircraftClass as *mut StageClass), 0) });
            }
            if ((self.Height) == (anon_56_FLIGHT_LEVEL as i32)) {
                (unsafe { self.Set_Speed(255) });
            } else {
                (unsafe { self.Set_Speed(0) });
            }
            return (true);
        }
        return (false);
    }
pub unsafe fn Shape_Number(this: *const Self) -> i32 {
        let mut shapenum: i32 = 0;
        'switch: {
            match {
                (*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const (*this).Class) }))
                    .Rotation
            } {
                __v if __v == 32 => {
                    shapenum = (*std::cell::LazyCell::force_mut(&mut *&raw mut BodyShape_79))[(unsafe {
                        Dir_To_32_98(
                            (unsafe {
                                FacingClass::to_DirType(&raw const (*this).SecondaryFacing)
                            }),
                        )
                    })
                        as usize];
                    break 'switch;
                }
                __v if __v == 16 => {
                    shapenum = (((*std::cell::LazyCell::force_mut(&mut *&raw mut BodyShape_79))[((unsafe {
                        Dir_To_16_100(
                            (unsafe {
                                FacingClass::to_DirType(&raw const (*this).SecondaryFacing)
                            }),
                        )
                    })
                        * (2))
                        as usize])
                        / (2));
                    break 'switch;
                }
                __v if __v == 8 => {
                    shapenum = (((*std::cell::LazyCell::force_mut(&mut *&raw mut BodyShape_79))[((unsafe {
                        Dir_To_8_101(
                            (unsafe {
                                FacingClass::to_DirType(&raw const (*this).SecondaryFacing)
                            }),
                        )
                    })
                        * (4))
                        as usize])
                        / (4));
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        if !(unsafe { DoorClass::Is_Door_Closed((this as *mut DoorClass)) }) {
            shapenum = (((*(unsafe {
                CCPtr_AircraftTypeClass_::operator_arrow(&raw const (*this).Class)
            }))
            .Rotation)
                + (unsafe { DoorClass::Door_Stage((this as *mut DoorClass)) }));
        }
        return (shapenum);
    }
unsafe fn Draw_It(&self, x: i32, y: i32, window: WindowNumberType) {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_13(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *const AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        let shapefile: *const c_void = (unsafe { Get_Image_Data_242() }).cast_const();
        if !(!(shapefile).is_null()) {
            return;
        }
        let mut shapenum: i32 =
            (unsafe { AircraftClass::Shape_Number((self as *const AircraftClass)) });
        let mut rotation: DirType = DirType_DIR_N;
        if (((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) }))
            .Rotation)
            == (16))
        {
            rotation = (((*Rotation16_99_get_mut())
                [(unsafe { FacingClass::to_DirType(&raw const self.SecondaryFacing) }) as usize])
                as DirType);
        }
        let mut jitter: i32 = 0;
        if ((self.Height) == (anon_56_FLIGHT_LEVEL as i32))
            && (((unsafe { FlyClass::Get_Speed((self as *const AircraftClass as *const FlyClass)) }) as i32) < (3))
        {
            jitter = (*_jitter_243_get_mut())
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53)) % (16)) as usize];
        }
        if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32)) {
            (unsafe {
                TechnoClass::Techno_Draw_Object((self as *const AircraftClass as *const TechnoClass),
                    shapefile,
                    shapenum,
                    x,
                    ((y) + (jitter)),
                    window,
                    rotation,
                    256,
                )
            });
            if (((unsafe { TechnoClass::Visual_Character((self as *const AircraftClass as *const TechnoClass), false) })
                as i32)
                <= (VisualType_VISUAL_DARKEN as i32))
            {
                (unsafe {
                    CC_Draw_Shape_244((self as *const AircraftClass as *const ObjectClass),
                        shapefile,
                        shapenum,
                        ((x) + (1)),
                        ((y) + (2)),
                        window,
                        ((((8) | (2)) | (4)) | (1)),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingShade_76)),
                        std::ptr::null(),
                    )
                });
            }
        } else {
            if (((unsafe { TechnoClass::Visual_Character((self as *const AircraftClass as *const TechnoClass), false) })
                as i32)
                <= (VisualType_VISUAL_DARKEN as i32))
            {
                (unsafe {
                    CC_Draw_Shape_244((self as *const AircraftClass as *const ObjectClass),
                        shapefile,
                        shapenum,
                        ((x) + (1)),
                        ((y) + (2)),
                        window,
                        ((((8) | (2)) | (4)) | (1)),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingShade_76)),
                        std::ptr::null(),
                    )
                });
            }
            (unsafe {
                TechnoClass::Techno_Draw_Object((self as *const AircraftClass as *const TechnoClass),
                    shapefile,
                    shapenum,
                    x,
                    ((y) + (jitter)),
                    window,
                    rotation,
                    256,
                )
            });
        }
        if ((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) })).get_IsRotorEquipped()
            != 0)
        {
            (unsafe {
                AircraftClass::Draw_Rotors(
                    (self as *const AircraftClass),
                    x,
                    ((y) + (jitter)),
                    window,
                )
            });
        }
        (unsafe {
            let _y: i32 = ((y) - (unsafe { Lepton_To_Pixel_93(self.Height) }));
            TechnoClass::Draw_It((self as *const AircraftClass as *const TechnoClass), x, _y, window)
        });
    }
pub unsafe fn Draw_Rotors(
        this: *const Self,
        mut x: i32,
        mut y: i32,
        mut window: WindowNumberType,
    ) {
        let mut flags: i32 = ((2) | (4));
        let mut shapenum: i32 = 0_i32;
        if (((*this).Height) == (0)) {
            shapenum = (((unsafe { StageClass::Fetch_Stage((this as *mut StageClass)) }) % (8)) + (4));
            flags = ((flags) | (16));
        } else {
            shapenum = ((unsafe { StageClass::Fetch_Stage((this as *mut StageClass)) }) % (4));
            flags = (((flags) | (1)) | (8));
        }
        if (((unsafe { AircraftClass::to_AircraftType(&raw const (*this)) }) as i32)
            == (AircraftType_AIRCRAFT_TRANSPORT as i32))
        {
            let mut _stretch: [i32; 8] = [8, 9, 10, 9, 8, 9, 10, 9];
            let mut xx: i16 = (x as i16);
            let mut yy: i16 = (((y) - (unsafe { Lepton_To_Pixel_93((*this).Height) })) as i16);
            let mut face: FacingType = (unsafe {
                Dir_Facing_256(
                    (unsafe { FacingClass::to_DirType(&raw const (*this).SecondaryFacing) }),
                )
            });
            (unsafe {
                Move_Point_257(
                    &mut xx,
                    &mut yy,
                    (unsafe { FacingClass::Current(&raw const (*this).SecondaryFacing) }),
                    (_stretch[(face) as usize] as u16),
                )
            });
            (unsafe {
                CC_Draw_Shape_258((this as *const ObjectClass),
                    c"RROTOR".as_ptr(),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut RRotorData_71)),
                    shapenum,
                    (xx as i32),
                    ((yy as i32) - (2)),
                    window,
                    flags,
                    std::ptr::null(),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadow_77)),
                )
            });
            (unsafe {
                Move_Point_257(
                    &mut xx,
                    &mut yy,
                    (unsafe {
                        let _a: DirType =
                            (unsafe { FacingClass::Current(&raw const (*this).SecondaryFacing) });
                        operator_add_121(_a, DirType_DIR_S)
                    }),
                    (((_stretch[(face) as usize]) * (2)) as u16),
                )
            });
            (unsafe {
                CC_Draw_Shape_258((this as *const ObjectClass),
                    c"LROTOR".as_ptr(),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut LRotorData_70)),
                    shapenum,
                    (xx as i32),
                    ((yy as i32) - (2)),
                    window,
                    flags,
                    std::ptr::null(),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadow_77)),
                )
            });
        } else {
            (unsafe {
                let _object: *const ObjectClass = (this as *const ObjectClass);
                let _y: i32 = (((y) - (unsafe { Lepton_To_Pixel_93((*this).Height) })) - (2));
                CC_Draw_Shape_258(
                    _object,
                    c"RROTOR".as_ptr(),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut RRotorData_71)),
                    shapenum,
                    x,
                    _y,
                    window,
                    flags,
                    std::ptr::null(),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadow_77)),
                )
            });
        }
    }
pub unsafe fn Read_INI(ini: *mut CCINIClass) {
        let mut air: *mut AircraftClass = std::ptr::null_mut();
        let mut inhouse: HousesType = (0 as c_char);
        let mut classid: AircraftType = (0 as c_char);
        let mut buf: [c_char; 128] = [(0 as c_char); 128];
        let mut counter: i32 = (unsafe {
            CCINIClass::Entry_Count(
                &raw mut (*ini),
                (unsafe { AircraftClass::INI_Name() }).cast_const(),
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (counter)) {
                'for_body: {
                    let mut entry: *const c_char = (unsafe {
                        CCINIClass::Get_Entry(
                            &raw mut (*ini),
                            (unsafe { AircraftClass::INI_Name() }).cast_const(),
                            index,
                        )
                    });
                    (unsafe {
                        let _buffer: *mut c_char = buf.as_mut_ptr();
                        let _size: i32 = (((::std::mem::size_of::<[c_char; 128]>() as usize)
                            .wrapping_sub(1_usize))
                            as i32);
                        CCINIClass::Get_String_16(
                            &raw mut (*ini),
                            (unsafe { AircraftClass::INI_Name() }).cast_const(),
                            entry,
                            std::ptr::null(),
                            _buffer,
                            _size,
                        )
                    });
                    inhouse = (unsafe {
                        HouseTypeClass::From_Name(
                            (unsafe { strtok_259(buf.as_mut_ptr(), c",".as_ptr()) }).cast_const(),
                        )
                    });
                    if ((inhouse as i32) != (HousesType_HOUSE_NONE as i32)) {
                        classid = (unsafe {
                            AircraftTypeClass::From_Name(
                                (unsafe { strtok_259(std::ptr::null_mut(), c",".as_ptr()) })
                                    .cast_const(),
                            )
                        });
                        if ((classid as i32) != (AircraftType_AIRCRAFT_NONE as i32)) {
                            if !((unsafe { HouseClass::As_Pointer(inhouse) }).is_null()) {
                                air = {
                                    let mut __p: *mut AircraftClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    AircraftClass::construct_3(__p, classid, inhouse);
                                    __p
                                };
                                if !(air).is_null() {
                                    let mut coord: u32 = 0_u32;
                                    let mut strength: i32 = 0_i32;
                                    let mut dir: DirType = 0_u8;
                                    let mut token: *mut c_char = (unsafe {
                                        strtok_259(std::ptr::null_mut(), c",".as_ptr())
                                    });
                                    if !(token).is_null() {
                                        strength = (unsafe { cnc_atoi((token).cast_const()) });
                                    } else {
                                        strength = 0;
                                    }
                                    token = (unsafe {
                                        strtok_259(std::ptr::null_mut(), c",".as_ptr())
                                    });
                                    if !(token).is_null() {
                                        coord = (unsafe {
                                            Cell_Coord_192(
                                                ((unsafe { cnc_atoi((token).cast_const()) })
                                                    as i16),
                                            )
                                        });
                                    } else {
                                        coord = 4294967295_u32;
                                    }
                                    token = (unsafe {
                                        strtok_259(std::ptr::null_mut(), c",".as_ptr())
                                    });
                                    if !(token).is_null() {
                                        dir = ((unsafe { cnc_atoi((token).cast_const()) })
                                            as DirType);
                                    } else {
                                        dir = DirType_DIR_N;
                                    }
                                    if !(unsafe {
                                        MapClass::In_Radar_21(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_129,
                                            )),
                                            (unsafe { Coord_Cell_78(coord) }),
                                        )
                                    }) {
                                        {
                                            let mut __p = air;
                                            if !__p.is_null() {

                                                ::std::mem::drop(Box::from_raw(__p))
                                            }
                                        };
                                    } else {
                                        (*air).Strength = ((unsafe {
                                            let _lvalue: i32 = ((*(unsafe {
                                                CCPtr_AircraftTypeClass_::operator_arrow(
                                                    &raw const (*air).Class,
                                                )
                                            }))
                                            .MaxStrength
                                                as i32);
                                            let mut _rvalue: fixed = std::mem::zeroed();
                                            fixed::construct_4(&raw mut _rvalue, strength, 256);
                                            operator_mul_17(_lvalue, &mut _rvalue)
                                        })
                                            as i16);
                                        if (unsafe { (*air).Unlimbo(coord, dir) }) {
                                            (unsafe {
                                                MissionClass::Assign_Mission(&raw mut (*( air as *mut MissionClass)),
                                                    (unsafe {
                                                        MissionClass::Mission_From_Name(
                                                            (unsafe {
                                                                strtok_259(
                                                                    std::ptr::null_mut(),
                                                                    c",\n\r".as_ptr(),
                                                                )
                                                            })
                                                            .cast_const(),
                                                        )
                                                    }),
                                                )
                                            });
                                        } else {
                                            {
                                                let mut __p = air;
                                                if !__p.is_null() {

                                                    ::std::mem::drop(Box::from_raw(__p))
                                                }
                                            };
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                index.postfix_inc();
            }
        }
    }
unsafe fn Mission_Hunt(&mut self) -> i32 {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *mut AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if ((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFixedWing()
            != 0)
        {
            if ((self.TarCom as i32) != (self.NavCom as i32)) {
                (unsafe {
                    let _target: u16 = self.TarCom;
                    self.Assign_Destination(_target)
                });
            };
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*LOOK_FOR_TARGET_214_get_mut()) =>
                    {
                        if (unsafe { Target_Legal_204(self.TarCom) }) {
                            self.Status =
                                ((*TAKE_OFF_215_get_mut())
                                    as c_char);
                            return (1);
                        } else {
                            if !(unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) }) {
                                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_135))
                                    .Type as i32)
                                    != (GameEnum_GAME_NORMAL as i32))
                                {
                                    (unsafe {
                                        let _target: u16 = (unsafe {
                                            FootClass::Greatest_Threat((self as *mut AircraftClass as *mut FootClass),
                                                ThreatType_THREAT_TIBERIUM,
                                            )
                                        });
                                        TechnoClass::Assign_Target((self as *mut AircraftClass as *mut TechnoClass),
                                            _target,
                                        )
                                    });
                                }
                                if !(unsafe { Target_Legal_204(self.TarCom) }) {
                                    (unsafe {
                                        let _target: u16 = (unsafe {
                                            FootClass::Greatest_Threat((self as *mut AircraftClass as *mut FootClass),
                                                ThreatType_THREAT_NORMAL,
                                            )
                                        });
                                        TechnoClass::Assign_Target((self as *mut AircraftClass as *mut TechnoClass),
                                            _target,
                                        )
                                    });
                                }
                                if (!(unsafe { Target_Legal_204(self.TarCom) }))
                                    && (!(unsafe {
                                        CCPtr_TeamClass_::Is_Valid(&raw const self.Team)
                                    }))
                                {
                                    (unsafe { self.Enter_Idle_Mode(false) });
                                }
                            }
                        }
                        break 'switch;
                    }
                    __v if __v
                        == (*TAKE_OFF_215_get_mut()) =>
                    {
                        if (unsafe {
                            AircraftClass::Process_Take_Off((self as *mut AircraftClass))
                        }) {
                            self.set_IsTakingOff( (false as u32));
                            (unsafe { self.Set_Speed(255) });
                            if (unsafe {
                                RadioClass::In_Radio_Contact((self as *mut AircraftClass as *mut RadioClass))
                            }) {
                                (unsafe {
                                    RadioClass::Transmit_Message_17((self as *mut AircraftClass as *mut RadioClass),
                                        RadioMessageType_RADIO_OVER_OUT,
                                    )
                                });
                            }
                            self.Status = ((*FLY_TO_TARGET_216_get_mut()) as c_char);
                        }
                        return (1);
                    }
                    __v if __v
                        == (*FLY_TO_TARGET_216_get_mut()) =>
                    {
                        'switch_2: {
                            match {
                                ((unsafe {
                                    let _target: u16 = self.TarCom;
                                    self.Can_Fire(_target, 0)
                                }) as i32)
                            } {
                                __v if __v == (FireErrorType_FIRE_FACING as i32) => {
                                    if (unsafe {
                                        let _target: u16 = self.TarCom;
                                        TechnoClass::In_Range_59((self as *mut AircraftClass as *mut TechnoClass),
                                            _target,
                                            0,
                                            true,
                                        )
                                    }) || (self.Passenger)
                                    {
                                        return ((15) * (2));
                                    }
                                    if (!((unsafe {
                                        FacingClass::Is_Rotating(&raw const self.PrimaryFacing)
                                    }) != 0))
                                        && (unsafe { Target_Legal_204(self.TarCom) })
                                    {
                                        (unsafe {
                                            let _facing: DirType =
                                                (unsafe { Direction_116(self.TarCom) });
                                            FacingClass::Set_Desired(
                                                &raw mut self.PrimaryFacing,
                                                _facing,
                                            )
                                        });
                                    }
                                    break 'switch_2;
                                }
                                __v if __v == (FireErrorType_FIRE_AMMO as i32) => {
                                    self.Status = ((*REGROUP_218_get_mut())
                                        as c_char);
                                    break 'switch_2;
                                }
                                __v if __v == (FireErrorType_FIRE_CANT as i32)
                                    || __v == (FireErrorType_FIRE_ILLEGAL as i32) =>
                                {
                                    if ((self.Mission as i32)
                                        == (MissionType_MISSION_ATTACK as i32))
                                    {
                                        self.Status = ((*REGROUP_218_get_mut())
                                            as c_char);
                                    } else {
                                        self.Status = ((*LOOK_FOR_TARGET_214_get_mut())
                                            as c_char);
                                    }
                                    break 'switch_2;
                                }
                                __v if __v == (FireErrorType_FIRE_OK as i32) => {
                                    self.Status = ((*DROP_BOMBS_217_get_mut())
                                        as c_char);
                                    return (1);
                                }
                                _ => {
                                    if (!((unsafe {
                                        FacingClass::Is_Rotating(&raw const self.PrimaryFacing)
                                    }) != 0))
                                        && (unsafe { Target_Legal_204(self.TarCom) })
                                    {
                                        (unsafe {
                                            let _facing: DirType =
                                                (unsafe { Direction_116(self.TarCom) });
                                            FacingClass::Set_Desired(
                                                &raw mut self.PrimaryFacing,
                                                _facing,
                                            )
                                        });
                                    }
                                    break 'switch_2;
                                }
                            }
                        };
                        return ((15) / (2));
                    }
                    __v if __v
                        == (*DROP_BOMBS_217_get_mut()) =>
                    {
                        let mut targ: u16 = 0_u16;
                        'switch_3: {
                            match {
                                ((unsafe {
                                    let _target: u16 = self.TarCom;
                                    self.Can_Fire(_target, 0)
                                }) as i32)
                            } {
                                __v if __v == (FireErrorType_FIRE_OK as i32) => {
                                    targ = (unsafe {
                                        As_Target_219(
                                            (unsafe {
                                                let _coord: u32 = (unsafe {
                                                    ObjectClass::Center_Coord((self as *mut AircraftClass as *mut ObjectClass),
                                                    )
                                                });
                                                let _dir: DirType = (unsafe {
                                                    FacingClass::to_DirType(
                                                        &raw const self.SecondaryFacing,
                                                    )
                                                });
                                                let _distance: i32 = ((unsafe {
                                                    TechnoClass::Weapon_Range((self as *mut AircraftClass as *const TechnoClass),
                                                        0,
                                                    )
                                                }) - (512));
                                                Coord_Move_46(_coord, _dir, _distance)
                                            }),
                                        )
                                    });
                                    if !(((*(unsafe {
                                        CCPtr_AircraftTypeClass_::operator_arrow(
                                            &raw const self.Class,
                                        )
                                    }))
                                    .PrimaryWeapon)
                                        .is_null())
                                    {
                                        if ((*(*(unsafe {
                                            CCPtr_AircraftTypeClass_::operator_arrow(
                                                &raw const self.Class,
                                            )
                                        }))
                                        .PrimaryWeapon).get_IsCamera()
                                            != 0)
                                        {
                                            self.Status = ((*REGROUP_218_get_mut())
                                                as c_char);
                                        } else {
                                            (unsafe {
                                                let _threat: u32 = self.Coord;
                                                CellClass::Incoming(
                                                    &raw mut (*(unsafe {
                                                        MapClass :: operator_index_6 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_129)) , ( unsafe { As_Cell_207 ( self . TarCom , ) } ) , )
                                                    })),
                                                    _threat,
                                                    true,
                                                    false,
                                                )
                                            });
                                        }
                                        if (!(((*(*(unsafe {
                                            CCPtr_AircraftTypeClass_::operator_arrow(
                                                &raw const self.Class,
                                            )
                                        }))
                                        .PrimaryWeapon)
                                            .Bullet)
                                            .is_null()))
                                            && (((*(*(*(unsafe {
                                                CCPtr_AircraftTypeClass_::operator_arrow(
                                                    &raw const self.Class,
                                                )
                                            }))
                                            .PrimaryWeapon)
                                                .Bullet)
                                                .ROT)
                                                > (0))
                                        {
                                            targ = self.TarCom;
                                        }
                                    }
                                    (unsafe { self.Fire_At(targ, 0) });
                                    if (unsafe {
                                        TechnoTypeClass::Is_Two_Shooter(
                                            &raw const (*((unsafe {
                                                CCPtr_AircraftTypeClass_::operator_arrow(
                                                    &raw const self.Class,
                                                )
                                            } as *const TechnoTypeClass))),
                                        )
                                    }) {
                                        (unsafe { self.Fire_At(targ, 0) });
                                    }
                                    return ((unsafe {
                                        CDTimerClass_FrameTimerClass_::to_u32(&raw const (self.Arm))
                                    }) as i32);
                                }
                                __v if __v == (FireErrorType_FIRE_RANGE as i32)
                                    || __v == (FireErrorType_FIRE_FACING as i32) =>
                                {
                                    self.Status = ((*FLY_TO_TARGET_216_get_mut())
                                        as c_char);
                                    return ((15) * (4));
                                }
                                __v if __v == (FireErrorType_FIRE_ILLEGAL as i32) => {
                                    if ((self.Mission as i32)
                                        == (MissionType_MISSION_ATTACK as i32))
                                    {
                                        self.Status = ((*REGROUP_218_get_mut())
                                            as c_char);
                                    } else {
                                        self.Status = ((*LOOK_FOR_TARGET_214_get_mut())
                                            as c_char);
                                    }
                                    break 'switch_3;
                                }
                                __v if __v == (FireErrorType_FIRE_CANT as i32) => {
                                    self.Status = ((*REGROUP_218_get_mut())
                                        as c_char);
                                    break 'switch_3;
                                }
                                __v if __v == (FireErrorType_FIRE_AMMO as i32) => {
                                    self.AttacksRemaining.postfix_dec();
                                    self.Status = ((*REGROUP_218_get_mut())
                                        as c_char);
                                    break 'switch_3;
                                }
                                _ => {
                                    break 'switch_3;
                                }
                            }
                        };
                        return (1);
                    }
                    __v if __v == (*REGROUP_218_get_mut()) => {
                        if ((self.Ammo) == (0)) {
                            self.AttacksRemaining = (0 as c_char);
                            if (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) }) {
                                (unsafe {
                                    let _aircraft: *mut AircraftClass =
                                        (self as *mut AircraftClass);
                                    TeamClass::Remove_4(
                                        &raw mut (*(unsafe {
                                            CCPtr_TeamClass_::operator_arrow(&raw const self.Team)
                                        })),
                                        _aircraft,
                                    )
                                });
                            }
                            (unsafe { self.Enter_Idle_Mode(false) });
                        }
                        if (((self.Mission as i32) == (MissionType_MISSION_ATTACK as i32))
                            || ((!(((*(unsafe {
                                CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .PrimaryWeapon)
                                .is_null()))
                                && ((*(*(unsafe {
                                    CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                                }))
                                .PrimaryWeapon).get_IsCamera()
                                    != 0)))
                            || ((!(self.AttacksRemaining != 0))
                                && (!(unsafe {
                                    CargoClass::Is_Something_Attached((self as *mut AircraftClass as *mut CargoClass))
                                })))
                        {
                            if (self.get_IsALoaner() != 0) {
                                if !(unsafe {
                                    CCPtr_TeamClass_::to_pmutTeamClass(&raw const self.Team)
                                })
                                .is_null()
                                {
                                    (unsafe {
                                        let _aircraft: *mut AircraftClass =
                                            (self as *mut AircraftClass);
                                        TeamClass::Remove_4(
                                            &raw mut (*(unsafe {
                                                CCPtr_TeamClass_::operator_arrow(
                                                    &raw const self.Team,
                                                )
                                            })),
                                            _aircraft,
                                        )
                                    });
                                }
                                (unsafe {
                                    MissionClass::Assign_Mission((self as *mut AircraftClass as *mut MissionClass),
                                        MissionType_MISSION_RETREAT,
                                    )
                                });
                                (unsafe { MissionClass::Commence((self as *mut AircraftClass as *mut MissionClass)) });
                            } else {
                                if !(unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) }) {
                                    (unsafe { self.Enter_Idle_Mode(false) });
                                }
                            }
                            (unsafe { MissionClass::Commence((self as *mut AircraftClass as *mut MissionClass)) });
                        } else {
                            self.Status = ((*LOOK_FOR_TARGET_214_get_mut()) as c_char);
                        }
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
        } else {
            if !(self.Ammo != 0) {
                if !(unsafe { CCPtr_TeamClass_::to_pmutTeamClass(&raw const self.Team) }).is_null()
                {
                    (unsafe {
                        let _aircraft: *mut AircraftClass = (self as *mut AircraftClass);
                        TeamClass::Remove_4(
                            &raw mut (*(unsafe {
                                CCPtr_TeamClass_::operator_arrow(&raw const self.Team)
                            })),
                            _aircraft,
                        )
                    });
                }
                (unsafe { self.Enter_Idle_Mode(false) });
            } else {
                if !(unsafe { Target_Legal_204(self.TarCom) }) {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_135)).Type as i32)
                        != (GameEnum_GAME_NORMAL as i32))
                    {
                        (unsafe {
                            let _target: u16 = (unsafe {
                                FootClass::Greatest_Threat((self as *mut AircraftClass as *mut FootClass),
                                    ThreatType_THREAT_TIBERIUM,
                                )
                            });
                            TechnoClass::Assign_Target((self as *mut AircraftClass as *mut TechnoClass), _target)
                        });
                    }
                    if !(unsafe { Target_Legal_204(self.TarCom) }) {
                        (unsafe {
                            let _target: u16 = (unsafe {
                                FootClass::Greatest_Threat((self as *mut AircraftClass as *mut FootClass),
                                    ThreatType_THREAT_NORMAL,
                                )
                            });
                            TechnoClass::Assign_Target((self as *mut AircraftClass as *mut TechnoClass), _target)
                        });
                    }
                    if !(unsafe { Target_Legal_204(self.TarCom) }) {
                        (unsafe { self.Enter_Idle_Mode(false) });
                        return (1);
                    }
                }
                (unsafe {
                    MissionClass::Assign_Mission((self as *mut AircraftClass as *mut MissionClass),
                        MissionType_MISSION_ATTACK,
                    )
                });
                return (1);
            }
        }
        return ((unsafe {
            MissionControlEntry::Normal_Delay(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_84))
                    [(self.Mission) as usize],
            )
        }) + (unsafe { Random_Pick_196(0, 2) }));
    }
unsafe fn AI(&mut self) {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *mut AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (!(self.get_IsLanding() != 0)) && (!(self.get_IsTakingOff() != 0)) {
            (unsafe { MissionClass::Commence((self as *mut AircraftClass as *mut MissionClass)) });
        }
        (unsafe { FootClass::AI((self as *mut AircraftClass as *mut FootClass)) });
        if !(self.get_IsActive() != 0) {
            return;
        }
        if (!(self.get_IsLanding() != 0)) && (!(self.get_IsTakingOff() != 0)) {
            (unsafe { MissionClass::Commence((self as *mut AircraftClass as *mut MissionClass)) });
        }
        (unsafe { AircraftClass::Rotation_AI((self as *mut AircraftClass)) });
        (unsafe { AircraftClass::Movement_AI((self as *mut AircraftClass)) });
        if (((unsafe { self.In_Which_Layer() }) as i32) != (LayerType_LAYER_GROUND as i32)) {
            (unsafe { FootClass::Mark((self as *mut AircraftClass as *mut FootClass), MarkType_MARK_CHANGE) });
        }
        if (((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsHuman() != 0)
            && ((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) }))
                .SightRange
                != 0))
            && ((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const self.SightTimer) })
                == (0_u32))
        {
            (unsafe { self.Look(false) });
            (unsafe {
                CDTimerClass_FrameTimerClass_::operator_assign_6(&raw mut self.SightTimer, 15_u32)
            });
        }
        if (unsafe { AircraftClass::Landing_Takeoff_AI((self as *mut AircraftClass)) }) {
            return;
        }
        if (unsafe {
            MapClass::In_View(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_129)),
                (unsafe { Coord_Cell_78(self.Coord) }),
            )
        }) {
            (unsafe {
                MapClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_129)),
                    false,
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsToRedraw_75)) = (true as u32);
        }
        if (unsafe { AircraftClass::Edge_Of_World_AI((self as *mut AircraftClass)) }) {
            return;
        }
    }
unsafe fn Overlap_List(&self, redraw: bool) -> *const i16 {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_13(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *const AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (redraw) || ((self.Height) != (0)) {
            if (((unsafe {
                AircraftClass::to_AircraftType(&raw const (*(self as *const AircraftClass)))
            }) as i32)
                == (AircraftType_AIRCRAFT_BADGER as i32))
            {
                return (*_listbadger_241_get_mut()).as_ptr();
            } else {
                return (*_list_240_get_mut()).as_ptr();
            }
        }
        return (unsafe {
            ObjectTypeClass::Overlap_List(&raw const (*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) } as *const ObjectTypeClass)),
            )
        });
    }
pub unsafe fn Init() {
        (unsafe {
            TFixedIHeapClass_AircraftClass_::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
            )
        });
    }
unsafe fn Mission_Unload(&mut self) -> i32 {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *mut AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if ((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFixedWing()
            != 0)
        {
            (unsafe {
                let _target: u16 = self.NavCom;
                TechnoClass::Assign_Target((self as *mut AircraftClass as *mut TechnoClass), _target)
            });
            return (unsafe { self.Mission_Hunt() });
        } else {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*SEARCH_FOR_LZ_208_get_mut()) =>
                    {
                        if ((self.Height) == (0))
                            && ((unsafe { Target_Legal_204(self.NavCom) })
                                || ((self.Coord) == (unsafe { As_Coord_206(self.NavCom) })))
                        {
                            self.Status = ((*UNLOAD_PASSENGERS_211_get_mut()) as c_char);
                        } else {
                            if !(unsafe {
                                let _target: u16 = self.NavCom;
                                AircraftClass::Is_LZ_Clear(
                                    (self as *mut AircraftClass).cast_const(),
                                    _target,
                                )
                            }) {
                                let foot: *mut FootClass = (unsafe {
                                    CargoClass::Attached_Object((self as *mut AircraftClass as *mut CargoClass))
                                });
                                if ((!((foot).is_null()))
                                    && (!(unsafe {
                                        CCPtr_TeamClass_::to_pmutTeamClass(&raw const (*foot).Team)
                                    })
                                    .is_null()))
                                    && (((*(*(unsafe {
                                        CCPtr_TeamClass_::operator_arrow(&raw const (*foot).Team)
                                    }))
                                    .Class)
                                        .Origin)
                                        != (-1_i32))
                                {
                                    (unsafe {
                                        self.Assign_Destination(
                                            (unsafe {
                                                As_Target_213(
                                                    (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Scen_136,
                                                    ))
                                                    .Waypoint
                                                        [((*(*(unsafe {
                                                            CCPtr_TeamClass_::operator_arrow(
                                                                &raw const (*foot).Team,
                                                            )
                                                        }))
                                                        .Class)
                                                            .Origin)
                                                            as usize],
                                                )
                                            }),
                                        )
                                    });
                                } else {
                                    (unsafe {
                                        let _target: u16 = (unsafe {
                                            AircraftClass::New_LZ(
                                                (self as *mut AircraftClass).cast_const(),
                                                (unsafe {
                                                    As_Target_213(
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Scen_136,
                                                        ))
                                                        .Waypoint
                                                            [(WaypointEnum_WAYPT_REINF) as usize],
                                                    )
                                                }),
                                            )
                                        });
                                        self.Assign_Destination(_target)
                                    });
                                    if (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) })
                                    {
                                        (unsafe {
                                            let _target: u16 = self.NavCom;
                                            TeamClass::Assign_Mission_Target(
                                                &raw mut (*(unsafe {
                                                    CCPtr_TeamClass_::operator_arrow(
                                                        &raw const self.Team,
                                                    )
                                                })),
                                                _target,
                                            )
                                        });
                                    }
                                }
                            } else {
                                if ((self.Height) == (anon_56_FLIGHT_LEVEL as i32)) {
                                    self.Status = ((*FLY_TO_LZ_209_get_mut())
                                        as c_char);
                                } else {
                                    self.Status = ((*TAKE_OFF_212_get_mut())
                                        as c_char);
                                }
                            }
                        }
                        break 'switch;
                    }
                    __v if __v
                        == (*FLY_TO_LZ_209_get_mut()) =>
                    {
                        if (unsafe {
                            let _target: u16 = self.NavCom;
                            AircraftClass::Is_LZ_Clear(
                                (self as *mut AircraftClass).cast_const(),
                                _target,
                            )
                        }) {
                            let mut distance: i32 = (unsafe {
                                let _dest: u16 = self.NavCom;
                                AircraftClass::Process_Fly_To(
                                    (self as *mut AircraftClass),
                                    true,
                                    _dest,
                                )
                            });
                            if ((distance) < (256)) {
                                (unsafe {
                                    let _facing: DirType = (unsafe {
                                        AircraftClass::Pose_Dir(
                                            (self as *mut AircraftClass).cast_const(),
                                        )
                                    });
                                    FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                                });
                                if ((distance) < (16)) {
                                    self.Status = ((*LAND_ON_LZ_210_get_mut())
                                        as c_char);
                                }
                                return (1);
                            } else {
                                (unsafe {
                                    let _facing: DirType = (unsafe {
                                        FacingClass::Desired(&raw const self.PrimaryFacing)
                                    });
                                    FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                                });
                                return (5);
                            }
                        } else {
                            self.Status = ((*SEARCH_FOR_LZ_208_get_mut()) as c_char);
                        }
                        break 'switch;
                    }
                    __v if __v
                        == (*LAND_ON_LZ_210_get_mut()) =>
                    {
                        if (self.get_IsTakingOff() != 0) {
                            self.Status =
                                ((*TAKE_OFF_212_get_mut())
                                    as c_char);
                        } else {
                            if (unsafe {
                                AircraftClass::Process_Landing((self as *mut AircraftClass))
                            }) {
                                self.Status = ((*UNLOAD_PASSENGERS_211_get_mut()) as c_char);
                            }
                        }
                        return (1);
                    }
                    __v if __v
                        == (*UNLOAD_PASSENGERS_211_get_mut()) =>
                    {
                        if !(self.get_IsTethered() != 0) {
                            if (unsafe {
                                CargoClass::Is_Something_Attached((self as *mut AircraftClass as *mut CargoClass))
                            }) {
                                let unit: *mut FootClass = ((unsafe {
                                    CargoClass::Detach_Object((self as *mut AircraftClass as *mut CargoClass))
                                })
                                    as *mut FootClass);
                                (unsafe {
                                    let _cell: i16 = (unsafe { Coord_Cell_78(self.Coord) });
                                    let _object: *mut ObjectClass = (self as *mut AircraftClass as *mut ObjectClass);
                                    MapClass::Pick_Up(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_129,
                                        )),
                                        _cell,
                                        _object,
                                    )
                                });
                                if !((unsafe { self.Exit_Object((unit as *mut TechnoClass)) }) != 0) {
                                    {
                                        let mut __p = unit;
                                        if !__p.is_null() {
                                            ::std::mem::drop(Box::from_raw(__p))
                                        }
                                    };
                                }
                                (unsafe {
                                    let _cell: i16 = (unsafe { Coord_Cell_78(self.Coord) });
                                    let _object: *mut ObjectClass = (self as *mut AircraftClass as *mut ObjectClass);
                                    MapClass::Place_Down(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_129,
                                        )),
                                        _cell,
                                        _object,
                                    )
                                });
                                if !(unsafe {
                                    CargoClass::Is_Something_Attached((self as *mut AircraftClass as *mut CargoClass))
                                }) {
                                    (unsafe { self.Enter_Idle_Mode(false) });
                                }
                            } else {
                                (unsafe { self.Enter_Idle_Mode(false) });
                            }
                        }
                        break 'switch;
                    }
                    __v if __v
                        == (*TAKE_OFF_212_get_mut()) =>
                    {
                        if (unsafe {
                            AircraftClass::Process_Take_Off((self as *mut AircraftClass))
                        }) {
                            if (unsafe {
                                CargoClass::Is_Something_Attached((self as *mut AircraftClass as *mut CargoClass))
                            }) {
                                self.Status = ((*SEARCH_FOR_LZ_208_get_mut()) as c_char);
                                if (unsafe {
                                    RadioClass::In_Radio_Contact((self as *mut AircraftClass as *mut RadioClass))
                                }) && ((unsafe {
                                    CellClass::Cell_Building(
                                        &raw const (*(unsafe {
                                            MapClass::operator_index_9(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_129,
                                                )),
                                                self.Coord,
                                            )
                                        })),
                                    )
                                }) == ((unsafe { RadioClass::Contact_With_Whom((self as *mut AircraftClass as *mut RadioClass)) } as *mut BuildingClass))) {
                                    (unsafe {
                                        RadioClass::Transmit_Message_17((self as *mut AircraftClass as *mut RadioClass),
                                            RadioMessageType_RADIO_OVER_OUT,
                                        )
                                    });
                                }
                            } else {
                                (unsafe { self.Enter_Idle_Mode(false) });
                            }
                        }
                        return (1);
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
        }
        return ((unsafe {
            MissionControlEntry::Normal_Delay(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_84))
                    [(self.Mission) as usize],
            )
        }) + (unsafe { Random_Pick_196(0, 2) }));
    }
pub unsafe fn Is_LZ_Clear(this: *const Self, mut target: u16) -> bool {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_13(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    this,
                )
            }) == ((*this).ID))
        );
        assert!(((*this).get_IsActive() != 0));
        if !(unsafe { Target_Legal_204(target) }) {
            return (false);
        }
        let mut cell: i16 = (unsafe { As_Cell_207(target) });
        if !(unsafe {
            MapClass::In_Radar_21(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_129)),
                cell,
            )
        }) {
            return (false);
        }
        let mut object: *mut ObjectClass = (unsafe {
            CellClass::Cell_Object(
                &raw const (*(unsafe {
                    MapClass::operator_index_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_129)),
                        cell,
                    )
                })),
            )
        });
        if !(object).is_null() {
            if (((object).cast_const()) == ((this as *const AircraftClass as *const ObjectClass))) {
                return (true);
            }
            if (unsafe { RadioClass::In_Radio_Contact((this as *mut RadioClass)) })
                && ((unsafe { RadioClass::Contact_With_Whom((this as *mut RadioClass)) }) == ((object as *mut TechnoClass)))
            {
                return (true);
            }
            return (false);
        }
        if !(unsafe {
            CellClass::Is_Clear_To_Move_14(
                &raw const (*(unsafe {
                    MapClass::operator_index_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_129)),
                        cell,
                    )
                })),
                SpeedType_SPEED_TRACK,
                false,
                false,
            )
        }) {
            return (false);
        }
        return (true);
    }
pub unsafe fn Sort_Y(&self) -> u32 {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_13(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *const AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        return (unsafe { Coord_Add_103(self.Coord, 8388608_u32) });
    }
pub unsafe fn Mission_Retreat(&mut self) -> i32 {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *mut AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if ((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFixedWing()
            != 0)
        {
            if ((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFixedWing()
                != 0)
                && ((self.Height) < (anon_56_FLIGHT_LEVEL as i32))
            {
                self.Height += 1;
                return (3);
            }
            return ((15) * (10));
        };
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*TAKE_OFF_220_get_mut()) => {
                    if (unsafe { AircraftClass::Process_Take_Off((self as *mut AircraftClass)) }) {
                        self.Status =
                            ((*FACE_MAP_EDGE_221_get_mut())
                                as c_char);
                    }
                    return (1);
                }
                __v if __v
                    == (*FACE_MAP_EDGE_221_get_mut()) =>
                {
                    (unsafe { self.Set_Speed(255) });
                    (unsafe {
                        let _facing: DirType = (((((*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                        }))
                        .Control
                        .Edge)
                            & (3))
                            << (6)) as DirType);
                        FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
                    });
                    (unsafe {
                        let _facing: DirType =
                            (unsafe { FacingClass::Desired(&raw const self.PrimaryFacing) });
                        FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                    });
                    self.Status = ((*KEEP_FLYING_222_get_mut())
                        as c_char);
                    break 'switch;
                }
                __v if __v == (*KEEP_FLYING_222_get_mut()) => {
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return ((unsafe {
            MissionControlEntry::Normal_Delay(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_84))
                    [(self.Mission) as usize],
            )
        }) + (unsafe { Random_Pick_196(0, 2) }));
    }
unsafe fn Exit_Object(&mut self, unit: *mut TechnoClass) -> i32 {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *mut AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        let mut cell: i16 = 0_i16;
        let mut face: FacingType = (0 as c_char);
        face = FacingType_FACING_N;
        'loop_: while ((face as i32) < (FacingType_FACING_COUNT as i32)) {
            'for_body: {
                cell = ((unsafe {
                    Adjacent_Cell_109(
                        ((unsafe { Coord_Cell_78(self.Coord) }) as u32),
                        (*_toface_238_get_mut())
                            [(face) as usize],
                    )
                }) as i16);
                if ((unsafe { ObjectClass::Can_Enter_Cell(&raw const (*( unit as *const ObjectClass)), cell) })
                    == (MoveType_MOVE_OK as i32))
                {
                    break 'loop_;
                }
            }
            (unsafe {
                let _value: *mut FacingType = &mut face;
                operator_post_inc_11(_value, 0)
            });
        }
        if (unsafe {
            TechnoClass::Unlimbo(&raw mut (*(unit as *mut TechnoClass)),
                self.Coord,
                (unsafe {
                    Facing_Dir_239(
                        ((*_toface_238_get_mut())
                            [(face) as usize] as i32),
                    )
                }),
            )
        }) {
            (unsafe { MissionClass::Assign_Mission(&raw mut (*( unit as *mut MissionClass)), MissionType_MISSION_MOVE) });
            (unsafe {
                TechnoClass::Assign_Destination(&raw mut (*(unit as *mut TechnoClass)), (unsafe { As_Target_213(cell) }))
            });
            if (((unsafe {
                RadioClass::Transmit_Message_16((self as *mut AircraftClass as *mut RadioClass),
                    RadioMessageType_RADIO_HELLO, (unit as *mut RadioClass),
                )
            }) as i32)
                == (RadioMessageType_RADIO_ROGER as i32))
            {
                (unsafe {
                    RadioClass::Transmit_Message_17((self as *mut AircraftClass as *mut RadioClass),
                        RadioMessageType_RADIO_UNLOAD,
                    )
                });
            }
            (unsafe { TechnoClass::Look(&raw mut (*( unit as *mut TechnoClass)), false) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Paradrop_Cargo(this: *mut Self) -> i32 {
        let mut passenger: *mut FootClass = (unsafe { CargoClass::Detach_Object((this as *mut CargoClass)) });
        if !(passenger).is_null() {
            if !(unsafe {
                FootClass::Paradrop(
                    &raw mut (*passenger),
                    (unsafe { ObjectClass::Center_Coord((this as *mut ObjectClass)) }),
                )
            }) {
                (unsafe { CargoClass::Attach((this as *mut CargoClass), passenger) });
            } else {
                (unsafe { Sound_Effect_261(0, (*this).Coord) });
                if (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const (*this).Team_AircraftClass) }) {
                    (unsafe {
                        TeamClass::Remove_5(
                            &raw mut (*(unsafe {
                                CCPtr_TeamClass_::operator_arrow(&raw const (*this).Team_AircraftClass)
                            })),
                            passenger,
                        )
                    });
                    if ((*(unsafe {
                        CCPtr_HouseClass_::operator_arrow(&raw const (*passenger).House)
                    })).get_IsHuman()
                        != 0)
                    {
                        (unsafe { MissionClass::Assign_Mission((this as *mut MissionClass), MissionType_MISSION_GUARD) });
                    } else {
                        (unsafe { MissionClass::Assign_Mission((this as *mut MissionClass), MissionType_MISSION_HUNT) });
                    }
                }
                (unsafe {
                    CDTimerClass_FrameTimerClass_::operator_assign_6(&raw mut (*this).Arm, 0_u32)
                });
            }
        }
        return ((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const ((*this).Arm)) })
            as i32);
    }
unsafe fn Fire_At(&mut self, target: u16, which: i32) -> *mut BulletClass {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *mut AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (unsafe { CargoClass::Is_Something_Attached((self as *mut AircraftClass as *mut CargoClass)) }) {
            (unsafe { AircraftClass::Paradrop_Cargo((self as *mut AircraftClass)) });
            return std::ptr::null_mut();
        }
        if (!(((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) }))
            .PrimaryWeapon)
            .is_null()))
            && ((*(*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) }))
                .PrimaryWeapon).get_IsCamera()
                != 0)
        {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_135)).Type as i32)
                != (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
            {
                if (unsafe {
                    HouseClass::Is_Ally_10(
                        &raw const (*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                        })
                        .cast_const()),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_131))
                            .cast_const(),
                    )
                }) {
                    (unsafe {
                        let _cell: i16 = (unsafe {
                            Coord_Cell_78(
                                (unsafe {
                                    ObjectClass::Center_Coord((self as *mut AircraftClass as *mut ObjectClass))
                                }),
                            )
                        });
                        let _house: *mut HouseClass = (unsafe {
                            CCPtr_HouseClass_::to_pmutHouseClass(&raw const self.House)
                        });
                        MapClass::Sight_From(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_129)),
                            _cell,
                            9,
                            _house,
                            false,
                        )
                    });
                }
            } else {
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i)
                        < (unsafe {
                            DynamicVectorClass_SessionClass_SessionPlayerRecorder_ptr_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Session_135,
                                ))
                                .Players,
                            )
                        }))
                    {
                        'for_body: {
                            let house_type : HousesType = ( * ( * ( unsafe { DynamicVectorClass_SessionClass_SessionPlayerRecorder_ptr_ :: operator_index_14 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_135)) . Players , i , ) } ) ) ) . Player . ID ;
                            let house: *mut HouseClass =
                                (unsafe { HouseClass::As_Pointer(house_type) });
                            if (unsafe {
                                let _lvalue: *mut HouseClass = house;
                                operator_eq_54(_lvalue, &self.House)
                            }) || (unsafe {
                                HouseClass::Is_Ally_10(
                                    &raw const (*(unsafe {
                                        CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                                    })
                                    .cast_const()),
                                    (house).cast_const(),
                                )
                            }) {
                                (unsafe {
                                    MapClass::Sight_From(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_129,
                                        )),
                                        (unsafe {
                                            Coord_Cell_78(
                                                (unsafe {
                                                    ObjectClass::Center_Coord((self as *mut AircraftClass as *mut ObjectClass),
                                                    )
                                                }),
                                            )
                                        }),
                                        9,
                                        house,
                                        false,
                                    )
                                });
                            }
                        }
                        i.postfix_inc();
                    }
                }
            }
            self.Ammo = 0;
            (unsafe {
                let _set: u32 = ((unsafe {
                    let _second: bool = (self.get_IsSecondShot() != 0);
                    TechnoClass::Rearm_Delay((self as *mut AircraftClass as *mut TechnoClass), _second, 0)
                }) as u32);
                CDTimerClass_FrameTimerClass_::operator_assign_6(&raw mut self.Arm, _set)
            });
            return std::ptr::null_mut();
        }
        let bullet: *mut BulletClass =
            (unsafe { TechnoClass::Fire_At((self as *mut AircraftClass as *mut TechnoClass), target, which) });
        if !(bullet).is_null() {
            let player: *mut HouseClass =
                (unsafe { HouseClass::As_Pointer((unsafe { self.Owner() })) });
            if (!((player).is_null())) && ((*player).get_IsHuman() != 0) {
                (unsafe {
                    MapClass::Sight_From(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_129)),
                        (unsafe {
                            Coord_Cell_78(
                                (unsafe {
                                    ObjectClass::Center_Coord((self as *mut AircraftClass as *mut ObjectClass))
                                }),
                            )
                        }),
                        1,
                        player,
                        false,
                    )
                });
            }
            if ((*(*bullet).Class).get_IsDropping() != 0) {
                (unsafe { FlyClass::Fly_Speed(&raw mut (*(bullet as *mut FlyClass)), 40, MPHType_MPH_MEDIUM_SLOW) });
            }
        }
        return (bullet);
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
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *mut AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        let mut res: ResultType = ResultType_RESULT_NONE;
        if (self.Height != 0) {
            (*damage) /= 2;
        }
        res = (unsafe {
            FootClass::Take_Damage((self as *mut AircraftClass as *mut FootClass),
                damage,
                distance,
                warhead,
                source,
                forced,
            )
        });
        'switch: {
            match { (res as i32) } {
                __v if __v == (ResultType_RESULT_DESTROYED as i32) => {
                    {
                        (unsafe { TechnoClass::Kill_Cargo((self as *mut AircraftClass as *mut TechnoClass), source) });
                        (unsafe {
                            FootClass::Death_Announcement((self as *mut AircraftClass as *mut FootClass),
                                std::ptr::null(),
                            )
                        });
                        let mut coord: u32 =
                            (unsafe { ObjectClass::Target_Coord((self as *mut AircraftClass as *const ObjectClass)) });
                        if !(((coord as i64) & (2147516416_i64)) != 0) {
                            {
                                let mut __p: *mut AnimClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                AnimClass::construct_1(__p, AnimType_ANIM_FBALL1, coord);
                                __p
                            };
                        }
                        if (((*(unsafe {
                            CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                        })).get_IsCrew()
                            != 0)
                            && (unsafe { Percent_Chance_252(90) }))
                            && (unsafe {
                                CellClass::Is_Clear_To_Move_14(
                                    &raw const (*(unsafe {
                                        MapClass::operator_index_9(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_129,
                                            )),
                                            (unsafe {
                                                ObjectClass::Center_Coord((self as *mut AircraftClass as *mut ObjectClass),
                                                )
                                            }),
                                        )
                                    })),
                                    SpeedType_SPEED_FOOT,
                                    true,
                                    false,
                                )
                            })
                        {
                            let infantry: *mut InfantryClass = {
                                let mut __p: *mut InfantryClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                InfantryClass::construct_1(
                                    __p,
                                    InfantryType_INFANTRY_E1,
                                    (*(*(unsafe {
                                        CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                                    }))
                                    .Class)
                                        .House,
                                );
                                __p
                            };
                            if !((infantry).is_null()) {
                                if !(unsafe {
                                    FootClass::Paradrop(&raw mut (*(infantry as *mut FootClass)),
                                        (unsafe {
                                            ObjectClass::Center_Coord((self as *mut AircraftClass as *mut ObjectClass))
                                        }),
                                    )
                                }) {
                                    {
                                        let mut __p = infantry;
                                        if !__p.is_null() {
                                            ::std::mem::drop(Box::from_raw(__p))
                                        }
                                    };
                                }
                            }
                        }
                        {
                            let mut __p = (self as *mut AircraftClass);
                            if !__p.is_null() {

                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return (res);
    }
unsafe fn Mission_Move(&mut self) -> i32 {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *mut AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if ((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFixedWing()
            != 0)
        {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*TAKE_OFF_223_get_mut()) =>
                    {
                        if (unsafe {
                            AircraftClass::Process_Take_Off((self as *mut AircraftClass))
                        }) {
                            self.set_IsTakingOff( (false as u32));
                            (unsafe { self.Set_Speed(255) });
                            if (unsafe {
                                RadioClass::In_Radio_Contact((self as *mut AircraftClass as *mut RadioClass))
                            }) && ((unsafe {
                                CellClass::Cell_Building(
                                    &raw const (*(unsafe {
                                        MapClass::operator_index_9(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_129,
                                            )),
                                            self.Coord,
                                        )
                                    })),
                                )
                            }) == ((unsafe { RadioClass::Contact_With_Whom((self as *mut AircraftClass as *mut RadioClass)) } as *mut BuildingClass))) {
                                (unsafe {
                                    RadioClass::Transmit_Message_17((self as *mut AircraftClass as *mut RadioClass),
                                        RadioMessageType_RADIO_OVER_OUT,
                                    )
                                });
                            }
                            self.Status = ((*FLY_TOWARD_TARGET_224_get_mut()) as c_char);
                        }
                        return (1);
                    }
                    __v if __v
                        == (*FLY_TOWARD_TARGET_224_get_mut()) =>
                    {
                        (unsafe {
                            let _facing: DirType = (unsafe { Direction_116(self.NavCom) });
                            FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
                        });
                        let mut distance = (unsafe {
                            let _coord: u32 = (self.NavCom as u32);
                            ObjectClass::Distance_27((self as *mut AircraftClass as *mut ObjectClass), _coord)
                        });
                        if ((distance) < (192)) {
                            let mut mission: MissionType = MissionType_MISSION_GUARD;
                            if !(self.get_IsALoaner() != 0) {
                                let mut building: *mut BuildingClass = (unsafe {
                                    let _b: StructType = (*(unsafe {
                                        CCPtr_AircraftTypeClass_::operator_arrow(
                                            &raw const self.Class,
                                        )
                                    }))
                                    .Building;
                                    TechnoClass::Find_Docking_Bay((self as *mut AircraftClass as *mut TechnoClass),
                                        _b,
                                        false,
                                    )
                                });
                                (unsafe { self.Assign_Destination((0_u16)) });
                                if (!(building).is_null())
                                    && (((unsafe {
                                        RadioClass::Transmit_Message_16((self as *mut AircraftClass as *mut RadioClass),
                                            RadioMessageType_RADIO_HELLO, (building as *mut RadioClass),
                                        )
                                    }) as i32)
                                        == (RadioMessageType_RADIO_ROGER as i32))
                                {
                                    mission = MissionType_MISSION_ENTER;
                                } else {
                                    (unsafe {
                                        let _target: u16 = (unsafe {
                                            AircraftClass::Good_LZ(
                                                (self as *mut AircraftClass).cast_const(),
                                            )
                                        });
                                        self.Assign_Destination(_target)
                                    });
                                    if (unsafe { Is_Target_Cell_225(self.NavCom) }) {
                                        if (unsafe {
                                            AircraftClass::Process_Landing(
                                                (self as *mut AircraftClass),
                                            )
                                        }) {
                                            self.Strength = 1_i16;
                                            let mut damage: i32 = (self.Strength as i32);
                                            (unsafe {
                                                self.Take_Damage(
                                                    &mut damage,
                                                    0,
                                                    WarheadType_WARHEAD_AP,
                                                    std::ptr::null_mut(),
                                                    true,
                                                )
                                            });
                                            return (1);
                                        }
                                        return (500);
                                    }
                                    mission = MissionType_MISSION_MOVE;
                                }
                                (unsafe {
                                    MissionClass::Assign_Mission((self as *mut AircraftClass as *mut MissionClass),
                                        mission,
                                    )
                                });
                                (unsafe { MissionClass::Commence((self as *mut AircraftClass as *mut MissionClass)) });
                            } else {
                                if !(unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) }) {
                                    (unsafe { self.Enter_Idle_Mode(false) });
                                }
                            }
                            return (1);
                        }
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            return (5);
        };
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*VALIDATE_LZ_226_get_mut()) => {
                    if !(unsafe { Target_Legal_204(self.NavCom) }) {
                        (unsafe { self.Enter_Idle_Mode(false) });
                    } else {
                        if (!(unsafe {
                            let _target: u16 = self.NavCom;
                            AircraftClass::Is_LZ_Clear(
                                (self as *mut AircraftClass).cast_const(),
                                _target,
                            )
                        })) || (!(unsafe {
                            let _cell: i16 = (unsafe { As_Cell_207(self.NavCom) });
                            AircraftClass::Cell_Seems_Ok(
                                (self as *mut AircraftClass).cast_const(),
                                _cell,
                                false,
                            )
                        })) {
                            (unsafe {
                                let _target: u16 = (unsafe {
                                    let _oldlz: u16 = self.NavCom;
                                    AircraftClass::New_LZ(
                                        (self as *mut AircraftClass).cast_const(),
                                        _oldlz,
                                    )
                                });
                                self.Assign_Destination(_target)
                            });
                            if (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) }) {
                                (unsafe {
                                    let _target: u16 = self.NavCom;
                                    TeamClass::Assign_Mission_Target(
                                        &raw mut (*(unsafe {
                                            CCPtr_TeamClass_::operator_arrow(&raw const self.Team)
                                        })),
                                        _target,
                                    )
                                });
                            }
                        } else {
                            self.Status =
                                ((*TAKE_OFF_227_get_mut())
                                    as c_char);
                        }
                    }
                    break 'switch;
                }
                __v if __v == (*TAKE_OFF_227_get_mut()) => {
                    if !(unsafe { Target_Legal_204(self.NavCom) }) {
                        self.Status =
                            ((*VALIDATE_LZ_226_get_mut())
                                as c_char);
                    } else {
                        if (unsafe {
                            AircraftClass::Process_Take_Off((self as *mut AircraftClass))
                        }) {
                            if (unsafe {
                                RadioClass::In_Radio_Contact((self as *mut AircraftClass as *mut RadioClass))
                            }) && ((unsafe {
                                CellClass::Cell_Building(
                                    &raw const (*(unsafe {
                                        MapClass::operator_index_9(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_129,
                                            )),
                                            self.Coord,
                                        )
                                    })),
                                )
                            }) == ((unsafe { RadioClass::Contact_With_Whom((self as *mut AircraftClass as *mut RadioClass)) } as *mut BuildingClass))) {
                                (unsafe {
                                    RadioClass::Transmit_Message_17((self as *mut AircraftClass as *mut RadioClass),
                                        RadioMessageType_RADIO_OVER_OUT,
                                    )
                                });
                            }
                            self.Status =
                                ((*FLY_TO_LZ_228_get_mut())
                                    as c_char);
                        }
                        return (1);
                    }
                    break 'switch;
                }
                __v if __v == (*FLY_TO_LZ_228_get_mut()) => {
                    if (unsafe {
                        let _target: u16 = self.NavCom;
                        AircraftClass::Is_LZ_Clear(
                            (self as *mut AircraftClass).cast_const(),
                            _target,
                        )
                    }) {
                        let mut distance: i32 = (unsafe {
                            let _dest: u16 = self.NavCom;
                            AircraftClass::Process_Fly_To((self as *mut AircraftClass), true, _dest)
                        });
                        if ((distance) < (128)) {
                            if (unsafe { Target_Legal_204(self.TarCom) }) {
                                (unsafe {
                                    let _facing: DirType = (unsafe { Direction_116(self.TarCom) });
                                    FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                                });
                            } else {
                                (unsafe {
                                    let _facing: DirType = (unsafe {
                                        AircraftClass::Pose_Dir(
                                            (self as *mut AircraftClass).cast_const(),
                                        )
                                    });
                                    FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                                });
                            }
                            if ((distance) < (16)) {
                                self.Status =
                                    ((*LAND_229_get_mut())
                                        as c_char);
                            }
                            return (1);
                        }
                        (unsafe {
                            let _facing: DirType = (unsafe { Direction_116(self.NavCom) });
                            FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                        });
                    } else {
                        (unsafe {
                            let _target: u16 = (unsafe {
                                let _oldlz: u16 = self.NavCom;
                                AircraftClass::New_LZ(
                                    (self as *mut AircraftClass).cast_const(),
                                    _oldlz,
                                )
                            });
                            self.Assign_Destination(_target)
                        });
                        if (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) }) {
                            (unsafe {
                                let _target: u16 = self.NavCom;
                                TeamClass::Assign_Mission_Target(
                                    &raw mut (*(unsafe {
                                        CCPtr_TeamClass_::operator_arrow(&raw const self.Team)
                                    })),
                                    _target,
                                )
                            });
                        }
                        if !(unsafe { Target_Legal_204(self.NavCom) }) {
                            self.Status =
                                ((*LAND_229_get_mut())
                                    as c_char);
                        }
                    }
                    return (1);
                }
                __v if __v == (*LAND_229_get_mut()) => {
                    if (self.get_IsTakingOff() != 0) {
                        (unsafe {
                            let _target: u16 = (unsafe {
                                let _oldlz: u16 = self.NavCom;
                                AircraftClass::New_LZ(
                                    (self as *mut AircraftClass).cast_const(),
                                    _oldlz,
                                )
                            });
                            self.Assign_Destination(_target)
                        });
                        if (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) }) {
                            (unsafe {
                                let _target: u16 = self.NavCom;
                                TeamClass::Assign_Mission_Target(
                                    &raw mut (*(unsafe {
                                        CCPtr_TeamClass_::operator_arrow(&raw const self.Team)
                                    })),
                                    _target,
                                )
                            });
                        }
                        self.Status =
                            ((*TAKE_OFF_227_get_mut())
                                as c_char);
                    }
                    if (unsafe { AircraftClass::Process_Landing((self as *mut AircraftClass)) }) {
                        if ((self.MissionQueue as i32) == (MissionType_MISSION_NONE as i32)) {
                            (unsafe { self.Enter_Idle_Mode(false) });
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
            MissionControlEntry::Normal_Delay(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_84))
                    [(self.Mission) as usize],
            )
        }) + (unsafe { Random_Pick_196(0, 2) }));
    }
unsafe fn Enter_Idle_Mode(&mut self, _a0: bool) {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *mut AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        let mut mission: MissionType =
            if ((((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFixedWing()
                != 0)
                && (self.get_IsALoaner() != 0))
                && (!(((*(unsafe {
                    CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                }))
                .PrimaryWeapon)
                    .is_null())))
            {
                MissionType_MISSION_HUNT
            } else {
                MissionType_MISSION_GUARD
            };
        if ((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFixedWing()
            != 0)
        {
            if (((unsafe { self.In_Which_Layer() }) as i32) == (LayerType_LAYER_GROUND as i32)) {
                if (self.get_IsALoaner() != 0) {
                    mission = MissionType_MISSION_RETREAT;
                } else {
                    (unsafe { self.Assign_Destination((0_u16)) });
                    (unsafe { TechnoClass::Assign_Target((self as *mut AircraftClass as *mut TechnoClass), (0_u16)) });
                    mission = MissionType_MISSION_GUARD;
                }
            } else {
                if ((self.get_IsALoaner() != 0)
                    && ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsHuman()
                        != 0))
                    || ((!((*(unsafe {
                        CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                    })).get_IsHuman()
                        != 0))
                        && (!(self.Ammo != 0)))
                {
                    if (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) })
                        && (unsafe {
                            TeamClass::Has_Entered_Map(
                                &raw const (*(unsafe {
                                    CCPtr_TeamClass_::operator_arrow(&raw const self.Team)
                                })
                                .cast_const()),
                            )
                        })
                    {
                        (unsafe {
                            let _aircraft: *mut AircraftClass = (self as *mut AircraftClass);
                            TeamClass::Remove_4(
                                &raw mut (*(unsafe {
                                    CCPtr_TeamClass_::operator_arrow(&raw const self.Team)
                                })),
                                _aircraft,
                            )
                        });
                    }
                }
                if (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) }) {
                    return;
                }
                if ((((self.Mission as i32) != (MissionType_MISSION_ATTACK as i32))
                    && (self.get_IsALoaner() != 0))
                    && ((self.Ammo) == (0)))
                    && (!(((*(unsafe {
                        CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                    }))
                    .PrimaryWeapon)
                        .is_null()))
                {
                    mission = MissionType_MISSION_HUNT;
                } else {
                    if !(self.get_IsALoaner() != 0) {
                        let mut building: *mut BuildingClass = std::ptr::null_mut();
                        if (unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass as *mut RadioClass)) })
                            && (((unsafe {
                                AbstractClass::What_Am_I(&raw const (*(unsafe { RadioClass::Contact_With_Whom((self as *mut AircraftClass as *mut RadioClass)) } as *const AbstractClass)),
                                )
                            }) as i32)
                                == (RTTIType_RTTI_BUILDING as i32))
                        {
                            building = ((unsafe {
                                RadioClass::Contact_With_Whom((self as *mut AircraftClass as *mut RadioClass))
                            }) as *mut BuildingClass);
                        } else {
                            building = (unsafe {
                                let _b: StructType = (*(unsafe {
                                    CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                                }))
                                .Building;
                                TechnoClass::Find_Docking_Bay((self as *mut AircraftClass as *mut TechnoClass),
                                    _b,
                                    false,
                                )
                            });
                            if (((unsafe {
                                RadioClass::Transmit_Message_16((self as *mut AircraftClass as *mut RadioClass),
                                    RadioMessageType_RADIO_HELLO, (building as *mut RadioClass),
                                )
                            }) as i32)
                                != (RadioMessageType_RADIO_ROGER as i32))
                            {
                                building = std::ptr::null_mut();
                            }
                        }
                        (unsafe { self.Assign_Destination((0_u16)) });
                        if !((building).is_null()) {
                            if ((*(unsafe {
                                CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                            })).get_IsFixedWing()
                                != 0)
                            {
                                self.Status = (0 as c_char);
                                if (self.get_IsLanding() != 0) {
                                    (unsafe {
                                        AircraftClass::Process_Take_Off(
                                            (self as *mut AircraftClass),
                                        )
                                    });
                                }
                            }
                            mission = MissionType_MISSION_ENTER;
                        } else {
                            mission = MissionType_MISSION_RETREAT;
                        }
                    }
                }
            }
        } else {
            if (((unsafe { self.In_Which_Layer() }) as i32) == (LayerType_LAYER_GROUND as i32)) {
                if (self.get_IsALoaner() != 0) {
                    if (unsafe { CargoClass::Is_Something_Attached((self as *mut AircraftClass as *mut CargoClass)) })
                    {
                        if (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) }) {
                            mission = MissionType_MISSION_GUARD;
                        } else {
                            mission = MissionType_MISSION_UNLOAD;
                        }
                    } else {
                        mission = MissionType_MISSION_RETREAT;
                    }
                } else {
                    (unsafe { self.Assign_Destination((0_u16)) });
                    (unsafe { TechnoClass::Assign_Target((self as *mut AircraftClass as *mut TechnoClass), (0_u16)) });
                    mission = MissionType_MISSION_GUARD;
                }
            } else {
                if (unsafe { CargoClass::Is_Something_Attached((self as *mut AircraftClass as *mut CargoClass)) }) {
                    if (self.get_IsALoaner() != 0) {
                        if !(unsafe { CCPtr_TeamClass_::to_pmutTeamClass(&raw const self.Team) })
                            .is_null()
                        {
                            mission = MissionType_MISSION_GUARD;
                        } else {
                            mission = MissionType_MISSION_UNLOAD;
                            (unsafe {
                                let _target: u16 = (unsafe {
                                    AircraftClass::Good_LZ(
                                        (self as *mut AircraftClass).cast_const(),
                                    )
                                });
                                self.Assign_Destination(_target)
                            });
                        }
                    } else {
                        (unsafe {
                            let _target: u16 = (unsafe {
                                AircraftClass::Good_LZ((self as *mut AircraftClass).cast_const())
                            });
                            self.Assign_Destination(_target)
                        });
                        mission = MissionType_MISSION_MOVE;
                    }
                } else {
                    if ((self.get_IsALoaner() != 0)
                        && ((*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                        })).get_IsHuman()
                            != 0))
                        || ((!((*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                        })).get_IsHuman()
                            != 0))
                            && (!(self.Ammo != 0)))
                    {
                        if (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) })
                            && (unsafe {
                                TeamClass::Has_Entered_Map(
                                    &raw const (*(unsafe {
                                        CCPtr_TeamClass_::operator_arrow(&raw const self.Team)
                                    })
                                    .cast_const()),
                                )
                            })
                        {
                            (unsafe {
                                let _aircraft: *mut AircraftClass = (self as *mut AircraftClass);
                                TeamClass::Remove_4(
                                    &raw mut (*(unsafe {
                                        CCPtr_TeamClass_::operator_arrow(&raw const self.Team)
                                    })),
                                    _aircraft,
                                )
                            });
                        }
                    }
                    if !(((*(unsafe {
                        CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                    }))
                    .PrimaryWeapon)
                        .is_null())
                    {
                        if (self.get_IsALoaner() != 0) {
                            if ((self.Ammo) == (0)) {
                                if (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) }) {
                                    (unsafe {
                                        let _aircraft: *mut AircraftClass =
                                            (self as *mut AircraftClass);
                                        TeamClass::Remove_4(
                                            &raw mut (*(unsafe {
                                                CCPtr_TeamClass_::operator_arrow(
                                                    &raw const self.Team,
                                                )
                                            })),
                                            _aircraft,
                                        )
                                    });
                                }
                                mission = MissionType_MISSION_RETREAT;
                            } else {
                                if !(unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) }) {
                                    mission = MissionType_MISSION_HUNT;
                                }
                            }
                        } else {
                            let mut building: *mut BuildingClass = (unsafe {
                                let _b: StructType = (*(unsafe {
                                    CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                                }))
                                .Building;
                                TechnoClass::Find_Docking_Bay((self as *mut AircraftClass as *mut TechnoClass),
                                    _b,
                                    false,
                                )
                            });
                            (unsafe { self.Assign_Destination((0_u16)) });
                            if (!(building).is_null())
                                && (((unsafe {
                                    RadioClass::Transmit_Message_16((self as *mut AircraftClass as *mut RadioClass),
                                        RadioMessageType_RADIO_HELLO, (building as *mut RadioClass),
                                    )
                                }) as i32)
                                    == (RadioMessageType_RADIO_ROGER as i32))
                            {
                                mission = MissionType_MISSION_ENTER;
                            } else {
                                (unsafe {
                                    let _target: u16 = (unsafe {
                                        AircraftClass::Good_LZ(
                                            (self as *mut AircraftClass).cast_const(),
                                        )
                                    });
                                    self.Assign_Destination(_target)
                                });
                                mission = MissionType_MISSION_MOVE;
                            }
                        }
                    } else {
                        if !(unsafe { CCPtr_TeamClass_::to_pmutTeamClass(&raw const self.Team) })
                            .is_null()
                        {
                            return;
                        }
                        (unsafe {
                            let _target: u16 = (unsafe {
                                AircraftClass::Good_LZ((self as *mut AircraftClass).cast_const())
                            });
                            self.Assign_Destination(_target)
                        });
                        mission = MissionType_MISSION_MOVE;
                    }
                }
            }
        }
        (unsafe { MissionClass::Assign_Mission((self as *mut AircraftClass as *mut MissionClass), mission) });
        (unsafe { MissionClass::Commence((self as *mut AircraftClass as *mut MissionClass)) });
    }
pub unsafe fn Process_Fly_To(this: *mut Self, mut slowdown: bool, mut dest: u16) -> i32 {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    this,
                )
            }) == ((*this).ID))
        );
        assert!(((*this).get_IsActive() != 0));
        if ((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const (*this).Class) })).get_IsFixedWing()
            != 0)
        {
            slowdown = false;
        }
        let mut coord: u32 = 0_u32;
        if (unsafe { Is_Target_Building_253(dest) }) {
            coord = (unsafe {
                ObjectClass::Docking_Coord(&raw const (*(unsafe { TechnoClass::As_Building(dest, true) } as *const ObjectClass)),
                )
            });
        } else {
            coord = (unsafe { As_Coord_206(dest) });
        }
        let mut distance: i32 = (unsafe { ObjectClass::Distance_27((this as *mut ObjectClass), coord) });
        (unsafe {
            FacingClass::Set_Desired(
                &raw mut (*this).PrimaryFacing,
                (unsafe { Direction_116((coord as u16)) }),
            )
        });
        if slowdown {
            let mut speed: i32 = (if ((distance) < (768)) {
                (distance)
            } else {
                (768)
            });
            speed = (unsafe { Bound_205(((speed) / (3)), 32, 255) });
            if (((*this).Speed_AircraftClass) != (speed)) {
                (unsafe { (*this).Set_Speed(speed) });
            }
        }
        if ((distance) < (16)) {
            if slowdown {
                (unsafe { (*this).Set_Speed(0) });
            }
            distance = 0;
        }
        return (distance);
    }
unsafe fn Debug_Dump(&self, mono: *mut MonoClass) {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_13(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *const AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 0, 0) });
        (unsafe {
            MonoClass::Print(
                &raw mut (*mono),
                (unsafe { Text_String_255(0) }),
                Box::new([]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 1, 11) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%3d".as_ptr(),
                Box::new([(self.AttacksRemaining as i32).into()]),
            )
        });
        (unsafe { FootClass::Debug_Dump((self as *const AircraftClass as *const FootClass), mono) });
    }
unsafe fn Active_Click_With_47(&mut self, mut action: ActionType, object: *mut ObjectClass) {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *mut AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        action = (unsafe { self.What_Action_26((object).cast_const()) });
        'switch: {
            match { (action as i32) } {
                __v if __v == (ActionType_ACTION_NOMOVE as i32) => {
                    return;
                }
                __v if __v == (ActionType_ACTION_ENTER as i32) => {
                    (unsafe {
                        self.Player_Assign_Mission(
                            MissionType_MISSION_ENTER,
                            (0_u16),
                            (unsafe {
                                ObjectClass::As_Target(&raw const (*(object).cast_const()))
                            }),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_SELF as i32) => {
                    (unsafe {
                        self.Player_Assign_Mission(MissionType_MISSION_UNLOAD, (0_u16), (0_u16))
                    });
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        (unsafe { FootClass::Active_Click_With_18((self as *mut AircraftClass as *mut FootClass), action, object) });
    }
unsafe fn Active_Click_With_48(&mut self, mut action: ActionType, mut cell: i16) {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *mut AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        (unsafe { FootClass::Active_Click_With_19((self as *mut AircraftClass as *mut FootClass), action, cell) });
    }
unsafe fn Player_Assign_Mission(
        &mut self,
        mut mission: MissionType,
        target: u16,
        destination: u16,
    ) {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *mut AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_51)) {
            if ((mission as i32) == (MissionType_MISSION_ATTACK as i32)) {
                (unsafe { self.Response_Attack() });
            } else {
                (unsafe { self.Response_Move() });
            }
        }
        (unsafe {
            Queue_Mission_245(
                (unsafe { TargetClass_246((self as *mut AircraftClass)) }),
                mission,
                target,
                destination,
            )
        });
    }
unsafe fn What_Action_26(&self, target: *const ObjectClass) -> ActionType {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_13(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *const AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        let mut action: ActionType =
            (unsafe { TechnoClass::What_Action_23((self as *const AircraftClass as *const TechnoClass), target) });
        if ((action as i32) == (ActionType_ACTION_SELF as i32))
            && (((!((unsafe { CargoClass::How_Many((self as *const AircraftClass as *const CargoClass)) }) != 0))
                || ((self.Height) > (0)))
                || (self.get_IsTethered() != 0))
        {
            action = ActionType_ACTION_NONE;
        }
        if ((action as i32) == (ActionType_ACTION_ATTACK as i32))
            && (((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) }))
                .PrimaryWeapon)
                .is_null())
        {
            action = ActionType_ACTION_NONE;
        }
        if ((((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsPlayerControl()
            != 0)
            && (unsafe {
                HouseClass::Is_Ally_12(
                    &raw const (*(unsafe {
                        CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                    })
                    .cast_const()),
                    target,
                )
            }))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*( target as *const AbstractClass))) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32)))
            && (((unsafe {
                RadioClass::Transmit_Message_16(((self as *const AircraftClass).cast_mut() as *mut RadioClass),
                    RadioMessageType_RADIO_CAN_LOAD,
                    (target as *mut TechnoClass as *mut RadioClass),
                )
            }) as i32)
                == (RadioMessageType_RADIO_ROGER as i32))
        {
            action = ActionType_ACTION_ENTER;
        }
        if ((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFixedWing()
            != 0)
            && ((action as i32) == (ActionType_ACTION_MOVE as i32))
        {
            action = ActionType_ACTION_NOMOVE;
        }
        if ((action as i32) == (ActionType_ACTION_NONE as i32)) {
            action = (unsafe {
                self.What_Action_27(
                    (unsafe {
                        Coord_Cell_78((unsafe { ObjectClass::Center_Coord(&raw const (*( target as *const ObjectClass))) }))
                    }),
                )
            });
        }
        if (((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsPlayerControl()
            != 0)
            && ((action as i32) == (ActionType_ACTION_SELECT as i32)))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*( target as *const AbstractClass))) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32))
        {
            let mut building: *mut BuildingClass = (target as *mut BuildingClass);
            if ((((*(*building).Class).Type as i32) == (StructType_STRUCT_REPAIR as i32))
                && (!(unsafe { RadioClass::In_Radio_Contact(&raw const (*( building as *const RadioClass))) })))
                && (!(unsafe { CargoClass::Is_Something_Attached(&raw const (*( building as *const CargoClass))) }))
            {
                action = ActionType_ACTION_ENTER;
            }
        }
        return (action);
    }
unsafe fn What_Action_27(&self, mut cell: i16) -> ActionType {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_13(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *const AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        let mut action: ActionType =
            (unsafe { TechnoClass::What_Action_22((self as *const AircraftClass as *const TechnoClass), cell) });
        if (((action as i32) == (ActionType_ACTION_MOVE as i32))
            || ((action as i32) == (ActionType_ACTION_ATTACK as i32)))
            && (!(unsafe {
                CellClass::Is_Visible(
                    &raw const (*(unsafe {
                        MapClass::operator_index_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_129)),
                            cell,
                        )
                    })),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_131)),
                )
            }))
        {
            action = ActionType_ACTION_NOMOVE;
        }
        if ((action as i32) == (ActionType_ACTION_ATTACK as i32))
            && (((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) }))
                .PrimaryWeapon)
                .is_null())
        {
            action = ActionType_ACTION_NONE;
        }
        if ((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFixedWing()
            != 0)
            && ((action as i32) == (ActionType_ACTION_MOVE as i32))
        {
            action = ActionType_ACTION_NOMOVE;
        }
        return (action);
    }
pub unsafe fn Pose_Dir(this: *const Self) -> DirType {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_13(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    this,
                )
            }) == ((*this).ID))
        );
        assert!(((*this).get_IsActive() != 0));
        if (((unsafe { AircraftClass::to_AircraftType(&raw const (*this)) }) as i32)
            == (AircraftType_AIRCRAFT_TRANSPORT as i32))
        {
            return (DirType_DIR_N);
        }
        if ((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const (*this).Class) })).get_IsFixedWing()
            != 0)
        {
            return (DirType_DIR_E);
        }
        return (DirType_DIR_NE);
    }
pub unsafe fn Mission_Attack(&mut self) -> i32 {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *mut AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if ((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFixedWing()
            != 0)
        {
            return (unsafe { self.Mission_Hunt() });
        };
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*VALIDATE_AZ_197_get_mut()) => {
                    if !(unsafe { Target_Legal_204(self.TarCom) }) {
                        self.Status =
                            ((*RETURN_TO_BASE_203_get_mut())
                                as c_char);
                    } else {
                        self.Status = ((*PICK_ATTACK_LOCATION_198_get_mut()) as c_char);
                    }
                    break 'switch;
                }
                __v if __v
                    == (*PICK_ATTACK_LOCATION_198_get_mut()) =>
                {
                    if !(unsafe { Target_Legal_204(self.TarCom) }) {
                        self.Status =
                            ((*RETURN_TO_BASE_203_get_mut())
                                as c_char);
                    } else {
                        (unsafe {
                            let _target: u16 = (unsafe {
                                let _target: u16 = self.TarCom;
                                AircraftClass::Good_Fire_Location(
                                    (self as *mut AircraftClass).cast_const(),
                                    _target,
                                )
                            });
                            self.Assign_Destination(_target)
                        });
                        if (unsafe { Target_Legal_204(self.NavCom) }) {
                            self.Status =
                                ((*TAKE_OFF_199_get_mut())
                                    as c_char);
                        } else {
                            self.Status = ((*RETURN_TO_BASE_203_get_mut()) as c_char);
                        }
                    }
                    break 'switch;
                }
                __v if __v == (*TAKE_OFF_199_get_mut()) => {
                    if !(unsafe { Target_Legal_204(self.TarCom) }) {
                        self.Status =
                            ((*RETURN_TO_BASE_203_get_mut())
                                as c_char);
                    } else {
                        if (unsafe {
                            AircraftClass::Process_Take_Off((self as *mut AircraftClass))
                        }) {
                            self.Status = ((*FLY_TO_POSITION_200_get_mut()) as c_char);
                            if (unsafe {
                                RadioClass::In_Radio_Contact((self as *mut AircraftClass as *mut RadioClass))
                            }) && ((unsafe {
                                CellClass::Cell_Building(
                                    &raw const (*(unsafe {
                                        MapClass::operator_index_9(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_129,
                                            )),
                                            self.Coord,
                                        )
                                    })),
                                )
                            }) == ((unsafe { RadioClass::Contact_With_Whom((self as *mut AircraftClass as *mut RadioClass)) } as *mut BuildingClass))) {
                                (unsafe {
                                    RadioClass::Transmit_Message_17((self as *mut AircraftClass as *mut RadioClass),
                                        RadioMessageType_RADIO_OVER_OUT,
                                    )
                                });
                            }
                            let mut diff: i32 = (unsafe {
                                let _facing: DirType = (unsafe { Direction_116(self.NavCom) });
                                FacingClass::Difference_13(&raw const self.SecondaryFacing, _facing)
                            });
                            diff = (unsafe { Bound_205(diff, -128_i32, 128) });
                            self.PrimaryFacing = {
                                let mut __v: FacingClass = std::mem::zeroed();
                                FacingClass::construct_2(
                                    &raw mut __v,
                                    ((((unsafe {
                                        FacingClass::Current(&raw const self.SecondaryFacing)
                                    }) as i32)
                                        + (diff)) as DirType),
                                );
                                __v
                            };
                        }
                        return (1);
                    }
                    break 'switch;
                }
                __v if __v
                    == (*FLY_TO_POSITION_200_get_mut()) =>
                {
                    if (unsafe { Target_Legal_204(self.TarCom) }) {
                        if !(unsafe { Target_Legal_204(self.NavCom) }) {
                            self.Status = ((*PICK_ATTACK_LOCATION_198_get_mut()) as c_char);
                            return (1);
                        }
                        let mut distance: i32 = (unsafe {
                            let _dest: u16 = self.NavCom;
                            AircraftClass::Process_Fly_To((self as *mut AircraftClass), true, _dest)
                        });
                        if ((distance) < (512)) {
                            (unsafe {
                                let _facing: DirType = (unsafe { Direction_116(self.TarCom) });
                                FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                            });
                            if ((distance) < (16)) {
                                self.Status = ((*FIRE_AT_TARGET_201_get_mut()) as c_char);
                                (unsafe { self.Assign_Destination((0_u16)) });
                            }
                        } else {
                            (unsafe {
                                let _facing: DirType = (unsafe {
                                    let _from: u32 = (unsafe {
                                        TechnoClass::Fire_Coord((self as *mut AircraftClass as *const TechnoClass), 0)
                                    });
                                    let _to: u32 = (unsafe { As_Coord_206(self.NavCom) });
                                    Direction_113(_from, _to)
                                });
                                FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                            });
                            return (1);
                        }
                    } else {
                        self.Status =
                            ((*RETURN_TO_BASE_203_get_mut())
                                as c_char);
                    }
                    return (1);
                }
                __v if __v
                    == (*FIRE_AT_TARGET_201_get_mut()) =>
                {
                    if !(unsafe { Target_Legal_204(self.TarCom) }) {
                        self.Status =
                            ((*RETURN_TO_BASE_203_get_mut())
                                as c_char);
                        return (1);
                    }
                    (unsafe {
                        let _facing: DirType = (unsafe { Direction_116(self.TarCom) });
                        FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
                    });
                    (unsafe {
                        let _facing: DirType = (unsafe { Direction_116(self.TarCom) });
                        FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                    });
                    'switch_4: {
                        match {
                            ((unsafe {
                                let _target: u16 = self.TarCom;
                                self.Can_Fire(_target, 0)
                            }) as i32)
                        } {
                            __v if __v == (FireErrorType_FIRE_CLOAKED as i32) => {
                                (unsafe { TechnoClass::Do_Uncloak((self as *mut AircraftClass as *mut TechnoClass)) });
                                break 'switch_4;
                            }
                            __v if __v == (FireErrorType_FIRE_OK as i32) => {
                                (unsafe {
                                    let _target: u16 = self.TarCom;
                                    self.Fire_At(_target, 0)
                                });
                                (unsafe {
                                    let _threat: u32 = self.Coord;
                                    CellClass::Incoming(
                                        &raw mut (*(unsafe {
                                            MapClass::operator_index_6(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_129,
                                                )),
                                                (unsafe { As_Cell_207(self.TarCom) }),
                                            )
                                        })),
                                        _threat,
                                        true,
                                        false,
                                    )
                                });
                                self.Status = ((*FIRE_AT_TARGET2_202_get_mut()) as c_char);
                                break 'switch_4;
                            }
                            __v if __v == (FireErrorType_FIRE_REARM as i32)
                                || __v == (FireErrorType_FIRE_FACING as i32) =>
                            {
                                break 'switch_4;
                            }
                            _ => {
                                if !(self.Ammo != 0) {
                                    self.Status = ((*RETURN_TO_BASE_203_get_mut())
                                        as c_char);
                                } else {
                                    self.Status = ((*FIRE_AT_TARGET2_202_get_mut())
                                        as c_char);
                                }
                                break 'switch_4;
                            }
                        }
                    };
                    return (1);
                }
                __v if __v
                    == (*FIRE_AT_TARGET2_202_get_mut()) =>
                {
                    if !(unsafe { Target_Legal_204(self.TarCom) }) {
                        self.Status =
                            ((*RETURN_TO_BASE_203_get_mut())
                                as c_char);
                        return (1);
                    }
                    (unsafe {
                        let _facing: DirType = (unsafe { Direction_116(self.TarCom) });
                        FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
                    });
                    (unsafe {
                        let _facing: DirType = (unsafe { Direction_116(self.TarCom) });
                        FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                    });
                    'switch_5: {
                        match {
                            ((unsafe {
                                let _target: u16 = self.TarCom;
                                self.Can_Fire(_target, 0)
                            }) as i32)
                        } {
                            __v if __v == (FireErrorType_FIRE_CLOAKED as i32) => {
                                (unsafe { TechnoClass::Do_Uncloak((self as *mut AircraftClass as *mut TechnoClass)) });
                                break 'switch_5;
                            }
                            __v if __v == (FireErrorType_FIRE_REARM as i32) => {
                                break 'switch_5;
                            }
                            __v if __v == (FireErrorType_FIRE_OK as i32) => {
                                (unsafe {
                                    let _target: u16 = self.TarCom;
                                    self.Fire_At(_target, 0)
                                });
                                (unsafe {
                                    let _threat: u32 = self.Coord;
                                    CellClass::Incoming(
                                        &raw mut (*(unsafe {
                                            MapClass::operator_index_6(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_129,
                                                )),
                                                (unsafe { As_Cell_207(self.TarCom) }),
                                            )
                                        })),
                                        _threat,
                                        true,
                                        false,
                                    )
                                });
                                if (self.Ammo != 0) {
                                    self.Status = (if (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Rule_134,
                                    ))
                                    .IsCurleyShuffle
                                    {
                                        (*PICK_ATTACK_LOCATION_198_get_mut())
                                    } else {
                                        (*FIRE_AT_TARGET_201_get_mut())
                                    }
                                        as c_char);
                                } else {
                                    self.Status = ((*RETURN_TO_BASE_203_get_mut())
                                        as c_char);
                                }
                                break 'switch_5;
                            }
                            _ => {
                                if !(self.Ammo != 0) {
                                    self.Status = ((*RETURN_TO_BASE_203_get_mut())
                                        as c_char);
                                } else {
                                    if !(unsafe {
                                        let _target: u16 = self.TarCom;
                                        TechnoClass::In_Range_59((self as *mut AircraftClass as *mut TechnoClass),
                                            _target,
                                            0,
                                            true,
                                        )
                                    }) {
                                        self.Status = ((*PICK_ATTACK_LOCATION_198_get_mut())
                                            as c_char);
                                    } else {
                                        self.Status = (if (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Rule_134,
                                        ))
                                        .IsCurleyShuffle
                                        {
                                            (*PICK_ATTACK_LOCATION_198_get_mut())
                                        } else {
                                            (*FIRE_AT_TARGET_201_get_mut())
                                        }
                                            as c_char);
                                    }
                                }
                                break 'switch_5;
                            }
                        }
                    };
                    break 'switch;
                }
                __v if __v
                    == (*RETURN_TO_BASE_203_get_mut()) =>
                {
                    if (!(self.Ammo != 0))
                        && ((self.get_IsALoaner() != 0)
                            || ((*(unsafe {
                                CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                            })).get_IsHuman()
                                != 0))
                    {
                        (unsafe {
                            TechnoClass::Assign_Target((self as *mut AircraftClass as *mut TechnoClass), (0_u16))
                        });
                    }
                    (unsafe { self.Assign_Destination((0_u16)) });
                    (unsafe { self.Enter_Idle_Mode(false) });
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return ((unsafe {
            MissionControlEntry::Normal_Delay(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_84))
                    [(self.Mission) as usize],
            )
        }) + (unsafe { Random_Pick_196(0, 2) }));
    }
pub unsafe fn New_LZ(this: *const Self, mut oldlz: u16) -> u16 {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_13(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    this,
                )
            }) == ((*this).ID))
        );
        assert!(((*this).get_IsActive() != 0));
        if (unsafe { Target_Legal_204(oldlz) })
            && ((!(unsafe { AircraftClass::Is_LZ_Clear(this, oldlz) }))
                || (!(unsafe {
                    AircraftClass::Cell_Seems_Ok(this, (unsafe { As_Cell_207(oldlz) }), false)
                })))
        {
            let mut coord: u32 = (unsafe { As_Coord_206(oldlz) });
            {
                let mut radius: i32 = 0;
                'loop_: while ((radius)
                    < (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_134)).LZScanRadius)
                        / (256)))
                {
                    'for_body: {
                        let mut modifier: FacingType =
                            (unsafe { Random_Pick_195(FacingType_FACING_N, FacingType_FACING_NW) });
                        let mut lastcell: i16 = (-1_i32 as i16);
                        {
                            let mut facing: FacingType = FacingType_FACING_N;
                            'loop__2: while ((facing as i32) < (FacingType_FACING_COUNT as i32)) {
                                'for_body_2: {
                                    let mut newcell: i16 = (unsafe {
                                        Coord_Cell_78(
                                            (unsafe {
                                                Coord_Move_46(
                                                    coord,
                                                    (unsafe {
                                                        Facing_Dir_239(
                                                            ((facing as i32) + (modifier as i32)),
                                                        )
                                                    }),
                                                    ((radius) * (256)),
                                                )
                                            }),
                                        )
                                    });
                                    if (unsafe {
                                        MapClass::In_Radar_21(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_129,
                                            )),
                                            newcell,
                                        )
                                    }) {
                                        let mut newtarget: u16 =
                                            (unsafe { As_Target_213(newcell) });
                                        if (((newcell as i32) != (lastcell as i32))
                                            && (unsafe {
                                                AircraftClass::Is_LZ_Clear(this, newtarget)
                                            }))
                                            && (unsafe {
                                                AircraftClass::Cell_Seems_Ok(this, newcell, false)
                                            })
                                        {
                                            return (newtarget);
                                        }
                                        lastcell = newcell;
                                    }
                                }
                                (unsafe {
                                    let _value: *mut FacingType = &mut facing;
                                    operator_post_inc_11(_value, 0)
                                });
                            }
                        }
                    }
                    radius.postfix_inc();
                }
            }
        }
        return (oldlz);
    }
unsafe fn Receive_Message(
        &mut self,
        from: *mut RadioClass,
        message: RadioMessageType,
        param: *mut i32,
    ) -> RadioMessageType {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *mut AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        'switch: {
            match { (message as i32) } {
                __v if __v == (RadioMessageType_RADIO_PREPARED as i32) => {
                    if (unsafe { Target_Legal_204(self.TarCom) }) {
                        return (RadioMessageType_RADIO_NEGATIVE);
                    }
                    if (((self.Height) == (0))
                        && ((self.Ammo)
                            == ((*(unsafe {
                                CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .MaxAmmo)))
                        || (((self.Height) > (0)) && ((self.Ammo) > (0)))
                    {
                        return (RadioMessageType_RADIO_ROGER);
                    }
                    return (RadioMessageType_RADIO_NEGATIVE);
                }
                __v if __v == (RadioMessageType_RADIO_RUN_AWAY as i32) => {
                    if (self.get_IsLanding() != 0) {
                        self.set_IsLanding( (false as u32));
                        self.set_IsTakingOff( (true as u32));
                    }
                    if ((*(unsafe {
                        CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                    })).get_IsFixedWing()
                        != 0)
                    {
                        (unsafe {
                            let _target: u16 = (unsafe {
                                AircraftClass::Good_LZ((self as *mut AircraftClass).cast_const())
                            });
                            self.Assign_Destination(_target)
                        });
                        if !(unsafe { Target_Legal_204(self.NavCom) }) {
                            (unsafe {
                                MissionClass::Assign_Mission((self as *mut AircraftClass as *mut MissionClass),
                                    MissionType_MISSION_RETREAT,
                                )
                            });
                        } else {
                            (unsafe {
                                MissionClass::Assign_Mission((self as *mut AircraftClass as *mut MissionClass),
                                    MissionType_MISSION_MOVE,
                                )
                            });
                        }
                    } else {
                        (unsafe { self.Scatter(0_u32, true, false) });
                    }
                    break 'switch;
                }
                __v if __v == (RadioMessageType_RADIO_MOVE_HERE as i32) => {
                    (unsafe {
                        FootClass::Receive_Message((self as *mut AircraftClass as *mut FootClass),
                            from,
                            message,
                            param,
                        )
                    });
                    if (unsafe { Is_Target_Building_253(((*param) as u16)) }) {
                        if (((unsafe {
                            RadioClass::Transmit_Message_16((self as *mut AircraftClass as *mut RadioClass),
                                RadioMessageType_RADIO_CAN_LOAD,
                                ((unsafe { TechnoClass::As_Techno_2(((*param) as u16), true) }) as *mut RadioClass),
                            )
                        }) as i32)
                            != (RadioMessageType_RADIO_ROGER as i32))
                        {
                            return (RadioMessageType_RADIO_NEGATIVE);
                        }
                        (unsafe {
                            MissionClass::Assign_Mission((self as *mut AircraftClass as *mut MissionClass),
                                MissionType_MISSION_ENTER,
                            )
                        });
                        (unsafe { self.Assign_Destination(((*param) as u16)) });
                    } else {
                        (unsafe {
                            MissionClass::Assign_Mission((self as *mut AircraftClass as *mut MissionClass),
                                MissionType_MISSION_MOVE,
                            )
                        });
                        (unsafe { self.Assign_Destination(((*param) as u16)) });
                    }
                    (unsafe { MissionClass::Commence((self as *mut AircraftClass as *mut MissionClass)) });
                    return (RadioMessageType_RADIO_ROGER);
                }
                __v if __v == (RadioMessageType_RADIO_NEED_TO_MOVE as i32) => {
                    (unsafe {
                        FootClass::Receive_Message((self as *mut AircraftClass as *mut FootClass),
                            from,
                            message,
                            param,
                        )
                    });
                    if ((!(unsafe { Target_Legal_204(self.NavCom) })) && (!(self.get_IsTakingOff() != 0)))
                        && (!(self.get_IsLanding() != 0))
                    {
                        return (RadioMessageType_RADIO_ROGER);
                    }
                    return (RadioMessageType_RADIO_NEGATIVE);
                }
                __v if __v == (RadioMessageType_RADIO_IM_IN as i32) => {
                    if ((unsafe { CargoClass::How_Many((self as *mut AircraftClass as *mut CargoClass)) })
                        == (unsafe {
                            TechnoTypeClass::Max_Passengers(
                                &raw const (*((unsafe {
                                    CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                                } as *const TechnoTypeClass))),
                            )
                        }))
                    {
                        (unsafe { DoorClass::Close_Door((self as *mut AircraftClass as *mut DoorClass), 5, 4) });
                    }
                    if (unsafe { _Counts_As_Civ_Evac_254((from as *const ObjectClass)) }) {
                        (unsafe {
                            MissionClass::Assign_Mission((self as *mut AircraftClass as *mut MissionClass),
                                MissionType_MISSION_RETREAT,
                            )
                        });
                    }
                    return (RadioMessageType_RADIO_ATTACH);
                }
                __v if __v == (RadioMessageType_RADIO_DOCKING as i32) => {
                    if ((unsafe {
                        TechnoTypeClass::Max_Passengers(
                            &raw const (*((unsafe {
                                CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                            } as *const TechnoTypeClass))),
                        )
                    }) > (0))
                        && ((unsafe { CargoClass::How_Many((self as *mut AircraftClass as *mut CargoClass)) })
                            < (unsafe {
                                TechnoTypeClass::Max_Passengers(
                                    &raw const (*((unsafe {
                                        CCPtr_AircraftTypeClass_::operator_arrow(
                                            &raw const self.Class,
                                        )
                                    } as *const TechnoTypeClass))),
                                )
                            }))
                    {
                        (unsafe {
                            FootClass::Receive_Message((self as *mut AircraftClass as *mut FootClass),
                                from,
                                message,
                                param,
                            )
                        });
                        if (((!(self.get_IsTethered() != 0)) && (!(self.get_IsLanding() != 0)))
                            && (!(self.get_IsTakingOff() != 0)))
                            && ((self.Height) == (0))
                        {
                            (unsafe { DoorClass::Open_Door((self as *mut AircraftClass as *mut DoorClass), 5, 4) });
                            if (((unsafe {
                                RadioClass::Transmit_Message_16((self as *mut AircraftClass as *mut RadioClass),
                                    RadioMessageType_RADIO_NEED_TO_MOVE,
                                    from,
                                )
                            }) as i32)
                                == (RadioMessageType_RADIO_ROGER as i32))
                            {
                                let mut cell: i16 = 0_i16;
                                (unsafe { self.Desired_Load_Dir((from as *mut ObjectClass), &mut cell) });
                                if ((cell as i32) == (0)) {
                                    (unsafe {
                                        RadioClass::Transmit_Message_16((self as *mut AircraftClass as *mut RadioClass),
                                            RadioMessageType_RADIO_OVER_OUT,
                                            from,
                                        )
                                    });
                                } else {
                                    (*param) = ((unsafe { As_Target_213(cell) }) as i32);
                                    if (((unsafe {
                                        RadioClass::Transmit_Message_15((self as *mut AircraftClass as *mut RadioClass),
                                            RadioMessageType_RADIO_MOVE_HERE,
                                            param,
                                            from,
                                        )
                                    }) as i32)
                                        == (RadioMessageType_RADIO_YEA_NOW_WHAT as i32))
                                    {
                                        (*param) = ((unsafe {
                                            ObjectClass::As_Target((self as *mut AircraftClass as *mut ObjectClass))
                                        })
                                            as i32);
                                        (unsafe {
                                            RadioClass::Transmit_Message_17((self as *mut AircraftClass as *mut RadioClass),
                                                RadioMessageType_RADIO_TETHER,
                                            )
                                        });
                                        if (((unsafe {
                                            RadioClass::Transmit_Message_15((self as *mut AircraftClass as *mut RadioClass),
                                                RadioMessageType_RADIO_MOVE_HERE,
                                                param,
                                                from,
                                            )
                                        }) as i32)
                                            != (RadioMessageType_RADIO_ROGER as i32))
                                        {
                                            (unsafe {
                                                RadioClass::Transmit_Message_16((self as *mut AircraftClass as *mut RadioClass),
                                                    RadioMessageType_RADIO_OVER_OUT,
                                                    from,
                                                )
                                            });
                                        } else {
                                            (unsafe {
                                                TechnoClass::Unselect(
                                                    &raw mut (*(unsafe {
                                                        RadioClass::Contact_With_Whom((self as *mut AircraftClass as *mut RadioClass),
                                                        )
                                                    })),
                                                )
                                            });
                                        }
                                    }
                                }
                            }
                        }
                        return (RadioMessageType_RADIO_ROGER);
                    }
                    break 'switch;
                }
                __v if __v == (RadioMessageType_RADIO_CAN_LOAD as i32) => {
                    if ((((unsafe {
                        TechnoTypeClass::Max_Passengers(
                            &raw const (*((unsafe {
                                CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                            } as *const TechnoTypeClass))),
                        )
                    }) == (0))
                        || ((from).is_null()))
                        || (!(unsafe {
                            HouseClass::Is_Ally_13(
                                &raw const (*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                                })
                                .cast_const()),
                                (unsafe { (*from).Owner() }),
                            )
                        })))
                        || ((self.Height) > (0))
                    {
                        return (RadioMessageType_RADIO_STATIC);
                    }
                    if ((unsafe { CargoClass::How_Many((self as *mut AircraftClass as *mut CargoClass)) })
                        < (unsafe {
                            TechnoTypeClass::Max_Passengers(
                                &raw const (*((unsafe {
                                    CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                                } as *const TechnoTypeClass))),
                            )
                        }))
                    {
                        return (RadioMessageType_RADIO_ROGER);
                    }
                    return (RadioMessageType_RADIO_NEGATIVE);
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return (unsafe {
            FootClass::Receive_Message((self as *mut AircraftClass as *mut FootClass), from, message, param)
        });
    }
unsafe fn Desired_Load_Dir(&self, object: *mut ObjectClass, moveto: *mut i16) -> DirType {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_13(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *const AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        let center: i16 = (unsafe {
            Coord_Cell_78((unsafe { ObjectClass::Center_Coord((self as *const AircraftClass as *const ObjectClass)) }))
        });
        {
            let mut sweep: i32 = (FacingType_FACING_N as i32);
            'loop_: while ((sweep) < (FacingType_FACING_S as i32)) {
                'for_body: {
                    (*moveto) = ((unsafe {
                        Adjacent_Cell_109(
                            (center as u32),
                            (((FacingType_FACING_S as i32) + (sweep)) as FacingType),
                        )
                    }) as i16);
                    if (unsafe {
                        MapClass::In_Radar_21(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_129)),
                            (*moveto),
                        )
                    }) && ((((unsafe {
                        Coord_Cell_78(
                            (unsafe {
                                ObjectClass::Center_Coord(&raw const (*(object).cast_const()))
                            }),
                        )
                    }) as i32)
                        == ((*moveto) as i32))
                        || (unsafe {
                            CellClass::Is_Clear_To_Move_14(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_6(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_129,
                                        )),
                                        (*moveto),
                                    )
                                })),
                                SpeedType_SPEED_FOOT,
                                false,
                                false,
                            )
                        }))
                    {
                        return (DirType_DIR_N);
                    }
                    (*moveto) = ((unsafe {
                        Adjacent_Cell_109(
                            (center as u32),
                            (((FacingType_FACING_S as i32) - (sweep)) as FacingType),
                        )
                    }) as i16);
                    if (unsafe {
                        MapClass::In_Radar_21(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_129)),
                            (*moveto),
                        )
                    }) && ((((unsafe {
                        Coord_Cell_78(
                            (unsafe {
                                ObjectClass::Center_Coord(&raw const (*(object).cast_const()))
                            }),
                        )
                    }) as i32)
                        == ((*moveto) as i32))
                        || (unsafe {
                            CellClass::Is_Clear_To_Move_14(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_6(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_129,
                                        )),
                                        (*moveto),
                                    )
                                })),
                                SpeedType_SPEED_FOOT,
                                false,
                                false,
                            )
                        }))
                    {
                        return (DirType_DIR_N);
                    }
                }
                sweep.postfix_inc();
            }
        }
        return (DirType_DIR_N);
    }
pub unsafe fn Process_Take_Off(this: *mut Self) -> bool {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    this,
                )
            }) == ((*this).ID))
        );
        assert!(((*this).get_IsActive() != 0));
        (*this).set_IsLanding( (false as u32));
        (*this).set_IsTakingOff( (true as u32));
        if ((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const (*this).Class) })).get_IsFixedWing()
            != 0)
        {
            (unsafe { (*this).Set_Speed(255) });
            if (((*this).Height) == (anon_56_FLIGHT_LEVEL as i32)) {
                return (true);
            }
        } else {
            'switch: {
                match { (*this).Height } {
                    __v if __v == 0 => {
                        (unsafe { DoorClass::Close_Door((this as *mut DoorClass), 5, 4) });
                        (*this).PrimaryFacing = (*this).SecondaryFacing;
                        break 'switch;
                    }
                    __v if __v == ((anon_56_FLIGHT_LEVEL as i32) / (2)) => {
                        (unsafe {
                            let _facing: DirType = (unsafe { Direction_116((*this).NavCom_AircraftClass) });
                            FacingClass::Set_Desired(&raw mut (*this).PrimaryFacing, _facing)
                        });
                        break 'switch;
                    }
                    __v if __v
                        == ((anon_56_FLIGHT_LEVEL as i32)
                            - ((anon_56_FLIGHT_LEVEL as i32) / (3))) =>
                    {
                        (unsafe {
                            let _facing: DirType =
                                (unsafe { FacingClass::Desired(&raw const (*this).PrimaryFacing) });
                            FacingClass::Set_Desired(&raw mut (*this).SecondaryFacing, _facing)
                        });
                        (unsafe { (*this).Set_Speed(32) });
                        break 'switch;
                    }
                    __v if __v
                        == ((anon_56_FLIGHT_LEVEL as i32)
                            - ((anon_56_FLIGHT_LEVEL as i32) / (5))) =>
                    {
                        (unsafe { (*this).Set_Speed(64) });
                        break 'switch;
                    }
                    __v if __v == (anon_56_FLIGHT_LEVEL as i32) => {
                        (unsafe { (*this).Set_Speed(255) });
                        (*this).set_IsTakingOff( (false as u32));
                        return (true);
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
        }
        return (false);
    }
pub unsafe fn Process_Landing(this: *mut Self) -> bool {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    this,
                )
            }) == ((*this).ID))
        );
        assert!(((*this).get_IsActive() != 0));
        (*this).set_IsTakingOff( (false as u32));
        (*this).set_IsLanding( (true as u32));
        if ((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const (*this).Class) })).get_IsFixedWing()
            != 0)
        {
            let mut distance: i32 = (unsafe {
                let _coord: u32 = ((*this).NavCom as u32);
                ObjectClass::Distance_27((this as *mut ObjectClass), _coord)
            });
            if ((distance) > (256)) {
                (unsafe {
                    let _facing: DirType = (unsafe {
                        let _from: u32 = (unsafe { TechnoClass::Fire_Coord((this as *const TechnoClass), 0) });
                        let _to: u32 = (unsafe { As_Coord_206((*this).NavCom_AircraftClass) });
                        Direction_113(_from, _to)
                    });
                    FacingClass::Set_Desired(&raw mut (*this).SecondaryFacing, _facing)
                });
            }
            'switch: {
                match { (*this).Height } {
                    __v if __v == 0 => {
                        (unsafe { (*this).Set_Speed(0) });
                        (*this).set_IsLanding( (false as u32));
                        return (true);
                    }
                    _ => {
                        (unsafe {
                            let _speed: i32 = (unsafe {
                                let _lvalue: i32 = (*(unsafe {
                                    CCPtr_AircraftTypeClass_::operator_arrow(
                                        &raw const (*this).Class,
                                    )
                                }))
                                .LandingSpeed;
                                let mut _rvalue: *const fixed = &(*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                                }))
                                .AirspeedBias;
                                operator_div_18(_lvalue, _rvalue)
                            });
                            (*this).Set_Speed(_speed)
                        });
                        break 'switch;
                    }
                }
            };
        } else {
            'switch: {
                match { (*this).Height } {
                    __v if __v == 0 => {
                        (*this).set_IsLanding( (false as u32));
                        return (true);
                    }
                    __v if __v == ((anon_56_FLIGHT_LEVEL as i32) / (2)) => {
                        (unsafe { (*this).Set_Speed(0) });
                        break 'switch;
                    }
                    __v if __v == (anon_56_FLIGHT_LEVEL as i32) => {
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
        }
        return (false);
    }
unsafe fn Can_Enter_Cell(&self, mut cell: i16, _a1: FacingType) -> MoveType {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_13(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *const AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if !(unsafe {
            MapClass::In_Radar_21(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_129)),
                cell,
            )
        }) {
            return (MoveType_MOVE_NO);
        }
        let cellptr: *mut CellClass = (&mut (*(unsafe {
            MapClass::operator_index_6(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_129)),
                cell,
            )
        })) as *mut CellClass);
        let occupier: *const ObjectClass =
            (unsafe { CellClass::Cell_Occupier(&raw const (*(cellptr).cast_const())) })
                .cast_const();
        if ((((occupier).is_null())
            || (!(unsafe { ObjectClass::Is_Techno(&raw const (*occupier)) })))
            || (unsafe {
                let _house: *const HouseClass =
                    (unsafe { CCPtr_HouseClass_::to_pmutHouseClass(&raw const self.House) })
                        .cast_const();
                HouseClass::Is_Ally_10(
                    &raw const (*(unsafe {
                        CCPtr_HouseClass_::operator_arrow(
                            &raw const (*(occupier as *mut TechnoClass)).House,
                        )
                    })
                    .cast_const()),
                    _house,
                )
            }))
            || ((!(unsafe {
                TechnoClass::Is_Cloaked_76(
                    &raw const (*(occupier as *mut TechnoClass).cast_const()), (self as *const AircraftClass as *const TechnoClass),
                    false,
                )
            })) && (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_133))
                == (0))
                && ((((unsafe { AbstractClass::What_Am_I(&raw const (*( occupier as *const AbstractClass))) }) as i32)
                    != (RTTIType_RTTI_BUILDING as i32))
                    || (!((*(*(occupier as *mut BuildingClass)).Class).get_IsInvisible() != 0)))))
        {
            if !(unsafe {
                CellClass::Is_Clear_To_Move_14(
                    &raw const (*(cellptr).cast_const()),
                    SpeedType_SPEED_TRACK,
                    false,
                    false,
                )
            }) {
                return (MoveType_MOVE_NO);
            }
        }
        if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_135)).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
            && (self.get_IsOwnedByPlayer() != 0))
            && (!((*cellptr).get_IsMapped() != 0))
        {
            return (MoveType_MOVE_NO);
        }
        return (MoveType_MOVE_OK);
    }
pub unsafe fn Good_Fire_Location(this: *const Self, mut target: u16) -> u16 {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_13(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    this,
                )
            }) == ((*this).ID))
        );
        assert!(((*this).get_IsActive() != 0));
        if (unsafe { Target_Legal_204(target) }) {
            let mut range: i32 = (unsafe { TechnoClass::Weapon_Range((this as *const TechnoClass), 0) });
            let mut tcoord: u32 = (unsafe { As_Coord_206(target) });
            let mut bestcell: i16 = 0_i16;
            let mut best2cell: i16 = 0_i16;
            let mut bestval: i32 = -1_i32;
            let mut best2val: i32 = -1_i32;
            let mut altcoord: u32 = 0_u32;
            if (unsafe { Is_Target_Object_262(target) })
                && (unsafe {
                    ObjectClass::Is_Foot(
                        &raw const (*(unsafe { As_Object_263(target) }).cast_const()),
                    )
                })
            {
                let mut alttarg: u16 =
                    (*((unsafe { As_Object_263(target) }) as *mut FootClass)).NavCom;
                if (unsafe { Target_Legal_204(alttarg) }) {
                    altcoord = (unsafe { As_Coord_206(alttarg) });
                }
            }
            {
                let mut r: i32 = ((range) - (256));
                'loop_: while ((r) > (256)) {
                    'for_body: {
                        {
                            let mut face: i32 = 0;
                            'loop__3: while ((face) < (255)) {
                                'for_body_3: {
                                    let mut newcoord: u32 =
                                        (unsafe { Coord_Move_46(tcoord, ((face) as DirType), r) });
                                    let mut newcell: i16 = (unsafe { Coord_Cell_78(newcoord) });
                                    let mut actualcell: i16 = (unsafe {
                                        Coord_Cell_78(
                                            (unsafe {
                                                Coord_Sub_105(
                                                    newcoord,
                                                    (unsafe {
                                                        XY_Coord_107(
                                                            0,
                                                            (anon_56_FLIGHT_LEVEL as i32),
                                                        )
                                                    }),
                                                )
                                            }),
                                        )
                                    });
                                    if ((unsafe {
                                        MapClass::In_Radar_21(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_129,
                                            )),
                                            actualcell,
                                        )
                                    }) && ((((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_135,
                                    ))
                                    .Type
                                        as i32)
                                        != (GameEnum_GAME_NORMAL as i32))
                                        || (unsafe {
                                            CellClass::Is_Visible(
                                                &raw const (*(unsafe {
                                                    MapClass::operator_index_6(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Map_129,
                                                        )),
                                                        newcell,
                                                    )
                                                })),
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut PlayerPtr_131,
                                                )),
                                            )
                                        })))
                                        && (unsafe {
                                            AircraftClass::Cell_Seems_Ok(this, newcell, true)
                                        })
                                    {
                                        let mut dist: i32 = 0_i32;
                                        if ((altcoord) != (0_u32)) {
                                            dist = (unsafe { Distance_264(newcoord, altcoord) });
                                        } else {
                                            dist = (unsafe {
                                                ObjectClass::Distance_27((this as *mut ObjectClass), newcoord)
                                            });
                                        }
                                        if ((bestval) == (-1_i32)) || ((dist) < (bestval)) {
                                            best2val = bestval;
                                            best2cell = bestcell;
                                            bestval = dist;
                                            bestcell = newcell;
                                        }
                                    }
                                }
                                face += 16;
                            }
                        }
                        if ((bestval) != (-1_i32)) {
                            break 'loop_;
                        }
                    }
                    r -= 256;
                }
            }
            if ((best2val) == (-1_i32)) {
                best2cell = bestcell;
            }
            if ((bestval) != (-1_i32)) {
                if (unsafe { Percent_Chance_252(50) }) {
                    return (unsafe { As_Target_213(bestcell) });
                } else {
                    return (unsafe { As_Target_213(best2cell) });
                }
            }
        }
        return (0_u16);
    }
pub unsafe fn Cell_Seems_Ok(this: *const Self, mut cell: i16, mut strict: bool) -> bool {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_13(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    this,
                )
            }) == ((*this).ID))
        );
        assert!(((*this).get_IsActive() != 0));
        let mut astarget: u16 = (unsafe { As_Target_213(cell) });
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    TFixedIHeapClass_AircraftClass_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    )
                }))
            {
                'for_body: {
                    let mut air: *mut AircraftClass = (unsafe {
                        TFixedIHeapClass_AircraftClass_::Ptr_10(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                            index,
                        )
                    });
                    if ((!(air).is_null()) && ((strict) || (((air).cast_const()) != (this))))
                        && (!((*air).get_IsInLimbo() != 0))
                    {
                        if (((unsafe { Coord_Cell_78((*air).Coord) }) as i32) == (cell as i32))
                            || (((*air).NavCom as i32) == (astarget as i32))
                        {
                            return (false);
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        return (true);
    }
pub unsafe fn Pip_Count(&self) -> i32 {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_13(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *const AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        let mut retval: i32 = 0;
        let carrying_passengers: bool = ((unsafe {
            TechnoTypeClass::Max_Passengers(
                &raw const (*((unsafe {
                    CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                } as *const TechnoTypeClass))),
            )
        }) > (0))
            && ((((unsafe {
                AircraftClass::to_AircraftType(&raw const (*(self as *const AircraftClass)))
            }) as i32)
                != (AircraftType_AIRCRAFT_BADGER as i32))
                || ((self.Mission as i32) != (MissionType_MISSION_HUNT as i32)));
        if carrying_passengers {
            retval = (unsafe { CargoClass::How_Many((self as *const AircraftClass as *const CargoClass)) });
        } else {
            if (self.Ammo != 0) {
                retval = (unsafe {
                    let _lvalue: i32 = (unsafe {
                        ObjectTypeClass::Max_Pips(&raw const (*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) } as *const ObjectTypeClass)),
                        )
                    });
                    let mut _rvalue: fixed = std::mem::zeroed();
                    fixed::construct_4(
                        &raw mut _rvalue,
                        self.Ammo,
                        (*(unsafe {
                            CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .MaxAmmo,
                    );
                    operator_mul_17(_lvalue, &mut _rvalue)
                });
                if !(retval != 0) {
                    retval = 1;
                }
            }
        }
        return (retval);
    }
unsafe fn Mission_Enter(&mut self) -> i32 {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *mut AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (!(unsafe { Target_Legal_204(self.NavCom) }))
            && (((unsafe { self.In_Which_Layer() }) as i32) != (LayerType_LAYER_GROUND as i32))
        {
            if (((unsafe {
                RadioClass::Transmit_Message_17((self as *mut AircraftClass as *mut RadioClass),
                    RadioMessageType_RADIO_DOCKING,
                )
            }) as i32)
                != (RadioMessageType_RADIO_ROGER as i32))
            {
                (unsafe { self.Enter_Idle_Mode(false) });
                return (1);
            }
        }
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*INITIAL_230_get_mut()) => {
                    if ((self.Height) < (anon_56_FLIGHT_LEVEL as i32)) || (self.get_IsLanding() != 0) {
                        self.Status = ((*TAKEOFF_231_get_mut())
                            as c_char);
                    } else {
                        self.Status =
                            ((*ALTITUDE_232_get_mut())
                                as c_char);
                    }
                    break 'switch;
                }
                __v if __v == (*TAKEOFF_231_get_mut()) => {
                    if (unsafe { AircraftClass::Process_Take_Off((self as *mut AircraftClass)) }) {
                        if (unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass as *mut RadioClass)) })
                            && ((unsafe {
                                CellClass::Cell_Building(
                                    &raw const (*(unsafe {
                                        MapClass::operator_index_9(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_129,
                                            )),
                                            self.Coord,
                                        )
                                    })),
                                )
                            }) == ((unsafe { RadioClass::Contact_With_Whom((self as *mut AircraftClass as *mut RadioClass)) } as *mut BuildingClass)))
                        {
                            (unsafe {
                                RadioClass::Transmit_Message_17((self as *mut AircraftClass as *mut RadioClass),
                                    RadioMessageType_RADIO_OVER_OUT,
                                )
                            });
                        }
                        self.Status =
                            ((*ALTITUDE_232_get_mut())
                                as c_char);
                    }
                    break 'switch;
                }
                __v if __v == (*ALTITUDE_232_get_mut()) => {
                    if (unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass as *mut RadioClass)) }) {
                        if !(unsafe { Target_Legal_204(self.NavCom) }) {
                            (unsafe {
                                RadioClass::Transmit_Message_17((self as *mut AircraftClass as *mut RadioClass),
                                    RadioMessageType_RADIO_DOCKING,
                                )
                            });
                            if !(unsafe { Target_Legal_204(self.NavCom) }) {
                                (unsafe { self.Enter_Idle_Mode(false) });
                                return (1);
                            }
                        }
                        self.Status = ((*STACK_233_get_mut())
                            as c_char);
                    } else {
                        let tech: *mut TechnoClass =
                            (unsafe { TechnoClass::As_Techno_2(self.NavCom, true) });
                        if (!(tech).is_null())
                            && (((unsafe {
                                RadioClass::Transmit_Message_16((self as *mut AircraftClass as *mut RadioClass),
                                    RadioMessageType_RADIO_CAN_LOAD, (tech as *mut RadioClass),
                                )
                            }) as i32)
                                == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            (unsafe {
                                RadioClass::Transmit_Message_16((self as *mut AircraftClass as *mut RadioClass),
                                    RadioMessageType_RADIO_HELLO, (tech as *mut RadioClass),
                                )
                            });
                            (unsafe {
                                RadioClass::Transmit_Message_17((self as *mut AircraftClass as *mut RadioClass),
                                    RadioMessageType_RADIO_DOCKING,
                                )
                            });
                            self.Status =
                                ((*STACK_233_get_mut())
                                    as c_char);
                        } else {
                            (unsafe { self.Assign_Destination((0_u16)) });
                            (unsafe { self.Enter_Idle_Mode(false) });
                        }
                    }
                    break 'switch;
                }
                __v if __v == (*STACK_233_get_mut()) => {
                    if ((*(unsafe {
                        CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                    })).get_IsFixedWing()
                        != 0)
                    {
                        let mut distance: i32 = 0_i32;
                        let mut togo: u16 = 0_u16;
                        let mut building: *const BuildingClass =
                            (unsafe { TechnoClass::As_Building(self.NavCom, true) }).cast_const();
                        if !(building).is_null() {
                            togo = (unsafe {
                                As_Target_219(
                                    (unsafe {
                                        BuildingClass::Check_Point(
                                            &raw const (*building),
                                            CheckPointType_CHECK_STACK,
                                        )
                                    }),
                                )
                            });
                        } else {
                            togo = self.NavCom;
                        }
                        let mut distance = (unsafe {
                            AircraftClass::Process_Fly_To((self as *mut AircraftClass), true, togo)
                        });
                        if ((distance) < (128)) {
                            self.Status =
                                ((*DOWNWIND_234_get_mut())
                                    as c_char);
                        }
                    } else {
                        self.Status =
                            ((*DOWNWIND_234_get_mut())
                                as c_char);
                    }
                    break 'switch;
                }
                __v if __v == (*DOWNWIND_234_get_mut()) => {
                    if ((*(unsafe {
                        CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                    })).get_IsFixedWing()
                        != 0)
                    {
                        let mut distance: i32 = 0_i32;
                        let mut togo: u16 = 0_u16;
                        (unsafe { self.Set_Speed(200) });
                        let mut building: *const BuildingClass =
                            (unsafe { TechnoClass::As_Building(self.NavCom, true) }).cast_const();
                        if !(building).is_null() {
                            togo = (unsafe {
                                As_Target_219(
                                    (unsafe {
                                        BuildingClass::Check_Point(
                                            &raw const (*building),
                                            CheckPointType_CHECK_DOWNWIND,
                                        )
                                    }),
                                )
                            });
                        } else {
                            togo = self.NavCom;
                        }
                        let mut distance = (unsafe {
                            AircraftClass::Process_Fly_To((self as *mut AircraftClass), true, togo)
                        });
                        if ((distance) < (128)) {
                            self.Status =
                                ((*CROSSWIND_235_get_mut())
                                    as c_char);
                        }
                    } else {
                        self.Status =
                            ((*CROSSWIND_235_get_mut())
                                as c_char);
                    }
                    break 'switch;
                }
                __v if __v == (*CROSSWIND_235_get_mut()) => {
                    if ((*(unsafe {
                        CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                    })).get_IsFixedWing()
                        != 0)
                    {
                        let mut distance: i32 = 0_i32;
                        let mut togo: u16 = 0_u16;
                        (unsafe { self.Set_Speed(140) });
                        let mut building: *const BuildingClass =
                            (unsafe { TechnoClass::As_Building(self.NavCom, true) }).cast_const();
                        if !(building).is_null() {
                            togo = (unsafe {
                                As_Target_219(
                                    (unsafe {
                                        BuildingClass::Check_Point(
                                            &raw const (*building),
                                            CheckPointType_CHECK_CROSSWIND,
                                        )
                                    }),
                                )
                            });
                        } else {
                            togo = self.NavCom;
                        }
                        let mut distance = (unsafe {
                            AircraftClass::Process_Fly_To((self as *mut AircraftClass), true, togo)
                        });
                        if ((distance) < (128)) {
                            self.Status =
                                ((*TRAVEL_236_get_mut())
                                    as c_char);
                        }
                    } else {
                        self.Status = ((*TRAVEL_236_get_mut())
                            as c_char);
                    }
                    break 'switch;
                }
                __v if __v == (*TRAVEL_236_get_mut()) => {
                    (unsafe {
                        RadioClass::Transmit_Message_17((self as *mut AircraftClass as *mut RadioClass),
                            RadioMessageType_RADIO_DOCKING,
                        )
                    });
                    if !(unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass as *mut RadioClass)) }) {
                        (unsafe { self.Assign_Destination((0_u16)) });
                        (unsafe { self.Enter_Idle_Mode(false) });
                    } else {
                        let mut distance: i32 = (unsafe {
                            let _dest: u16 = self.NavCom;
                            AircraftClass::Process_Fly_To((self as *mut AircraftClass), true, _dest)
                        });
                        if ((*(unsafe {
                            CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                        })).get_IsFixedWing()
                            != 0)
                        {
                            if ((distance) < (1024)) {
                                self.Status =
                                    ((*LANDING_237_get_mut())
                                        as c_char);
                            }
                            return (1);
                        } else {
                            if ((distance) < (128)) {
                                if (unsafe { Target_Legal_204(self.TarCom) }) {
                                    (unsafe {
                                        let _facing: DirType =
                                            (unsafe { Direction_116(self.TarCom) });
                                        FacingClass::Set_Desired(
                                            &raw mut self.SecondaryFacing,
                                            _facing,
                                        )
                                    });
                                } else {
                                    (unsafe {
                                        let _facing: DirType = (unsafe {
                                            AircraftClass::Pose_Dir(
                                                (self as *mut AircraftClass).cast_const(),
                                            )
                                        });
                                        FacingClass::Set_Desired(
                                            &raw mut self.SecondaryFacing,
                                            _facing,
                                        )
                                    });
                                }
                                if ((distance) < (16)) {
                                    self.Status = ((*LANDING_237_get_mut())
                                        as c_char);
                                }
                                break 'switch;
                            } else {
                                (unsafe {
                                    let _facing: DirType = (unsafe { Direction_116(self.NavCom) });
                                    FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                                });
                            }
                        }
                        return (3);
                    }
                    break 'switch;
                }
                __v if __v == (*LANDING_237_get_mut()) => {
                    if (self.get_IsTakingOff() != 0)
                        && (!((*(unsafe {
                            CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                        })).get_IsFixedWing()
                            != 0))
                    {
                        (unsafe { self.Assign_Destination((0_u16)) });
                        (unsafe { self.Enter_Idle_Mode(false) });
                    }
                    if (unsafe { AircraftClass::Process_Landing((self as *mut AircraftClass)) }) {
                        'switch_inner: { match ((unsafe {
                            RadioClass::Transmit_Message_17((self as *mut AircraftClass as *mut RadioClass),
                                RadioMessageType_RADIO_IM_IN,
                            )
                        }) as i32)
                        {
                            __v if __v == (RadioMessageType_RADIO_ROGER as i32) => {
                                (unsafe {
                                    MissionClass::Assign_Mission((self as *mut AircraftClass as *mut MissionClass),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                                break 'switch_inner;
                            }
                            __v if __v == (RadioMessageType_RADIO_ATTACH as i32) => {
                                (unsafe { RadioClass::Limbo((self as *mut AircraftClass as *mut RadioClass)) });
                                (unsafe {
                                    let _object: *mut FootClass = (self as *mut AircraftClass as *mut FootClass);
                                    CargoClass::Attach(&raw mut (*(unsafe { RadioClass::Contact_With_Whom((self as *mut AircraftClass as *mut RadioClass)) } as *mut CargoClass)),
                                        _object,
                                    )
                                });
                                break 'switch_inner;
                            }
                            _ => {
                                (unsafe { self.Enter_Idle_Mode(false) });
                            }
                        } }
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
pub unsafe fn Good_LZ(this: *const Self) -> u16 {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_13(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    this,
                )
            }) == ((*this).ID))
        );
        assert!(((*this).get_IsActive() != 0));
        let mut bestcell: i16 = 0_i16;
        let mut bestdist: i32 = -1_i32;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_BuildingClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_139)),
                    )
                }))
            {
                'for_body: {
                    let mut building: *mut BuildingClass = (*(unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_139,
                            )),
                            index,
                        )
                    }));
                    if ((!(building).is_null()) && (!((*building).get_IsInLimbo() != 0)))
                        && (unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*building).House) == CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })
                    {
                        let mut dist: i32 = (unsafe { ObjectClass::Distance_25((this as *mut ObjectClass), (building as *const TechnoClass)) });
                        if (unsafe {
                            BuildingClass::operator_eq(
                                &raw const (*building),
                                (*(unsafe {
                                    CCPtr_AircraftTypeClass_::operator_arrow(
                                        &raw const (*this).Class,
                                    )
                                }))
                                .Building,
                            )
                        }) {
                            dist /= 4;
                        }
                        if ((bestdist) == (-1_i32)) || ((dist) < (bestdist)) {
                            bestdist = dist;
                            bestcell = (unsafe {
                                Coord_Cell_78(
                                    (unsafe { ObjectClass::Center_Coord(&raw const (*( building as *const ObjectClass))) }),
                                )
                            });
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        if ((bestdist) != (-1_i32)) {
            return (unsafe { As_Target_213(bestcell) });
        }
        return (unsafe { As_Target_213((unsafe { Coord_Cell_78((*this).Coord) })) });
    }
unsafe fn Set_Speed(&mut self, mut speed: i32) {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *mut AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        (unsafe { FootClass::Set_Speed((self as *mut AircraftClass as *mut FootClass), speed) });
        let sp: MPHType = ((if ((unsafe {
            let _lvalue: i32 = (unsafe {
                let _lvalue: i32 = ((*(unsafe {
                    CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                }))
                .MaxSpeed as i32);
                let mut _rvalue: *const fixed = &self.SpeedBias;
                operator_mul_17(_lvalue, _rvalue)
            });
            let mut _rvalue: *const fixed =
                &(*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                    .AirspeedBias;
            operator_mul_17(_lvalue, _rvalue)
        }) < ((MPHType_MPH_LIGHT_SPEED) as i32))
        {
            (unsafe {
                let _lvalue: i32 = (unsafe {
                    let _lvalue: i32 = ((*(unsafe {
                        CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                    }))
                    .MaxSpeed as i32);
                    let mut _rvalue: *const fixed = &self.SpeedBias;
                    operator_mul_17(_lvalue, _rvalue)
                });
                let mut _rvalue: *const fixed =
                    &(*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                        .AirspeedBias;
                operator_mul_17(_lvalue, _rvalue)
            })
        } else {
            ((MPHType_MPH_LIGHT_SPEED) as i32)
        }) as MPHType);
        (unsafe { FlyClass::Fly_Speed((self as *mut AircraftClass as *mut FlyClass), speed, sp) });
    }
unsafe fn Fire_Direction(&self) -> DirType {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_13(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *const AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        return (unsafe { FacingClass::Current(&raw const self.SecondaryFacing) });
    }
unsafe fn Scatter(&mut self, _a0: u32, _a1: bool, _a2: bool) {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *mut AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_84))
            [(self.Mission) as usize].get_IsScatter()
            != 0)
        {
            return;
        }
        if ((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFixedWing()
            != 0)
        {
            return;
        }
        if (self.get_IsLanding() != 0) || ((self.Height) == (0)) {
            self.set_IsLanding( (false as u32));
            self.set_IsTakingOff( (true as u32));
        }
        (unsafe { self.Enter_Idle_Mode(false) });
    }
unsafe fn Mission_Guard(&mut self) -> i32 {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *mut AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if ((self.Height) == (anon_56_FLIGHT_LEVEL as i32)) {
            if !(unsafe { CCPtr_TeamClass_::to_pmutTeamClass(&raw const self.Team) }).is_null() {
                if (unsafe { Target_Legal_204(self.NavCom) }) {
                    (unsafe {
                        MissionClass::Assign_Mission((self as *mut AircraftClass as *mut MissionClass),
                            MissionType_MISSION_MOVE,
                        )
                    });
                }
                return (unsafe {
                    MissionControlEntry::Normal_Delay(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut MissionControl_84,
                        ))[(self.Mission) as usize],
                    )
                });
            }
            if ((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) }))
                .PrimaryWeapon)
                .is_null()
            {
                (unsafe {
                    let _target: u16 =
                        (unsafe { As_Target_213((unsafe { Coord_Cell_78(self.Coord) })) });
                    self.Assign_Destination(_target)
                });
                (unsafe {
                    MissionClass::Assign_Mission((self as *mut AircraftClass as *mut MissionClass),
                        MissionType_MISSION_MOVE,
                    )
                });
            } else {
                if !(unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) }) {
                    (unsafe { self.Enter_Idle_Mode(false) });
                }
            }
            return (1);
        }
        if ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsHuman() != 0) {
            return (unsafe {
                MissionControlEntry::Normal_Delay(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_84))
                        [(self.Mission) as usize],
                )
            });
        }
        if ((unsafe {
            HouseClass::Available_Money(
                &raw const (*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })
                    .cast_const()),
            )
        }) >= (100))
            && ({
                let mut __tmp_29: fixed = std::mem::zeroed();
                (unsafe {
                    ((*{
                            (unsafe {
                                ObjectClass::Health_Ratio((self as *mut AircraftClass as *mut ObjectClass),
                                    &raw mut __tmp_29,
                                )
                            });
                            &mut __tmp_29
                        })) <= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_134)).ConditionYellow)
                })
            })
        {
            if (!(unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass as *mut RadioClass)) }))
                || (((self.Height) == (0))
                    && ((((unsafe {
                        AbstractClass::What_Am_I(&raw const (*(unsafe { RadioClass::Contact_With_Whom((self as *mut AircraftClass as *mut RadioClass)) } as *const AbstractClass)),
                        )
                    }) as i32)
                        != (RTTIType_RTTI_BUILDING as i32))
                        || (unsafe {
                            BuildingClass::operator_ne(
                                &raw const (*((unsafe {
                                    RadioClass::Contact_With_Whom((self as *mut AircraftClass as *mut RadioClass))
                                })
                                    as *mut BuildingClass)),
                                StructType_STRUCT_REPAIR,
                            )
                        })))
            {
                let mut building: *mut BuildingClass = (unsafe {
                    TechnoClass::Find_Docking_Bay((self as *mut AircraftClass as *mut TechnoClass),
                        StructType_STRUCT_REPAIR,
                        true,
                    )
                });
                if !((building).is_null()) {
                    (unsafe {
                        self.Assign_Destination(
                            (unsafe { ObjectClass::As_Target(&raw const (*( building as *const ObjectClass))) }),
                        )
                    });
                    (unsafe { TechnoClass::Assign_Target((self as *mut AircraftClass as *mut TechnoClass), (0_u16)) });
                    (unsafe {
                        MissionClass::Assign_Mission((self as *mut AircraftClass as *mut MissionClass),
                            MissionType_MISSION_ENTER,
                        )
                    });
                    return (1);
                }
            }
        }
        if ((self.Ammo) == (0))
            && (unsafe { TechnoClass::Is_Weapon_Equipped((self as *mut AircraftClass as *mut TechnoClass)) })
        {
            if !(unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass as *mut RadioClass)) }) {
                let mut building: *mut BuildingClass = (unsafe {
                    TechnoClass::Find_Docking_Bay((self as *mut AircraftClass as *mut TechnoClass),
                        StructType_STRUCT_HELIPAD,
                        false,
                    )
                });
                if !((building).is_null()) {
                    (unsafe {
                        self.Assign_Destination(
                            (unsafe { ObjectClass::As_Target(&raw const (*( building as *const ObjectClass))) }),
                        )
                    });
                    (unsafe { TechnoClass::Assign_Target((self as *mut AircraftClass as *mut TechnoClass), (0_u16)) });
                    (unsafe {
                        MissionClass::Assign_Mission((self as *mut AircraftClass as *mut MissionClass),
                            MissionType_MISSION_ENTER,
                        )
                    });
                    return (1);
                }
            }
        }
        if (unsafe { Target_Legal_204(self.TarCom) }) {
            (unsafe {
                MissionClass::Assign_Mission((self as *mut AircraftClass as *mut MissionClass),
                    MissionType_MISSION_ATTACK,
                )
            });
            return (1);
        }
        if !(unsafe { TechnoClass::Is_Weapon_Equipped((self as *mut AircraftClass as *mut TechnoClass)) }) {
            return ((15) * (3));
        }
        if ((self.Height) == (0))
            && (!(unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass as *mut RadioClass)) }))
        {
            (unsafe { self.Scatter(0_u32, true, false) });
            return ((15) * (3));
        }
        if (((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).State as i32)
            != (StateType_STATE_ATTACKED as i32))
        {
            let target: u16 = (unsafe {
                let _coord: u32 = self.Coord;
                HouseClass::Find_Juicy_Target(
                    &raw const (*(unsafe {
                        CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                    })
                    .cast_const()),
                    _coord,
                )
            });
            if (unsafe { Target_Legal_204(target) }) {
                (unsafe { TechnoClass::Assign_Target((self as *mut AircraftClass as *mut TechnoClass), target) });
                (unsafe {
                    MissionClass::Assign_Mission((self as *mut AircraftClass as *mut MissionClass),
                        MissionType_MISSION_ATTACK,
                    )
                });
            }
        }
        return (unsafe { FootClass::Mission_Guard((self as *mut AircraftClass as *mut FootClass)) });
    }
unsafe fn Mission_Guard_Area(&mut self) -> i32 {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *mut AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if ((self.Height) == (anon_56_FLIGHT_LEVEL as i32)) {
            if !(unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) }) {
                (unsafe { self.Enter_Idle_Mode(false) });
            }
            return (1);
        }
        if ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsHuman() != 0) {
            return (15);
        }
        if ((self.Height) == (0))
            && (!(unsafe { RadioClass::In_Radio_Contact((self as *mut AircraftClass as *mut RadioClass)) }))
        {
            (unsafe { self.Scatter(0_u32, true, false) });
            return ((15) * (3));
        }
        if (unsafe { Target_Legal_204(self.TarCom) }) {
            (unsafe {
                MissionClass::Assign_Mission((self as *mut AircraftClass as *mut MissionClass),
                    MissionType_MISSION_ATTACK,
                )
            });
            return (1);
        }
        return (unsafe { FootClass::Mission_Guard_Area((self as *mut AircraftClass as *mut FootClass)) });
    }
unsafe fn Response_Attack(&mut self) {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *mut AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        let response: VocType = (*_response_251_get_mut())[(unsafe {
            Sim_Random_Pick_248(
                0,
                (((((::std::mem::size_of::<[VocType; 2]>() as usize)
                    .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                    as usize)
                    .wrapping_sub(1_usize)) as i32),
            )
        })
            as usize];
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_51)) {
            (unsafe {
                let mut _volume: fixed = {
                    let mut __v: fixed = std::mem::zeroed();
                    fixed::construct_1(&raw mut __v, 1);
                    __v
                };
                Sound_Effect_249(response, &mut _volume, -((self.ID) + (1)))
            });
        }
    }
unsafe fn Response_Move(&mut self) {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *mut AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        let response: VocType = (*_response_250_get_mut())[(unsafe {
            Sim_Random_Pick_248(
                0,
                (((((::std::mem::size_of::<[VocType; 2]>() as usize)
                    .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                    as usize)
                    .wrapping_sub(1_usize)) as i32),
            )
        })
            as usize];
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_51)) {
            (unsafe {
                let mut _volume: fixed = {
                    let mut __v: fixed = std::mem::zeroed();
                    fixed::construct_1(&raw mut __v, 1);
                    __v
                };
                Sound_Effect_249(response, &mut _volume, -((self.ID) + (1)))
            });
        }
    }
unsafe fn Response_Select(&mut self) {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_12(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *mut AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        let response: VocType = (*_response_247_get_mut())[(unsafe {
            Sim_Random_Pick_248(
                0,
                (((((::std::mem::size_of::<[VocType; 6]>() as usize)
                    .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                    as usize)
                    .wrapping_sub(1_usize)) as i32),
            )
        })
            as usize];
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_51)) {
            (unsafe {
                let mut _volume: fixed = {
                    let mut __v: fixed = std::mem::zeroed();
                    fixed::construct_1(&raw mut __v, 1);
                    __v
                };
                Sound_Effect_249(response, &mut _volume, -((self.ID) + (1)))
            });
        }
    }
pub unsafe fn Can_Fire(&self, target: u16, which: i32) -> FireErrorType {
        assert!(
            ((unsafe {
                TFixedIHeapClass_AircraftClass_::ID_13(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_185)),
                    (self as *const AircraftClass),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (self.Passenger)
            && (!(unsafe { CargoClass::Is_Something_Attached((self as *const AircraftClass as *const CargoClass)) }))
        {
            return (FireErrorType_FIRE_AMMO);
        }
        let camera: bool = ((!(((*(unsafe {
            CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
        }))
        .PrimaryWeapon)
            .is_null()))
            && ((*(*(unsafe {
                CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
            }))
            .PrimaryWeapon).get_IsCamera()
                != 0));
        let fudge: bool = ((self.Passenger)
            || (((!(((*(unsafe {
                CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
            }))
            .PrimaryWeapon)
                .is_null()))
                && (!(((*(*(unsafe {
                    CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                }))
                .PrimaryWeapon)
                    .Bullet)
                    .is_null())))
                && ((*(*(*(unsafe {
                    CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class)
                }))
                .PrimaryWeapon)
                    .Bullet).get_IsParachuted()
                    != 0)));
        if (((fudge) && (!(camera))) && (!(self.Ammo != 0))) && (!(self.Passenger)) {
            return (FireErrorType_FIRE_AMMO);
        }
        if (camera)
            || (((fudge) && (self.Passenger))
                && (unsafe { CargoClass::Is_Something_Attached((self as *const AircraftClass as *const CargoClass)) }))
        {
            if ((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const self.Arm) }) != (0_u32))
            {
                return (FireErrorType_FIRE_REARM);
            }
            if ((unsafe {
                ObjectClass::Distance_27((self as *const AircraftClass as *const ObjectClass), (target as u32))
            }) < (if camera { 896 } else { 512 }))
                && (unsafe {
                    MapClass::In_Radar_21(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_129)),
                        (unsafe {
                            Coord_Cell_78(
                                (unsafe {
                                    ObjectClass::Center_Coord((self as *const AircraftClass as *const ObjectClass))
                                }),
                            )
                        }),
                    )
                })
            {
                return (FireErrorType_FIRE_OK);
            }
            return (FireErrorType_FIRE_RANGE);
        }
        let canfire: FireErrorType =
            (unsafe { TechnoClass::Can_Fire((self as *const AircraftClass as *const TechnoClass), target, which) });
        if ((canfire as i32) == (FireErrorType_FIRE_OK as i32)) {
            if ((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFixedWing()
                != 0)
            {
                let mut diff: i32 = (unsafe {
                    let _facing: DirType = (unsafe { Direction_116(self.TarCom) });
                    FacingClass::Difference_13(&raw const self.PrimaryFacing, _facing)
                });
                if ((unsafe { ABS_122(diff) }) > (if fudge { 16 } else { 8 })) {
                    return (FireErrorType_FIRE_FACING);
                }
            }
        }
        return (canfire);
    }
pub unsafe fn Landing_Takeoff_AI(this: *mut Self) -> bool {
        if (unsafe { DoorClass::Is_Door_Closed((this as *mut DoorClass)) })
            && (((*this).get_IsLanding() != 0) || ((*this).get_IsTakingOff() != 0))
        {
            let mut layer: LayerType = (unsafe { (*(this).cast_const()).In_Which_Layer() });
            if ((*this).get_IsLanding() != 0) {
                (unsafe { FootClass::Mark((this as *mut FootClass), MarkType_MARK_UP) });
                if ((*this).Height != 0) {
                    (*this).Height -= ((unsafe { Pixel_To_Lepton_102(1) }) as i32);
                }
                if (((*this).Height) <= (0)) {
                    (*this).Height = 0;
                    (*this).set_IsLanding( (false as u32));
                    (unsafe { (*this).Set_Speed(0) });
                    if (((unsafe { Coord_Cell_78((unsafe { ObjectClass::Center_Coord((this as *mut ObjectClass)) })) })
                        as i32)
                        == ((unsafe { As_Cell_207((*this).NavCom_AircraftClass) }) as i32))
                    {
                        (unsafe { (*this).Assign_Destination((0_u16)) });
                    }
                    if ((*(unsafe {
                        CCPtr_AircraftTypeClass_::operator_arrow(&raw const (*this).Class)
                    })).get_IsFixedWing()
                        != 0)
                        && (((*this).Mission as i32) != (MissionType_MISSION_ENTER as i32))
                    {
                        (*this).Strength = 1_i16;
                        let mut damage: i32 = ((*this).Strength as i32);
                        (unsafe {
                            MapClass::Remove(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_129)),
                                (this as *mut ObjectClass),
                                layer,
                            )
                        });
                        (unsafe {
                            (*this).Take_Damage(
                                &mut damage,
                                0,
                                WarheadType_WARHEAD_AP,
                                std::ptr::null_mut(),
                                true,
                            )
                        });
                        return (true);
                    }
                    if (unsafe { Target_Legal_204((*this).NavCom_AircraftClass) })
                        && ((unsafe { TechnoClass::As_Techno_2((*this).NavCom_AircraftClass, true) })
                            == (unsafe { RadioClass::Contact_With_Whom((this as *mut RadioClass)) }))
                    {
                        if (unsafe { RadioClass::In_Radio_Contact((this as *mut RadioClass)) })
                            && (((unsafe {
                                RadioClass::Transmit_Message_17((this as *mut RadioClass), RadioMessageType_RADIO_IM_IN)
                            }) as i32)
                                != (RadioMessageType_RADIO_ROGER as i32))
                        {
                            (unsafe { (*this).Scatter(0_u32, true, false) });
                        }
                    }
                }
                (unsafe { FootClass::Mark((this as *mut FootClass), MarkType_MARK_DOWN) });
            }
            if ((*this).get_IsTakingOff() != 0) {
                (unsafe { FootClass::Mark((this as *mut FootClass), MarkType_MARK_UP) });
                (*this).Height += ((unsafe { Pixel_To_Lepton_102(1) }) as i32);
                if (((*this).Height) >= (anon_56_FLIGHT_LEVEL as i32)) {
                    (*this).Height = (anon_56_FLIGHT_LEVEL as i32);
                    (*this).set_IsTakingOff( (false as u32));
                }
                (unsafe { FootClass::Mark((this as *mut FootClass), MarkType_MARK_DOWN) });
            }
            if ((layer as i32) != ((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)) {
                let mut ok: bool = true;
                if ((((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
                    == (LayerType_LAYER_GROUND as i32))
                    && (!((*this).get_IsTakingOff() != 0)))
                    && (!((*(unsafe {
                        CCPtr_AircraftTypeClass_::operator_arrow(&raw const (*this).Class)
                    })).get_IsFixedWing()
                        != 0))
                {
                    if !(unsafe {
                        let _target: u16 =
                            (unsafe { As_Target_213((unsafe { Coord_Cell_78((*this).Coord) })) });
                        AircraftClass::Is_LZ_Clear((this).cast_const(), _target)
                    }) {
                        (*this).set_IsTakingOff( (true as u32));
                        (unsafe { FootClass::Mark((this as *mut FootClass), MarkType_MARK_UP) });
                        (*this).Height += ((unsafe { Pixel_To_Lepton_102(1) }) as i32);
                        (unsafe { FootClass::Mark((this as *mut FootClass), MarkType_MARK_DOWN) });
                        ok = false;
                    }
                }
                if ok {
                    (unsafe {
                        MapClass::Remove(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_129)),
                            (this as *mut ObjectClass),
                            layer,
                        )
                    });
                    (unsafe {
                        let _object: *mut ObjectClass = (this as *mut ObjectClass);
                        let _layer: LayerType =
                            (unsafe { (*(this).cast_const()).In_Which_Layer() });
                        MapClass::Submit(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_129)),
                            _object,
                            _layer,
                        )
                    });
                    if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                    {
                        (unsafe { (*this).Assign_Destination((0_u16)) });
                        (unsafe {
                            RadioClass::Transmit_Message_17((this as *mut RadioClass), RadioMessageType_RADIO_TETHER)
                        });
                        (unsafe { (*this).Look(false) });
                    } else {
                        (unsafe {
                            RadioClass::Transmit_Message_17((this as *mut RadioClass), RadioMessageType_RADIO_UNTETHER)
                        });
                        if ((unsafe { RadioClass::In_Radio_Contact((this as *mut RadioClass)) })
                            && (unsafe { Target_Legal_204((*this).NavCom_AircraftClass) }))
                            && (((*this).NavCom as i32)
                                != ((unsafe {
                                    ObjectClass::As_Target(&raw const (*(unsafe { RadioClass::Contact_With_Whom((this as *mut RadioClass)) } as *const ObjectClass)),
                                    )
                                }) as i32))
                        {
                            (unsafe {
                                RadioClass::Transmit_Message_17((this as *mut RadioClass),
                                    RadioMessageType_RADIO_OVER_OUT,
                                )
                            });
                        }
                    }
                }
            }
        }
        return (false);
    }
pub unsafe fn Edge_Of_World_AI(this: *mut Self) -> bool {
        if !(unsafe {
            MapClass::In_Radar_21(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_129)),
                (unsafe { Coord_Cell_78((*this).Coord) }),
            )
        }) {
            if (((*this).Mission as i32) == (MissionType_MISSION_RETREAT as i32)) {
                'loop_: while (unsafe { CargoClass::Is_Something_Attached((this as *mut CargoClass)) }) {
                    let mut obj: *mut FootClass = (unsafe { CargoClass::Detach_Object((this as *mut CargoClass)) });
                    if (unsafe { _Counts_As_Civ_Evac_254((obj as *const ObjectClass)) }) {
                        (*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const (*obj).House)
                        }))
                        .IsCivEvacuated = true;
                    }
                    if (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const (*obj).Team) }) {
                        (*(unsafe { CCPtr_TeamClass_::operator_arrow(&raw const (*obj).Team) })).set_IsLeaveMap( (true as u32));
                    }
                    {
                        let mut __p = obj;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
                if (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const (*this).Team_AircraftClass) }) {
                    (*(unsafe { CCPtr_TeamClass_::operator_arrow(&raw const (*this).Team_AircraftClass) })).set_IsLeaveMap( (true as u32));
                }
                (unsafe { FootClass::Stun((this as *mut FootClass)) });
                {
                    let mut __p = this;
                    if !__p.is_null() {

                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                return (true);
            }
        } else {
            (*this).set_IsLocked( (true as u32));
        }
        return (false);
    }
pub unsafe fn Movement_AI(this: *mut Self) {
        if ((unsafe { Target_Legal_204((*this).NavCom_AircraftClass) })
            && (((*this).Mission as i32) == (MissionType_MISSION_GUARD as i32)))
            && (((*this).MissionQueue as i32) == (MissionType_MISSION_NONE as i32))
        {
            (unsafe { MissionClass::Assign_Mission((this as *mut MissionClass), MissionType_MISSION_MOVE) });
        }
        if (((*this).Speed_AircraftClass) != (0)) {
            if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
                == (LayerType_LAYER_GROUND as i32))
            {
                (unsafe { FootClass::Mark((this as *mut FootClass), MarkType_MARK_UP) });
                (unsafe {
                    let _coord: *mut u32 = &mut (*this).Coord;
                    let _facing: DirType =
                        (unsafe { FacingClass::to_DirType(&raw const (*this).PrimaryFacing) });
                    FlyClass::Physics((this as *mut FlyClass), _coord, _facing)
                });
                (unsafe { FootClass::Mark((this as *mut FootClass), MarkType_MARK_DOWN) });
            } else {
                (unsafe { FootClass::Mark((this as *mut FootClass), MarkType_MARK_CHANGE_REDRAW) });
                if (((unsafe {
                    let _coord: *mut u32 = &mut (*this).Coord;
                    let _facing: DirType =
                        (unsafe { FacingClass::to_DirType(&raw const (*this).PrimaryFacing) });
                    FlyClass::Physics((this as *mut FlyClass), _coord, _facing)
                }) as i32)
                    != (ResultType_RESULT_NONE as i32))
                {
                    (unsafe { FootClass::Mark((this as *mut FootClass), MarkType_MARK_CHANGE_REDRAW) });
                }
            }
        }
    }
pub unsafe fn Rotation_AI(this: *mut Self) {
        if ((unsafe { FacingClass::Is_Rotating(&raw const (*this).PrimaryFacing) }) != 0) {
            (unsafe { FootClass::Mark((this as *mut FootClass), MarkType_MARK_CHANGE_REDRAW) });
            if ((unsafe {
                let _rate: i32 = (*(unsafe {
                    CCPtr_AircraftTypeClass_::operator_arrow(&raw const (*this).Class)
                }))
                .ROT;
                FacingClass::Rotation_Adjust(&raw mut (*this).PrimaryFacing, _rate)
            }) != 0)
            {
                (unsafe { FootClass::Mark((this as *mut FootClass), MarkType_MARK_CHANGE_REDRAW) });
            }
        }
        if ((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const (*this).Class) })).get_IsFixedWing()
            != 0)
        {
            (*this).SecondaryFacing = (*this).PrimaryFacing;
        }
        if ((unsafe { FacingClass::Is_Rotating(&raw const (*this).SecondaryFacing) }) != 0) {
            (unsafe { FootClass::Mark((this as *mut FootClass), MarkType_MARK_CHANGE_REDRAW) });
            if ((unsafe {
                let _rate: i32 = (*(unsafe {
                    CCPtr_AircraftTypeClass_::operator_arrow(&raw const (*this).Class)
                }))
                .ROT;
                FacingClass::Rotation_Adjust(&raw mut (*this).SecondaryFacing, _rate)
            }) != 0)
            {
                (unsafe { FootClass::Mark((this as *mut FootClass), MarkType_MARK_CHANGE_REDRAW) });
            }
        }
    }
unsafe fn Per_Cell_Process(&mut self, why: PCPType) {
        (unsafe { BStart_82(8) });
        (unsafe { FootClass::Per_Cell_Process((self as *mut AircraftClass as *mut FootClass), why) });
        (unsafe { BEnd_83(8) });
    }
unsafe fn Assign_Destination(&mut self, dest: u16) {
        assert!((self.get_IsActive() != 0));
        if ((dest as i32) == (self.NavCom as i32)) {
            return;
        }
        if ((unsafe { Target_Legal_204(dest) })
            && ((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFixedWing()
                != 0))
            && ((self.get_IsLanding() != 0)
                || ((unsafe { Target_Legal_204(self.NavCom) })
                    && ((dest as i32) != (self.NavCom as i32))))
        {
            (unsafe { AircraftClass::Process_Take_Off((self as *mut AircraftClass)) });
            self.Status = (0 as c_char);
        }
        (unsafe { FootClass::Assign_Destination((self as *mut AircraftClass as *mut FootClass), dest) });
    }
pub unsafe fn In_Which_Layer(&self) -> LayerType {
        if ((*(unsafe { CCPtr_AircraftTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFixedWing()
            != 0)
            && ((self.Height) > (0))
        {
            return (LayerType_LAYER_TOP);
        }
        return (unsafe { ObjectClass::In_Which_Layer((self as *const AircraftClass as *const ObjectClass)) });
    }
unsafe fn Look(&mut self, incremental: bool) {
        assert!((self.get_IsActive() != 0));
        assert!(!(self.get_IsInLimbo() != 0));
        let mut sight_range: i32 =
            (*(unsafe { TechnoClass::Techno_Type_Class((self as *mut AircraftClass as *mut TechnoClass)) })).SightRange;
        if ((self.Height) == (0)) {
            sight_range = 1;
        }
        if (sight_range != 0) {
            (unsafe {
                let _cell: i16 = (unsafe { Coord_Cell_78(self.Coord) });
                let _house: *mut HouseClass =
                    (unsafe { CCPtr_HouseClass_::to_pmutHouseClass(&raw const self.House) });
                MapClass::Sight_From(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_129)),
                    _cell,
                    sight_range,
                    _house,
                    incremental,
                )
            });
        }
    }
pub unsafe fn Spied_By(&self) -> u32 {
        let mut spiedby: u32 = (unsafe { TechnoClass::Spied_By((self as *const AircraftClass as *const TechnoClass)) });
        let mut building: *mut BuildingClass = (unsafe {
            CellClass::Cell_Building(
                &raw const (*(unsafe {
                    MapClass::operator_index_9(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_129)),
                        self.Coord,
                    )
                })),
            )
        });
        if (((self.Height) == (0))
            && (unsafe { RadioClass::In_Radio_Contact((self as *const AircraftClass as *const RadioClass)) }))
            && ((building)
                == ((unsafe { RadioClass::Contact_With_Whom((self as *const AircraftClass as *const RadioClass)) } as *mut BuildingClass)))
        {
            spiedby |= (unsafe { TechnoClass::Spied_By(&raw const (*(building as *const TechnoClass))) });
        }
        return spiedby;
    }
unsafe fn Turret_Facing(&self) -> DirType {
        return (unsafe { FacingClass::Current(&raw const self.SecondaryFacing) });
    }
unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return &(*(unsafe { CCPtr_AircraftTypeClass_::operator_deref(&raw const self.Class) } as *const ObjectTypeClass));
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VALIDATE_AZ_197_SyncCell<T>(T);
impl<T> std::ops::Deref for VALIDATE_AZ_197_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VALIDATE_AZ_197_SyncCell<T> {}
unsafe impl<T> Send for VALIDATE_AZ_197_SyncCell<T> {}

unsafe fn __static_init_VALIDATE_AZ_197() -> VALIDATE_AZ_197_SyncCell<i32> {
    VALIDATE_AZ_197_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static VALIDATE_AZ_197: std::sync::OnceLock<VALIDATE_AZ_197_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VALIDATE_AZ_197_get() -> &'static i32 {
    &VALIDATE_AZ_197.get_or_init(|| unsafe { __static_init_VALIDATE_AZ_197() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VALIDATE_AZ_197_get_mut() -> &'static mut i32 {
    let cell = VALIDATE_AZ_197.get_or_init(|| unsafe { __static_init_VALIDATE_AZ_197() });
    &mut (*(cell as *const VALIDATE_AZ_197_SyncCell<i32> as *mut VALIDATE_AZ_197_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PICK_ATTACK_LOCATION_198_SyncCell<T>(T);
impl<T> std::ops::Deref for PICK_ATTACK_LOCATION_198_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PICK_ATTACK_LOCATION_198_SyncCell<T> {}
unsafe impl<T> Send for PICK_ATTACK_LOCATION_198_SyncCell<T> {}

unsafe fn __static_init_PICK_ATTACK_LOCATION_198() -> PICK_ATTACK_LOCATION_198_SyncCell<i32> {
    PICK_ATTACK_LOCATION_198_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static PICK_ATTACK_LOCATION_198: std::sync::OnceLock<PICK_ATTACK_LOCATION_198_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PICK_ATTACK_LOCATION_198_get() -> &'static i32 {
    &PICK_ATTACK_LOCATION_198.get_or_init(|| unsafe { __static_init_PICK_ATTACK_LOCATION_198() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PICK_ATTACK_LOCATION_198_get_mut() -> &'static mut i32 {
    let cell = PICK_ATTACK_LOCATION_198.get_or_init(|| unsafe { __static_init_PICK_ATTACK_LOCATION_198() });
    &mut (*(cell as *const PICK_ATTACK_LOCATION_198_SyncCell<i32> as *mut PICK_ATTACK_LOCATION_198_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TAKE_OFF_199_SyncCell<T>(T);
impl<T> std::ops::Deref for TAKE_OFF_199_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TAKE_OFF_199_SyncCell<T> {}
unsafe impl<T> Send for TAKE_OFF_199_SyncCell<T> {}

unsafe fn __static_init_TAKE_OFF_199() -> TAKE_OFF_199_SyncCell<i32> {
    TAKE_OFF_199_SyncCell(unsafe {  2
    })
}

/// The static, initialised exactly once.
pub static TAKE_OFF_199: std::sync::OnceLock<TAKE_OFF_199_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TAKE_OFF_199_get() -> &'static i32 {
    &TAKE_OFF_199.get_or_init(|| unsafe { __static_init_TAKE_OFF_199() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TAKE_OFF_199_get_mut() -> &'static mut i32 {
    let cell = TAKE_OFF_199.get_or_init(|| unsafe { __static_init_TAKE_OFF_199() });
    &mut (*(cell as *const TAKE_OFF_199_SyncCell<i32> as *mut TAKE_OFF_199_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FLY_TO_POSITION_200_SyncCell<T>(T);
impl<T> std::ops::Deref for FLY_TO_POSITION_200_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FLY_TO_POSITION_200_SyncCell<T> {}
unsafe impl<T> Send for FLY_TO_POSITION_200_SyncCell<T> {}

unsafe fn __static_init_FLY_TO_POSITION_200() -> FLY_TO_POSITION_200_SyncCell<i32> {
    FLY_TO_POSITION_200_SyncCell(unsafe {  3
    })
}

/// The static, initialised exactly once.
pub static FLY_TO_POSITION_200: std::sync::OnceLock<FLY_TO_POSITION_200_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FLY_TO_POSITION_200_get() -> &'static i32 {
    &FLY_TO_POSITION_200.get_or_init(|| unsafe { __static_init_FLY_TO_POSITION_200() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FLY_TO_POSITION_200_get_mut() -> &'static mut i32 {
    let cell = FLY_TO_POSITION_200.get_or_init(|| unsafe { __static_init_FLY_TO_POSITION_200() });
    &mut (*(cell as *const FLY_TO_POSITION_200_SyncCell<i32> as *mut FLY_TO_POSITION_200_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FIRE_AT_TARGET_201_SyncCell<T>(T);
impl<T> std::ops::Deref for FIRE_AT_TARGET_201_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FIRE_AT_TARGET_201_SyncCell<T> {}
unsafe impl<T> Send for FIRE_AT_TARGET_201_SyncCell<T> {}

unsafe fn __static_init_FIRE_AT_TARGET_201() -> FIRE_AT_TARGET_201_SyncCell<i32> {
    FIRE_AT_TARGET_201_SyncCell(unsafe {  4
    })
}

/// The static, initialised exactly once.
pub static FIRE_AT_TARGET_201: std::sync::OnceLock<FIRE_AT_TARGET_201_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FIRE_AT_TARGET_201_get() -> &'static i32 {
    &FIRE_AT_TARGET_201.get_or_init(|| unsafe { __static_init_FIRE_AT_TARGET_201() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FIRE_AT_TARGET_201_get_mut() -> &'static mut i32 {
    let cell = FIRE_AT_TARGET_201.get_or_init(|| unsafe { __static_init_FIRE_AT_TARGET_201() });
    &mut (*(cell as *const FIRE_AT_TARGET_201_SyncCell<i32> as *mut FIRE_AT_TARGET_201_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FIRE_AT_TARGET2_202_SyncCell<T>(T);
impl<T> std::ops::Deref for FIRE_AT_TARGET2_202_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FIRE_AT_TARGET2_202_SyncCell<T> {}
unsafe impl<T> Send for FIRE_AT_TARGET2_202_SyncCell<T> {}

unsafe fn __static_init_FIRE_AT_TARGET2_202() -> FIRE_AT_TARGET2_202_SyncCell<i32> {
    FIRE_AT_TARGET2_202_SyncCell(unsafe {  5
    })
}

/// The static, initialised exactly once.
pub static FIRE_AT_TARGET2_202: std::sync::OnceLock<FIRE_AT_TARGET2_202_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FIRE_AT_TARGET2_202_get() -> &'static i32 {
    &FIRE_AT_TARGET2_202.get_or_init(|| unsafe { __static_init_FIRE_AT_TARGET2_202() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FIRE_AT_TARGET2_202_get_mut() -> &'static mut i32 {
    let cell = FIRE_AT_TARGET2_202.get_or_init(|| unsafe { __static_init_FIRE_AT_TARGET2_202() });
    &mut (*(cell as *const FIRE_AT_TARGET2_202_SyncCell<i32> as *mut FIRE_AT_TARGET2_202_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RETURN_TO_BASE_203_SyncCell<T>(T);
impl<T> std::ops::Deref for RETURN_TO_BASE_203_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RETURN_TO_BASE_203_SyncCell<T> {}
unsafe impl<T> Send for RETURN_TO_BASE_203_SyncCell<T> {}

unsafe fn __static_init_RETURN_TO_BASE_203() -> RETURN_TO_BASE_203_SyncCell<i32> {
    RETURN_TO_BASE_203_SyncCell(unsafe {  6
    })
}

/// The static, initialised exactly once.
pub static RETURN_TO_BASE_203: std::sync::OnceLock<RETURN_TO_BASE_203_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RETURN_TO_BASE_203_get() -> &'static i32 {
    &RETURN_TO_BASE_203.get_or_init(|| unsafe { __static_init_RETURN_TO_BASE_203() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RETURN_TO_BASE_203_get_mut() -> &'static mut i32 {
    let cell = RETURN_TO_BASE_203.get_or_init(|| unsafe { __static_init_RETURN_TO_BASE_203() });
    &mut (*(cell as *const RETURN_TO_BASE_203_SyncCell<i32> as *mut RETURN_TO_BASE_203_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SEARCH_FOR_LZ_208_SyncCell<T>(T);
impl<T> std::ops::Deref for SEARCH_FOR_LZ_208_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SEARCH_FOR_LZ_208_SyncCell<T> {}
unsafe impl<T> Send for SEARCH_FOR_LZ_208_SyncCell<T> {}

unsafe fn __static_init_SEARCH_FOR_LZ_208() -> SEARCH_FOR_LZ_208_SyncCell<i32> {
    SEARCH_FOR_LZ_208_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SEARCH_FOR_LZ_208: std::sync::OnceLock<SEARCH_FOR_LZ_208_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SEARCH_FOR_LZ_208_get() -> &'static i32 {
    &SEARCH_FOR_LZ_208.get_or_init(|| unsafe { __static_init_SEARCH_FOR_LZ_208() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SEARCH_FOR_LZ_208_get_mut() -> &'static mut i32 {
    let cell = SEARCH_FOR_LZ_208.get_or_init(|| unsafe { __static_init_SEARCH_FOR_LZ_208() });
    &mut (*(cell as *const SEARCH_FOR_LZ_208_SyncCell<i32> as *mut SEARCH_FOR_LZ_208_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FLY_TO_LZ_209_SyncCell<T>(T);
impl<T> std::ops::Deref for FLY_TO_LZ_209_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FLY_TO_LZ_209_SyncCell<T> {}
unsafe impl<T> Send for FLY_TO_LZ_209_SyncCell<T> {}

unsafe fn __static_init_FLY_TO_LZ_209() -> FLY_TO_LZ_209_SyncCell<i32> {
    FLY_TO_LZ_209_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static FLY_TO_LZ_209: std::sync::OnceLock<FLY_TO_LZ_209_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FLY_TO_LZ_209_get() -> &'static i32 {
    &FLY_TO_LZ_209.get_or_init(|| unsafe { __static_init_FLY_TO_LZ_209() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FLY_TO_LZ_209_get_mut() -> &'static mut i32 {
    let cell = FLY_TO_LZ_209.get_or_init(|| unsafe { __static_init_FLY_TO_LZ_209() });
    &mut (*(cell as *const FLY_TO_LZ_209_SyncCell<i32> as *mut FLY_TO_LZ_209_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LAND_ON_LZ_210_SyncCell<T>(T);
impl<T> std::ops::Deref for LAND_ON_LZ_210_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LAND_ON_LZ_210_SyncCell<T> {}
unsafe impl<T> Send for LAND_ON_LZ_210_SyncCell<T> {}

unsafe fn __static_init_LAND_ON_LZ_210() -> LAND_ON_LZ_210_SyncCell<i32> {
    LAND_ON_LZ_210_SyncCell(unsafe {  2
    })
}

/// The static, initialised exactly once.
pub static LAND_ON_LZ_210: std::sync::OnceLock<LAND_ON_LZ_210_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LAND_ON_LZ_210_get() -> &'static i32 {
    &LAND_ON_LZ_210.get_or_init(|| unsafe { __static_init_LAND_ON_LZ_210() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LAND_ON_LZ_210_get_mut() -> &'static mut i32 {
    let cell = LAND_ON_LZ_210.get_or_init(|| unsafe { __static_init_LAND_ON_LZ_210() });
    &mut (*(cell as *const LAND_ON_LZ_210_SyncCell<i32> as *mut LAND_ON_LZ_210_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UNLOAD_PASSENGERS_211_SyncCell<T>(T);
impl<T> std::ops::Deref for UNLOAD_PASSENGERS_211_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UNLOAD_PASSENGERS_211_SyncCell<T> {}
unsafe impl<T> Send for UNLOAD_PASSENGERS_211_SyncCell<T> {}

unsafe fn __static_init_UNLOAD_PASSENGERS_211() -> UNLOAD_PASSENGERS_211_SyncCell<i32> {
    UNLOAD_PASSENGERS_211_SyncCell(unsafe {  3
    })
}

/// The static, initialised exactly once.
pub static UNLOAD_PASSENGERS_211: std::sync::OnceLock<UNLOAD_PASSENGERS_211_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UNLOAD_PASSENGERS_211_get() -> &'static i32 {
    &UNLOAD_PASSENGERS_211.get_or_init(|| unsafe { __static_init_UNLOAD_PASSENGERS_211() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UNLOAD_PASSENGERS_211_get_mut() -> &'static mut i32 {
    let cell = UNLOAD_PASSENGERS_211.get_or_init(|| unsafe { __static_init_UNLOAD_PASSENGERS_211() });
    &mut (*(cell as *const UNLOAD_PASSENGERS_211_SyncCell<i32> as *mut UNLOAD_PASSENGERS_211_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TAKE_OFF_212_SyncCell<T>(T);
impl<T> std::ops::Deref for TAKE_OFF_212_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TAKE_OFF_212_SyncCell<T> {}
unsafe impl<T> Send for TAKE_OFF_212_SyncCell<T> {}

unsafe fn __static_init_TAKE_OFF_212() -> TAKE_OFF_212_SyncCell<i32> {
    TAKE_OFF_212_SyncCell(unsafe {  4
    })
}

/// The static, initialised exactly once.
pub static TAKE_OFF_212: std::sync::OnceLock<TAKE_OFF_212_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TAKE_OFF_212_get() -> &'static i32 {
    &TAKE_OFF_212.get_or_init(|| unsafe { __static_init_TAKE_OFF_212() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TAKE_OFF_212_get_mut() -> &'static mut i32 {
    let cell = TAKE_OFF_212.get_or_init(|| unsafe { __static_init_TAKE_OFF_212() });
    &mut (*(cell as *const TAKE_OFF_212_SyncCell<i32> as *mut TAKE_OFF_212_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LOOK_FOR_TARGET_214_SyncCell<T>(T);
impl<T> std::ops::Deref for LOOK_FOR_TARGET_214_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LOOK_FOR_TARGET_214_SyncCell<T> {}
unsafe impl<T> Send for LOOK_FOR_TARGET_214_SyncCell<T> {}

unsafe fn __static_init_LOOK_FOR_TARGET_214() -> LOOK_FOR_TARGET_214_SyncCell<i32> {
    LOOK_FOR_TARGET_214_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static LOOK_FOR_TARGET_214: std::sync::OnceLock<LOOK_FOR_TARGET_214_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LOOK_FOR_TARGET_214_get() -> &'static i32 {
    &LOOK_FOR_TARGET_214.get_or_init(|| unsafe { __static_init_LOOK_FOR_TARGET_214() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LOOK_FOR_TARGET_214_get_mut() -> &'static mut i32 {
    let cell = LOOK_FOR_TARGET_214.get_or_init(|| unsafe { __static_init_LOOK_FOR_TARGET_214() });
    &mut (*(cell as *const LOOK_FOR_TARGET_214_SyncCell<i32> as *mut LOOK_FOR_TARGET_214_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TAKE_OFF_215_SyncCell<T>(T);
impl<T> std::ops::Deref for TAKE_OFF_215_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TAKE_OFF_215_SyncCell<T> {}
unsafe impl<T> Send for TAKE_OFF_215_SyncCell<T> {}

unsafe fn __static_init_TAKE_OFF_215() -> TAKE_OFF_215_SyncCell<i32> {
    TAKE_OFF_215_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static TAKE_OFF_215: std::sync::OnceLock<TAKE_OFF_215_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TAKE_OFF_215_get() -> &'static i32 {
    &TAKE_OFF_215.get_or_init(|| unsafe { __static_init_TAKE_OFF_215() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TAKE_OFF_215_get_mut() -> &'static mut i32 {
    let cell = TAKE_OFF_215.get_or_init(|| unsafe { __static_init_TAKE_OFF_215() });
    &mut (*(cell as *const TAKE_OFF_215_SyncCell<i32> as *mut TAKE_OFF_215_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FLY_TO_TARGET_216_SyncCell<T>(T);
impl<T> std::ops::Deref for FLY_TO_TARGET_216_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FLY_TO_TARGET_216_SyncCell<T> {}
unsafe impl<T> Send for FLY_TO_TARGET_216_SyncCell<T> {}

unsafe fn __static_init_FLY_TO_TARGET_216() -> FLY_TO_TARGET_216_SyncCell<i32> {
    FLY_TO_TARGET_216_SyncCell(unsafe {  2
    })
}

/// The static, initialised exactly once.
pub static FLY_TO_TARGET_216: std::sync::OnceLock<FLY_TO_TARGET_216_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FLY_TO_TARGET_216_get() -> &'static i32 {
    &FLY_TO_TARGET_216.get_or_init(|| unsafe { __static_init_FLY_TO_TARGET_216() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FLY_TO_TARGET_216_get_mut() -> &'static mut i32 {
    let cell = FLY_TO_TARGET_216.get_or_init(|| unsafe { __static_init_FLY_TO_TARGET_216() });
    &mut (*(cell as *const FLY_TO_TARGET_216_SyncCell<i32> as *mut FLY_TO_TARGET_216_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DROP_BOMBS_217_SyncCell<T>(T);
impl<T> std::ops::Deref for DROP_BOMBS_217_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DROP_BOMBS_217_SyncCell<T> {}
unsafe impl<T> Send for DROP_BOMBS_217_SyncCell<T> {}

unsafe fn __static_init_DROP_BOMBS_217() -> DROP_BOMBS_217_SyncCell<i32> {
    DROP_BOMBS_217_SyncCell(unsafe {  3
    })
}

/// The static, initialised exactly once.
pub static DROP_BOMBS_217: std::sync::OnceLock<DROP_BOMBS_217_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DROP_BOMBS_217_get() -> &'static i32 {
    &DROP_BOMBS_217.get_or_init(|| unsafe { __static_init_DROP_BOMBS_217() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DROP_BOMBS_217_get_mut() -> &'static mut i32 {
    let cell = DROP_BOMBS_217.get_or_init(|| unsafe { __static_init_DROP_BOMBS_217() });
    &mut (*(cell as *const DROP_BOMBS_217_SyncCell<i32> as *mut DROP_BOMBS_217_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct REGROUP_218_SyncCell<T>(T);
impl<T> std::ops::Deref for REGROUP_218_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for REGROUP_218_SyncCell<T> {}
unsafe impl<T> Send for REGROUP_218_SyncCell<T> {}

unsafe fn __static_init_REGROUP_218() -> REGROUP_218_SyncCell<i32> {
    REGROUP_218_SyncCell(unsafe {  4
    })
}

/// The static, initialised exactly once.
pub static REGROUP_218: std::sync::OnceLock<REGROUP_218_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn REGROUP_218_get() -> &'static i32 {
    &REGROUP_218.get_or_init(|| unsafe { __static_init_REGROUP_218() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn REGROUP_218_get_mut() -> &'static mut i32 {
    let cell = REGROUP_218.get_or_init(|| unsafe { __static_init_REGROUP_218() });
    &mut (*(cell as *const REGROUP_218_SyncCell<i32> as *mut REGROUP_218_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TAKE_OFF_220_SyncCell<T>(T);
impl<T> std::ops::Deref for TAKE_OFF_220_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TAKE_OFF_220_SyncCell<T> {}
unsafe impl<T> Send for TAKE_OFF_220_SyncCell<T> {}

unsafe fn __static_init_TAKE_OFF_220() -> TAKE_OFF_220_SyncCell<i32> {
    TAKE_OFF_220_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static TAKE_OFF_220: std::sync::OnceLock<TAKE_OFF_220_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TAKE_OFF_220_get() -> &'static i32 {
    &TAKE_OFF_220.get_or_init(|| unsafe { __static_init_TAKE_OFF_220() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TAKE_OFF_220_get_mut() -> &'static mut i32 {
    let cell = TAKE_OFF_220.get_or_init(|| unsafe { __static_init_TAKE_OFF_220() });
    &mut (*(cell as *const TAKE_OFF_220_SyncCell<i32> as *mut TAKE_OFF_220_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FACE_MAP_EDGE_221_SyncCell<T>(T);
impl<T> std::ops::Deref for FACE_MAP_EDGE_221_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FACE_MAP_EDGE_221_SyncCell<T> {}
unsafe impl<T> Send for FACE_MAP_EDGE_221_SyncCell<T> {}

unsafe fn __static_init_FACE_MAP_EDGE_221() -> FACE_MAP_EDGE_221_SyncCell<i32> {
    FACE_MAP_EDGE_221_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static FACE_MAP_EDGE_221: std::sync::OnceLock<FACE_MAP_EDGE_221_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FACE_MAP_EDGE_221_get() -> &'static i32 {
    &FACE_MAP_EDGE_221.get_or_init(|| unsafe { __static_init_FACE_MAP_EDGE_221() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FACE_MAP_EDGE_221_get_mut() -> &'static mut i32 {
    let cell = FACE_MAP_EDGE_221.get_or_init(|| unsafe { __static_init_FACE_MAP_EDGE_221() });
    &mut (*(cell as *const FACE_MAP_EDGE_221_SyncCell<i32> as *mut FACE_MAP_EDGE_221_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KEEP_FLYING_222_SyncCell<T>(T);
impl<T> std::ops::Deref for KEEP_FLYING_222_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KEEP_FLYING_222_SyncCell<T> {}
unsafe impl<T> Send for KEEP_FLYING_222_SyncCell<T> {}

unsafe fn __static_init_KEEP_FLYING_222() -> KEEP_FLYING_222_SyncCell<i32> {
    KEEP_FLYING_222_SyncCell(unsafe {  2
    })
}

/// The static, initialised exactly once.
pub static KEEP_FLYING_222: std::sync::OnceLock<KEEP_FLYING_222_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KEEP_FLYING_222_get() -> &'static i32 {
    &KEEP_FLYING_222.get_or_init(|| unsafe { __static_init_KEEP_FLYING_222() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KEEP_FLYING_222_get_mut() -> &'static mut i32 {
    let cell = KEEP_FLYING_222.get_or_init(|| unsafe { __static_init_KEEP_FLYING_222() });
    &mut (*(cell as *const KEEP_FLYING_222_SyncCell<i32> as *mut KEEP_FLYING_222_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TAKE_OFF_223_SyncCell<T>(T);
impl<T> std::ops::Deref for TAKE_OFF_223_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TAKE_OFF_223_SyncCell<T> {}
unsafe impl<T> Send for TAKE_OFF_223_SyncCell<T> {}

unsafe fn __static_init_TAKE_OFF_223() -> TAKE_OFF_223_SyncCell<i32> {
    TAKE_OFF_223_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static TAKE_OFF_223: std::sync::OnceLock<TAKE_OFF_223_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TAKE_OFF_223_get() -> &'static i32 {
    &TAKE_OFF_223.get_or_init(|| unsafe { __static_init_TAKE_OFF_223() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TAKE_OFF_223_get_mut() -> &'static mut i32 {
    let cell = TAKE_OFF_223.get_or_init(|| unsafe { __static_init_TAKE_OFF_223() });
    &mut (*(cell as *const TAKE_OFF_223_SyncCell<i32> as *mut TAKE_OFF_223_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FLY_TOWARD_TARGET_224_SyncCell<T>(T);
impl<T> std::ops::Deref for FLY_TOWARD_TARGET_224_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FLY_TOWARD_TARGET_224_SyncCell<T> {}
unsafe impl<T> Send for FLY_TOWARD_TARGET_224_SyncCell<T> {}

unsafe fn __static_init_FLY_TOWARD_TARGET_224() -> FLY_TOWARD_TARGET_224_SyncCell<i32> {
    FLY_TOWARD_TARGET_224_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static FLY_TOWARD_TARGET_224: std::sync::OnceLock<FLY_TOWARD_TARGET_224_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FLY_TOWARD_TARGET_224_get() -> &'static i32 {
    &FLY_TOWARD_TARGET_224.get_or_init(|| unsafe { __static_init_FLY_TOWARD_TARGET_224() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FLY_TOWARD_TARGET_224_get_mut() -> &'static mut i32 {
    let cell = FLY_TOWARD_TARGET_224.get_or_init(|| unsafe { __static_init_FLY_TOWARD_TARGET_224() });
    &mut (*(cell as *const FLY_TOWARD_TARGET_224_SyncCell<i32> as *mut FLY_TOWARD_TARGET_224_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VALIDATE_LZ_226_SyncCell<T>(T);
impl<T> std::ops::Deref for VALIDATE_LZ_226_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VALIDATE_LZ_226_SyncCell<T> {}
unsafe impl<T> Send for VALIDATE_LZ_226_SyncCell<T> {}

unsafe fn __static_init_VALIDATE_LZ_226() -> VALIDATE_LZ_226_SyncCell<i32> {
    VALIDATE_LZ_226_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static VALIDATE_LZ_226: std::sync::OnceLock<VALIDATE_LZ_226_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VALIDATE_LZ_226_get() -> &'static i32 {
    &VALIDATE_LZ_226.get_or_init(|| unsafe { __static_init_VALIDATE_LZ_226() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VALIDATE_LZ_226_get_mut() -> &'static mut i32 {
    let cell = VALIDATE_LZ_226.get_or_init(|| unsafe { __static_init_VALIDATE_LZ_226() });
    &mut (*(cell as *const VALIDATE_LZ_226_SyncCell<i32> as *mut VALIDATE_LZ_226_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TAKE_OFF_227_SyncCell<T>(T);
impl<T> std::ops::Deref for TAKE_OFF_227_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TAKE_OFF_227_SyncCell<T> {}
unsafe impl<T> Send for TAKE_OFF_227_SyncCell<T> {}

unsafe fn __static_init_TAKE_OFF_227() -> TAKE_OFF_227_SyncCell<i32> {
    TAKE_OFF_227_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static TAKE_OFF_227: std::sync::OnceLock<TAKE_OFF_227_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TAKE_OFF_227_get() -> &'static i32 {
    &TAKE_OFF_227.get_or_init(|| unsafe { __static_init_TAKE_OFF_227() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TAKE_OFF_227_get_mut() -> &'static mut i32 {
    let cell = TAKE_OFF_227.get_or_init(|| unsafe { __static_init_TAKE_OFF_227() });
    &mut (*(cell as *const TAKE_OFF_227_SyncCell<i32> as *mut TAKE_OFF_227_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FLY_TO_LZ_228_SyncCell<T>(T);
impl<T> std::ops::Deref for FLY_TO_LZ_228_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FLY_TO_LZ_228_SyncCell<T> {}
unsafe impl<T> Send for FLY_TO_LZ_228_SyncCell<T> {}

unsafe fn __static_init_FLY_TO_LZ_228() -> FLY_TO_LZ_228_SyncCell<i32> {
    FLY_TO_LZ_228_SyncCell(unsafe {  2
    })
}

/// The static, initialised exactly once.
pub static FLY_TO_LZ_228: std::sync::OnceLock<FLY_TO_LZ_228_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FLY_TO_LZ_228_get() -> &'static i32 {
    &FLY_TO_LZ_228.get_or_init(|| unsafe { __static_init_FLY_TO_LZ_228() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FLY_TO_LZ_228_get_mut() -> &'static mut i32 {
    let cell = FLY_TO_LZ_228.get_or_init(|| unsafe { __static_init_FLY_TO_LZ_228() });
    &mut (*(cell as *const FLY_TO_LZ_228_SyncCell<i32> as *mut FLY_TO_LZ_228_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LAND_229_SyncCell<T>(T);
impl<T> std::ops::Deref for LAND_229_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LAND_229_SyncCell<T> {}
unsafe impl<T> Send for LAND_229_SyncCell<T> {}

unsafe fn __static_init_LAND_229() -> LAND_229_SyncCell<i32> {
    LAND_229_SyncCell(unsafe {  3
    })
}

/// The static, initialised exactly once.
pub static LAND_229: std::sync::OnceLock<LAND_229_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LAND_229_get() -> &'static i32 {
    &LAND_229.get_or_init(|| unsafe { __static_init_LAND_229() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LAND_229_get_mut() -> &'static mut i32 {
    let cell = LAND_229.get_or_init(|| unsafe { __static_init_LAND_229() });
    &mut (*(cell as *const LAND_229_SyncCell<i32> as *mut LAND_229_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INITIAL_230_SyncCell<T>(T);
impl<T> std::ops::Deref for INITIAL_230_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INITIAL_230_SyncCell<T> {}
unsafe impl<T> Send for INITIAL_230_SyncCell<T> {}

unsafe fn __static_init_INITIAL_230() -> INITIAL_230_SyncCell<i32> {
    INITIAL_230_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static INITIAL_230: std::sync::OnceLock<INITIAL_230_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_230_get() -> &'static i32 {
    &INITIAL_230.get_or_init(|| unsafe { __static_init_INITIAL_230() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_230_get_mut() -> &'static mut i32 {
    let cell = INITIAL_230.get_or_init(|| unsafe { __static_init_INITIAL_230() });
    &mut (*(cell as *const INITIAL_230_SyncCell<i32> as *mut INITIAL_230_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TAKEOFF_231_SyncCell<T>(T);
impl<T> std::ops::Deref for TAKEOFF_231_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TAKEOFF_231_SyncCell<T> {}
unsafe impl<T> Send for TAKEOFF_231_SyncCell<T> {}

unsafe fn __static_init_TAKEOFF_231() -> TAKEOFF_231_SyncCell<i32> {
    TAKEOFF_231_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static TAKEOFF_231: std::sync::OnceLock<TAKEOFF_231_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TAKEOFF_231_get() -> &'static i32 {
    &TAKEOFF_231.get_or_init(|| unsafe { __static_init_TAKEOFF_231() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TAKEOFF_231_get_mut() -> &'static mut i32 {
    let cell = TAKEOFF_231.get_or_init(|| unsafe { __static_init_TAKEOFF_231() });
    &mut (*(cell as *const TAKEOFF_231_SyncCell<i32> as *mut TAKEOFF_231_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ALTITUDE_232_SyncCell<T>(T);
impl<T> std::ops::Deref for ALTITUDE_232_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ALTITUDE_232_SyncCell<T> {}
unsafe impl<T> Send for ALTITUDE_232_SyncCell<T> {}

unsafe fn __static_init_ALTITUDE_232() -> ALTITUDE_232_SyncCell<i32> {
    ALTITUDE_232_SyncCell(unsafe {  2
    })
}

/// The static, initialised exactly once.
pub static ALTITUDE_232: std::sync::OnceLock<ALTITUDE_232_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ALTITUDE_232_get() -> &'static i32 {
    &ALTITUDE_232.get_or_init(|| unsafe { __static_init_ALTITUDE_232() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ALTITUDE_232_get_mut() -> &'static mut i32 {
    let cell = ALTITUDE_232.get_or_init(|| unsafe { __static_init_ALTITUDE_232() });
    &mut (*(cell as *const ALTITUDE_232_SyncCell<i32> as *mut ALTITUDE_232_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct STACK_233_SyncCell<T>(T);
impl<T> std::ops::Deref for STACK_233_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for STACK_233_SyncCell<T> {}
unsafe impl<T> Send for STACK_233_SyncCell<T> {}

unsafe fn __static_init_STACK_233() -> STACK_233_SyncCell<i32> {
    STACK_233_SyncCell(unsafe {  3
    })
}

/// The static, initialised exactly once.
pub static STACK_233: std::sync::OnceLock<STACK_233_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn STACK_233_get() -> &'static i32 {
    &STACK_233.get_or_init(|| unsafe { __static_init_STACK_233() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn STACK_233_get_mut() -> &'static mut i32 {
    let cell = STACK_233.get_or_init(|| unsafe { __static_init_STACK_233() });
    &mut (*(cell as *const STACK_233_SyncCell<i32> as *mut STACK_233_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DOWNWIND_234_SyncCell<T>(T);
impl<T> std::ops::Deref for DOWNWIND_234_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DOWNWIND_234_SyncCell<T> {}
unsafe impl<T> Send for DOWNWIND_234_SyncCell<T> {}

unsafe fn __static_init_DOWNWIND_234() -> DOWNWIND_234_SyncCell<i32> {
    DOWNWIND_234_SyncCell(unsafe {  4
    })
}

/// The static, initialised exactly once.
pub static DOWNWIND_234: std::sync::OnceLock<DOWNWIND_234_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DOWNWIND_234_get() -> &'static i32 {
    &DOWNWIND_234.get_or_init(|| unsafe { __static_init_DOWNWIND_234() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DOWNWIND_234_get_mut() -> &'static mut i32 {
    let cell = DOWNWIND_234.get_or_init(|| unsafe { __static_init_DOWNWIND_234() });
    &mut (*(cell as *const DOWNWIND_234_SyncCell<i32> as *mut DOWNWIND_234_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CROSSWIND_235_SyncCell<T>(T);
impl<T> std::ops::Deref for CROSSWIND_235_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CROSSWIND_235_SyncCell<T> {}
unsafe impl<T> Send for CROSSWIND_235_SyncCell<T> {}

unsafe fn __static_init_CROSSWIND_235() -> CROSSWIND_235_SyncCell<i32> {
    CROSSWIND_235_SyncCell(unsafe {  5
    })
}

/// The static, initialised exactly once.
pub static CROSSWIND_235: std::sync::OnceLock<CROSSWIND_235_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CROSSWIND_235_get() -> &'static i32 {
    &CROSSWIND_235.get_or_init(|| unsafe { __static_init_CROSSWIND_235() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CROSSWIND_235_get_mut() -> &'static mut i32 {
    let cell = CROSSWIND_235.get_or_init(|| unsafe { __static_init_CROSSWIND_235() });
    &mut (*(cell as *const CROSSWIND_235_SyncCell<i32> as *mut CROSSWIND_235_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TRAVEL_236_SyncCell<T>(T);
impl<T> std::ops::Deref for TRAVEL_236_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TRAVEL_236_SyncCell<T> {}
unsafe impl<T> Send for TRAVEL_236_SyncCell<T> {}

unsafe fn __static_init_TRAVEL_236() -> TRAVEL_236_SyncCell<i32> {
    TRAVEL_236_SyncCell(unsafe {  6
    })
}

/// The static, initialised exactly once.
pub static TRAVEL_236: std::sync::OnceLock<TRAVEL_236_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TRAVEL_236_get() -> &'static i32 {
    &TRAVEL_236.get_or_init(|| unsafe { __static_init_TRAVEL_236() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TRAVEL_236_get_mut() -> &'static mut i32 {
    let cell = TRAVEL_236.get_or_init(|| unsafe { __static_init_TRAVEL_236() });
    &mut (*(cell as *const TRAVEL_236_SyncCell<i32> as *mut TRAVEL_236_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LANDING_237_SyncCell<T>(T);
impl<T> std::ops::Deref for LANDING_237_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LANDING_237_SyncCell<T> {}
unsafe impl<T> Send for LANDING_237_SyncCell<T> {}

unsafe fn __static_init_LANDING_237() -> LANDING_237_SyncCell<i32> {
    LANDING_237_SyncCell(unsafe {  7
    })
}

/// The static, initialised exactly once.
pub static LANDING_237: std::sync::OnceLock<LANDING_237_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LANDING_237_get() -> &'static i32 {
    &LANDING_237.get_or_init(|| unsafe { __static_init_LANDING_237() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LANDING_237_get_mut() -> &'static mut i32 {
    let cell = LANDING_237.get_or_init(|| unsafe { __static_init_LANDING_237() });
    &mut (*(cell as *const LANDING_237_SyncCell<i32> as *mut LANDING_237_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _toface_238_SyncCell<T>(T);
impl<T> std::ops::Deref for _toface_238_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _toface_238_SyncCell<T> {}
unsafe impl<T> Send for _toface_238_SyncCell<T> {}

unsafe fn __static_init__toface_238() -> _toface_238_SyncCell<[FacingType; 8]> {
    _toface_238_SyncCell(unsafe {
        [
            FacingType_FACING_S,
            FacingType_FACING_SW,
            FacingType_FACING_SE,
            FacingType_FACING_NW,
            FacingType_FACING_NE,
            FacingType_FACING_N,
            FacingType_FACING_W,
            FacingType_FACING_E,
        ]

    })
}

/// The static, initialised exactly once.
pub static _toface_238: std::sync::OnceLock<_toface_238_SyncCell<[FacingType; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _toface_238_get() -> &'static [FacingType; 8] {
    &_toface_238.get_or_init(|| unsafe { __static_init__toface_238() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _toface_238_get_mut() -> &'static mut [FacingType; 8] {
    let cell = _toface_238.get_or_init(|| unsafe { __static_init__toface_238() });
    &mut (*(cell as *const _toface_238_SyncCell<[FacingType; 8]> as *mut _toface_238_SyncCell<[FacingType; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _list_240_SyncCell<T>(T);
impl<T> std::ops::Deref for _list_240_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _list_240_SyncCell<T> {}
unsafe impl<T> Send for _list_240_SyncCell<T> {}

unsafe fn __static_init__list_240() -> _list_240_SyncCell<[i16; 16]> {
    _list_240_SyncCell(unsafe {
    [
        (-(((1) << (6)) - (1)) as i16),
        (-((1) << (6)) as i16),
        (-(((1) << (6)) + (1)) as i16),
        (-1_i32 as i16),
        0_i16,
        1_i16,
        ((((1) << (6)) - (1)) as i16),
        (((1) << (6)) as i16),
        ((((1) << (6)) + (1)) as i16),
        (-((((1) << (6)) * (2)) - (1)) as i16),
        (-(((1) << (6)) * (2)) as i16),
        (-((((1) << (6)) * (2)) + (1)) as i16),
        (-((((1) << (6)) * (3)) - (1)) as i16),
        (-(((1) << (6)) * (3)) as i16),
        (-((((1) << (6)) * (3)) + (1)) as i16),
        ((-1_i32) as i16),
    ]

    })
}

/// The static, initialised exactly once.
pub static _list_240: std::sync::OnceLock<_list_240_SyncCell<[i16; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _list_240_get() -> &'static [i16; 16] {
    &_list_240.get_or_init(|| unsafe { __static_init__list_240() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _list_240_get_mut() -> &'static mut [i16; 16] {
    let cell = _list_240.get_or_init(|| unsafe { __static_init__list_240() });
    &mut (*(cell as *const _list_240_SyncCell<[i16; 16]> as *mut _list_240_SyncCell<[i16; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _listbadger_241_SyncCell<T>(T);
impl<T> std::ops::Deref for _listbadger_241_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _listbadger_241_SyncCell<T> {}
unsafe impl<T> Send for _listbadger_241_SyncCell<T> {}

unsafe fn __static_init__listbadger_241() -> _listbadger_241_SyncCell<[i16; 26]> {
    _listbadger_241_SyncCell(unsafe {
    [
        (-(((1) << (6)) - (2)) as i16),
        (-(((1) << (6)) - (1)) as i16),
        (-((1) << (6)) as i16),
        (-(((1) << (6)) + (1)) as i16),
        (-(((1) << (6)) + (2)) as i16),
        (-2_i32 as i16),
        (-1_i32 as i16),
        0_i16,
        1_i16,
        2_i16,
        ((((1) << (6)) - (2)) as i16),
        ((((1) << (6)) - (1)) as i16),
        (((1) << (6)) as i16),
        ((((1) << (6)) + (1)) as i16),
        ((((1) << (6)) + (2)) as i16),
        (-((((1) << (6)) * (2)) - (2)) as i16),
        (-((((1) << (6)) * (2)) - (1)) as i16),
        (-(((1) << (6)) * (2)) as i16),
        (-((((1) << (6)) * (2)) + (1)) as i16),
        (-((((1) << (6)) * (2)) + (2)) as i16),
        (-((((1) << (6)) * (3)) - (2)) as i16),
        (-((((1) << (6)) * (3)) - (1)) as i16),
        (-(((1) << (6)) * (3)) as i16),
        (-((((1) << (6)) * (3)) + (1)) as i16),
        (-((((1) << (6)) * (3)) + (2)) as i16),
        ((-1_i32) as i16),
    ]

    })
}

/// The static, initialised exactly once.
pub static _listbadger_241: std::sync::OnceLock<_listbadger_241_SyncCell<[i16; 26]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _listbadger_241_get() -> &'static [i16; 26] {
    &_listbadger_241.get_or_init(|| unsafe { __static_init__listbadger_241() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _listbadger_241_get_mut() -> &'static mut [i16; 26] {
    let cell = _listbadger_241.get_or_init(|| unsafe { __static_init__listbadger_241() });
    &mut (*(cell as *const _listbadger_241_SyncCell<[i16; 26]> as *mut _listbadger_241_SyncCell<[i16; 26]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _jitter_243_SyncCell<T>(T);
impl<T> std::ops::Deref for _jitter_243_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _jitter_243_SyncCell<T> {}
unsafe impl<T> Send for _jitter_243_SyncCell<T> {}

unsafe fn __static_init__jitter_243() -> _jitter_243_SyncCell<[i32; 16]> {
    _jitter_243_SyncCell(unsafe {
    [
        0, 0, 0, 0, 1, 1, 1, 0, 0, 0, 0, 0, -1_i32, -1_i32, -1_i32, 0,
    ]

    })
}

/// The static, initialised exactly once.
pub static _jitter_243: std::sync::OnceLock<_jitter_243_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _jitter_243_get() -> &'static [i32; 16] {
    &_jitter_243.get_or_init(|| unsafe { __static_init__jitter_243() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _jitter_243_get_mut() -> &'static mut [i32; 16] {
    let cell = _jitter_243.get_or_init(|| unsafe { __static_init__jitter_243() });
    &mut (*(cell as *const _jitter_243_SyncCell<[i32; 16]> as *mut _jitter_243_SyncCell<[i32; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _response_247_SyncCell<T>(T);
impl<T> std::ops::Deref for _response_247_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _response_247_SyncCell<T> {}
unsafe impl<T> Send for _response_247_SyncCell<T> {}

unsafe fn __static_init__response_247() -> _response_247_SyncCell<[VocType; 6]> {
    _response_247_SyncCell(unsafe {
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
pub static _response_247: std::sync::OnceLock<_response_247_SyncCell<[VocType; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _response_247_get() -> &'static [VocType; 6] {
    &_response_247.get_or_init(|| unsafe { __static_init__response_247() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _response_247_get_mut() -> &'static mut [VocType; 6] {
    let cell = _response_247.get_or_init(|| unsafe { __static_init__response_247() });
    &mut (*(cell as *const _response_247_SyncCell<[VocType; 6]> as *mut _response_247_SyncCell<[VocType; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _response_250_SyncCell<T>(T);
impl<T> std::ops::Deref for _response_250_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _response_250_SyncCell<T> {}
unsafe impl<T> Send for _response_250_SyncCell<T> {}

unsafe fn __static_init__response_250() -> _response_250_SyncCell<[VocType; 2]> {
    _response_250_SyncCell(unsafe {  [VocType_VOC_ACKNOWL, VocType_VOC_AFFIRM]
    })
}

/// The static, initialised exactly once.
pub static _response_250: std::sync::OnceLock<_response_250_SyncCell<[VocType; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _response_250_get() -> &'static [VocType; 2] {
    &_response_250.get_or_init(|| unsafe { __static_init__response_250() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _response_250_get_mut() -> &'static mut [VocType; 2] {
    let cell = _response_250.get_or_init(|| unsafe { __static_init__response_250() });
    &mut (*(cell as *const _response_250_SyncCell<[VocType; 2]> as *mut _response_250_SyncCell<[VocType; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _response_251_SyncCell<T>(T);
impl<T> std::ops::Deref for _response_251_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _response_251_SyncCell<T> {}
unsafe impl<T> Send for _response_251_SyncCell<T> {}

unsafe fn __static_init__response_251() -> _response_251_SyncCell<[VocType; 2]> {
    _response_251_SyncCell(unsafe {  [VocType_VOC_AFFIRM, VocType_VOC_ACKNOWL]
    })
}

/// The static, initialised exactly once.
pub static _response_251: std::sync::OnceLock<_response_251_SyncCell<[VocType; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _response_251_get() -> &'static [VocType; 2] {
    &_response_251.get_or_init(|| unsafe { __static_init__response_251() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _response_251_get_mut() -> &'static mut [VocType; 2] {
    let cell = _response_251.get_or_init(|| unsafe { __static_init__response_251() });
    &mut (*(cell as *const _response_251_SyncCell<[VocType; 2]> as *mut _response_251_SyncCell<[VocType; 2]>)).0
}
pub unsafe fn _Counts_As_Civ_Evac_254(mut candidate: *const ObjectClass) -> bool {
    if (candidate).is_null() {
        return (false);
    }
    if (((unsafe { AbstractClass::What_Am_I(&raw const (*( candidate as *const AbstractClass))) }) as i32)
        != (RTTIType_RTTI_INFANTRY as i32))
    {
        return (false);
    }
    let mut inf: *const InfantryClass = (candidate as *const InfantryClass);
    if (((unsafe {
        InfantryClass::operator_eq(&raw const (*inf), InfantryType_INFANTRY_EINSTEIN)
    }) || (unsafe {
        InfantryClass::operator_eq(&raw const (*inf), InfantryType_INFANTRY_GENERAL)
    })) || (unsafe {
        InfantryClass::operator_eq(&raw const (*inf), InfantryType_INFANTRY_DELPHI)
    })) || (unsafe { InfantryClass::operator_eq(&raw const (*inf), InfantryType_INFANTRY_CHAN) })
    {
        return (true);
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_136)).IsTanyaEvac)
        && (unsafe { InfantryClass::operator_eq(&raw const (*inf), InfantryType_INFANTRY_TANYA) })
    {
        return (true);
    }
    if !((*(*inf).Class).get_IsCivilian() != 0) {
        return (false);
    }
    if ((*inf).get_IsTechnician() != 0) {
        return (false);
    }
    return (true);
}

pub unsafe fn __cpp2rust_init_globals() {
    *PRECISION_16_get();
    *Facing32__97_get();
    *Rotation16_99_get();
    *AdjacentCoord__108_get();
}
