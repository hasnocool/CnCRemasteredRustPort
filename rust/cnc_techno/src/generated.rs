use std::ffi::{c_char, c_void};

// ---------------------------------------------------------------------------
// Object-model state the translation reaches but could not define.
// ---------------------------------------------------------------------------
pub static mut Frame_53: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Map_86: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PlayerPtr_88: std::cell::LazyCell<*mut HouseClass> = std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut Rule_91: std::cell::LazyCell<RulesClass> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Session_92: std::cell::LazyCell<SessionClass> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Scen_93: std::cell::LazyCell<ScenarioClass> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut ScenarioInit_90: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut Units_97: std::cell::LazyCell<DynamicVectorClass_UnitClass_ptr_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Infantry_98: std::cell::LazyCell<DynamicVectorClass_InfantryClass_ptr_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Aircraft_99: std::cell::LazyCell<DynamicVectorClass_AircraftClass_ptr_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Buildings_96: std::cell::LazyCell<DynamicVectorClass_BuildingClass_ptr_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AllowVoice_51: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut Debug_Map_50: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut Debug_Unshroud_49: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut TargetScan_52: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut SpecialDialog_73: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut FormMove_75: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut FormSpeed_76: std::cell::LazyCell<SpeedType> = std::cell::LazyCell::new(|| 0);
pub static mut FormMaxSpeed_77: std::cell::LazyCell<MPHType> = std::cell::LazyCell::new(|| 0);
pub static mut TeamFormData_78: std::cell::LazyCell<[TeamFormDataStruct; 32]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut MissionControl_72: std::cell::LazyCell<[MissionControlEntry; 64]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut ColorRemaps_81: std::cell::LazyCell<[ColorRemapEntry; 16]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut FadingRed_79: std::cell::LazyCell<*const c_void> = std::cell::LazyCell::new(|| std::ptr::null());
pub static mut NewUnitsEnabled_85: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut PlayingAgainstVersion_84: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut UnitBuildPenalty_198: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut WindowList_69: std::cell::LazyCell<[[i32; 8]; 8]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut LightningShapes_74: std::cell::LazyCell<*const c_void> = std::cell::LazyCell::new(|| std::ptr::null());
pub static mut HouseTypes_138: std::cell::LazyCell<[HouseTypeClass; 20]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_139: std::cell::LazyCell<[BuildingTypeClass; 110]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_140: std::cell::LazyCell<[UnitTypeClass; 20]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_141: std::cell::LazyCell<[InfantryTypeClass; 40]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_142: std::cell::LazyCell<[AircraftTypeClass; 10]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_144: std::cell::LazyCell<[OverlayTypeClass; 60]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PipShapes_60: std::cell::LazyCell<*const c_void> = std::cell::LazyCell::new(|| std::ptr::null());
pub static mut SelectShapes_59: std::cell::LazyCell<*const c_void> = std::cell::LazyCell::new(|| std::ptr::null());
pub static mut _1_2_39: std::cell::LazyCell<fixed> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CurrentObject_83: std::cell::LazyCell<DynamicVectorClass_ObjectClass_ptr_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut LogicPage_68: std::cell::LazyCell<*mut GraphicViewPortClass> = std::cell::LazyCell::new(|| std::ptr::null_mut());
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
    pub unsafe fn operator_arrow(this: *const Self) -> *mut TriggerClass {
        return ((*this).Ptr);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (!(((*this).Ptr).is_null()));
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
    pub unsafe fn operator_eq_10(this: *const Self, mut rvalue: *mut HouseClass) -> bool {
        return (((*this).Ptr) == (rvalue));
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
    pub unsafe fn construct_1(this: *mut Self, mut ptr: *mut TeamClass) {
        (&raw mut (*this).Ptr).write(ptr);
    }
    pub unsafe fn operator_arrow(this: *const Self) -> *mut TeamClass {
        return ((*this).Ptr);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (!(((*this).Ptr).is_null()));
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
pub unsafe fn operator_ne_55(
    mut lvalue: *mut HouseClass,
    rvalue: *const CCPtr_HouseClass_,
) -> bool {
    return ((lvalue)
        != ((unsafe { CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*rvalue)) })
            as *mut HouseClass));
}
pub type anon_56 = u32;
pub const anon_56_ANIMATION_STAGES: anon_56 = 102;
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
        (&raw mut (*this).Riser).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (*this).set_IsAnimAttached(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        CCPtr_TriggerClass_::construct_1(&raw mut (*this).Trigger, std::ptr::null_mut());
        (&raw mut (*this).Strength).write(0_i16);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
    }
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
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
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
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
        if (unsafe { StageClass::About_To_Change(this as *const StageClass) }) {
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
pub type anon_57 = u32;
pub const anon_57_IS_CLOSED: anon_57 = 0;
pub const anon_57_IS_OPENING: anon_57 = 1;
pub const anon_57_IS_OPEN: anon_57 = 2;
pub const anon_57_IS_CLOSING: anon_57 = 3;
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
    pub Class: *const TeamTypeClass,
    pub House: *mut HouseClass,
    /// Packed bitfields: IsForcedActive bits 0..1, IsHasBeen bits 1..2, IsFullStrength bits 2..3, IsUnderStrength bits 3..4, IsReforming bits 4..5, IsLagging bits 5..6, IsAltered bits 6..7, IsMoving bits 7..8, IsNextMission bits 8..9, Suspended bits 9..10.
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
    pub SaveLoadPadding: [u8; 32],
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
pub unsafe fn construct_2(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut name: i32,
        mut ininame: *const c_char,
        mut remap: RemapType,
        mut verticaloffset: i32,
        mut primaryoffset: i32,
        mut primarylateral: i32,
        mut secondaryoffset: i32,
        mut secondarylateral: i32,
        mut is_nominal: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut is_theater: bool,
        mut is_turret_equipped: bool,
        mut is_remappable: bool,
        mut is_footprint: bool,
        mut rotation: i32,
        mut speed: SpeedType,
        mut horizontaloffset: i32,
    ) {
        (&raw mut (*this).Remap).write(remap);
        (*this).set_IsDoubleOwned((false as u32));
        (*this).set_IsInvisible((false as u32));
        (*this).set_IsLeader((false as u32));
        (*this).set_IsScanner((false as u32));
        (*this).set_IsNominal((is_nominal as u32));
        (*this).set_IsTheater((is_theater as u32));
        (*this).set_IsTurretEquipped((is_turret_equipped as u32));
        (*this).set_IsRepairable((true as u32));
        (*this).set_IsCrew((false as u32));
        (*this).set_IsRemappable((is_remappable as u32));
        (*this).set_IsCloakable((false as u32));
        (*this).set_IsSelfHealing((false as u32));
        (*this).set_IsExploding((false as u32));
        (*this).set_IsTwoShooter(0_u32);
        (*this).set_IsBuildable(0_u32);
        (*this).set_IsTransporter(0_u32);
        (&raw mut (*this).MZone).write(MZoneType_MZONE_NORMAL);
        (&raw mut (*this).ThreatRange).write(0_u16);
        (&raw mut (*this).MaxPassengers).write(0);
        (&raw mut (*this).SightRange).write(0);
        (&raw mut (*this).Cost).write(0);
        (&raw mut (*this).Level).write((-1_i32 as u32));
        (&raw mut (*this).Prerequisite).write(0_i32);
        (&raw mut (*this).Risk).write(0);
        (&raw mut (*this).Reward).write(0);
        (&raw mut (*this).MaxSpeed).write(MPHType_MPH_IMMOBILE);
        (&raw mut (*this).Speed).write(speed);
        (&raw mut (*this).MaxAmmo).write(-1_i32);
        (&raw mut (*this).Ownable).write(0);
        (&raw mut (*this).CameoData).write(std::ptr::null());
        (&raw mut (*this).Rotation).write(rotation);
        (&raw mut (*this).ROT).write(0);
        (&raw mut (*this).PrimaryWeapon).write(std::ptr::null());
        (&raw mut (*this).SecondaryWeapon).write(std::ptr::null());
        (&raw mut (*this).HorizontalOffset).write(horizontaloffset);
        (&raw mut (*this).VerticalOffset).write(verticaloffset);
        (&raw mut (*this).PrimaryOffset).write(primaryoffset);
        (&raw mut (*this).PrimaryLateral).write(primarylateral);
        (&raw mut (*this).SecondaryOffset).write(secondaryoffset);
        (&raw mut (*this).SecondaryLateral).write(secondarylateral);
        (&raw mut (*this).Points).write(0);
        (&raw mut (*this).Scenario).write(0_u8);
    }
pub unsafe fn Max_Passengers(this: *const Self) -> i32 {
        return ((*this).MaxPassengers);
    }
pub unsafe fn Raw_Cost(this: *const Self) -> i32 {
        return ((*this).Cost);
    }
pub unsafe fn Get_Ownable(this: *const Self) -> i32 {
        if ((*this).get_IsDoubleOwned() != 0)
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_92)).Type as i32)
                != (GameEnum_GAME_NORMAL as i32))
        {
            return ((((*this).Ownable) | (1)) | (2));
        }
        return ((*this).Ownable);
    }
pub unsafe fn Time_To_Build(this: *const Self, mut house: HousesType) -> i32 {
        let mut time: i32 = (unsafe {
            let _lvalue: i32 = (unsafe {
                let _lvalue: i32 = (*this).Cost;
                operator_mul_17(
                    _lvalue,
                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).BuildSpeedBias,
                )
            });
            let mut _rvalue: fixed = std::mem::zeroed();
            fixed::construct_4(&raw mut _rvalue, ((15) * (60)), 1000);
            operator_mul_17(_lvalue, &mut _rvalue)
        });
        let mut hptr: *mut HouseClass = (unsafe { HouseClass::As_Pointer(house) });
        if (!(!(hptr).is_null())) || (!((*hptr).get_IsActive() != 0)) {
            return time;
        }
        if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_92)).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayingAgainstVersion_84))
                == (104)))
            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayingAgainstVersion_84)) == (107))
        {
            (unsafe {
                let _lvalue: *mut i32 = &mut time;
                operator_mul_assign_27(_lvalue, &(*hptr).BuildSpeedBias)
            });
        } else {
            if (((unsafe { AbstractTypeClass::What_Am_I(this as *mut AbstractTypeClass) }) as i32)
                == (RTTIType_RTTI_BUILDINGTYPE as i32))
                || (((unsafe { AbstractTypeClass::What_Am_I(this as *mut AbstractTypeClass) }) as i32)
                    == (RTTIType_RTTI_INFANTRYTYPE as i32))
            {
                (unsafe {
                    let _lvalue: *mut i32 = &mut time;
                    operator_mul_assign_27(_lvalue, &(*hptr).BuildSpeedBias)
                });
            } else {
                (unsafe {
                    let _lvalue: *mut i32 = &mut time;
                    let mut _rvalue: fixed = std::mem::zeroed();
                    (unsafe {
                        let mut _rvalue: fixed = std::mem::zeroed();
                        fixed::construct_4(
                            &raw mut _rvalue,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitBuildPenalty_198)),
                            100,
                        );
                        fixed::operator_mul_15(
                            &raw const (*hptr).BuildSpeedBias,
                            &raw mut _rvalue,
                            &mut _rvalue,
                        )
                    });
                    operator_mul_assign_27(_lvalue, &mut _rvalue)
                });
            }
        }
        if (!((*hptr).get_IsHuman() != 0))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).Diff
                [((*hptr).Difficulty) as usize].get_IsBuildSlowdown()
                != 0)
        {
            time = (unsafe {
                let _lvalue: i32 = time;
                let mut _rvalue: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _value: fixed = std::mem::zeroed();
                    fixed::construct_4(
                        &raw mut _value,
                        (((*hptr).IQ)
                            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).MaxIQ)),
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).MaxIQ) * (2)),
                    );
                    Inverse_38(&raw mut _rvalue, &mut _value)
                });
                operator_mul_17(_lvalue, &mut _rvalue)
            });
        }
        let mut power: fixed = {
            let mut __v: fixed = std::mem::zeroed();
            fixed::construct_1(
                &raw mut __v,
                (unsafe { HouseClass::Power_Fraction(&raw const (*(hptr).cast_const())) }),
            );
            __v
        };
        let mut scale: fixed = std::mem::zeroed();
    fixed::construct_1(&raw mut scale, 1);
        if (unsafe { fixed::operator_eq_38(&raw const power, 0) }) {
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                fixed::construct_4(&raw mut _arg0, 4, 1);
                scale = _arg0;
            });
        } else if (unsafe {
            ((*(&raw const power))) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_39)))
        }) {
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                fixed::construct_4(&raw mut _arg0, 5, 2);
                scale = _arg0;
            });
        } else if (unsafe { fixed::operator_lt_34(&raw const power, 1) }) {
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                fixed::construct_4(&raw mut _arg0, 3, 2);
                scale = _arg0;
            });
        }
        (unsafe {
            let _lvalue: *mut i32 = &mut time;
            operator_mul_assign_27(_lvalue, &scale)
        });
        let mut divisor: i32 = (unsafe {
            HouseClass::Factory_Count(
                &raw const (*(hptr).cast_const()),
                (unsafe { AbstractTypeClass::What_Am_I(this as *mut AbstractTypeClass) }),
            )
        });
        if ((divisor) != (0)) {
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut NewUnitsEnabled_85)) {
                time /= (if ((divisor) < (2)) { (divisor) } else { (2) });
            } else {
                time /= divisor;
            }
        }
        return (time);
    }
pub unsafe fn Cost_Of(this: *const Self) -> i32 {
        return ((*this).Cost);
    }
pub unsafe fn Get_Cameo_Data(this: *const Self) -> *const c_void {
        return ((*this).CameoData);
    }
pub unsafe fn Repair_Cost(this: *const Self) -> i32 {
        let mut repair_cost: i32 = 0;
        if (unsafe { ObjectTypeClass::Is_Foot(this as *mut ObjectTypeClass) }) {
            repair_cost = (((unsafe { TechnoTypeClass::Raw_Cost(this) })
                / (((*this).MaxStrength as i32)
                    / ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).URepairStep)))
                * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).URepairPercent));
        } else {
            repair_cost = (((unsafe { TechnoTypeClass::Raw_Cost(this) })
                / (((*this).MaxStrength as i32)
                    / ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).RepairStep)))
                * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).RepairPercent));
        }
        repair_cost = (if ((repair_cost) > (1)) {
            (repair_cost)
        } else {
            (1)
        });
        return repair_cost;
    }
pub unsafe fn Repair_Step(this: *const Self) -> i32 {
        if (unsafe { ObjectTypeClass::Is_Foot(this as *mut ObjectTypeClass) }) {
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).URepairStep);
        }
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).RepairStep);
    }
pub unsafe fn Is_Two_Shooter(this: *const Self) -> bool {
        if (!(((*this).PrimaryWeapon).is_null()))
            && ((((*this).PrimaryWeapon) == ((*this).SecondaryWeapon))
                || (((*(*this).PrimaryWeapon).Burst) > (1)))
        {
            return (true);
        }
        return (false);
    }
pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present(&raw mut (*ini), (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) }))
        }) {
            (*this).set_IsDoubleOwned( ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                let _def: bool = ((*this).get_IsDoubleOwned() != 0);
                CCINIClass::Get_Bool(&raw mut (*ini), _section, c"DoubleOwned".as_ptr(), _def)
            }) as u32));
            (*this).ThreatRange = ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                let _def: i32 = ((*this).ThreatRange as i32);
                CCINIClass::Get_Lepton(&raw mut (*ini), _section, c"GuardRange".as_ptr(), _def)
            }) as u16);
            (*this).set_IsExploding( ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                let _def: bool = ((*this).get_IsExploding() != 0);
                CCINIClass::Get_Bool(&raw mut (*ini), _section, c"Explodes".as_ptr(), _def)
            }) as u32));
            (*this).PrimaryWeapon = (unsafe {
                WeaponTypeClass::As_Pointer(
                    (unsafe {
                        let _section: *const c_char =
                            (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                        let _def: WeaponType = if !(((*this).PrimaryWeapon).is_null()) {
                            (((*(*this).PrimaryWeapon).ID) as WeaponType)
                        } else {
                            WeaponType_WEAPON_NONE
                        };
                        CCINIClass::Get_WeaponType(
                            &raw mut (*ini),
                            _section,
                            c"Primary".as_ptr(),
                            _def,
                        )
                    }),
                )
            })
            .cast_const();
            (*this).SecondaryWeapon = (unsafe {
                WeaponTypeClass::As_Pointer(
                    (unsafe {
                        let _section: *const c_char =
                            (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                        let _def: WeaponType = if !(((*this).SecondaryWeapon).is_null()) {
                            (((*(*this).SecondaryWeapon).ID) as WeaponType)
                        } else {
                            WeaponType_WEAPON_NONE
                        };
                        CCINIClass::Get_WeaponType(
                            &raw mut (*ini),
                            _section,
                            c"Secondary".as_ptr(),
                            _def,
                        )
                    }),
                )
            })
            .cast_const();
            (*this).set_IsCloakable( ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                let _def: bool = ((*this).get_IsCloakable() != 0);
                CCINIClass::Get_Bool(&raw mut (*ini), _section, c"Cloakable".as_ptr(), _def)
            }) as u32));
            (*this).set_IsCrushable( ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                let _def: bool = ((*this).get_IsCrushable() != 0);
                CCINIClass::Get_Bool(&raw mut (*ini), _section, c"Crushable".as_ptr(), _def)
            }) as u32));
            (*this).set_IsScanner( ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                let _def: bool = ((*this).get_IsScanner() != 0);
                CCINIClass::Get_Bool(&raw mut (*ini), _section, c"Sensors".as_ptr(), _def)
            }) as u32));
            (*this).Armor = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                let _def: ArmorType = (*this).Armor;
                CCINIClass::Get_ArmorType(&raw mut (*ini), _section, c"Armor".as_ptr(), _def)
            });
            (*this).Prerequisite = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                let _def: i32 = (*this).Prerequisite;
                CCINIClass::Get_Buildings(&raw mut (*ini), _section, c"Prerequisite".as_ptr(), _def)
            });
            (*this).MaxStrength = ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                let _def: i32 = ((*this).MaxStrength as i32);
                CCINIClass::Get_Int(&raw mut (*ini), _section, c"Strength".as_ptr(), _def)
            }) as u16);
            (*this).SightRange = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                let _def: i32 = (*this).SightRange;
                CCINIClass::Get_Int(&raw mut (*ini), _section, c"Sight".as_ptr(), _def)
            });
            (*this).Level = ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                let _def: i32 = ((*this).Level as i32);
                CCINIClass::Get_Int(&raw mut (*ini), _section, c"TechLevel".as_ptr(), _def)
            }) as u32);
            {
                let mut __tmp_39: fixed = std::mem::zeroed();
                (*this).MaxSpeed = ((unsafe {
                    _Scale_To_256_199(
                        (unsafe {
                            let _section: *const c_char =
                                (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                            let _def: i32 = (unsafe {
                                fixed::operator_mul_16(
                                    &(*{
                                        fixed::construct_4(
                                            &raw mut __tmp_39,
                                            ((*this).MaxSpeed as i32),
                                            256,
                                        );
                                        &mut __tmp_39
                                    }),
                                    100,
                                )
                            });
                            CCINIClass::Get_Int(&raw mut (*ini), _section, c"Speed".as_ptr(), _def)
                        }),
                    )
                }) as MPHType)
            };
            (*this).Cost = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                let _def: i32 = (*this).Cost;
                CCINIClass::Get_Int(&raw mut (*ini), _section, c"Cost".as_ptr(), _def)
            });
            (*this).MaxAmmo = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                let _def: i32 = (*this).MaxAmmo;
                CCINIClass::Get_Int(&raw mut (*ini), _section, c"Ammo".as_ptr(), _def)
            });
            (*this).Risk = {
                (*this).Reward = {
                    (*this).Points = (unsafe {
                        let _section: *const c_char =
                            (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                        let _def: i32 = (*this).Points;
                        CCINIClass::Get_Int(&raw mut (*ini), _section, c"Points".as_ptr(), _def)
                    });
                    (*this).Points
                };
                (*this).Reward
            };
            (*this).Ownable = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                let _def: i32 = (*this).Ownable;
                CCINIClass::Get_Owners(&raw mut (*ini), _section, c"Owner".as_ptr(), _def)
            });
            (*this).set_IsCrew( ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                let _def: bool = ((*this).get_IsCrew() != 0);
                CCINIClass::Get_Bool(&raw mut (*ini), _section, c"Crewed".as_ptr(), _def)
            }) as u32));
            (*this).set_IsRepairable( ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                let _def: bool = ((*this).get_IsRepairable() != 0);
                CCINIClass::Get_Bool(&raw mut (*ini), _section, c"Repairable".as_ptr(), _def)
            }) as u32));
            (*this).set_IsInvisible( ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                let _def: bool = ((*this).get_IsInvisible() != 0);
                CCINIClass::Get_Bool(&raw mut (*ini), _section, c"Invisible".as_ptr(), _def)
            }) as u32));
            (*this).set_IsSelfHealing( ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                let _def: bool = ((*this).get_IsSelfHealing() != 0);
                CCINIClass::Get_Bool(&raw mut (*ini), _section, c"SelfHealing".as_ptr(), _def)
            }) as u32));
            (*this).ROT = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                let _def: i32 = (*this).ROT;
                CCINIClass::Get_Int(&raw mut (*ini), _section, c"ROT".as_ptr(), _def)
            });
            (*this).MaxPassengers = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                let _def: i32 = (*this).MaxPassengers;
                CCINIClass::Get_Int(&raw mut (*ini), _section, c"Passengers".as_ptr(), _def)
            });
            (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this as *mut AbstractTypeClass) });
                let _def: *const c_char = ((*this).GraphicName.as_mut_ptr()).cast_const();
                let _buffer: *mut c_char = (*this).GraphicName.as_mut_ptr();
                let _size: i32 = (::std::mem::size_of::<[c_char; 16]>() as i32);
                CCINIClass::Get_String_13(
                    &raw mut (*ini),
                    _section,
                    c"Image".as_ptr(),
                    _def,
                    _buffer,
                    _size,
                )
            });
            (*this).set_IsLeader( (false as u32));
            if (!(((*this).PrimaryWeapon).is_null())) && (((*(*this).PrimaryWeapon).Attack) > (0)) {
                (*this).set_IsLeader( (true as u32));
            }
            if ((!(((*this).PrimaryWeapon).is_null()))
                && (!(((*(*this).PrimaryWeapon).WarheadPtr).is_null())))
                && ((*(*(*this).PrimaryWeapon).WarheadPtr).get_IsWallDestroyer() != 0)
            {
                (*this).MZone = MZoneType_MZONE_DESTROYER;
            }
            if (((*this).Speed as i32) == (SpeedType_SPEED_FLOAT as i32)) {
                (*this).MZone = MZoneType_MZONE_WATER;
            }
            return (true);
        }
        return (false);
    }
pub unsafe fn Legal_Placement(this: *const Self, mut pos: i16) -> i32 {
        if ((pos as i32) == (-1_i32)) {
            return (0);
        }
        let mut offset: *const i16 = (unsafe { ObjectTypeClass::Occupy_List(this as *mut ObjectTypeClass, true) });
        let mut build: bool = (((unsafe { AbstractTypeClass::What_Am_I(this as *mut AbstractTypeClass) }) as i32)
            == (RTTIType_RTTI_BUILDINGTYPE as i32));
        'loop_: while (!((offset).is_null())) && (((*offset) as i32) != (-1_i32)) {
            let mut cell: i16 = (((pos as i32) + ((*offset.postfix_inc()) as i32)) as i16);
            if !(unsafe {
                MapClass::In_Radar_17(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                    cell,
                )
            }) {
                return ((false) as i32);
            }
            if build {
                if !(unsafe {
                    CellClass::Is_Clear_To_Build(
                        &raw const (*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                                cell,
                            )
                        })),
                        (*this).Speed,
                    )
                }) {
                    return (0);
                }
            } else {
                if !(unsafe {
                    CellClass::Is_Clear_To_Move_9(
                        &raw const (*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                                cell,
                            )
                        })),
                        (*this).Speed,
                        false,
                        false,
                    )
                }) {
                    return (0);
                }
            }
        }
        return (1);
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

impl Default for InfantryTypeClass { fn default() -> Self { unsafe { std::mem::zeroed() } } }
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

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AnimTypeClass {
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
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_ObjectClass_ptr_ {
    Items: [*mut ObjectClass; 1024],
    ActiveCount: i32,
}
impl DynamicVectorClass_ObjectClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
}
impl Default for DynamicVectorClass_ObjectClass_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_ObjectClass_ptr_ {
                Items: [std::ptr::null_mut(); 1024],
                ActiveCount: 0_i32,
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
pub struct DynamicVectorClass_InfantryClass_ptr_ {
    Items: [*mut InfantryClass; 1024],
    ActiveCount: i32,
}
impl DynamicVectorClass_InfantryClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Ptr_6(this: *mut Self, mut index: i32) -> *mut *mut InfantryClass {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl Default for DynamicVectorClass_InfantryClass_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_InfantryClass_ptr_ {
                Items: [std::ptr::null_mut(); 1024],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_AircraftClass_ptr_ {
    Items: [*mut AircraftClass; 1024],
    ActiveCount: i32,
}
impl DynamicVectorClass_AircraftClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Ptr_6(this: *mut Self, mut index: i32) -> *mut *mut AircraftClass {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl Default for DynamicVectorClass_AircraftClass_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_AircraftClass_ptr_ {
                Items: [std::ptr::null_mut(); 1024],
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
pub struct anon_66 {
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
pub union anon_65 {
    pub Occupy: anon_66,
    pub Composite: u8,
}
impl Default for anon_65 {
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
    pub Flag: anon_65,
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
        return &mut ((*this).Cells[((unsafe { Coord_Cell_67(coord) }) as u16) as usize]);
    }
    pub unsafe fn operator_index_6(this: *const Self, mut coord: u32) -> *const CellClass {
        return &((*this).Cells[((unsafe { Coord_Cell_67(coord) }) as u16) as usize]);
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
pub unsafe fn BStart_70(mut bench: i32) {}
pub unsafe fn BEnd_71(mut bench: i32) {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MissionControlEntry {
    pub IsNoThreat: bool,
    pub IsZombie: bool,
    pub IsRecruitable: bool,
    pub IsRetaliate: bool,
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
pub unsafe fn Lepton_To_Pixel_82(mut lepton: i32) -> i32 {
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
pub unsafe fn Coord_X_145(mut coord: u32) -> i32 {
    return ((((coord) >> (16)) & (65535_u32)) as i32);
}
pub unsafe fn Coord_Y_146(mut coord: u32) -> i32 {
    return ((((coord) >> (0)) & (65535_u32)) as i32);
}
pub unsafe fn Cell_X_147(mut cell: i16) -> i32 {
    return (((cell as u16) as i32) & (63));
}
pub unsafe fn Cell_Y_148(mut cell: i16) -> i32 {
    return ((((cell as u16) as i32) >> (6)) & (63));
}
pub unsafe fn XY_Cell_149(mut x: i32, mut y: i32) -> i16 {
    return (((((y) & (63)) << (6)) | ((x) & (63))) as i16);
}
pub unsafe fn XY_Coord_150(mut x: i32, mut y: i32) -> u32 {
    return (((((x) & (65535)) as u32) << (16)) | (((y) & (65535)) as u32));
}
pub unsafe fn Cell_Coord_151(mut cell: i16) -> u32 {
    return (unsafe {
        let _x: i32 = (unsafe { Cell_X_147(cell) });
        let _y: i32 = (unsafe { Cell_Y_148(cell) });
        XY_Coord_150(_x, _y)
    });
}
pub unsafe fn Coord_Cell_67(mut coord: u32) -> i16 {
    let mut value: u32 = coord;
    return (((((value) >> (8)) & (255_u32)) | (((value) >> (26)) & (63_u32))) as i16);
}
pub unsafe fn Coord_Move_152(mut coord: u32, mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        let _x: i32 = ((unsafe { Coord_X_145(coord) }) + (x));
        let _y: i32 = ((unsafe { Coord_Y_146(coord) }) + (y));
        XY_Coord_150(_x, _y)
    });
}
pub unsafe fn Cell_To_Lepton_153(mut cell: i16) -> i32 {
    return (cell as i32);
}
pub unsafe fn Random_Pick_154(mut low: InfantryType, mut high: InfantryType) -> InfantryType {
    return (low);
}
pub unsafe fn Random_Pick_155(mut low: i32, mut high: i32) -> i32 {
    return (low);
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut type_: StructType) -> *const BuildingTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_139))
            [(type_ as i32) as usize]);
    }
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut type_: UnitType) -> *const UnitTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypes_140))
            [(type_ as i32) as usize]);
    }
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut type_: InfantryType) -> *const InfantryTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_141))
            [(type_ as i32) as usize]);
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut type_: AircraftType) -> *const AircraftTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypes_142))
            [(type_ as i32) as usize]);
    }
}
impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: HousesType) -> *const HouseTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_138))
            [(house as i32) as usize]);
    }
}
impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_144))
            [(type_ as i32) as usize]);
    }
}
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
    pub State: anon_57,
    pub Bits_IsToRedraw: u32,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Crew: CrewClass,
    pub Bits: u32,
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
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl TechnoClass {
pub unsafe fn construct_2(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut house: HousesType,
    ) {

        (*this).set_IsUseless((false as u32));
        (*this).set_IsTickedOff((false as u32));
        (*this).set_IsCloakable((false as u32));
        (*this).set_IsLeader((false as u32));
        (*this).set_IsALoaner((false as u32));
        (*this).set_IsLocked((false as u32));
        (*this).set_IsInRecoilState((false as u32));
        (*this).set_IsTethered((false as u32));
        (*this).set_IsOwnedByPlayer((false as u32));
        (*this).set_IsDiscoveredByPlayer((false as u32));
        (*this).set_IsDiscoveredByComputer((false as u32));
        (*this).set_IsALemon((false as u32));
        (*this).set_IsSecondShot((true as u32));
        fixed::construct_1(&raw mut (*this).ArmorBias, 1);
        fixed::construct_1(&raw mut (*this).FirepowerBias, 1);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).IdleTimer, 0_u32);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).IronCurtainCountDown, 0_u32);
        (&raw mut (*this).SpiedBy).write(0_u32);
        (&raw mut (*this).ArchiveTarget).write((0_u16));
        CCPtr_HouseClass_::construct_2(
            &raw mut (*this).House,
            (unsafe { HouseClass::As_Pointer(house) }),
        );
        (&raw mut (*this).Cloak).write(CloakType_UNCLOAKED);

        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).CloakDelay, 0_u32);
        (&raw mut (*this).TarCom).write((0_u16));
        (&raw mut (*this).SuspendedTarCom).write((0_u16));
        FacingClass::construct_2(&raw mut (*this).PrimaryFacing, DirType_DIR_N);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Arm, 0_u32);
        (&raw mut (*this).Ammo).write(-1_i32);
        (&raw mut (*this).ElectricZapDelay).write(-1_i32);
        (&raw mut (*this).ElectricZapTarget).write(0_u32);
        (&raw mut (*this).ElectricZapWhich).write(0);
        (&raw mut (*this).PurchasePrice).write(0);
        (&raw mut (*this).IsDiscoveredByPlayerMask).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        (*this).IsDiscoveredByPlayerMask = 0_u32;
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_92)).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            (*this).set_IsOwnedByPlayer( ((unsafe {
                let _lvalue: *mut HouseClass =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88));
                operator_eq_54(_lvalue, &(*this).House)
            }) as u32));
        } else {
            (*this).set_IsOwnedByPlayer(
                (*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsHuman());
        }
    }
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
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
    }
pub unsafe fn Turret_Facing(this: *const Self) -> DirType {
        return (unsafe { FacingClass::Current(&raw const (*this).PrimaryFacing) });
    }
pub unsafe fn Techno_Type_Class(this: *const Self) -> *mut TechnoTypeClass {
        return ((unsafe { ObjectClass::Class_Of(this as *mut ObjectClass) }) as *mut TechnoTypeClass);
    }
pub unsafe fn Made_A_Kill(this: *mut Self) -> i32 {
        return (unsafe { CrewClass::Made_A_Kill(&raw mut (*this).Crew) });
    }
pub unsafe fn Random_Animate(this: *mut Self) -> bool {
        return (false);
    }
pub unsafe fn Is_Players_Army(this: *const Self) -> bool {
        if (((*this).Strength as i32) <= (0)) {
            return (false);
        }
        if ((*this).get_IsInLimbo() != 0) || (!((*this).get_IsLocked() != 0)) {
            return (false);
        }
        if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) == (RTTIType_RTTI_BUILDING as i32))
        {
            return (false);
        }
        if !(unsafe { TechnoClass::Is_Discovered_By_Player(this as *mut TechnoClass, std::ptr::null_mut()) }) {
            return (false);
        }
        if !((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).get_IsSelectable() != 0) {
            return (false);
        }
        if !((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsPlayerControl()
            != 0)
        {
            return (false);
        }
        return (true);
    }
pub unsafe fn Can_Teleport_Here(this: *const Self, mut cell: i16) -> bool {
        if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) == (RTTIType_RTTI_INFANTRY as i32))
        {
            return (false);
        }
        if !(unsafe {
            MapClass::In_Radar_17(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                cell,
            )
        }) {
            return (false);
        }
        if (((*(unsafe {
            MapClass::operator_index_2(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                cell,
            )
        }))
        .Overlay as i32)
            == (OverlayType_OVERLAY_FLAG_SPOT as i32))
        {
            return (false);
        }
        let mut ttype: *const TechnoTypeClass =
            (unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) }).cast_const();
        if !(unsafe {
            let _speed: SpeedType = (*ttype).Speed;
            let _mzone: MZoneType = if (((*ttype).Speed as i32) == (SpeedType_SPEED_FLOAT as i32)) {
                MZoneType_MZONE_WATER
            } else {
                MZoneType_MZONE_NORMAL
            };
            CellClass::Is_Clear_To_Move_8(
                &raw const (*(unsafe {
                    MapClass::operator_index_2(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                        cell,
                    )
                })),
                _speed,
                true,
                true,
                -1_i32,
                _mzone,
            )
        }) {
            return (false);
        }
        return (true);
    }
pub unsafe fn What_Weapon_Should_I_Use(this: *const Self, mut target: u16) -> i32 {
        if !(unsafe { Target_Legal_157(target) }) {
            return (0);
        }
        let mut armor: ArmorType = ArmorType_ARMOR_WOOD;
        if (unsafe { Is_Target_Object_158(target) }) {
            armor = (*(unsafe {
                ObjectClass::Class_Of(&raw const (*(unsafe { As_Object_159(target) }).cast_const()))
            }))
            .Armor;
        }
        let mut ttype: *const TechnoTypeClass =
            (unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) }).cast_const();
        let mut w1: i32 = 0;
        let mut wptr: *const WeaponTypeClass = (*ttype).PrimaryWeapon;
        if (!((wptr).is_null())) && (!(((*wptr).WarheadPtr).is_null())) {
            w1 = (((*(*wptr).WarheadPtr).Modifier[(armor) as usize]) * (1000));
        }
        if (unsafe { TechnoClass::In_Range_56(this as *mut TechnoClass, target, 0, true) }) {
            w1 *= 2;
        }
        let mut ok: FireErrorType = (unsafe { TechnoClass::Can_Fire(this as *mut TechnoClass, target, 0) });
        if ((ok as i32) == (FireErrorType_FIRE_CANT as i32))
            || ((ok as i32) == (FireErrorType_FIRE_ILLEGAL as i32))
        {
            w1 = 0;
        }
        let mut w2: i32 = 0;
        wptr = (*ttype).SecondaryWeapon;
        if (!((wptr).is_null())) && (!(((*wptr).WarheadPtr).is_null())) {
            w2 = (((*(*wptr).WarheadPtr).Modifier[(armor) as usize]) * (1000));
        }
        if (unsafe { TechnoClass::In_Range_56(this as *mut TechnoClass, target, 1, true) }) {
            w2 *= 2;
        }
        ok = (unsafe { TechnoClass::Can_Fire(this as *mut TechnoClass, target, 1) });
        if ((ok as i32) == (FireErrorType_FIRE_CANT as i32))
            || ((ok as i32) == (FireErrorType_FIRE_ILLEGAL as i32))
        {
            w2 = 0;
        }
        if ((w2) > (w1)) {
            return (1);
        }
        return (0);
    }
pub unsafe fn How_Many_Survivors(this: *const Self) -> i32 {
        if ((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).get_IsCrew() != 0) {
            return (1);
        }
        return (0);
    }
pub unsafe fn Combat_Damage(this: *const Self, mut which: i32) -> i32 {
        let mut ttype: *const TechnoTypeClass =
            (unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) }).cast_const();
        let mut divisor: i32 = 0;
        let mut value: i32 = 0;
        if ((which) == (0)) || ((which) == (-1_i32)) {
            if !(((*ttype).PrimaryWeapon).is_null()) {
                value += (*(*ttype).PrimaryWeapon).Attack;
                divisor += 1;
            }
        }
        if ((which) == (1)) || ((which) == (-1_i32)) {
            if !(((*ttype).SecondaryWeapon).is_null()) {
                value += (*(*ttype).SecondaryWeapon).Attack;
                divisor += 1;
            }
        }
        if ((divisor) > (1)) {
            return ((value) / (divisor));
        }
        return (value);
    }
pub unsafe fn Is_Allowed_To_Recloak(this: *const Self) -> bool {
        return (true);
    }
pub unsafe fn Fire_Data(this: *const Self, mut which: i32) -> FireDataType {
        assert!(((*this).get_IsActive() != 0));
        let mut tclass: *const TechnoTypeClass =
            (unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) }).cast_const();
        let mut dist: i32 = 0;
        if ((which) == (0)) {
            dist = (*tclass).PrimaryOffset;
        } else {
            dist = (*tclass).SecondaryOffset;
        }
        let mut coord: u32 = (unsafe {
            let _coord: u32 = (unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) });
            let _distance: i32 = (((*tclass).VerticalOffset) + ((*this).Height));
            Coord_Move_46(_coord, DirType_DIR_N, _distance)
        });
        coord = (unsafe { Coord_Move_46(coord, DirType_DIR_E, (*tclass).HorizontalOffset) });
        return FireDataType {
            Center: coord,
            Distance: dist,
        };
    }
pub unsafe fn Fire_Coord(this: *const Self, mut which: i32) -> u32 {
        assert!(((*this).get_IsActive() != 0));
        let mut dir: DirType = (unsafe { TechnoClass::Turret_Facing(this as *mut TechnoClass) });
        let mut tclass: *const TechnoTypeClass =
            (unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) }).cast_const();
        let mut dist: i32 = 0;
        let mut lateral: i32 = 0;
        if ((which) == (0)) {
            dist = (*tclass).PrimaryOffset;
            lateral = (*tclass).PrimaryLateral;
        } else {
            dist = (*tclass).SecondaryOffset;
            lateral = (*tclass).SecondaryLateral;
        }
        let mut coord: u32 = (unsafe {
            let _coord: u32 = (unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) });
            let _distance: i32 = (((*tclass).VerticalOffset) + ((*this).Height));
            Coord_Move_46(_coord, DirType_DIR_N, _distance)
        });
        coord = (unsafe { Coord_Move_46(coord, DirType_DIR_E, (*tclass).HorizontalOffset) });
        if ((*this).get_IsSecondShot() != 0) {
            coord = (unsafe {
                Coord_Move_46(
                    coord,
                    (((dir as i32) + (DirType_DIR_E as i32)) as DirType),
                    lateral,
                )
            });
        } else {
            coord = (unsafe {
                Coord_Move_46(
                    coord,
                    (((dir as i32) + (DirType_DIR_W as i32)) as DirType),
                    lateral,
                )
            });
        }
        coord = (unsafe { Coord_Move_46(coord, dir, dist) });
        return (coord);
    }
pub unsafe fn Debug_Dump(this: *const Self, mut mono: *mut MonoClass) {
        assert!(((*this).get_IsActive() != 0));
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 10, 7) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%2d".as_ptr(),
                Box::new([(unsafe { StageClass::Fetch_Rate(this as *mut StageClass) }).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 14, 7) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%2d".as_ptr(),
                Box::new([(unsafe { StageClass::Fetch_Stage(this as *mut StageClass) }).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 49, 1) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%3d".as_ptr(),
                Box::new([((*this).Ammo).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 71, 1) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"$%4d".as_ptr(),
                Box::new([((*this).PurchasePrice).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 54, 1) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%3d".as_ptr(),
                Box::new([((unsafe {
                    CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).Arm)
                }) as i32)
                    .into()]),
            )
        });
        if (unsafe { CargoClass::Is_Something_Attached(this as *mut CargoClass) }) {
            (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 1, 5) });
            (unsafe {
                MonoClass::Printf(
                    &raw mut (*mono),
                    c"%08X".as_ptr(),
                    Box::new([CrtArg::Signed((unsafe { CargoClass::Attached_Object(this as *mut CargoClass) }) as i64)]),
                )
            });
        }
        if (unsafe { Target_Legal_157((*this).TarCom) }) {
            (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 29, 3) });
            (unsafe {
                MonoClass::Printf(
                    &raw mut (*mono),
                    c"%08X".as_ptr(),
                    Box::new([((*this).TarCom as i32).into()]),
                )
            });
        }
        if (unsafe { Target_Legal_157((*this).SuspendedTarCom) }) {
            (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 38, 3) });
            (unsafe {
                MonoClass::Printf(
                    &raw mut (*mono),
                    c"%08X".as_ptr(),
                    Box::new([((*this).SuspendedTarCom as i32).into()]),
                )
            });
        }
        if (unsafe { Target_Legal_157((*this).ArchiveTarget) }) {
            (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 69, 5) });
            (unsafe {
                MonoClass::Printf(
                    &raw mut (*mono),
                    c"%08X".as_ptr(),
                    Box::new([((*this).ArchiveTarget as i32).into()]),
                )
            });
        }
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 47, 3) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%02X:%02X".as_ptr(),
                Box::new([
                    ((unsafe { FacingClass::Current(&raw const (*this).PrimaryFacing) }) as i32)
                        .into(),
                    ((unsafe { FacingClass::Desired(&raw const (*this).PrimaryFacing) }) as i32)
                        .into(),
                ]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 64, 1) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%d(%d)".as_ptr(),
                Box::new([
                    ((*this).Cloak as i32).into(),
                    ({
                        (unsafe { __builtin_trap_160() });
                        (*this).CloakingDevice.Stage as i64
                    })
                    .into(),
                ]),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                14,
                15,
                12,
                1,
                (if ((*this).get_IsUseless() != 0) {
                    MonoClass_MonoAttribs_INVERSE
                } else {
                    MonoClass_MonoAttribs_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                14,
                16,
                12,
                1,
                (if ((*this).get_IsTickedOff() != 0) {
                    MonoClass_MonoAttribs_INVERSE
                } else {
                    MonoClass_MonoAttribs_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                14,
                17,
                12,
                1,
                (if ((*this).get_IsCloakable() != 0) {
                    MonoClass_MonoAttribs_INVERSE
                } else {
                    MonoClass_MonoAttribs_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                27,
                13,
                12,
                1,
                (if ((*this).get_IsLeader() != 0) {
                    MonoClass_MonoAttribs_INVERSE
                } else {
                    MonoClass_MonoAttribs_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                27,
                14,
                12,
                1,
                (if ((*this).get_IsALoaner() != 0) {
                    MonoClass_MonoAttribs_INVERSE
                } else {
                    MonoClass_MonoAttribs_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                27,
                15,
                12,
                1,
                (if ((*this).get_IsLocked() != 0) {
                    MonoClass_MonoAttribs_INVERSE
                } else {
                    MonoClass_MonoAttribs_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                27,
                16,
                12,
                1,
                (if ((*this).get_IsInRecoilState() != 0) {
                    MonoClass_MonoAttribs_INVERSE
                } else {
                    MonoClass_MonoAttribs_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                27,
                17,
                12,
                1,
                (if ((*this).get_IsTethered() != 0) {
                    MonoClass_MonoAttribs_INVERSE
                } else {
                    MonoClass_MonoAttribs_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                40,
                13,
                12,
                1,
                (if ((*this).get_IsOwnedByPlayer() != 0) {
                    MonoClass_MonoAttribs_INVERSE
                } else {
                    MonoClass_MonoAttribs_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                40,
                14,
                12,
                1,
                (if ((*this).get_IsDiscoveredByPlayer() != 0) {
                    MonoClass_MonoAttribs_INVERSE
                } else {
                    MonoClass_MonoAttribs_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                40,
                15,
                12,
                1,
                (if ((*this).get_IsDiscoveredByComputer() != 0) {
                    MonoClass_MonoAttribs_INVERSE
                } else {
                    MonoClass_MonoAttribs_NORMAL
                } as i32),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                40,
                16,
                12,
                1,
                (if ((*this).get_IsALemon() != 0) {
                    MonoClass_MonoAttribs_INVERSE
                } else {
                    MonoClass_MonoAttribs_NORMAL
                } as i32),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 47, 17) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%3d".as_ptr(),
                Box::new([((unsafe {
                    CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).IronCurtainCountDown)
                }) as i32)
                    .into()]),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                40,
                17,
                12,
                1,
                (if ((unsafe {
                    CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).IronCurtainCountDown)
                }) > (0_u32))
                {
                    MonoClass_MonoAttribs_INVERSE
                } else {
                    MonoClass_MonoAttribs_NORMAL
                } as i32),
            )
        });
        (unsafe { RadioClass::Debug_Dump((this as *const RadioClass), mono) });
    }
pub unsafe fn Is_Visible_On_Radar(this: *const Self) -> bool {
        if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) == (RTTIType_RTTI_UNIT as i32)) {
            if (unsafe {
                UnitClass::operator_eq(&raw const (*(this as *mut UnitClass)), UnitType_UNIT_MRJ)
            }) {
                if !(unsafe {
                    HouseClass::Is_Ally_4(
                        &raw const (*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                        })
                        .cast_const()),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88)).cast_const(),
                    )
                }) {
                    return (false);
                }
            }
        }
        if !(unsafe {
            TechnoClass::Is_Cloaked_73(this as *mut TechnoClass,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88)).cast_const(),
                true,
            )
        }) {
            return (true);
        }
        return (false);
    }
pub unsafe fn Revealed(this: *mut Self, mut house: *mut HouseClass) -> bool {
        assert!(((*this).get_IsActive() != 0));
        if (house).is_null() {
            return false;
        }
        if (unsafe { TechnoClass::Is_Discovered_By_Player((this).cast_const(), house) }) {
            return false;
        }
        if (((*house).get_IsHuman() as i32) == (false as i32)) {
            if ((*this).get_IsDiscoveredByComputer() != 0) {
                return false;
            }
            (*this).set_IsDiscoveredByComputer( (true as u32));
        }
        if (unsafe { RadioClass::Revealed(this as *mut RadioClass, house) }) {
            if (!((*house).get_IsHuman() != 0))
                && (((*this).Mission as i32) == (MissionType_MISSION_AMBUSH as i32))
            {
                (unsafe { MissionClass::Assign_Mission(this as *mut MissionClass, MissionType_MISSION_HUNT) });
            }
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_92)).Type as i32)
                == (GameEnum_GAME_NORMAL as i32))
            {
                if ((house) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88))) {
                    (*this).set_IsDiscoveredByPlayer( (true as u32));
                    if !((*this).get_IsOwnedByPlayer() != 0) {
                        if (!((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_90))
                            != 0))
                            && (unsafe {
                                CCPtr_TriggerClass_::Is_Valid(&raw const (*this).Trigger)
                            })
                        {
                            (unsafe {
                                let _object: *mut ObjectClass = (this as *mut ObjectClass);
                                TriggerClass::Spring_3(
                                    &raw mut (*(unsafe {
                                        CCPtr_TriggerClass_::operator_arrow(
                                            &raw const (*this).Trigger,
                                        )
                                    })),
                                    TEventType_TEVENT_DISCOVERED,
                                    _object,
                                )
                            });
                        }
                        (*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                        })).set_IsDiscovered( (true as u32));
                        if ((*house).get_IsHuman() != 0) {
                            (unsafe { TechnoClass::Set_Discovered_By_Player(this as *mut TechnoClass, house) });
                        } else {
                            (*this).set_IsDiscoveredByComputer( (true as u32));
                        }
                    } else {
                        if ((*house).get_IsHuman() != 0) {
                            (unsafe { TechnoClass::Set_Discovered_By_Player(this as *mut TechnoClass, house) });
                        } else {
                            (*this).set_IsDiscoveredByComputer( (true as u32));
                        }
                        (unsafe { TechnoClass::Look(this as *mut TechnoClass, false) });
                    }
                } else {
                    (*this).set_IsDiscoveredByComputer( (true as u32));
                }
            } else {
                if ((*house).get_IsHuman() != 0) {
                    (unsafe { TechnoClass::Set_Discovered_By_Player(this as *mut TechnoClass, house) });
                }
                (unsafe { TechnoClass::Look(this as *mut TechnoClass, false) });
            }
            return (true);
        }
        return (false);
    }
pub unsafe fn Hidden(this: *mut Self) {
        assert!(((*this).get_IsActive() != 0));
        if !(unsafe {
            TechnoClass::Is_Discovered_By_Player((this).cast_const(), std::ptr::null_mut())
        }) {
            return;
        }
        if !((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsHuman()
            != 0)
        {
            (unsafe { TechnoClass::Clear_Discovered_By_Players(this as *mut TechnoClass) });
        }
    }
pub unsafe fn Mark(this: *mut Self, mut mark: MarkType) -> bool {
        assert!(((*this).get_IsActive() != 0));
        if (unsafe { RadioClass::Mark(this as *mut RadioClass, mark) }) {
            if ((*this).get_IsTethered() != 0) {
                (unsafe { RadioClass::Transmit_Message_17(this as *mut RadioClass, RadioMessageType_RADIO_REDRAW) });
            }
            return (true);
        }
        return (false);
    }
pub unsafe fn Receive_Message(
        this: *mut Self,
        mut from: *mut RadioClass,
        mut message: RadioMessageType,
        param: *mut i32,
    ) -> RadioMessageType {
        assert!(((*this).get_IsActive() != 0));
        'switch: {
            match { (message as i32) } {
                __v if __v == (RadioMessageType_RADIO_ATTACK_THIS as i32) => {
                    if !(((*(unsafe { TechnoClass::Techno_Type_Class((this).cast_const()) }))
                        .PrimaryWeapon)
                        .is_null())
                    {
                        (unsafe { TechnoClass::Assign_Target(this as *mut TechnoClass, ((*param) as u16)) });
                        (unsafe { MissionClass::Assign_Mission(this as *mut MissionClass, MissionType_MISSION_ATTACK) });
                        return (RadioMessageType_RADIO_ROGER);
                    }
                    break 'switch;
                }
                __v if __v == (RadioMessageType_RADIO_TETHER as i32) => {
                    if !((*this).get_IsTethered() != 0) {
                        (*this).set_IsTethered( (true as u32));
                        (unsafe {
                            RadioClass::Transmit_Message_16(this as *mut RadioClass,
                                RadioMessageType_RADIO_TETHER,
                                from,
                            )
                        });
                        return (RadioMessageType_RADIO_ROGER);
                    }
                    break 'switch;
                }
                __v if __v == (RadioMessageType_RADIO_UNTETHER as i32) => {
                    if ((*this).get_IsTethered() != 0) {
                        (*this).set_IsTethered( (false as u32));
                        (unsafe {
                            RadioClass::Transmit_Message_16(this as *mut RadioClass,
                                RadioMessageType_RADIO_UNTETHER,
                                from,
                            )
                        });
                        return (RadioMessageType_RADIO_ROGER);
                    }
                    break 'switch;
                }
                __v if __v == (RadioMessageType_RADIO_UNLOADED as i32) => {
                    (unsafe {
                        RadioClass::Transmit_Message_16(this as *mut RadioClass, RadioMessageType_RADIO_UNTETHER, from)
                    });
                    return (unsafe {
                        RadioClass::Transmit_Message_16(this as *mut RadioClass, RadioMessageType_RADIO_OVER_OUT, from)
                    });
                }
                __v if __v == (RadioMessageType_RADIO_OVER_OUT as i32) => {
                    (unsafe {
                        RadioClass::Transmit_Message_16(this as *mut RadioClass, RadioMessageType_RADIO_UNTETHER, from)
                    });
                    (unsafe { RadioClass::Receive_Message(this as *mut RadioClass, from, message, param) });
                    return (RadioMessageType_RADIO_ROGER);
                }
                __v if __v == (RadioMessageType_RADIO_UNLOAD as i32)
                    || __v == (RadioMessageType_RADIO_BACKUP_NOW as i32)
                    || __v == (RadioMessageType_RADIO_HOLD_STILL as i32) =>
                {
                    (unsafe {
                        RadioClass::Transmit_Message_16(this as *mut RadioClass, RadioMessageType_RADIO_TETHER, from)
                    });
                    (unsafe { RadioClass::Receive_Message(this as *mut RadioClass, from, message, param) });
                    return (RadioMessageType_RADIO_ROGER);
                }
                __v if __v == (RadioMessageType_RADIO_RELOAD as i32) => {
                    if (((*this).Ammo)
                        == ((*(unsafe { TechnoClass::Techno_Type_Class((this).cast_const()) }))
                            .MaxAmmo))
                    {
                        return (RadioMessageType_RADIO_NEGATIVE);
                    }
                    (unsafe { TechnoClass::Mark(this as *mut TechnoClass, MarkType_MARK_CHANGE_REDRAW) });
                    (*this).Ammo.postfix_inc();
                    return (RadioMessageType_RADIO_ROGER);
                }
                __v if __v == (RadioMessageType_RADIO_REPAIR as i32) => {
                    if ((((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                        == (RTTIType_RTTI_UNIT as i32))
                        && (unsafe {
                            UnitClass::operator_eq(
                                &raw const (*(this as *mut UnitClass)),
                                UnitType_UNIT_MINELAYER,
                            )
                        }))
                        && (((*(this as *mut UnitClass)).Ammo)
                            < ((*(*(this as *mut UnitClass)).Class).MaxAmmo))
                    {
                        (*(this as *mut UnitClass)).Ammo =
                            (*(*(this as *mut UnitClass)).Class).MaxAmmo;
                        return (RadioMessageType_RADIO_NEGATIVE);
                    }
                    if {
                        let mut __tmp_29: fixed = std::mem::zeroed();
                        (unsafe {
                            ((*{
                                    (unsafe { ObjectClass::Health_Ratio(this as *mut ObjectClass, &raw mut __tmp_29) });
                                    &mut __tmp_29
                                })) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91))
                                    .ConditionGreen)
                        })
                    } {
                        let mut cost: i32 = (unsafe {
                            TechnoTypeClass::Repair_Cost(
                                &raw const (*(unsafe {
                                    TechnoClass::Techno_Type_Class((this).cast_const())
                                })
                                .cast_const()),
                            )
                        });
                        cost = (if ((cost) > (1)) { (cost) } else { (1) });
                        let mut step: i32 = (unsafe {
                            TechnoTypeClass::Repair_Step(
                                &raw const (*(unsafe {
                                    TechnoClass::Techno_Type_Class((this).cast_const())
                                })
                                .cast_const()),
                            )
                        });
                        step = (if ((step) > (1)) { (step) } else { (1) });
                        let mut house: *mut HouseClass = (unsafe {
                            CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*this).House)
                        });
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_92)).Type
                            as i32)
                            == (GameEnum_GAME_NORMAL as i32))
                            && ((unsafe {
                                HouseClass::Available_Money(&raw const (*(house).cast_const()))
                            }) < (cost))
                        {
                            house =
                                (unsafe { HouseClass::As_Pointer((unsafe { (*from).Owner() })) });
                        }
                        if (!((house).is_null()))
                            && ((unsafe {
                                HouseClass::Available_Money(&raw const (*(house).cast_const()))
                            }) >= (cost))
                        {
                            (unsafe { HouseClass::Spend_Money(&raw mut (*house), (cost as u32)) });
                            (*this).Strength = (((*this).Strength as i32) + step) as i16;
                            if {
                                let mut __tmp_30: fixed = std::mem::zeroed();
                                (unsafe {
                                    ((*{
                                            (unsafe {
                                                ObjectClass::Health_Ratio(this as *mut ObjectClass, &raw mut __tmp_30)
                                            });
                                            &mut __tmp_30
                                        })) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91))
                                            .ConditionGreen)
                                })
                            } {
                                return (RadioMessageType_RADIO_ROGER);
                            } else {
                                (*this).Strength = ((*(unsafe {
                                    TechnoClass::Techno_Type_Class((this).cast_const())
                                }))
                                .MaxStrength
                                    as i16);
                                return (RadioMessageType_RADIO_ALL_DONE);
                            }
                        } else {
                            return (RadioMessageType_RADIO_CANT);
                        }
                    }
                    return (RadioMessageType_RADIO_NEGATIVE);
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return (unsafe { RadioClass::Receive_Message(this as *mut RadioClass, from, message, param) });
    }
pub unsafe fn Per_Cell_Process(this: *mut Self, mut why: PCPType) {
        assert!(((*this).get_IsActive() != 0));
        if ((why as i32) == (PCPType_PCP_END as i32)) {
            let mut cell: i16 =
                (unsafe { Coord_Cell_67((unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) })) });
            if (!((*this).get_IsLocked() != 0))
                && (unsafe {
                    MapClass::In_Radar_17(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                        cell,
                    )
                })
            {
                (*this).set_IsLocked( (true as u32));
            }
            if (!(unsafe {
                TechnoClass::Is_Discovered_By_Player((this).cast_const(), std::ptr::null_mut())
            })) && (unsafe {
                CellClass::Is_Visible(
                    &raw const (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                            cell,
                        )
                    })),
                    (unsafe { CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*this).House) }),
                )
            }) {
                (unsafe {
                    let _house: *mut HouseClass =
                        (unsafe { CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*this).House) });
                    TechnoClass::Revealed(this as *mut TechnoClass, _house)
                });
            }
        }
    }
pub unsafe fn Draw_It(this: *const Self, mut x: i32, mut y: i32, mut window: WindowNumberType) {
        assert!(((*this).get_IsActive() != 0));
        (unsafe { DoorClass::Clear_Redraw_Flag(&raw mut (*(this as *mut DoorClass))) });
        if (((*this).ElectricZapDelay) >= (0)) && ((*this).ElectricZapTarget != 0) {
            (unsafe {
                let _target_coord: u32 = (*this).ElectricZapTarget;
                let _which: i32 = (*this).ElectricZapWhich;
                TechnoClass::Electric_Zap(this as *mut TechnoClass,
                    _target_coord,
                    _which,
                    window,
                    0_u32,
                    std::ptr::null_mut(),
                )
            });
        }
        let mut width: i32 = 0_i32;
        let mut height: i32 = 0_i32;
        (unsafe {
            ObjectTypeClass::Dimensions(
                &raw const (*(unsafe { ObjectClass::Class_Of(this as *mut ObjectClass) })),
                &mut width,
                &mut height,
            )
        });
        let show_health_bar: bool = ((((*this).Strength as i32) > (0))
            && (!(unsafe {
                TechnoClass::Is_Cloaked_73(this as *mut TechnoClass,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88)).cast_const(),
                    false,
                )
            })))
            && (((unsafe { ObjectClass::Is_Selected_By_Player(this as *mut ObjectClass) })
                || ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).HealthBarDisplayMode
                    as i32)
                    == (RulesClass_eHealthBarDisplayMode_HB_DAMAGED as i32))
                    && (((*this).Strength as i32)
                        < ((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).MaxStrength
                            as i32))))
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).HealthBarDisplayMode
                    as i32)
                    == (RulesClass_eHealthBarDisplayMode_HB_ALWAYS as i32)));
        let mut lx: i32 = ((width) / (2));
        let mut ly: i32 = ((height) / (2));
        let mut dx: i32 = ((width) / (5));
        let mut dy: i32 = ((height) / (5));
        let mut fudge: i32 = if show_health_bar { 4 } else { 0 };
        if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) == (RTTIType_RTTI_VESSEL as i32)) {
            lx = ((width) / (2));
        }
        if (unsafe { ObjectClass::Is_Selected_By_Player(this as *mut ObjectClass) }) || (show_health_bar) {
            let mut draw_window: GraphicViewPortClass = std::mem::zeroed();
    GraphicViewPortClass::construct(&raw mut draw_window,
                    (unsafe {
                        GraphicViewPortClass::Get_Graphic_Buffer(
                            &raw const (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_68,
                            ))
                            .cast_const()),
                        )
                    }),
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_69))
                        [(window) as usize][(0) as usize])
                        + (unsafe {
                            GraphicViewPortClass::Get_XPos(
                                &raw const (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_68,
                                ))
                                .cast_const()),
                            )
                        })),
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_69))
                        [(window) as usize][(1) as usize])
                        + (unsafe {
                            GraphicViewPortClass::Get_YPos(
                                &raw const (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_68,
                                ))
                                .cast_const()),
                            )
                        })),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_69))
                        [(window) as usize][(2) as usize],
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_69))
                        [(window) as usize][(3) as usize]
                );
            if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                == (RTTIType_RTTI_INFANTRY as i32))
            {
                y -= 6;
            }
            if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32))
                && (((*(unsafe { ObjectClass::Class_Of(this as *mut ObjectClass) } as *const BuildingTypeClass)).Type as i32)
                    == (StructType_STRUCT_BARRACKS as i32))
            {
                y -= 5;
            }
            if show_health_bar {
                let mut ratio: fixed = {
                    let mut __v: fixed = std::mem::zeroed();
                    (unsafe { ObjectClass::Health_Ratio(this as *mut ObjectClass, &raw mut __v) });
                    __v
                };
                let mut pwidth: i32 = 0_i32;
                let mut color: i32 = 0_i32;
                let mut xx: i32 = ((x) - ((width) / (2)));
                let mut yy: i32 = ((y) - ((height) / (2)));
                (unsafe {
                    GraphicViewPortClass::Remap(
                        &raw mut draw_window,
                        ((xx) + (1)),
                        ((yy) + (1)),
                        ((width) - (1)),
                        ((3) - (1)),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)).FadingShade,
                    )
                });
                (unsafe {
                    let _x1: i32 = xx;
                    let _y1: i32 = yy;
                    let _x2: i32 = (((xx) + (width)) - (1));
                    let _y2: i32 = ((yy) + (3));
                    GraphicViewPortClass::Draw_Rect(&raw mut draw_window, _x1, _y1, _x2, _y2, 0)
                });
                pwidth = (unsafe {
                    let _lvalue: i32 = ((width) - (2));
                    operator_mul_17(_lvalue, &ratio)
                });
                pwidth = (unsafe { Bound_161(pwidth, 1, ((width) - (2))) });
                color = 10;
                if (unsafe {
                    ((*(&raw const ratio))) <= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).ConditionYellow)
                }) {
                    color = 14;
                }
                if (unsafe {
                    ((*(&raw const ratio))) <= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).ConditionRed)
                }) {
                    color = 4;
                }
                (unsafe {
                    let _x1: i32 = ((xx) + (1));
                    let _y1: i32 = ((yy) + (1));
                    let _x2: i32 = ((xx) + (pwidth));
                    let _y2: i32 = ((yy) + ((3) - (1)));
                    GraphicViewPortClass::Fill_Rect(&raw mut draw_window, _x1, _y1, _x2, _y2, color)
                });
            }
            if (unsafe { ObjectClass::Is_Selected_By_Player(this as *mut ObjectClass) }) {
                (unsafe {
                    let _x1: i32 = ((x) - (lx));
                    let _y1: i32 = (((fudge) + (y)) - (ly));
                    let _x2: i32 = (((x) - (lx)) + (dx));
                    let _y2: i32 = (((fudge) + (y)) - (ly));
                    GraphicViewPortClass::Draw_Line(&raw mut draw_window, _x1, _y1, _x2, _y2, 15)
                });
                (unsafe {
                    let _x1: i32 = ((x) - (lx));
                    let _y1: i32 = (((fudge) + (y)) - (ly));
                    let _x2: i32 = ((x) - (lx));
                    let _y2: i32 = ((((fudge) + (y)) - (ly)) + (dy));
                    GraphicViewPortClass::Draw_Line(&raw mut draw_window, _x1, _y1, _x2, _y2, 15)
                });
                (unsafe {
                    let _x1: i32 = ((x) + (lx));
                    let _y1: i32 = (((fudge) + (y)) - (ly));
                    let _x2: i32 = (((x) + (lx)) - (dx));
                    let _y2: i32 = (((fudge) + (y)) - (ly));
                    GraphicViewPortClass::Draw_Line(&raw mut draw_window, _x1, _y1, _x2, _y2, 15)
                });
                (unsafe {
                    let _x1: i32 = ((x) + (lx));
                    let _y1: i32 = (((fudge) + (y)) - (ly));
                    let _x2: i32 = ((x) + (lx));
                    let _y2: i32 = ((((fudge) + (y)) - (ly)) + (dy));
                    GraphicViewPortClass::Draw_Line(&raw mut draw_window, _x1, _y1, _x2, _y2, 15)
                });
                (unsafe {
                    let _x1: i32 = ((x) + (lx));
                    let _y1: i32 = ((y) + (ly));
                    let _x2: i32 = (((x) + (lx)) - (dx));
                    let _y2: i32 = ((y) + (ly));
                    GraphicViewPortClass::Draw_Line(&raw mut draw_window, _x1, _y1, _x2, _y2, 15)
                });
                (unsafe {
                    let _x1: i32 = ((x) + (lx));
                    let _y1: i32 = ((y) + (ly));
                    let _x2: i32 = ((x) + (lx));
                    let _y2: i32 = (((y) + (ly)) - (dy));
                    GraphicViewPortClass::Draw_Line(&raw mut draw_window, _x1, _y1, _x2, _y2, 15)
                });
                (unsafe {
                    let _x1: i32 = ((x) - (lx));
                    let _y1: i32 = ((y) + (ly));
                    let _x2: i32 = (((x) - (lx)) + (dx));
                    let _y2: i32 = ((y) + (ly));
                    GraphicViewPortClass::Draw_Line(&raw mut draw_window, _x1, _y1, _x2, _y2, 15)
                });
                (unsafe {
                    let _x1: i32 = ((x) - (lx));
                    let _y1: i32 = ((y) + (ly));
                    let _x2: i32 = ((x) - (lx));
                    let _y2: i32 = (((y) + (ly)) - (dy));
                    GraphicViewPortClass::Draw_Line(&raw mut draw_window, _x1, _y1, _x2, _y2, 15)
                });
            }
        }
        let mut selected: bool = (unsafe { ObjectClass::Is_Selected_By_Player(this as *mut ObjectClass) })
            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).ResourceBarDisplayMode
                as i32)
                == (RulesClass_eResourceBarDisplayMode_RB_ALWAYS as i32));
        if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32))
            || ((selected)
                && ((unsafe {
                    HouseClass::Is_Ally_4(
                        &raw const (*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                        })
                        .cast_const()),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88)).cast_const(),
                    )
                }) || (((unsafe { TechnoClass::Spied_By(this as *mut TechnoClass) })
                    & (((1)
                        << (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88)))
                            .Class)
                            .House) as i32)) as u32))
                    != 0)))
        {
            (unsafe {
                TechnoClass::Draw_Pips(this as *mut TechnoClass, (((x) - (lx)) + (5)), (((y) + (ly)) - (3)), window)
            });
        }
    }
pub unsafe fn Unlimbo(this: *mut Self, mut coord: u32, mut dir: DirType) -> bool {
        assert!(((*this).get_IsActive() != 0));
        if (unsafe { ObjectClass::Unlimbo_33(this as *mut ObjectClass, coord, dir) }) {
            (*this).PrimaryFacing = {
                let mut __v: FacingClass = std::mem::zeroed();
                FacingClass::construct_2(&raw mut __v, dir);
                __v
            };
            (unsafe { TechnoClass::Enter_Idle_Mode(this as *mut TechnoClass, true) });
            (unsafe { MissionClass::Commence(this as *mut MissionClass) });
            (*this).set_IsLocked( ((unsafe {
                MapClass::In_Radar_17(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                    (unsafe { Coord_Cell_67(coord) }),
                )
            }) as u32));
            return (true);
        }
        return (false);
    }
pub unsafe fn In_Range_56(
        this: *const Self,
        mut target: u16,
        mut which: i32,
        mut reciprocal_check: bool,
    ) -> bool {
        assert!(((*this).get_IsActive() != 0));
        if ((*this).get_IsLocked() != 0) && (unsafe { Target_Legal_157(target) }) {
            let mut range: i32 = (unsafe { TechnoClass::Weapon_Range(this as *mut TechnoClass, which) });
            let mut building: *const BuildingClass =
                (unsafe { As_Building_162(target) }).cast_const();
            if !((building).is_null()) {
                range += (((unsafe { BuildingTypeClass::Width(&raw const (*(*building).Class)) })
                    + (unsafe { BuildingTypeClass::Height(&raw const (*(*building).Class)) }))
                    * ((256) / (4)));
            }
            let mut data: FireDataType = (unsafe { TechnoClass::Fire_Data(this as *mut TechnoClass, which) });
            if ((if ((0)
                > ((unsafe { Distance_163(data.Center, (unsafe { As_Coord_164(target) })) })
                    - (data.Distance)))
            {
                (0)
            } else {
                ((unsafe { Distance_163(data.Center, (unsafe { As_Coord_164(target) })) })
                    - (data.Distance))
            }) <= (range))
            {
                return (true);
            }
            if (reciprocal_check) && (!(!(building).is_null())) {
                let mut target_object: *mut ObjectClass = (unsafe { As_Object_159(target) });
                if !(target_object).is_null() {
                    let mut my_type: RTTIType = (unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) });
                    if (((unsafe { AbstractClass::What_Am_I(&raw const (*(target_object as *const AbstractClass))) }) as i32)
                        == (my_type as i32))
                    {
                        if ((range)
                            == (unsafe {
                                ObjectClass::Weapon_Range(
                                    &raw const (*(target_object).cast_const()),
                                    which,
                                )
                            }))
                        {
                            let mut tech: *mut TechnoClass = (unsafe { As_Techno_165(target) });
                            if (unsafe {
                                TechnoClass::In_Range_56(
                                    &raw const (*(tech).cast_const()),
                                    (unsafe { ObjectClass::As_Target(this as *mut ObjectClass) }),
                                    which,
                                    false,
                                )
                            }) {
                                return true;
                            }
                        }
                    }
                }
            }
        }
        return (false);
    }
pub unsafe fn In_Range_57(
        this: *const Self,
        mut target: *const ObjectClass,
        mut which: i32,
        mut reciprocal_check: bool,
    ) -> bool {
        assert!(((*this).get_IsActive() != 0));
        if ((*this).get_IsLocked() != 0) && (!(target).is_null()) {
            let mut range: i32 = (unsafe { TechnoClass::Weapon_Range(this as *mut TechnoClass, which) });
            if (((unsafe { AbstractClass::What_Am_I(&raw const (*(target as *const AbstractClass))) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32))
            {
                let mut building: *const BuildingClass = (target as *const BuildingClass);
                range += (((unsafe { BuildingTypeClass::Width(&raw const (*(*building).Class)) })
                    + (unsafe { BuildingTypeClass::Height(&raw const (*(*building).Class)) }))
                    * ((256) / (4)));
            }
            let mut data: FireDataType = (unsafe { TechnoClass::Fire_Data(this as *mut TechnoClass, which) });
            if ((if ((0)
                > ((unsafe {
                    Distance_163(
                        data.Center,
                        (unsafe { ObjectClass::Center_Coord(&raw const (*(target as *const ObjectClass))) }),
                    )
                }) - (data.Distance)))
            {
                (0)
            } else {
                ((unsafe {
                    Distance_163(
                        data.Center,
                        (unsafe { ObjectClass::Center_Coord(&raw const (*(target as *const ObjectClass))) }),
                    )
                }) - (data.Distance))
            }) <= (range))
            {
                return (true);
            }
            if reciprocal_check {
                let mut my_type: RTTIType = (unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) });
                if ((my_type as i32) != (RTTIType_RTTI_BUILDING as i32)) {
                    if (((unsafe { AbstractClass::What_Am_I(&raw const (*(target as *const AbstractClass))) }) as i32)
                        == (my_type as i32))
                    {
                        if ((range)
                            == (unsafe { ObjectClass::Weapon_Range(&raw const (*(target as *const ObjectClass)), which) }))
                        {
                            if (unsafe {
                                TechnoClass::In_Range_57(
                                    &raw const (*(target as *mut TechnoClass).cast_const()),
                                    (this as *const ObjectClass),
                                    which,
                                    false,
                                )
                            }) {
                                return true;
                            }
                        }
                    }
                }
            }
        }
        return (false);
    }
pub unsafe fn In_Range_55(this: *const Self, mut coord: u32, mut which: i32) -> bool {
        assert!(((*this).get_IsActive() != 0));
        return (((*this).get_IsLocked() != 0)
            && ((unsafe {
                Distance_163((unsafe { TechnoClass::Fire_Coord(this as *mut TechnoClass, which) }), coord)
            }) <= (unsafe { TechnoClass::Weapon_Range(this as *mut TechnoClass, which) })));
    }
pub unsafe fn Area_Modify(this: *const Self, __return: *mut fixed, mut cell: i16) {
        if (((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).PrimaryWeapon).is_null())
            || (!((*(*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).PrimaryWeapon).get_IsSupressed()
                != 0))
        {
            __return.write({
                let mut __v: fixed = std::mem::zeroed();
                fixed::construct_1(&raw mut __v, (1));
                __v
            });
            return;
        }
        let mut crange: i32 = (unsafe {
            Lepton_To_Cell_47(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).SupressRadius,
            )
        });
        let mut odds: fixed = {
            let mut __v: fixed = std::mem::zeroed();
            fixed::construct_1(&raw mut __v, 1);
            __v
        };
        {
            let mut radius: i32 = 1;
            'loop_: while ((radius) < (crange)) {
                'for_body: {
                    {
                        let mut x: i32 = -radius;
                        'loop__2: while ((x) <= (radius)) {
                            'for_body_2: {
                                let mut newcell: i16 = 0_i16;
                                if (((unsafe { Cell_X_147(cell) }) + (x))
                                    < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86))
                                        .MapCellX))
                                {
                                    break 'for_body_2;
                                }
                                if (((unsafe { Cell_X_147(cell) }) + (x))
                                    >= (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86))
                                        .MapCellX)
                                        + ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_86,
                                        ))
                                        .MapCellWidth)))
                                {
                                    break 'for_body_2;
                                }
                                if (((unsafe { Cell_Y_148(cell) }) - (radius))
                                    >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86))
                                        .MapCellY))
                                {
                                    newcell = (unsafe {
                                        let _x: i32 = ((unsafe { Cell_X_147(cell) }) + (x));
                                        let _y: i32 = ((unsafe { Cell_Y_148(cell) }) - (radius));
                                        XY_Cell_149(_x, _y)
                                    });
                                    let mut building: *const BuildingClass = (unsafe {
                                        CellClass::Cell_Building(
                                            &raw const (*(unsafe {
                                                MapClass::operator_index_2(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Map_86,
                                                    )),
                                                    newcell,
                                                )
                                            })),
                                        )
                                    })
                                    .cast_const();
                                    if (!((building).is_null()))
                                        && (unsafe {
                                            HouseClass::Is_Ally_5(
                                                &raw const (*(unsafe {
                                                    CCPtr_HouseClass_::operator_arrow(
                                                        &raw const (*this).House,
                                                    )
                                                })
                                                .cast_const()),
                                                (building as *const ObjectClass),
                                            )
                                        })
                                    {
                                        (unsafe {
                                            fixed::operator_div_assign_12(&raw mut odds, 2)
                                        });
                                    }
                                }
                                if (((unsafe { Cell_Y_148(cell) }) + (radius))
                                    < (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86))
                                        .MapCellY)
                                        + ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_86,
                                        ))
                                        .MapCellHeight)))
                                {
                                    newcell = (unsafe {
                                        let _x: i32 = ((unsafe { Cell_X_147(cell) }) + (x));
                                        let _y: i32 = ((unsafe { Cell_Y_148(cell) }) + (radius));
                                        XY_Cell_149(_x, _y)
                                    });
                                    let mut building: *const BuildingClass = (unsafe {
                                        CellClass::Cell_Building(
                                            &raw const (*(unsafe {
                                                MapClass::operator_index_2(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Map_86,
                                                    )),
                                                    newcell,
                                                )
                                            })),
                                        )
                                    })
                                    .cast_const();
                                    if (!((building).is_null()))
                                        && (unsafe {
                                            HouseClass::Is_Ally_5(
                                                &raw const (*(unsafe {
                                                    CCPtr_HouseClass_::operator_arrow(
                                                        &raw const (*this).House,
                                                    )
                                                })
                                                .cast_const()),
                                                (building as *const ObjectClass),
                                            )
                                        })
                                    {
                                        (unsafe {
                                            fixed::operator_div_assign_12(&raw mut odds, 2)
                                        });
                                    }
                                }
                            }
                            x.postfix_inc();
                        }
                    }
                    {
                        let mut y: i32 = -((radius) - (1));
                        'loop__3: while ((y) < (radius)) {
                            'for_body_3: {
                                let mut newcell: i16 = 0_i16;
                                if (((unsafe { Cell_Y_148(cell) }) + (y))
                                    < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86))
                                        .MapCellY))
                                {
                                    break 'for_body_3;
                                }
                                if (((unsafe { Cell_Y_148(cell) }) + (y))
                                    >= (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86))
                                        .MapCellY)
                                        + ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_86,
                                        ))
                                        .MapCellHeight)))
                                {
                                    break 'for_body_3;
                                }
                                if (((unsafe { Cell_X_147(cell) }) - (radius))
                                    >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86))
                                        .MapCellX))
                                {
                                    newcell = (unsafe {
                                        let _x: i32 = ((unsafe { Cell_X_147(cell) }) - (radius));
                                        let _y: i32 = ((unsafe { Cell_Y_148(cell) }) + (y));
                                        XY_Cell_149(_x, _y)
                                    });
                                    let mut building: *const BuildingClass = (unsafe {
                                        CellClass::Cell_Building(
                                            &raw const (*(unsafe {
                                                MapClass::operator_index_2(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Map_86,
                                                    )),
                                                    newcell,
                                                )
                                            })),
                                        )
                                    })
                                    .cast_const();
                                    if (!((building).is_null()))
                                        && (unsafe {
                                            HouseClass::Is_Ally_5(
                                                &raw const (*(unsafe {
                                                    CCPtr_HouseClass_::operator_arrow(
                                                        &raw const (*this).House,
                                                    )
                                                })
                                                .cast_const()),
                                                (building as *const ObjectClass),
                                            )
                                        })
                                    {
                                        (unsafe {
                                            fixed::operator_div_assign_12(&raw mut odds, 2)
                                        });
                                    }
                                }
                                if (((unsafe { Cell_X_147(cell) }) + (radius))
                                    < (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86))
                                        .MapCellX)
                                        + ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_86,
                                        ))
                                        .MapCellWidth)))
                                {
                                    newcell = (unsafe {
                                        let _x: i32 = ((unsafe { Cell_X_147(cell) }) + (radius));
                                        let _y: i32 = ((unsafe { Cell_Y_148(cell) }) + (y));
                                        XY_Cell_149(_x, _y)
                                    });
                                    let mut building: *const BuildingClass = (unsafe {
                                        CellClass::Cell_Building(
                                            &raw const (*(unsafe {
                                                MapClass::operator_index_2(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Map_86,
                                                    )),
                                                    newcell,
                                                )
                                            })),
                                        )
                                    })
                                    .cast_const();
                                    if (!((building).is_null()))
                                        && (unsafe {
                                            HouseClass::Is_Ally_5(
                                                &raw const (*(unsafe {
                                                    CCPtr_HouseClass_::operator_arrow(
                                                        &raw const (*this).House,
                                                    )
                                                })
                                                .cast_const()),
                                                (building as *const ObjectClass),
                                            )
                                        })
                                    {
                                        (unsafe {
                                            fixed::operator_div_assign_12(&raw mut odds, 2)
                                        });
                                    }
                                }
                            }
                            y.postfix_inc();
                        }
                    }
                }
                radius.postfix_inc();
            }
        }
        std::ptr::write(__return, odds);;
        return;
    }
pub unsafe fn Evaluate_Object(
        this: *const Self,
        mut method: ThreatType,
        mut mask: i32,
        mut range: i32,
        mut object: *const TechnoClass,
        mut value: *mut i32,
        mut zone: i32,
    ) -> bool {
        assert!(((*this).get_IsActive() != 0));
        assert!(!((object).is_null()));
        (unsafe { BStart_70(0) });
        if ((object).is_null()) || ((*object).get_IsInLimbo() != 0) {
            (unsafe { BEnd_71(0) });
            return (false);
        }
        if (unsafe { TechnoClass::Is_Cloaked_74(&raw const (*(object as *const TechnoClass)), (this as *const ObjectClass), false) }) {
            (unsafe { BEnd_71(0) });
            return (false);
        }
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_72))
            [((*object).Mission) as usize]
            .IsNoThreat
        {
            (unsafe { BEnd_71(0) });
            return (false);
        }
        let mut objectcoord: u32 = (unsafe { ObjectClass::Center_Coord(&raw const (*(object as *const ObjectClass))) });
        if ((zone) != (-1_i32))
            && (((*(unsafe {
                MapClass::operator_index_5(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                    objectcoord,
                )
            }))
            .Zones[((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).MZone) as usize]
                as i32)
                != (zone))
        {
            (unsafe { BEnd_71(0) });
            return (false);
        }
        let mut is_ally: bool = (unsafe {
            HouseClass::Is_Ally_5(
                &raw const (*(unsafe {
                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                })
                .cast_const()),
                (object as *const ObjectClass),
            )
        });
        let mut is_medic: bool = ((unsafe { TechnoClass::Combat_Damage(this as *mut TechnoClass, -1_i32) }) < (0));
        let mut green_health: bool = {
            let mut __tmp_31: fixed = std::mem::zeroed();
            (unsafe {
                ((*{
                        (unsafe {
                            ObjectClass::Health_Ratio(&raw const (*(object as *const ObjectClass)), &raw mut __tmp_31)
                        });
                        &mut __tmp_31
                    })) == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).ConditionGreen)
            })
        };
        if ((is_ally) && ((!(is_medic)) || (green_health))) || ((!(is_ally)) && (is_medic)) {
            (unsafe { BEnd_71(0) });
            return (false);
        }
        let mut dist: i32 = (unsafe { ObjectClass::Distance_22(this as *mut ObjectClass, object) });
        if ((range) > (0)) && ((dist) > (range)) {
            (unsafe { BEnd_71(0) });
            return (false);
        }
        if ((range) == (0)) {
            let mut primary: i32 = (unsafe {
                TechnoClass::What_Weapon_Should_I_Use(this as *mut TechnoClass,
                    (unsafe { ObjectClass::As_Target(&raw const (*(object as *const ObjectClass))) }),
                )
            });
            if !(unsafe { TechnoClass::In_Range_57(this as *mut TechnoClass, (object as *const ObjectClass), primary, true) }) {
                (unsafe { BEnd_71(0) });
                return (false);
            }
        }
        if (((!((*object).get_IsOwnedByPlayer() != 0)) && (!((*object).get_IsDiscoveredByPlayer() != 0)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_92)).Type as i32)
                == (GameEnum_GAME_NORMAL as i32)))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*(object as *const AbstractClass))) }) as i32)
                != (RTTIType_RTTI_AIRCRAFT as i32))
        {
            (unsafe { BEnd_71(0) });
            return (false);
        }
        let mut otype: RTTIType = (unsafe { AbstractClass::What_Am_I(&raw const (*(object as *const AbstractClass))) });
        if !((((1) << (otype as i32)) & (mask)) != 0) {
            (unsafe { BEnd_71(0) });
            return (false);
        }
        let mut tclass: *const TechnoTypeClass =
            (unsafe { TechnoClass::Techno_Type_Class(&raw const (*(object as *const TechnoClass))) }).cast_const();
        if !((*tclass).get_IsLegalTarget() != 0) {
            (unsafe { BEnd_71(0) });
            return (false);
        }
        if ((otype as i32) == (RTTIType_RTTI_INFANTRY as i32))
            && (((*(tclass as *const InfantryTypeClass)).Type as i32)
                == (InfantryType_INFANTRY_SPY as i32))
        {
            if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                == (RTTIType_RTTI_INFANTRY as i32))
                && ((*(*(this as *mut InfantryClass)).Class).get_IsDog() != 0)
            {
            } else {
                (unsafe { BEnd_71(0) });
                return (false);
            }
        }
        if (((otype as i32) == (RTTIType_RTTI_AIRCRAFT as i32))
            && (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32)))
            && (unsafe {
                BuildingClass::operator_eq(
                    &raw const (*(this as *mut BuildingClass)),
                    StructType_STRUCT_SAM,
                )
            })
        {
            if (((*(object as *mut AircraftClass)).Height) == (0)) {
                (unsafe { BEnd_71(0) });
                return (false);
            }
        }
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_3(_a, ThreatType_THREAT_CIVILIANS)
        }) != 0)
            && (((unsafe { (*object).Owner() }) as i32) != (HousesType_HOUSE_NEUTRAL as i32))
        {
            (unsafe { BEnd_71(0) });
            return (false);
        }
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_3(_a, ThreatType_THREAT_CAPTURE)
        }) != 0)
            && (((otype as i32) != (RTTIType_RTTI_BUILDING as i32))
                || (!(unsafe { ObjectClass::Can_Capture(&raw const (*(object as *const ObjectClass))) })))
        {
            (unsafe { BEnd_71(0) });
            return (false);
        }
        if (((otype as i32) == (RTTIType_RTTI_BUILDING as i32))
            && (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                == (RTTIType_RTTI_VESSEL as i32)))
            && (unsafe {
                VesselClass::operator_eq(
                    &raw const (*(this as *mut VesselClass)),
                    VesselType_VESSEL_SS,
                )
            })
        {
            let mut ostruc: StructType = (unsafe {
                BuildingClass::to_StructType(&raw const (*(object as *mut BuildingClass)))
            });
            if ((ostruc as i32) != (StructType_STRUCT_SUB_PEN as i32))
                && ((ostruc as i32) != (StructType_STRUCT_SHIP_YARD as i32))
            {
                (unsafe { BEnd_71(0) });
                return (false);
            }
        }
        if ((((!(unsafe { ObjectClass::Is_Foot(this as *mut ObjectClass) }))
            || (!(unsafe {
                CCPtr_TeamClass_::Is_Valid(&raw const (*(this as *mut FootClass)).Team)
            })))
            && (((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsHuman()
                != 0)
                || (((*(unsafe {
                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                })).get_IsPlayerControl()
                    != 0)
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_92)).Type
                        as i32)
                        == (GameEnum_GAME_NORMAL as i32)))))
            && ((otype as i32) == (RTTIType_RTTI_BUILDING as i32)))
            && (((*tclass).PrimaryWeapon).is_null())
        {
            (unsafe { BEnd_71(0) });
            return (false);
        }
        if ((((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsHuman()
            != 0)
            || (((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsPlayerControl()
                != 0)
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_92)).Type as i32)
                    == (GameEnum_GAME_NORMAL as i32))))
            && (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                == (RTTIType_RTTI_UNIT as i32)))
            && (unsafe {
                UnitClass::operator_eq(
                    &raw const (*(this as *mut UnitClass)),
                    UnitType_UNIT_DEMOTRUCK,
                )
            })
        {
            (unsafe { BEnd_71(0) });
            return (false);
        }
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_3(_a, ThreatType_THREAT_TIBERIUM)
        }) != 0)
        {
            'switch: {
                match { (otype as i32) } {
                    __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                        if !((*(tclass as *const UnitTypeClass)).get_IsToHarvest() != 0) {
                            (unsafe { BEnd_71(0) });
                            return (false);
                        }
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                        if (!((*(tclass as *const BuildingTypeClass)).Capacity != 0))
                            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_92)).Type
                                as i32)
                                != (GameEnum_GAME_NORMAL as i32))
                        {
                            (unsafe { BEnd_71(0) });
                            return (false);
                        }
                        break 'switch;
                    }
                    _ => {
                        (unsafe { BEnd_71(0) });
                        return (false);
                    }
                }
            };
        }
        let mut rawval: i32 = (unsafe { TechnoClass::Value(&raw const (*(object as *const TechnoClass))) });
        (*value) = ((rawval) + ((*object).Crew.Kills as i32));
        if (((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).Enemy
            as i32)
            != (HousesType_HOUSE_NONE as i32))
            && (((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).Enemy
                as i32)
                == ((*(*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*object).House) }))
                    .Class)
                    .House as i32))
        {
            (*value) += 500;
            (*value) *= 3;
        }
        if (((unsafe {
            let _techno: *const TechnoClass = object;
            HouseClass::Which_Zone(
                &raw const (*(unsafe {
                    CCPtr_HouseClass_::operator_arrow(&raw const (*object).House)
                })
                .cast_const()),
                _techno,
            )
        }) as i32)
            == (ZoneType_ZONE_NONE as i32))
        {
            (*value) *= 2;
        }
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_3(_a, ThreatType_THREAT_FAKES)
        }) != 0)
            && ((otype as i32) == (RTTIType_RTTI_BUILDING as i32))
        {
            'switch: {
                match { ((*(tclass as *const BuildingTypeClass)).Type as i32) } {
                    __v if __v == (StructType_STRUCT_FAKECONST as i32)
                        || __v == (StructType_STRUCT_FAKEWEAP as i32)
                        || __v == (StructType_STRUCT_FAKE_YARD as i32)
                        || __v == (StructType_STRUCT_FAKE_PEN as i32)
                        || __v == (StructType_STRUCT_FAKE_RADAR as i32) =>
                    {
                        break 'switch;
                    }
                    _ => {
                        (*value) = 0;
                        break 'switch;
                    }
                }
            };
        }
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_3(_a, ThreatType_THREAT_POWER)
        }) != 0)
            && ((otype as i32) == (RTTIType_RTTI_BUILDING as i32))
        {
            if (((*(tclass as *const BuildingTypeClass)).Power) > (0)) {
                (*value) += (((*(tclass as *const BuildingTypeClass)).Power) * (1000));
            } else {
                (*value) = 0;
            }
        }
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_3(_a, ThreatType_THREAT_FACTORIES)
        }) != 0)
            && ((otype as i32) == (RTTIType_RTTI_BUILDING as i32))
        {
            if (((*(tclass as *const BuildingTypeClass)).ToBuild as i32)
                == (RTTIType_RTTI_NONE as i32))
            {
                (*value) = 0;
            }
        }
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_3(_a, ThreatType_THREAT_BASE_DEFENSE)
        }) != 0)
        {
            if ((*tclass).PrimaryWeapon).is_null() {
                (*value) = 0;
            }
        }
        let mut areamod: fixed = {
            let mut __v: fixed = std::mem::zeroed();
            (unsafe {
                TechnoClass::Area_Modify(this as *mut TechnoClass,
                    &raw mut __v,
                    (unsafe {
                        Coord_Cell_67((unsafe { ObjectClass::Center_Coord(&raw const (*(object as *const ObjectClass))) }))
                    }),
                )
            });
            __v
        };
        if (unsafe { fixed::operator_ne_39(&raw const areamod, 1) }) {
            (*value) = (unsafe { fixed::operator_mul_16(&raw const areamod, (*value)) });
        }
        if (((unsafe {
            HouseClass::Which_Zone(
                &raw const (*(unsafe {
                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                })
                .cast_const()),
                (object as *const TechnoClass),
            )
        }) as i32)
            != (ZoneType_ZONE_NONE as i32))
        {
            (unsafe {
                let _lvalue: *mut i32 = value;
                operator_mul_assign_27(
                    _lvalue,
                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).NervousBias,
                )
            });
        }
        if ((*value) != 0) {
            (*value) = (((*value) * (32000)) / (((dist) / (256)) + (1)));
            (*value) = (if ((*value) > (1)) { (*value) } else { (1) });
            (unsafe { BEnd_71(0) });
            return (true);
        }
        (*value) = 0;
        (unsafe { BEnd_71(0) });
        return (false);
    }
pub unsafe fn Evaluate_Cell(
        this: *const Self,
        mut method: ThreatType,
        mut mask: i32,
        mut cell: i16,
        mut range: i32,
        mut object: *mut *const TechnoClass,
        mut value: *mut i32,
        mut zone: i32,
    ) -> bool {
        assert!(((*this).get_IsActive() != 0));
        (unsafe { BStart_70(1) });
        (*object) = std::ptr::null();
        (*value) = 0;
        if ((cell as u32) > ((((1) << (6)) * ((1) << (6))) as u32)) {
            (unsafe { BEnd_71(1) });
            return (false);
        }
        if !(unsafe {
            MapClass::In_Radar_17(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                cell,
            )
        }) {
            (unsafe { BEnd_71(1) });
            return (false);
        }
        let mut cellptr: *mut CellClass = (&mut (*(unsafe {
            MapClass::operator_index_2(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                cell,
            )
        })) as *mut CellClass);
        if ((zone) != (-1_i32))
            && (((*cellptr).Zones
                [((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).MZone) as usize]
                as i32)
                != (zone))
        {
            (unsafe { BEnd_71(1) });
            return (false);
        }
        let mut tentative: *const TechnoClass =
            ((unsafe { CellClass::Cell_Occupier(&raw const (*(cellptr).cast_const())) })
                as *const TechnoClass);
        'loop_: while !((tentative).is_null()) {
            if ((tentative) != (this)) {
                if (unsafe { ObjectClass::Is_Techno(&raw const (*(tentative as *const ObjectClass))) }) {
                    if ((unsafe { TechnoClass::Combat_Damage(this as *mut TechnoClass, -1_i32) }) < (0)) {
                        if ({
                            let mut __tmp_32: fixed = std::mem::zeroed();
                            (unsafe {
                                ((*{
                                        (unsafe {
                                            ObjectClass::Health_Ratio(
                                                &raw const (*(tentative as *const ObjectClass)),
                                                &raw mut __tmp_32,
                                            )
                                        });
                                        &mut __tmp_32
                                    })) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91))
                                        .ConditionGreen)
                            })
                        }) && (unsafe {
                            HouseClass::Is_Ally_5(
                                &raw const (*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                                })
                                .cast_const()),
                                (tentative as *const ObjectClass),
                            )
                        }) {
                            break;
                        }
                    } else {
                        if !(unsafe {
                            HouseClass::Is_Ally_5(
                                &raw const (*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                                })
                                .cast_const()),
                                (tentative as *const ObjectClass),
                            )
                        }) {
                            break;
                        }
                    }
                }
            }
            tentative = ((*tentative).Next as *const TechnoClass);
        }
        if (tentative).is_null() {
            (unsafe { BEnd_71(1) });
            return (false);
        }
        (*object) = tentative;
        let mut result: bool = (unsafe {
            TechnoClass::Evaluate_Object(this as *mut TechnoClass, method, mask, range, tentative, value, -1_i32)
        });
        (unsafe { BEnd_71(1) });
        return (result);
    }
pub unsafe fn Evaluate_Just_Cell(this: *const Self, mut cell: i16) -> i32 {
        (unsafe { BStart_70(2) });
        if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) == (RTTIType_RTTI_VESSEL as i32)) {
            return (0);
        }
        if ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsHuman()
            != 0)
        {
            (unsafe { BEnd_71(2) });
            return (0);
        }
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).Diff[((*(unsafe {
            CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
        }))
        .Difficulty)
            as usize].get_IsWallDestroyer()
            != 0)
        {
            (unsafe { BEnd_71(2) });
            return (0);
        }
        let mut cellptr: *const CellClass = (&mut (*(unsafe {
            MapClass::operator_index_2(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                cell,
            )
        })) as *mut CellClass)
            .cast_const();
        if (((*cellptr).Overlay as i32) == (OverlayType_OVERLAY_NONE as i32))
            || (!((*(unsafe { OverlayTypeClass::As_Reference((*cellptr).Overlay) })).get_IsWall() != 0))
        {
            (unsafe { BEnd_71(2) });
            return (0);
        }
        let mut primary: i32 = (unsafe {
            TechnoClass::What_Weapon_Should_I_Use(this as *mut TechnoClass, (unsafe { As_Target_166(cell) }))
        });
        if !(unsafe { TechnoClass::In_Range_55(this as *mut TechnoClass, (unsafe { Cell_Coord_151(cell) }), primary) })
        {
            (unsafe { BEnd_71(2) });
            return (0);
        }
        let mut ttype: *const TechnoTypeClass =
            ((unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) }) as *const TechnoTypeClass);
        if (((*ttype).PrimaryWeapon).is_null())
            || (((*(*ttype).PrimaryWeapon).WarheadPtr).is_null())
        {
            (unsafe { BEnd_71(2) });
            return (0);
        }
        if (!(((*(*ttype).PrimaryWeapon).Bullet).is_null()))
            && (!((*(*(*ttype).PrimaryWeapon).Bullet).get_IsAntiGround() != 0))
        {
            (unsafe { BEnd_71(2) });
            return (0);
        }
        if !((*(*(*ttype).PrimaryWeapon).WarheadPtr).get_IsWallDestroyer() != 0) {
            (unsafe { BEnd_71(2) });
            return (0);
        }
        if (unsafe {
            HouseClass::Is_Ally_7(
                &raw const (*(unsafe {
                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                })
                .cast_const()),
                (*cellptr).Owner,
            )
        }) {
            (unsafe { BEnd_71(2) });
            return (0);
        }
        (unsafe { BEnd_71(2) });
        return ((unsafe { TechnoClass::Weapon_Range(this as *mut TechnoClass, 0) })
            - (unsafe { ObjectClass::Distance_24(this as *mut ObjectClass, (unsafe { Cell_Coord_151(cell) })) }));
    }
pub unsafe fn Is_Cloaked_72(
        this: *const Self,
        mut house: HousesType,
        mut check_invisible: bool,
    ) -> bool {
        let is_invisible: bool = (check_invisible)
            && ((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).get_IsInvisible() != 0);
        return (!(unsafe {
            HouseClass::Is_Ally_7(
                &raw const (*(unsafe {
                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                })
                .cast_const()),
                house,
            )
        })) && ((((*this).Cloak as i32) == (CloakType_CLOAKED as i32)) || (is_invisible));
    }
pub unsafe fn Is_Cloaked_73(
        this: *const Self,
        mut house: *const HouseClass,
        mut check_invisible: bool,
    ) -> bool {
        let is_invisible: bool = (check_invisible)
            && ((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).get_IsInvisible() != 0);
        return (!(unsafe {
            HouseClass::Is_Ally_4(
                &raw const (*(unsafe {
                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                })
                .cast_const()),
                house,
            )
        })) && ((((*this).Cloak as i32) == (CloakType_CLOAKED as i32)) || (is_invisible));
    }
pub unsafe fn Is_Cloaked_74(
        this: *const Self,
        mut object: *const ObjectClass,
        mut check_invisible: bool,
    ) -> bool {
        let is_invisible: bool = (check_invisible)
            && ((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).get_IsInvisible() != 0);
        return (!(unsafe {
            HouseClass::Is_Ally_6(
                &raw const (*(unsafe {
                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                })
                .cast_const()),
                (object as *const ObjectClass),
            )
        })) && ((((*this).Cloak as i32) == (CloakType_CLOAKED as i32)) || (is_invisible));
    }
pub unsafe fn Greatest_Threat(this: *const Self, mut method: ThreatType) -> u16 {
        assert!(((*this).get_IsActive() != 0));
        (unsafe { BStart_70(3) });
        let mut bestobject: *const ObjectClass = std::ptr::null();
        let mut bestval: i32 = -1_i32;
        let mut zone: i32 = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TargetScan_52)).postfix_inc();
        if (((!((unsafe {
            let _a: ThreatType = method;
            operator_bitand_3(_a, ThreatType_THREAT_RANGE)
        }) != 0))
            && (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                != (RTTIType_RTTI_VESSEL as i32)))
            && (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                != (RTTIType_RTTI_BUILDING as i32)))
            && (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                != (RTTIType_RTTI_AIRCRAFT as i32))
        {
            zone = ((*(unsafe {
                MapClass::operator_index_5(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                    (unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) }),
                )
            }))
            .Zones[((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).MZone) as usize]
                as i32);
        }
        if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) == (RTTIType_RTTI_INFANTRY as i32))
        {
            if ((*(*(this as *mut InfantryClass)).Class).get_IsDog() != 0)
                || ((unsafe { TechnoClass::Combat_Damage(this as *mut TechnoClass, -1_i32) }) < (0))
            {
                method = (unsafe {
                    operator_bitor_2(
                        ThreatType_THREAT_INFANTRY,
                        (unsafe {
                            let _a: ThreatType = method;
                            operator_bitand_3(
                                _a,
                                (unsafe {
                                    operator_bitor_2(
                                        ThreatType_THREAT_RANGE,
                                        ThreatType_THREAT_AREA,
                                    )
                                }),
                            )
                        }),
                    )
                });
                if (unsafe {
                    InfantryClass::operator_eq(
                        &raw const (*(this as *mut InfantryClass)),
                        InfantryType_INFANTRY_MECHANIC,
                    )
                }) {
                    method = (unsafe {
                        let _a: ThreatType = (unsafe {
                            operator_bitor_2(ThreatType_THREAT_VEHICLES, ThreatType_THREAT_AIR)
                        });
                        let _b: ThreatType = (unsafe {
                            let _a: ThreatType = method;
                            operator_bitand_3(
                                _a,
                                (unsafe {
                                    operator_bitor_2(
                                        ThreatType_THREAT_RANGE,
                                        ThreatType_THREAT_AREA,
                                    )
                                }),
                            )
                        });
                        operator_bitor_2(_a, _b)
                    });
                }
            }
        }
        let mut mask: i32 = 0;
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_3(_a, ThreatType_THREAT_CIVILIANS)
        }) != 0)
        {
            mask |= ((((1) << (RTTIType_RTTI_BUILDING as i32))
                | ((1) << (RTTIType_RTTI_INFANTRY as i32)))
                | ((1) << (RTTIType_RTTI_UNIT as i32)));
        }
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_3(_a, ThreatType_THREAT_AIR)
        }) != 0)
        {
            mask |= ((1) << (RTTIType_RTTI_AIRCRAFT as i32));
        }
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_3(_a, ThreatType_THREAT_CAPTURE)
        }) != 0)
        {
            mask |= ((1) << (RTTIType_RTTI_BUILDING as i32));
        }
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_3(
                _a,
                (unsafe {
                    let _a: ThreatType = (unsafe {
                        let _a: ThreatType = (unsafe {
                            let _a: ThreatType = (unsafe {
                                let _a: ThreatType = (unsafe {
                                    let _a: ThreatType = (unsafe {
                                        operator_bitor_2(
                                            ThreatType_THREAT_CIVILIANS,
                                            ThreatType_THREAT_BUILDINGS,
                                        )
                                    });
                                    operator_bitor_2(_a, ThreatType_THREAT_FACTORIES)
                                });
                                operator_bitor_2(_a, ThreatType_THREAT_POWER)
                            });
                            operator_bitor_2(_a, ThreatType_THREAT_FAKES)
                        });
                        operator_bitor_2(_a, ThreatType_THREAT_BASE_DEFENSE)
                    });
                    operator_bitor_2(_a, ThreatType_THREAT_TIBERIUM)
                }),
            )
        }) != 0)
        {
            mask |= ((1) << (RTTIType_RTTI_BUILDING as i32));
        }
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_3(
                _a,
                (unsafe {
                    let _a: ThreatType = (unsafe {
                        operator_bitor_2(ThreatType_THREAT_CIVILIANS, ThreatType_THREAT_INFANTRY)
                    });
                    operator_bitor_2(_a, ThreatType_THREAT_BASE_DEFENSE)
                }),
            )
        }) != 0)
        {
            mask |= ((1) << (RTTIType_RTTI_INFANTRY as i32));
        }
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_3(_a, ThreatType_THREAT_VEHICLES)
        }) != 0)
        {
            mask |= ((1) << (RTTIType_RTTI_UNIT as i32));
        }
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_3(_a, ThreatType_THREAT_BASE_DEFENSE)
        }) != 0)
        {
            mask |= ((1) << (RTTIType_RTTI_BUILDING as i32));
        }
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_3(_a, ThreatType_THREAT_BOATS)
        }) != 0)
        {
            mask |= ((1) << (RTTIType_RTTI_VESSEL as i32));
        }
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_3(
                _a,
                (unsafe { operator_bitor_2(ThreatType_THREAT_AREA, ThreatType_THREAT_RANGE) }),
            )
        }) != 0)
        {
            let mut range: i32 = (unsafe {
                TechnoClass::Threat_Range(this as *mut TechnoClass,
                    if ((unsafe {
                        let _a: ThreatType = method;
                        operator_bitand_3(_a, ThreatType_THREAT_RANGE)
                    }) != 0)
                    {
                        0
                    } else {
                        1
                    },
                )
            });
            let mut crange: i32 = ((range) / (256));
            if ((range) == (0)) {
                crange = ((if ((unsafe { TechnoClass::Weapon_Range(this as *mut TechnoClass, 0) })
                    > (unsafe { TechnoClass::Weapon_Range(this as *mut TechnoClass, 1) }))
                {
                    (unsafe { TechnoClass::Weapon_Range(this as *mut TechnoClass, 0) })
                } else {
                    (unsafe { TechnoClass::Weapon_Range(this as *mut TechnoClass, 1) })
                }) / (256));
                crange.postfix_inc();
            }
            let mut cell: i16 =
                (unsafe { Coord_Cell_67((unsafe { TechnoClass::Fire_Coord(this as *mut TechnoClass, 0) })) });
            if ((unsafe { TechnoClass::Combat_Damage(this as *mut TechnoClass, -1_i32) }) < (0)) {
                crange.postfix_inc();
            }
            if ((unsafe {
                let _a: ThreatType = method;
                operator_bitand_3(_a, ThreatType_THREAT_AIR)
            }) != 0)
            {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            DynamicVectorClass_AircraftClass_ptr_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Aircraft_99,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut object: *mut AircraftClass = (*(unsafe {
                                DynamicVectorClass_AircraftClass_ptr_::Ptr_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Aircraft_99,
                                    )),
                                    index,
                                )
                            }));
                            let mut value: i32 = 0;
                            if (((unsafe { ObjectClass::In_Which_Layer(&raw const (*(object as *const ObjectClass))) })
                                as i32)
                                != (LayerType_LAYER_GROUND as i32))
                                && (unsafe {
                                    TechnoClass::Evaluate_Object(this as *mut TechnoClass,
                                        method,
                                        mask,
                                        range,
                                        ((object as *const TechnoClass)),
                                        &mut value,
                                        -1_i32,
                                    )
                                })
                            {
                                if ((value) > (bestval)) {
                                    bestobject = (object as *const ObjectClass);
                                    bestval = value;
                                }
                            }
                        }
                        index.postfix_inc();
                    }
                }
            }
            if ((unsafe {
                let _a: ThreatType = method;
                operator_bitand_3(_a, ThreatType_THREAT_VEHICLES)
            }) != 0)
            {
                mask |= ((1) << (RTTIType_RTTI_AIRCRAFT as i32));
            }
            let mut bestcell: i16 = (-1_i32 as i16);
            let mut bestcellvalue: i32 = 0;
            let mut object: *const TechnoClass = std::ptr::null();
            let mut value: i32 = 0_i32;
            {
                let mut radius: i32 = 0;
                'loop_: while ((radius) < (crange)) {
                    'for_body: {
                        {
                            let mut x: i32 = -radius;
                            'loop__4: while ((x) <= (radius)) {
                                'for_body_4: {
                                    let mut newcell: i16 = 0_i16;
                                    if (((unsafe { Cell_X_147(cell) }) + (x))
                                        < ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_86,
                                        ))
                                        .MapCellX))
                                    {
                                        break 'for_body_4;
                                    }
                                    if (((unsafe { Cell_X_147(cell) }) + (x))
                                        >= (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_86,
                                        ))
                                        .MapCellX)
                                            + ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_86,
                                            ))
                                            .MapCellWidth)))
                                    {
                                        break 'for_body_4;
                                    }
                                    if (((unsafe { Cell_Y_148(cell) }) - (radius))
                                        >= ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_86,
                                        ))
                                        .MapCellY))
                                    {
                                        newcell = (unsafe {
                                            let _x: i32 = ((unsafe { Cell_X_147(cell) }) + (x));
                                            let _y: i32 =
                                                ((unsafe { Cell_Y_148(cell) }) - (radius));
                                            XY_Cell_149(_x, _y)
                                        });
                                        if (unsafe {
                                            TechnoClass::Evaluate_Cell(this as *mut TechnoClass,
                                                method,
                                                mask,
                                                newcell,
                                                range,
                                                (&mut object as *mut *const TechnoClass),
                                                &mut value,
                                                zone,
                                            )
                                        }) {
                                            if ((bestval) < (value)) {
                                                bestobject = (object as *const ObjectClass);
                                            }
                                        }
                                        if (bestobject).is_null() {
                                            value = (unsafe {
                                                TechnoClass::Evaluate_Just_Cell(this as *mut TechnoClass, newcell)
                                            });
                                            if ((bestcellvalue) < (value)) {
                                                bestcellvalue = value;
                                                bestcell = newcell;
                                            }
                                        }
                                    }
                                    if (((unsafe { Cell_Y_148(cell) }) + (radius))
                                        < (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_86,
                                        ))
                                        .MapCellY)
                                            + ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_86,
                                            ))
                                            .MapCellHeight)))
                                    {
                                        newcell = (unsafe {
                                            let _x: i32 = ((unsafe { Cell_X_147(cell) }) + (x));
                                            let _y: i32 =
                                                ((unsafe { Cell_Y_148(cell) }) + (radius));
                                            XY_Cell_149(_x, _y)
                                        });
                                        if (unsafe {
                                            TechnoClass::Evaluate_Cell(this as *mut TechnoClass,
                                                method,
                                                mask,
                                                newcell,
                                                range,
                                                (&mut object as *mut *const TechnoClass),
                                                &mut value,
                                                zone,
                                            )
                                        }) {
                                            if ((bestval) < (value)) {
                                                bestobject = (object as *const ObjectClass);
                                            }
                                        }
                                        if (bestobject).is_null() {
                                            value = (unsafe {
                                                TechnoClass::Evaluate_Just_Cell(this as *mut TechnoClass, newcell)
                                            });
                                            if ((bestcellvalue) < (value)) {
                                                bestcellvalue = value;
                                                bestcell = newcell;
                                            }
                                        }
                                    }
                                }
                                x.postfix_inc();
                            }
                        }
                        {
                            let mut y: i32 = -((radius) - (1));
                            'loop__5: while ((y) < (radius)) {
                                'for_body_5: {
                                    let mut newcell: i16 = 0_i16;
                                    if (((unsafe { Cell_Y_148(cell) }) + (y))
                                        < ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_86,
                                        ))
                                        .MapCellY))
                                    {
                                        break 'for_body_5;
                                    }
                                    if (((unsafe { Cell_Y_148(cell) }) + (y))
                                        >= (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_86,
                                        ))
                                        .MapCellY)
                                            + ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_86,
                                            ))
                                            .MapCellHeight)))
                                    {
                                        break 'for_body_5;
                                    }
                                    if (((unsafe { Cell_X_147(cell) }) - (radius))
                                        >= ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_86,
                                        ))
                                        .MapCellX))
                                    {
                                        newcell = (unsafe {
                                            let _x: i32 =
                                                ((unsafe { Cell_X_147(cell) }) - (radius));
                                            let _y: i32 = ((unsafe { Cell_Y_148(cell) }) + (y));
                                            XY_Cell_149(_x, _y)
                                        });
                                        if (unsafe {
                                            TechnoClass::Evaluate_Cell(this as *mut TechnoClass,
                                                method,
                                                mask,
                                                newcell,
                                                range,
                                                (&mut object as *mut *const TechnoClass),
                                                &mut value,
                                                zone,
                                            )
                                        }) {
                                            if ((bestval) < (value)) {
                                                bestobject = (object as *const ObjectClass);
                                            }
                                        }
                                        if (bestobject).is_null() {
                                            value = (unsafe {
                                                TechnoClass::Evaluate_Just_Cell(this as *mut TechnoClass, newcell)
                                            });
                                            if ((bestcellvalue) < (value)) {
                                                bestcellvalue = value;
                                                bestcell = newcell;
                                            }
                                        }
                                    }
                                    if (((unsafe { Cell_X_147(cell) }) + (radius))
                                        < (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_86,
                                        ))
                                        .MapCellX)
                                            + ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_86,
                                            ))
                                            .MapCellWidth)))
                                    {
                                        newcell = (unsafe {
                                            let _x: i32 =
                                                ((unsafe { Cell_X_147(cell) }) + (radius));
                                            let _y: i32 = ((unsafe { Cell_Y_148(cell) }) + (y));
                                            XY_Cell_149(_x, _y)
                                        });
                                        if (unsafe {
                                            TechnoClass::Evaluate_Cell(this as *mut TechnoClass,
                                                method,
                                                mask,
                                                newcell,
                                                range,
                                                (&mut object as *mut *const TechnoClass),
                                                &mut value,
                                                zone,
                                            )
                                        }) {
                                            if ((bestval) < (value)) {
                                                bestobject = (object as *const ObjectClass);
                                            }
                                        }
                                        if (bestobject).is_null() {
                                            value = (unsafe {
                                                TechnoClass::Evaluate_Just_Cell(this as *mut TechnoClass, newcell)
                                            });
                                            if ((bestcellvalue) < (value)) {
                                                bestcellvalue = value;
                                                bestcell = newcell;
                                            }
                                        }
                                    }
                                }
                                y.postfix_inc();
                            }
                        }
                        if !((bestobject).is_null()) {
                            if ((radius) == ((crange) / (4))) {
                                return (unsafe {
                                    ObjectClass::As_Target(&raw const (*(bestobject as *const ObjectClass)))
                                });
                            }
                            if ((radius) == ((crange) / (2))) {
                                return (unsafe {
                                    ObjectClass::As_Target(&raw const (*(bestobject as *const ObjectClass)))
                                });
                            }
                        }
                        if ((bestcell as i32) != (-1_i32)) {
                            return (unsafe { As_Target_166(bestcell) });
                        }
                    }
                    radius.postfix_inc();
                }
            }
        } else {
            if (((mask as i64) & ((1_i64) << (RTTIType_RTTI_AIRCRAFT as i32))) != 0) {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            DynamicVectorClass_AircraftClass_ptr_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Aircraft_99,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut object: *mut AircraftClass = (*(unsafe {
                                DynamicVectorClass_AircraftClass_ptr_::Ptr_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Aircraft_99,
                                    )),
                                    index,
                                )
                            }));
                            let mut value: i32 = 0;
                            if (unsafe {
                                TechnoClass::Evaluate_Object(this as *mut TechnoClass,
                                    method,
                                    mask,
                                    -1_i32,
                                    ((object as *const TechnoClass)),
                                    &mut value,
                                    -1_i32,
                                )
                            }) {
                                if ((value) > (bestval)) {
                                    bestobject = (object as *const ObjectClass);
                                    bestval = value;
                                }
                            }
                        }
                        index.postfix_inc();
                    }
                }
            }
            if ((unsafe {
                let _a: ThreatType = method;
                operator_bitand_3(_a, ThreatType_THREAT_VEHICLES)
            }) != 0)
            {
                mask |= ((1) << (RTTIType_RTTI_AIRCRAFT as i32));
            }
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        MapClass_LayerList::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86))
                                .Layer[(LayerType_LAYER_GROUND) as usize],
                        )
                    }))
                {
                    'for_body: {
                        let mut object: *const ObjectClass = (unsafe {
                            MapClass_LayerList::operator_index(
                                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86))
                                    .Layer[(LayerType_LAYER_GROUND) as usize],
                                index,
                            )
                        });
                        let mut value: i32 = 0;
                        if (unsafe { ObjectClass::Is_Techno(&raw const (*(object as *const ObjectClass))) })
                            && (unsafe {
                                TechnoClass::Evaluate_Object(this as *mut TechnoClass,
                                    method,
                                    mask,
                                    -1_i32,
                                    (object as *const TechnoClass),
                                    &mut value,
                                    zone,
                                )
                            })
                        {
                            if ((value) > (bestval)) {
                                bestobject = (object as *const ObjectClass);
                                bestval = value;
                            }
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        (unsafe { BEnd_71(3) });
        if !((bestobject).is_null()) {
            return (unsafe { ObjectClass::As_Target(&raw const (*(bestobject as *const ObjectClass))) });
        }
        return (0_u16);
    }
pub unsafe fn Clicked_As_Target(this: *mut Self, mut house: HousesType, mut count: i32) {
        assert!(((*this).get_IsActive() != 0));
        (*this).set_FlashCount( (count as u32));
        if ((house as i32) < (HousesType_HOUSE_COUNT as i32)) {
            (*this).FlashCountPerPlayer[(house) as usize] = (count as u32);
        } else {
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (HousesType_HOUSE_COUNT as i32)) {
                    'for_body: {
                        (*this).FlashCountPerPlayer[(i) as usize] = (count as u32);
                    }
                    i.prefix_inc();
                }
            }
        }
    }
pub unsafe fn AI(this: *mut Self) {
        assert!(((*this).get_IsActive() != 0));
        if ((*this).get_IsInRecoilState() != 0) {
            (*this).set_IsInRecoilState( (false as u32));
            (unsafe { TechnoClass::Mark(this as *mut TechnoClass, MarkType_MARK_CHANGE_REDRAW) });
        }
        if (unsafe { ObjectClass::Is_Selected_By_Player(this as *mut ObjectClass) }) {
            if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32))
            {
                let mut spiedby: i32 = (((unsafe { TechnoClass::Spied_By((this).cast_const()) })
                    & (((1)
                        << (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88)))
                            .Class)
                            .House) as i32)) as u32))
                    as i32);
                if (spiedby != 0) {
                    if ((*(*(this as *mut BuildingClass)).Class).Capacity != 0) {
                        (unsafe { TechnoClass::Mark(this as *mut TechnoClass, MarkType_MARK_CHANGE_REDRAW) });
                    }
                }
            }
        }
        (unsafe { CargoClass::AI(this as *mut CargoClass) });
        (unsafe { DoorClass::AI(this as *mut DoorClass) });
        if (!((*this).get_IsActive() != 0))
            || ((((*this).Height) > (0))
                && (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                    != (RTTIType_RTTI_AIRCRAFT as i32)))
        {
            return;
        }
        (unsafe { DoorClass::AI(this as *mut DoorClass) });
        if (((*(unsafe { TechnoClass::Techno_Type_Class((this).cast_const()) })).get_IsSelfHealing()
            != 0)
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_53))
                % (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).RepairRate)
                    * ((15) * (60))))
                == (0)))
            && ({
                let mut __tmp_33: fixed = std::mem::zeroed();
                (unsafe {
                    ((*{
                            (unsafe { ObjectClass::Health_Ratio(this as *mut ObjectClass, &raw mut __tmp_33) });
                            &mut __tmp_33
                        })) <= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).ConditionYellow)
                })
            })
        {
            (*this).Strength.postfix_inc();
            (unsafe { TechnoClass::Mark(this as *mut TechnoClass, MarkType_MARK_CHANGE) });
        }
        (unsafe { TechnoClass::Cloaking_AI(this as *mut TechnoClass) });
        if (((!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsHuman()
            != 0))
            && (!(unsafe { As_Techno_165((*this).TarCom) }).is_null()))
            && (unsafe {
                let _techno: *const TechnoClass = (this).cast_const();
                HouseClass::Is_Ally_5(
                    &raw const (*(unsafe {
                        CCPtr_HouseClass_::operator_arrow(
                            &raw const (*(unsafe { As_Techno_165((*this).TarCom) })).House,
                        )
                    })
                    .cast_const()),
                    (_techno as *const ObjectClass),
                )
            }))
            && ((unsafe { TechnoClass::Combat_Damage((this).cast_const(), -1_i32) }) >= (0))
        {
            (unsafe { TechnoClass::Assign_Target(this as *mut TechnoClass, (0_u16)) });
        }
        if (((((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
            != (RTTIType_RTTI_AIRCRAFT as i32))
            && (unsafe { Target_Legal_157((*this).TarCom) }))
            && ((!(unsafe { ObjectClass::Is_Foot(this as *mut ObjectClass) }))
                || (!(unsafe {
                    CCPtr_TeamClass_::Is_Valid(&raw const (*(this as *mut FootClass)).Team)
                }))))
            && ((!(unsafe { ObjectClass::Is_Foot(this as *mut ObjectClass) }))
                || (!(unsafe {
                    let _cell: i16 = (unsafe { As_Cell_167((*this).TarCom) });
                    TechnoClass::Is_In_Same_Zone((this).cast_const(), _cell)
                })))
        {
            let mut primary: i32 = (unsafe {
                let _target: u16 = (*this).TarCom;
                TechnoClass::What_Weapon_Should_I_Use((this).cast_const(), _target)
            });
            if !(unsafe {
                let _target: u16 = (*this).TarCom;
                TechnoClass::In_Range_56((this).cast_const(), _target, primary, true)
            }) {
                (unsafe { TechnoClass::Assign_Target(this as *mut TechnoClass, (0_u16)) });
            }
        }
        if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) != (RTTIType_RTTI_BUILDING as i32))
        {
            if (unsafe { StageClass::About_To_Change(this as *const StageClass) }) {
                (unsafe { TechnoClass::Mark(this as *mut TechnoClass, MarkType_MARK_CHANGE_REDRAW) });
            }
            if (unsafe { StageClass::Graphic_Logic(this as *mut StageClass) })
                || (unsafe { DoorClass::Time_To_Redraw(this as *mut DoorClass) })
            {
                (unsafe { TechnoClass::Mark(this as *mut TechnoClass, MarkType_MARK_CHANGE_REDRAW) });
            }
        }
        if (unsafe { FlasherClass::Process(this as *mut FlasherClass) }) {
            (unsafe { TechnoClass::Mark(this as *mut TechnoClass, MarkType_MARK_CHANGE) });
        }
        if (((*this).ElectricZapDelay) >= (0)) {
            (unsafe {
                MapClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                    true,
                )
            });
            if (((*this).ElectricZapDelay.prefix_dec()) < (0)) {
                (*this).ElectricZapTarget = 0_u32;
                (*this).ElectricZapWhich = 0;
            }
        }
    }
pub unsafe fn Cloaking_AI(this: *mut Self) {
        if ((*this).get_IsCloakable() != 0) {
            if (((*this).Cloak as i32) == (CloakType_UNCLOAKED as i32)) {
                (unsafe { StageClass::Graphic_Logic(&raw mut (*this).CloakingDevice) });
                if (unsafe { TechnoClass::Is_Ready_To_Cloak((this).cast_const()) }) {
                    if {
                        let mut __tmp_34: fixed = std::mem::zeroed();
                        (unsafe {
                            ((*{
                                    (unsafe { ObjectClass::Health_Ratio(this as *mut ObjectClass, &raw mut __tmp_34) });
                                    &mut __tmp_34
                                })) > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91))
                                    .ConditionRed)
                        })
                    } {
                        (unsafe { TechnoClass::Do_Cloak(this as *mut TechnoClass) });
                    } else {
                        if (unsafe { Percent_Chance_168(4) }) {
                            (unsafe { TechnoClass::Do_Cloak(this as *mut TechnoClass) });
                        }
                    }
                }
            } else {
                (unsafe { StageClass::Graphic_Logic(&raw mut (*this).CloakingDevice) });
                'switch: {
                    match { ((*this).Cloak as i32) } {
                        __v if __v == (CloakType_UNCLOAKING as i32) => {
                            (unsafe { TechnoClass::Mark(this as *mut TechnoClass, MarkType_MARK_CHANGE) });
                            if (((unsafe {
                                TechnoClass::Visual_Character((this).cast_const(), true)
                            }) as i32)
                                == (VisualType_VISUAL_NORMAL as i32))
                            {
                                (unsafe {
                                    StageClass::Set_Rate(&raw mut (*this).CloakingDevice, 0)
                                });
                                (unsafe {
                                    StageClass::Set_Stage(&raw mut (*this).CloakingDevice, 0)
                                });
                                (*this).Cloak = CloakType_UNCLOAKED;
                                (unsafe {
                                    CDTimerClass_FrameTimerClass_::operator_assign_6(
                                        &raw mut (*this).CloakDelay,
                                        ((((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Rule_91,
                                        ))
                                        .CloakDelay)
                                            * ((15) * (60)))
                                            as u32),
                                    )
                                });
                                (unsafe { TechnoClass::Mark(this as *mut TechnoClass, MarkType_MARK_CHANGE) });
                            }
                            break 'switch;
                        }
                        __v if __v == (CloakType_CLOAKING as i32) => {
                            (unsafe { TechnoClass::Mark(this as *mut TechnoClass, MarkType_MARK_CHANGE) });
                            if !((unsafe {
                                StageClass::Fetch_Rate(&raw const (*this).CloakingDevice)
                            }) != 0)
                            {
                                (unsafe {
                                    StageClass::Set_Rate(&raw mut (*this).CloakingDevice, 1)
                                });
                            }
                            'switch_2: {
                                match {
                                    ((unsafe {
                                        TechnoClass::Visual_Character((this).cast_const(), true)
                                    }) as i32)
                                } {
                                    __v if __v == (VisualType_VISUAL_DARKEN as i32) => {
                                        if ({
                                            let mut __tmp_35: fixed = std::mem::zeroed();
                                            (unsafe {
                                                ((*{
                                                        (unsafe {
                                                            ObjectClass::Health_Ratio(this as *mut ObjectClass,
                                                                &raw mut __tmp_35,
                                                            )
                                                        });
                                                        &mut __tmp_35
                                                    })) <= ((*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Rule_91,
                                                    ))
                                                    .ConditionRed)
                                            })
                                        }) && (unsafe { Percent_Chance_168(25) })
                                        {
                                            (*this).Cloak = CloakType_UNCLOAKING;
                                        }
                                        break 'switch_2;
                                    }
                                    __v if __v == (VisualType_VISUAL_HIDDEN as i32) => {
                                        (*this).Cloak = CloakType_CLOAKED;
                                        (unsafe {
                                            StageClass::Set_Rate(&raw mut (*this).CloakingDevice, 0)
                                        });
                                        (unsafe {
                                            StageClass::Set_Stage(
                                                &raw mut (*this).CloakingDevice,
                                                0,
                                            )
                                        });
                                        (unsafe { TechnoClass::Mark(this as *mut TechnoClass, MarkType_MARK_CHANGE) });
                                        (unsafe {
                                            CellClass::Redraw_Objects_14(
                                                &raw mut (*(unsafe {
                                                    MapClass::operator_index_5(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Map_86,
                                                        )),
                                                        (unsafe {
                                                            ObjectClass::Center_Coord(this as *mut ObjectClass)
                                                        }),
                                                    )
                                                })),
                                                true,
                                            )
                                        });
                                        (unsafe {
                                            RadarClass::Flag_To_Redraw(
                                                &raw mut (*(std::cell::LazyCell::force_mut(&mut *&raw mut Map_86) as *mut MapClass as *mut RadarClass)),
                                                true,
                                            )
                                        });
                                        if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                                            == (RTTIType_RTTI_UNIT as i32))
                                            && (((*(this as *mut UnitClass)).Flagged as i32)
                                                != (HousesType_HOUSE_NONE as i32))
                                        {
                                            (unsafe { TechnoClass::Do_Shimmer(this as *mut TechnoClass) });
                                        } else {
                                            (unsafe { ObjectClass::Detach_All(this as *mut ObjectClass, false) });
                                        }
                                        if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                                            == (RTTIType_RTTI_UNIT as i32))
                                            && (!((*(unsafe {
                                                CCPtr_HouseClass_::operator_arrow(
                                                    &raw const (*this).House,
                                                )
                                            })).get_IsHuman()
                                                != 0))
                                        {
                                            (unsafe { ObjectClass::Scatter_28(this as *mut ObjectClass, 0_u32, true) });
                                        }
                                        break 'switch_2;
                                    }
                                    _ => {}
                                }
                            };
                            break 'switch;
                        }
                        __v if __v == (CloakType_CLOAKED as i32) => {
                            break 'switch;
                        }
                        _ => {}
                    }
                };
            }
        }
    }
pub unsafe fn Is_Ready_To_Cloak(this: *const Self) -> bool {
        if (((*this).Cloak as i32) == (CloakType_CLOAKED as i32))
            || ((((*this).Cloak as i32) == (CloakType_CLOAKING as i32))
                && ((unsafe { StageClass::Fetch_Rate(&raw const (*this).CloakingDevice) }) != 0))
        {
            return (false);
        }
        if (!((*this).get_IsCloakable() != 0)) || (!(unsafe { TechnoClass::Is_Allowed_To_Recloak(this as *mut TechnoClass) }))
        {
            return (false);
        }
        if ((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).Arm) }) != (0_u32)) {
            return (false);
        }
        if (unsafe { Target_Legal_157((*this).TarCom) })
            && (unsafe {
                let _target: u16 = (*this).TarCom;
                TechnoClass::In_Range_56(this as *mut TechnoClass, _target, 0, true)
            })
        {
            return (false);
        }
        if ((unsafe { StageClass::Fetch_Stage(&raw const (*this).CloakingDevice) }) != (0)) {
            return (false);
        }
        if ((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).CloakDelay) })
            != (0_u32))
        {
            return (false);
        }
        return (true);
    }
pub unsafe fn Select(this: *mut Self, mut allow_mixed: bool) -> bool {
        assert!(((*this).get_IsActive() != 0));
        if ((!(unsafe {
            TechnoClass::Is_Discovered_By_Player((this).cast_const(), std::ptr::null_mut())
        })) && (!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsPlayerControl()
            != 0)))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_49)))
        {
            return (false);
        }
        if (unsafe { RadioClass::Select(this as *mut RadioClass, allow_mixed) }) {
            if ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsPlayerControl()
                != 0)
                && (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_51))
            {
                (unsafe { TechnoClass::Response_Select(this as *mut TechnoClass) });
            }
            return (true);
        }
        return (false);
    }
pub unsafe fn Can_Fire(this: *const Self, mut target: u16, mut which: i32) -> FireErrorType {
        assert!(((*this).get_IsActive() != 0));
        if !(unsafe { Target_Legal_157(target) }) {
            return (FireErrorType_FIRE_ILLEGAL);
        }
        let mut object: *mut ObjectClass = (unsafe { As_Object_159(target) });
        if ((!((object).is_null()))
            && (unsafe { ObjectClass::Is_Techno(&raw const (*(object).cast_const())) }))
            && (unsafe {
                TechnoClass::Is_Cloaked_74(
                    &raw const (*(object as *mut TechnoClass).cast_const()),
                    (this as *const ObjectClass),
                    false,
                )
            })
        {
            return (FireErrorType_FIRE_CANT);
        }
        if ((*this).get_IsFalling() != 0) {
            return (FireErrorType_FIRE_CANT);
        }
        let mut weapon: *const WeaponTypeClass = (if ((which) == (0)) {
            (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).PrimaryWeapon
        } else {
            (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).SecondaryWeapon
        });
        if (weapon).is_null() {
            return (FireErrorType_FIRE_CANT);
        }
        if (((!((object).is_null()))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*(object as *const AbstractClass))) }) as i32)
                == (RTTIType_RTTI_AIRCRAFT as i32)))
            && (!((*(*weapon).Bullet).get_IsAntiAircraft() != 0)))
            && (((*(object as *mut AircraftClass)).Height) > (0))
        {
            return (FireErrorType_FIRE_CANT);
        }
        if (((!((object).is_null())) && (((*object).Height) == (0)))
            && ((((unsafe { AbstractClass::What_Am_I(&raw const (*(object as *const AbstractClass))) }) as i32)
                != (RTTIType_RTTI_VESSEL as i32))
                || ((((unsafe {
                    VesselClass::to_VesselType(&raw const (*(object as *mut VesselClass)))
                }) as i32)
                    != (VesselType_VESSEL_SS as i32))
                    && (((unsafe {
                        VesselClass::to_VesselType(&raw const (*(object as *mut VesselClass)))
                    }) as i32)
                        != (VesselType_VESSEL_MISSILESUB as i32)))))
            && (!((*(*weapon).Bullet).get_IsAntiGround() != 0))
        {
            return (FireErrorType_FIRE_CANT);
        }
        if (unsafe { Is_Target_Cell_169(target) }) && (!((*(*weapon).Bullet).get_IsAntiGround() != 0)) {
            return (FireErrorType_FIRE_CANT);
        }
        if ((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).Arm) }) != (0_u32)) {
            return (FireErrorType_FIRE_REARM);
        }
        if !(unsafe { TechnoClass::In_Range_56(this as *mut TechnoClass, target, which, true) }) {
            return (FireErrorType_FIRE_RANGE);
        }
        if !((*this).Ammo != 0) {
            return (FireErrorType_FIRE_AMMO);
        }
        if (((*this).Cloak as i32) != (CloakType_UNCLOAKED as i32)) {
            if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                == (RTTIType_RTTI_INFANTRY as i32))
                && ((*(*(this as *mut InfantryClass)).Class).get_IsCivilian() != 0)
            {
                return (FireErrorType_FIRE_OK);
            }
            return (FireErrorType_FIRE_CLOAKED);
        }
        return (FireErrorType_FIRE_OK);
    }
pub unsafe fn Stun(this: *mut Self) {
        assert!(((*this).get_IsActive() != 0));
        (unsafe { TechnoClass::Assign_Target(this as *mut TechnoClass, (0_u16)) });
        (unsafe { TechnoClass::Assign_Destination(this as *mut TechnoClass, (0_u16)) });
        (unsafe { RadioClass::Transmit_Message_17(this as *mut RadioClass, RadioMessageType_RADIO_OVER_OUT) });
        (unsafe { ObjectClass::Detach_All(this as *mut ObjectClass, true) });
        (unsafe { Unselect_All_Players_170() });
    }
pub unsafe fn Assign_Target(this: *mut Self, mut target: u16) {
        assert!(((*this).get_IsActive() != 0));
        if ((target as i32) == ((*this).TarCom as i32)) {
            return;
        }
        if !(unsafe { Target_Legal_157(target) }) {
            target = (0_u16);
        } else {
            if ((target as i32) == ((unsafe { ObjectClass::As_Target(this as *mut ObjectClass) }) as i32)) {
                target = (unsafe { As_Target_166((unsafe { Coord_Cell_67((*this).Coord) })) });
            } else {
                let mut object: *mut ObjectClass = (unsafe { As_Object_159(target) });
                if (!((object).is_null()))
                    && ((((*object).get_IsActive() as i32) == (false as i32))
                        || (((*object).Strength as i32) == (0)))
                {
                    target = (0_u16);
                }
            }
        }
        (*this).TarCom = target;
    }
pub unsafe fn Rearm_Delay(this: *const Self, mut second: bool, mut which: i32) -> i32 {
        assert!(((*this).get_IsActive() != 0));
        if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) == (RTTIType_RTTI_BUILDING as i32))
            && (((*this).Ammo) > (1))
        {
            return (1);
        }
        let mut weapon: *const WeaponTypeClass = if ((which) == (0)) {
            (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).PrimaryWeapon
        } else {
            (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).SecondaryWeapon
        };
        if (second) && (!((weapon).is_null())) {
            return (unsafe {
                let _lvalue: i32 = (*weapon).ROF;
                operator_mul_17(
                    _lvalue,
                    &(*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) }))
                        .ROFBias,
                )
            });
        }
        return (3);
    }
pub unsafe fn Electric_Zap(
        this: *const Self,
        mut target_coord: u32,
        mut which: i32,
        mut window: WindowNumberType,
        mut source_coord: u32,
        mut remap: *mut u8,
    ) -> bool {
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut x1: i32 = 0;
        let mut y1: i32 = 0;
        let mut source: u32 = 0_u32;
        if ((source_coord) != (0_u32)) {
            source = source_coord;
        } else {
            source = (unsafe { TechnoClass::Fire_Coord(this as *mut TechnoClass, which) });
        }
        if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) == (RTTIType_RTTI_BUILDING as i32))
        {
            (*(this as *mut BuildingClass)).set_IsCharging( (false as u32));
        }
        let mut gonnadraw: bool = false;
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_73)) == (0)) {
            (unsafe {
                MapClass::Coord_To_Pixel(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                    source,
                    &mut x,
                    &mut y,
                )
            });
            (unsafe {
                MapClass::Coord_To_Pixel(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                    target_coord,
                    &mut x1,
                    &mut y1,
                )
            });
            x += (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)).TacPixelX;
            x1 += (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)).TacPixelX;
            y += (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)).TacPixelY;
            y1 += (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)).TacPixelY;
            gonnadraw = true;
        };
        let mut savex: i32 = x;
        let mut savey: i32 = y;
        if gonnadraw {
            {
                let mut shots: i32 = 0;
                'loop_: while ((shots) < (3)) {
                    'for_body: {
                        x = savex;
                        y = savey;
                        let mut lastfacing: i32 = 0;
                        'loop__6: while ((unsafe { Distance_48(x, y, x1, y1) }) > (8)) {
                            let mut facing: i32 = (unsafe {
                                Dir_Facing_174((unsafe { Desired_Facing8_175(x, y, x1, y1) }))
                            });
                            if ((unsafe { Distance_48(x, y, x1, y1) }) > (40)) {
                                'switch: {
                                    match {
                                        (unsafe {
                                            Sim_Random_Pick_176(
                                                1,
                                                ((3) + (if ((shots) == (0)) { 3 } else { 0 })),
                                            )
                                        })
                                    } {
                                        __v if __v == 1 => {
                                            facing.postfix_inc();
                                            break 'switch;
                                        }
                                        __v if __v == 2 => {
                                            facing.postfix_dec();
                                            break 'switch;
                                        }
                                        _ => {
                                            break 'switch;
                                        }
                                    }
                                };
                                facing &= 7;
                            }
                            x += (*_xadd_172_get_mut())
                                [(facing) as usize][(lastfacing) as usize];
                            y += (*_yadd_173_get_mut())
                                [(facing) as usize][(lastfacing) as usize];
                            if !((remap).is_null()) {
                                (unsafe {
                                    CC_Draw_Shape_177(
                                        this,
                                        c"LITNING".as_ptr(),
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut LightningShapes_74,
                                        )),
                                        (((*_shape_171_get_mut())[(facing) as usize])
                                            + (if (shots != 0) { 4 } else { 0 })),
                                        x,
                                        y,
                                        if ((window as i32)
                                            != (WindowNumberType_WINDOW_PARTIAL as i32))
                                        {
                                            window
                                        } else {
                                            WindowNumberType_WINDOW_TACTICAL
                                        },
                                        (((1) | (2)) | (4)),
                                        remap,
                                    )
                                });
                            } else {
                                (unsafe {
                                    CC_Draw_Shape_178(
                                        this,
                                        c"LITNING".as_ptr(),
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut LightningShapes_74,
                                        )),
                                        (((*_shape_171_get_mut())[(facing) as usize])
                                            + (if (shots != 0) { 4 } else { 0 })),
                                        x,
                                        y,
                                        if ((window as i32)
                                            != (WindowNumberType_WINDOW_PARTIAL as i32))
                                        {
                                            window
                                        } else {
                                            WindowNumberType_WINDOW_TACTICAL
                                        },
                                        ((2) | (4)),
                                    )
                                });
                            }
                            lastfacing = facing;
                        }
                    }
                    shots.postfix_inc();
                }
            }
        }
        return (gonnadraw);
    }
pub unsafe fn Fire_At(this: *mut Self, mut target: u16, mut which: i32) -> *mut BulletClass {
        assert!(((*this).get_IsActive() != 0));
        let mut bullet: *mut BulletClass = std::ptr::null_mut();
        let mut dir: DirType = 0_u8;
        let mut target_coord: u32 = 0_u32;
        let mut fire_coord: u32 = 0_u32;
        let tclass: *const TechnoTypeClass =
            &(*(unsafe { TechnoClass::Techno_Type_Class((this).cast_const()) }));
        let mut object: *mut ObjectClass = std::ptr::null_mut();
        let mut weapon: *const WeaponTypeClass = if ((which) == (0)) {
            (*tclass).PrimaryWeapon
        } else {
            (*tclass).SecondaryWeapon
        };
        if (weapon).is_null() {
            return std::ptr::null_mut();
        }
        let btype: *const BulletTypeClass = &(*(*weapon).Bullet);
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_50))
            || (!(unsafe { Target_Legal_157(target) }))
        {
            return std::ptr::null_mut();
        }
        object = (unsafe { As_Object_159(target) });
        if !((object).is_null()) {
            target_coord =
                (unsafe { ObjectClass::Target_Coord(&raw const (*(object).cast_const())) });
        } else {
            target_coord = (unsafe { As_Coord_164(target) });
        }
        fire_coord = (unsafe { TechnoClass::Fire_Coord((this).cast_const(), which) });
        if (((*btype).ROT) != (0)) || ((*btype).get_IsDropping() != 0) {
            dir = (unsafe { TechnoClass::Fire_Direction((this).cast_const()) });
            if ((*btype).get_IsDropping() != 0) {
                fire_coord = (unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) });
            }
        } else {
            dir = (unsafe { Direction_179(fire_coord, target_coord) });
        }
        let mut firepower: i32 = (*weapon).Attack;
        if ((firepower) > (0)) {
            firepower = (unsafe {
                let _lvalue: i32 = (unsafe {
                    let _lvalue: i32 = (*weapon).Attack;
                    operator_mul_17(_lvalue, &(*this).FirepowerBias)
                });
                let mut _rvalue: *const fixed =
                    &(*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) }))
                        .FirepowerBias;
                operator_mul_17(_lvalue, _rvalue)
            });
        }
        let mut firespeed: i32 = (*weapon).MaxSpeed;
        if ((*weapon).get_IsTurboBoosted() != 0) && (unsafe { Is_Target_Aircraft_180(target) }) {
            firespeed *= (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).TurboBoost;
        }
        bullet = {
            let mut __p: *mut BulletClass = Box::leak(Box::new(std::mem::zeroed()));
            BulletClass::construct_2(
                __p,
                (*(*weapon).Bullet).Type,
                target,
                this,
                firepower,
                (((*(*weapon).WarheadPtr).ID) as WarheadType),
                firespeed,
            );
            __p
        };
        if !((bullet).is_null()) {
            if (unsafe { ObjectClass::Is_Foot(this as *mut ObjectClass) })
                && ((*(this as *const FootClass)).get_IsDriving() != 0)
            {
                (*bullet).set_IsInaccurate( (true as u32));
            }
            if (unsafe { ObjectClass::Unlimbo_33(&raw mut (*(bullet as *mut ObjectClass)), fire_coord, dir) }) {
            } else {
                {
                    let mut __p = bullet;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
            if ((*tclass).get_IsTurretEquipped() != 0) {
                (*this).set_IsInRecoilState( (true as u32));
                (unsafe { TechnoClass::Mark(this as *mut TechnoClass, MarkType_MARK_CHANGE_REDRAW) });
            }
            (unsafe {
                let _set: u32 = ((unsafe {
                    let _second: bool = ((*this).get_IsSecondShot() != 0);
                    TechnoClass::Rearm_Delay((this).cast_const(), _second, which)
                }) as u32);
                CDTimerClass_FrameTimerClass_::operator_assign_6(&raw mut (*this).Arm, _set)
            });
            if (unsafe { TechnoTypeClass::Is_Two_Shooter(&raw const (*tclass)) }) {
                (*this).set_IsSecondShot( ((((*this).get_IsSecondShot() as i32) == (false as i32)) as u32));
            }
            let mut a: AnimType = (*weapon).Anim;
            'switch: {
                match { (a as i32) } {
                    __v if __v == (AnimType_ANIM_GUN_N as i32) => {
                        a = (((a as i32)
                            + (unsafe {
                                Dir_Facing_181(
                                    (unsafe { TechnoClass::Fire_Direction((this).cast_const()) }),
                                )
                            })) as AnimType);
                        break 'switch;
                    }
                    __v if __v == (AnimType_ANIM_SAM_N as i32) => {
                        a = (((AnimType_ANIM_SAM_N as i32)
                            + (unsafe {
                                Dir_Facing_181(
                                    (unsafe {
                                        FacingClass::Current(&raw const (*this).PrimaryFacing)
                                    }),
                                )
                            })) as AnimType);
                        break 'switch;
                    }
                    _ => {}
                }
            };
            (unsafe {
                Sound_Effect_182(
                    (*weapon).Sound,
                    (unsafe { TechnoClass::Fire_Coord((this).cast_const(), which) }),
                )
            });
            if ((a as i32) != (AnimType_ANIM_NONE as i32)) {
                let mut anim: *mut AnimClass = {
                    let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                    AnimClass::construct_1(
                        __p,
                        a,
                        (unsafe { TechnoClass::Fire_Coord((this).cast_const(), which) }),
                    );
                    __p
                };
                if !((anim).is_null()) {
                    (unsafe { AnimClass::Attach_To(&raw mut (*anim), this) });
                }
            }
            if ((*weapon).get_IsElectric() != 0) {
                (*this).ElectricZapDelay = 3;
                (*this).ElectricZapTarget = target_coord;
                (*this).ElectricZapWhich = which;
                if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                    != (RTTIType_RTTI_INFANTRY as i32))
                {
                    (unsafe { StageClass::Set_Stage(this as *mut StageClass, 0) });
                    (unsafe { StageClass::Set_Rate(this as *mut StageClass, 0) });
                }
                if (((*this).Ammo) <= (1))
                    && (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                        == (RTTIType_RTTI_BUILDING as i32))
                {
                    (*(this as *mut BuildingClass)).set_IsCharged( (false as u32));
                }
                let mut tech: *mut TechnoClass = (unsafe { As_Techno_165(target) });
                if !((tech).is_null()) {
                    (unsafe {
                        TechnoClass::Clicked_As_Target(
                            &raw mut (*tech),
                            (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88)))
                                .Class)
                                .House,
                            4,
                        )
                    });
                }
            }
            if (((*this).Ammo) > (0)) {
                (*this).Ammo.postfix_dec();
            }
            (unsafe { TechnoClass::Mark(this as *mut TechnoClass, MarkType_MARK_CHANGE) });
            let mut obj: *mut ObjectClass = (unsafe { As_Object_159(target) });
            if !(obj).is_null() {
                let mut tgt_owner: HousesType = (unsafe { (*obj).Owner() });
                let mut player: *mut HouseClass = (unsafe { HouseClass::As_Pointer(tgt_owner) });
                if (!((player).is_null())) && ((*player).get_IsHuman() != 0) {
                    if ((!(unsafe {
                        TechnoClass::Is_Owned_By_Player((this).cast_const(), player)
                    })) && (!(unsafe {
                        TechnoClass::Is_Discovered_By_Player((this).cast_const(), player)
                    }))) || ((!(unsafe {
                        let _house: *mut HouseClass = (unsafe {
                            CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*this).House)
                        });
                        CellClass::Is_Mapped(
                            &raw const (*(unsafe {
                                MapClass::operator_index_2(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_86,
                                    )),
                                    (unsafe {
                                        Coord_Cell_67((unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) }))
                                    }),
                                )
                            })),
                            _house,
                        )
                    })) && ((((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                        != (RTTIType_RTTI_AIRCRAFT as i32))
                        || (!(unsafe {
                            TechnoClass::Is_Owned_By_Player((this).cast_const(), player)
                        }))))
                    {
                        (unsafe {
                            MapClass::Sight_From(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                                (unsafe {
                                    Coord_Cell_67((unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) }))
                                }),
                                1,
                                player,
                                false,
                            )
                        });
                    }
                }
            }
            if ((*weapon).get_IsElectric() != 0) {
                (unsafe { BulletClass::AI(&raw mut (*bullet)) });
            }
        }
        return (bullet);
    }
pub unsafe fn Player_Assign_Mission(
        this: *mut Self,
        mut mission: MissionType,
        mut target: u16,
        mut destination: u16,
    ) {
        assert!(((*this).get_IsActive() != 0));
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_51)) {
            if ((mission as i32) == (MissionType_MISSION_ATTACK as i32)) {
                (unsafe { TechnoClass::Response_Attack(this as *mut TechnoClass) });
            } else {
                (unsafe { TechnoClass::Response_Move(this as *mut TechnoClass) });
            }
        }
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut FormMove_75)) {
            let mut speed: SpeedType =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut FormSpeed_76));
            let mut maxspeed: MPHType =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut FormMaxSpeed_77));
            if (unsafe { ObjectClass::Is_Foot(this as *mut ObjectClass) }) {
                let mut foot: *const FootClass = (this as *const FootClass);
                if (((*foot).Group as i32) < (8)) {
                    let team_form_data: *mut TeamFormDataStruct =
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamFormData_78))
                            [(unsafe { (*foot).Owner() }) as usize];
                    speed = (*team_form_data).TeamSpeed[((*foot).Group) as usize];
                    maxspeed = (*team_form_data).TeamMaxSpeed[((*foot).Group) as usize];
                }
            }
            (unsafe {
                Queue_Mission_183(
                    (unsafe { TargetClass_184(this) }),
                    mission,
                    target,
                    destination,
                    speed,
                    maxspeed,
                )
            });
        } else {
            if (!(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88)).is_null())
                && (!(unsafe { CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*this).House) })
                    .is_null())
            {
                if (unsafe {
                    let _lvalue: *mut HouseClass =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88));
                    operator_eq_54(_lvalue, &(*this).House)
                }) {
                    if ((mission as i32) == (MissionType_MISSION_MOVE as i32))
                        && ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88))).get_IsQueuedMovementToggle()
                            != 0)
                    {
                        mission = MissionType_MISSION_QMOVE;
                    }
                }
            }
            (unsafe {
                Queue_Mission_185(
                    (unsafe { TargetClass_184(this) }),
                    mission,
                    target,
                    destination,
                )
            });
        }
    }
pub unsafe fn What_Action_20(this: *const Self, mut object: *const ObjectClass) -> ActionType {
        assert!(((*this).get_IsActive() != 0));
        if !((object).is_null()) {
            if (((object) == (this as *const ObjectClass))
                && ((unsafe {
                    DynamicVectorClass_ObjectClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_83,
                        )),
                    )
                }) == (1)))
                && ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsPlayerControl()
                    != 0)
            {
                return (ActionType_ACTION_SELF);
            }
            let mut altdown: bool = (unsafe { DLL_Export_Get_Input_Key_State_186(1) });
            let mut ctrldown: bool = (unsafe { DLL_Export_Get_Input_Key_State_186(2) });
            let mut shiftdown: bool = (unsafe { DLL_Export_Get_Input_Key_State_186(3) });
            if ((((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsPlayerControl()
                != 0)
                && (ctrldown))
                && (altdown))
                && (unsafe { TechnoClass::Can_Player_Move(this as *mut TechnoClass) })
            {
                return (ActionType_ACTION_GUARD_AREA);
            }
            if altdown {
                if ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsPlayerControl()
                    != 0)
                    && (unsafe { TechnoClass::Can_Player_Move(this as *mut TechnoClass) })
                {
                    return (ActionType_ACTION_MOVE);
                }
            }
            let mut is_a_loaner: bool = (unsafe { ObjectClass::Is_Techno(&raw const (*(object as *const ObjectClass))) })
                && ((*(object as *mut TechnoClass)).get_IsALoaner() != 0);
            if shiftdown {
                if !(is_a_loaner) {
                    return (ActionType_ACTION_TOGGLE_SELECT);
                }
            }
            let mut ttype: *const TechnoTypeClass =
                (unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) }).cast_const();
            if (((unsafe { TechnoClass::Is_Weapon_Equipped(this as *mut TechnoClass) })
                && (!(((*(*ttype).PrimaryWeapon).Bullet).is_null())))
                && ((*(*(*ttype).PrimaryWeapon).Bullet).get_IsSubSurface() != 0))
                && (((unsafe {
                    CellClass::Land_Type(
                        &raw const (*(unsafe {
                            MapClass::operator_index_5(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                                (unsafe { ObjectClass::Target_Coord(&raw const (*(object as *const ObjectClass))) }),
                            )
                        })),
                    )
                }) as i32)
                    != (LandType_LAND_WATER as i32))
            {
            } else {
                if (((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsPlayerControl()
                    != 0)
                    && ((ctrldown)
                        || (!(unsafe {
                            HouseClass::Is_Ally_6(
                                &raw const (*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                                })
                                .cast_const()),
                                (object as *const ObjectClass),
                            )
                        }))))
                    && (((ctrldown)
                        || ((*(unsafe { ObjectClass::Class_Of(&raw const (*(object as *const ObjectClass))) })).get_IsLegalTarget()
                            != 0))
                        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91))
                            .IsTreeTarget)
                            && (((unsafe { AbstractClass::What_Am_I(&raw const (*(object as *const AbstractClass))) })
                                as i32)
                                == (RTTIType_RTTI_TERRAIN as i32))))
                {
                    if (unsafe { TechnoClass::Is_Weapon_Equipped(this as *mut TechnoClass) })
                        || ((((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                            == (RTTIType_RTTI_INFANTRY as i32))
                            && (((*(ttype as *const InfantryTypeClass)).get_IsBomber() != 0)
                                || ((*(ttype as *const InfantryTypeClass)).get_IsCapture() != 0)))
                    {
                        let mut primary: i32 = (unsafe {
                            TechnoClass::What_Weapon_Should_I_Use(this as *mut TechnoClass,
                                (unsafe { ObjectClass::As_Target(&raw const (*(object as *const ObjectClass))) }),
                            )
                        });
                        let mut weapon: *const WeaponTypeClass = if ((primary) == (0)) {
                            (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).PrimaryWeapon
                        } else {
                            (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).SecondaryWeapon
                        };
                        if ((((unsafe { AbstractClass::What_Am_I(&raw const (*(object as *const AbstractClass))) }) as i32)
                            != (RTTIType_RTTI_AIRCRAFT as i32))
                            || ((!((weapon).is_null()))
                                && ((*(*weapon).Bullet).get_IsAntiAircraft() != 0)))
                            || ((unsafe { ObjectClass::Is_Techno(&raw const (*(object as *const ObjectClass))) })
                                && (((*(object as *mut TechnoClass)).Height) == (0)))
                        {
                            if (unsafe { TechnoClass::Can_Player_Move(this as *mut TechnoClass) })
                                || (unsafe {
                                    TechnoClass::In_Range_57(this as *mut TechnoClass, (object as *const ObjectClass), primary, true)
                                })
                            {
                                if (unsafe {
                                    TechnoClass::In_Range_57(this as *mut TechnoClass, (object as *const ObjectClass), primary, true)
                                }) || ((((((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) })
                                    as i32)
                                    == (RTTIType_RTTI_INFANTRY as i32))
                                    && ((*(*(this as *mut InfantryClass)).Class).get_IsCapture() != 0))
                                    && (((unsafe { AbstractClass::What_Am_I(&raw const (*(object as *const AbstractClass))) })
                                        as i32)
                                        == (RTTIType_RTTI_BUILDING as i32)))
                                    && (unsafe { ObjectClass::Can_Capture(&raw const (*(object as *const ObjectClass))) }))
                                {
                                    return (ActionType_ACTION_ATTACK);
                                } else {
                                    if !(unsafe { TechnoClass::Can_Player_Move(this as *mut TechnoClass) }) {
                                        return (ActionType_ACTION_NONE);
                                    } else {
                                        return (ActionType_ACTION_ATTACK);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if ((!(unsafe { TechnoClass::Is_Weapon_Equipped(this as *mut TechnoClass) }))
                || (!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsPlayerControl()
                    != 0)))
                || (((unsafe { (*object).Owner() }) as i32)
                    == ((unsafe { (*this).Owner() }) as i32))
            {
                if (((!(is_a_loaner))
                    || (!(unsafe { TechnoClass::Is_Owned_By_Player(this as *mut TechnoClass, std::ptr::null_mut()) })))
                    && ((*(unsafe { ObjectClass::Class_Of(&raw const (*(object as *const ObjectClass))) })).get_IsSelectable()
                        != 0))
                    && ((!(unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*(object as *const ObjectClass))) }))
                        || ((unsafe {
                            DynamicVectorClass_ObjectClass_ptr_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_83,
                                )),
                            )
                        }) != 0))
                {
                    return (ActionType_ACTION_SELECT);
                }
                return (ActionType_ACTION_NONE);
            }
        }
        return (ActionType_ACTION_NONE);
    }
pub unsafe fn What_Action_19(this: *const Self, mut cell: i16) -> ActionType {
        assert!(((*this).get_IsActive() != 0));
        let mut cellptr: *const CellClass = (&mut (*(unsafe {
            MapClass::operator_index_2(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                cell,
            )
        })) as *mut CellClass)
            .cast_const();
        let mut optr: *const OverlayTypeClass = std::ptr::null();
        let mut altdown: bool = (unsafe { DLL_Export_Get_Input_Key_State_186(1) });
        let mut ctrldown: bool = (unsafe { DLL_Export_Get_Input_Key_State_186(2) });
        let mut shiftdown: bool = (unsafe { DLL_Export_Get_Input_Key_State_186(3) });
        if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) == (RTTIType_RTTI_BUILDING as i32))
        {
            ctrldown = false;
        }
        if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) == (RTTIType_RTTI_VESSEL as i32)) {
            let mut weapon: *const WeaponTypeClass =
                (*(*(this as *mut VesselClass)).Class).PrimaryWeapon;
            if (!(weapon).is_null()) && ((*(*weapon).Bullet).get_IsSubSurface() != 0) {
                ctrldown = false;
            }
        }
        if (((*cellptr).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            optr = (unsafe { OverlayTypeClass::As_Reference((*cellptr).Overlay) });
        }
        if (((((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsPlayerControl()
            != 0)
            && (ctrldown))
            && (altdown))
            && (unsafe { TechnoClass::Can_Player_Move(this as *mut TechnoClass) }))
            && (unsafe { TechnoClass::Can_Player_Fire(this as *mut TechnoClass) })
        {
            return (ActionType_ACTION_GUARD_AREA);
        }
        if (((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsPlayerControl()
            != 0)
            && (!(((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).PrimaryWeapon).is_null())))
            && ((ctrldown) || ((!(optr).is_null()) && ((*optr).get_IsLegalTarget() != 0)))
        {
            let mut whead: *const WarheadTypeClass =
                (*(*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).PrimaryWeapon).WarheadPtr;
            if ((optr).is_null())
                || (((*optr).get_IsWall() != 0)
                    && (((*whead).get_IsWallDestroyer() != 0)
                        || (((*whead).get_IsWoodDestroyer() != 0) && ((*optr).get_IsWooden() != 0))))
            {
                let mut primary: i32 = (unsafe {
                    TechnoClass::What_Weapon_Should_I_Use(this as *mut TechnoClass, (unsafe { As_Target_166(cell) }))
                });
                if (unsafe { TechnoClass::Can_Player_Move(this as *mut TechnoClass) })
                    || (unsafe {
                        TechnoClass::In_Range_56(this as *mut TechnoClass,
                            (unsafe { As_Target_166(cell) }),
                            primary,
                            true,
                        )
                    })
                {
                    return (ActionType_ACTION_ATTACK);
                }
            }
        }
        if ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsPlayerControl()
            != 0)
            && (unsafe { TechnoClass::Can_Player_Move(this as *mut TechnoClass) })
        {
            if shiftdown {
                return (ActionType_ACTION_MOVE);
            }
            if ((unsafe { ObjectClass::Can_Enter_Cell(this as *mut ObjectClass, cell) }) <= (0)) {
                return (ActionType_ACTION_MOVE);
            }
            return (ActionType_ACTION_NOMOVE);
        }
        return (ActionType_ACTION_NONE);
    }
pub unsafe fn Can_Player_Move(this: *const Self) -> bool {
        assert!(((*this).get_IsActive() != 0));
        return (((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsPlayerControl())
            != 0);
    }
pub unsafe fn Can_Player_Fire(this: *const Self) -> bool {
        assert!(((*this).get_IsActive() != 0));
        if (((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsPlayerControl()
            != 0)
            && (unsafe { ObjectClass::Is_Techno(this as *mut ObjectClass) }))
            && (!(((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).PrimaryWeapon).is_null()))
        {
            return (true);
        }
        return (false);
    }
pub unsafe fn Is_Weapon_Equipped(this: *const Self) -> bool {
        assert!(((*this).get_IsActive() != 0));
        return (!(((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).PrimaryWeapon).is_null()));
    }
pub unsafe fn Can_Repair(this: *const Self) -> bool {
        assert!(((*this).get_IsActive() != 0));
        if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) != (RTTIType_RTTI_BUILDING as i32))
        {
            return (false);
        }
        return (((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).get_IsRepairable() != 0)
            && (((*this).Strength as i32)
                != ((*(unsafe { ObjectClass::Class_Of(this as *mut ObjectClass) })).MaxStrength as i32)));
    }
pub unsafe fn Weapon_Range(this: *const Self, mut which: i32) -> i32 {
        assert!(((*this).get_IsActive() != 0));
        assert!(((which as u32) < (2_u32)));
        let mut weapon: *const WeaponTypeClass = std::ptr::null();
        let ttype: *const TechnoTypeClass = &(*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) }));
        'switch: {
            match { which } {
                __v if __v == 0 => {
                    weapon = (*ttype).PrimaryWeapon;
                    break 'switch;
                }
                __v if __v == 1 => {
                    weapon = (*ttype).SecondaryWeapon;
                    break 'switch;
                }
                _ => {}
            }
        };
        if !((weapon).is_null()) {
            return ((*weapon).Range);
        }
        return (0);
    }
pub unsafe fn Override_Mission(
        this: *mut Self,
        mut mission: MissionType,
        mut tarcom: u16,
        mut navcom: u16,
    ) {
        assert!(((*this).get_IsActive() != 0));
        (*this).SuspendedTarCom = (*this).TarCom;
        (unsafe { RadioClass::Override_Mission(this as *mut RadioClass, mission, tarcom, navcom) });
        (unsafe { TechnoClass::Assign_Target(this as *mut TechnoClass, tarcom) });
    }
pub unsafe fn Restore_Mission(this: *mut Self) -> bool {
        assert!(((*this).get_IsActive() != 0));
        if (unsafe { RadioClass::Restore_Mission(this as *mut RadioClass) }) {
            (unsafe {
                let _target: u16 = (*this).SuspendedTarCom;
                TechnoClass::Assign_Target(this as *mut TechnoClass, _target)
            });
            return (true);
        }
        return (false);
    }
pub unsafe fn Renovate(this: *mut Self) {
        assert!(((*this).get_IsActive() != 0));
        (unsafe { TechnoClass::Mark(this as *mut TechnoClass, MarkType_MARK_CHANGE) });
        (*this).Strength = ((*(unsafe { TechnoClass::Techno_Type_Class((this).cast_const()) }))
            .MaxStrength as i16);
        if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) == (RTTIType_RTTI_BUILDING as i32))
        {
            (unsafe { BuildingClass::Repair(&raw mut (*(this as *mut BuildingClass)), false) });
        }
    }
pub unsafe fn Captured(this: *mut Self, mut newowner: *mut HouseClass) -> bool {
        assert!(((*this).get_IsActive() != 0));
        if (unsafe {
            let _lvalue: *mut HouseClass = newowner;
            operator_ne_55(_lvalue, &(*this).House)
        }) {
            if (unsafe { CCPtr_TriggerClass_::Is_Valid(&raw const (*this).Trigger) }) {
                (unsafe {
                    let _object: *mut ObjectClass = (this as *mut ObjectClass);
                    TriggerClass::Spring_3(
                        &raw mut (*(unsafe {
                            CCPtr_TriggerClass_::operator_arrow(&raw const (*this).Trigger)
                        })),
                        TEventType_TEVENT_PLAYER_ENTERED,
                        _object,
                    )
                });
            }
            (unsafe { TechnoClass::Record_The_Kill(this as *mut TechnoClass, std::ptr::null_mut()) });
            (unsafe {
                let _techno: *mut TechnoClass = this;
                HouseClass::Tracking_Remove(
                    &raw mut (*(unsafe {
                        CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                    })),
                    (_techno as *mut TechnoClass),
                )
            });
            (unsafe { HouseClass::Tracking_Add(&raw mut (*newowner), this) });
            'switch: {
                match { ((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) } {
                    __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                        (*newowner).BuildingsKilled
                            [(unsafe { (*(this).cast_const()).Owner() }) as usize]
                            .postfix_inc();
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_AIRCRAFT as i32)
                        || __v == (RTTIType_RTTI_INFANTRY as i32)
                        || __v == (RTTIType_RTTI_UNIT as i32)
                        || __v == (RTTIType_RTTI_VESSEL as i32) =>
                    {
                        (*newowner).UnitsKilled
                            [(unsafe { (*(this).cast_const()).Owner() }) as usize]
                            .postfix_inc();
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            (*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) }))
                .WhoLastHurtMe = (*(*newowner).Class).House;
            (unsafe { ObjectClass::Detach_All(this as *mut ObjectClass, false) });
            (unsafe { CCPtr_HouseClass_::operator_assign_12(&raw mut (*this).House, newowner) });
            (*this).set_IsOwnedByPlayer( ((unsafe {
                CCPtr_HouseClass_::operator_eq_10(
                    &raw const (*this).House,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88)),
                )
            }) as u32));
            return (true);
        }
        return (false);
    }
pub unsafe fn Take_Damage(
        this: *mut Self,
        damage: *mut i32,
        mut distance: i32,
        mut warhead: WarheadType,
        mut source: *mut TechnoClass,
        mut forced: bool,
    ) -> ResultType {
        assert!(((*this).get_IsActive() != 0));
        let mut result: ResultType = ResultType_RESULT_NONE;
        if (!(forced)) && ((*damage) > (0)) {
            (*damage) = (unsafe {
                let _lvalue: i32 = (unsafe {
                    let _lvalue: i32 = (*damage);
                    operator_mul_17(_lvalue, &(*this).ArmorBias)
                });
                let mut _rvalue: *const fixed =
                    &(*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) }))
                        .ArmorBias;
                operator_mul_17(_lvalue, _rvalue)
            });
        }
        if ((unsafe {
            CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).IronCurtainCountDown)
        }) == (0_u32))
        {
            result = (unsafe {
                ObjectClass::Take_Damage(this as *mut ObjectClass, damage, distance, warhead, source, forced)
            });
        }
        'switch: {
            match { (result as i32) } {
                __v if __v == (ResultType_RESULT_DESTROYED as i32) => {
                    (unsafe {
                        RadioClass::Transmit_Message_17(this as *mut RadioClass, RadioMessageType_RADIO_OVER_OUT)
                    });
                    (unsafe { TechnoClass::Stun(this as *mut TechnoClass) });
                    if ((*(unsafe { TechnoClass::Techno_Type_Class((this).cast_const()) })).get_IsExploding()
                        != 0)
                    {
                        let mut wh: WarheadType = WarheadType_WARHEAD_HE;
                        if !(((*(unsafe { TechnoClass::Techno_Type_Class((this).cast_const()) }))
                            .PrimaryWeapon)
                            .is_null())
                        {
                            wh = (((*(*(*(unsafe {
                                TechnoClass::Techno_Type_Class((this).cast_const())
                            }))
                            .PrimaryWeapon)
                                .WarheadPtr)
                                .ID) as WarheadType);
                        }
                        let mut damage: i32 =
                            ((*(unsafe { TechnoClass::Techno_Type_Class((this).cast_const()) }))
                                .MaxStrength as i32);
                        {
                            let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                            AnimClass::construct_1(
                                __p,
                                (unsafe {
                                    Combat_Anim_187(
                                        damage,
                                        wh,
                                        (unsafe {
                                            CellClass::Land_Type(
                                                &raw const (*(unsafe {
                                                    MapClass::operator_index_5(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Map_86,
                                                        )),
                                                        (unsafe {
                                                            ObjectClass::Center_Coord(this as *mut ObjectClass)
                                                        }),
                                                    )
                                                })),
                                            )
                                        }),
                                    )
                                }),
                                (unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) }),
                            );
                            __p
                        };
                        let mut radius: i32 = ((damage)
                            * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91))
                                .ExplosionSpread));
                        (unsafe {
                            Wide_Area_Damage_188(
                                (unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) }),
                                radius,
                                damage,
                                (source as *mut TechnoClass),
                                wh,
                            )
                        });
                    }
                    if ((this)
                        == ((unsafe {
                            As_Object_159(
                                (*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                                }))
                                .UnitToTeleport,
                            )
                        }) as *mut TechnoClass))
                    {
                        (*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                        }))
                        .UnitToTeleport = 0_u16;
                        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_93))
                            .IsFadingColor)
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_93)).IsFadingBW =
                                false;
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_93))
                                .IsFadingColor = true;
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_93)).FadeTimer =
                                10;
                        }
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)).get_IsTargettingMode() as i32)
                            == (1))
                        {
                            let mut input: i32 = 4;
                            (unsafe {
                                MapClass::AI_9(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_86,
                                    )),
                                    input,
                                    0,
                                    0,
                                )
                            });
                        }
                    }
                    if ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_92)).Type
                        as i32)
                        == (GameEnum_GAME_NORMAL as i32))
                        && (!((*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                        })).get_IsHuman()
                            != 0)))
                        && (!(source).is_null()))
                        && (!(unsafe {
                            CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*source).House)
                        })
                        .is_null()))
                        && ((*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const (*source).House)
                        })).get_IsHuman()
                            != 0)
                    {
                        let mut object_type: *const TechnoTypeClass =
                            (unsafe { TechnoClass::Techno_Type_Class((this).cast_const()) })
                                .cast_const();
                        if !(object_type).is_null() {
                            let mut what: RTTIType = (unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) });
                            if ((((what as i32) == (RTTIType_RTTI_AIRCRAFT as i32))
                                || ((what as i32) == (RTTIType_RTTI_INFANTRY as i32)))
                                || ((what as i32) == (RTTIType_RTTI_UNIT as i32)))
                                || ((what as i32) == (RTTIType_RTTI_VESSEL as i32))
                            {
                                (unsafe {
                                    On_Achievement_Event_189(
                                        (unsafe {
                                            CCPtr_HouseClass_::to_pmutHouseClass(
                                                &raw const (*source).House,
                                            )
                                        }),
                                        c"UNIT_DESTROYED".as_ptr(),
                                        (*object_type).IniName.as_ptr(),
                                    )
                                });
                            }
                        }
                    }
                    break 'switch;
                }
                __v if __v == (ResultType_RESULT_NONE as i32) => {
                    break 'switch;
                }
                _ => {
                    if (!((source).is_null()))
                        && (!(unsafe {
                            HouseClass::Is_Ally_5(
                                &raw const (*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                                })
                                .cast_const()),
                                ((source as *const ObjectClass)),
                            )
                        }))
                    {
                        (*this).set_IsTickedOff( (true as u32));
                    }
                    (unsafe { TechnoClass::Do_Shimmer(this as *mut TechnoClass) });
                    break 'switch;
                }
            }
        };
        return (result);
    }
pub unsafe fn Record_The_Kill(this: *mut Self, mut source: *mut TechnoClass) {
        assert!(((*this).get_IsActive() != 0));
        let mut total_recorded: i32 = 0;
        let mut points: i32 =
            (*(unsafe { TechnoClass::Techno_Type_Class((this).cast_const()) })).Points;
        if (unsafe { CCPtr_TriggerClass_::Is_Valid(&raw const (*this).Trigger) })
            && (!(source).is_null())
        {
            (unsafe {
                let _object: *mut ObjectClass = (this as *mut ObjectClass);
                TriggerClass::Spring_3(
                    &raw mut (*(unsafe {
                        CCPtr_TriggerClass_::operator_arrow(&raw const (*this).Trigger)
                    })),
                    TEventType_TEVENT_ATTACKED,
                    _object,
                )
            });
        }
        if (unsafe { CCPtr_TriggerClass_::Is_Valid(&raw const (*this).Trigger) })
            && (!(source).is_null())
        {
            (unsafe {
                let _object: *mut ObjectClass = (this as *mut ObjectClass);
                TriggerClass::Spring_3(
                    &raw mut (*(unsafe {
                        CCPtr_TriggerClass_::operator_arrow(&raw const (*this).Trigger)
                    })),
                    TEventType_TEVENT_DISCOVERED,
                    _object,
                )
            });
        }
        if (unsafe { CCPtr_TriggerClass_::Is_Valid(&raw const (*this).Trigger) }) {
            (unsafe {
                let _object: *mut ObjectClass = (this as *mut ObjectClass);
                TriggerClass::Spring_3(
                    &raw mut (*(unsafe {
                        CCPtr_TriggerClass_::operator_arrow(&raw const (*this).Trigger)
                    })),
                    TEventType_TEVENT_DESTROYED,
                    _object,
                )
            });
        }
        if !((source).is_null()) {
            (unsafe { CrewClass::Made_A_Kill(&raw mut (*this).Crew) });
            (*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) }))
                .WhoLastHurtMe = (unsafe { (*(source).cast_const()).Owner() });
            (*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*source).House) }))
                .PointTotal += points;
        }
        if (((*this).get_IsOwnedByPlayer() != 0)
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)).get_IsTargettingMode() as i32)
                == (1)))
            && (((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) }))
                .UnitToTeleport as i32)
                == ((unsafe { ObjectClass::As_Target(this as *mut ObjectClass) }) as i32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)).set_IsTargettingMode( 0_u32);
        }
        match ((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass,) }) as i32) {
                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                    {
                        let mut bldg: StructType = (unsafe {
                            BuildingClass::to_StructType(&raw const (*(this as *mut BuildingClass)))
                        });
                        if ((((bldg as i32) != (StructType_STRUCT_BARREL as i32))
                            && ((bldg as i32) != (StructType_STRUCT_BARREL3 as i32)))
                            && ((bldg as i32) != (StructType_STRUCT_APMINE as i32)))
                            && ((bldg as i32) != (StructType_STRUCT_AVMINE as i32))
                        {
                            if (((*(this as *mut BuildingClass)).WhoLastHurtMe as i32)
                                != (HousesType_HOUSE_NONE as i32))
                            {
                                (*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                                }))
                                .BuildingsLost
                                .postfix_inc();
                            }
                            if !((source).is_null()) {
                                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_92))
                                    .Type as i32)
                                    == (GameEnum_GAME_INTERNET as i32))
                                {
                                    (unsafe {
                                        UnitTrackerClass::Increment_Unit_Total_4(
                                            &raw mut (*(*(unsafe {
                                                CCPtr_HouseClass_::operator_arrow(
                                                    &raw const (*source).House,
                                                )
                                            }))
                                            .DestroyedBuildings),
                                            ((*(*(this as *mut BuildingClass)).Class).Type as i32),
                                        )
                                    });
                                }
                                (*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const (*source).House)
                                }))
                                .BuildingsKilled
                                    [(unsafe { (*(this).cast_const()).Owner() }) as usize]
                                    .postfix_inc();
                            }
                            if (unsafe {
                                MapClass::Is_Player_Names(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_86,
                                    )),
                                )
                            }) {
                                (unsafe {
                                    MapClass::Player_Names(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_86,
                                        )),
                                        (true as i32),
                                    )
                                });
                            }
                        }
                    }
                    {}
                }
                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                    if (!((source).is_null()))
                        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_92)).Type
                            as i32)
                            == (GameEnum_GAME_INTERNET as i32))
                    {
                        (unsafe {
                            UnitTrackerClass::Increment_Unit_Total_4(
                                &raw mut (*(*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const (*source).House)
                                }))
                                .DestroyedAircraft),
                                ((*(*(this as *mut AircraftClass)).Class).Type as i32),
                            )
                        });
                        total_recorded.postfix_inc();
                    }
                }
                __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                    if ((!((source).is_null())) && (!(total_recorded != 0)))
                        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_92)).Type
                            as i32)
                            == (GameEnum_GAME_INTERNET as i32))
                    {
                        (unsafe {
                            UnitTrackerClass::Increment_Unit_Total_4(
                                &raw mut (*(*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const (*source).House)
                                }))
                                .DestroyedInfantry),
                                ((*(*(this as *mut InfantryClass)).Class).Type as i32),
                            )
                        });
                        total_recorded.postfix_inc();
                    }
                }
                __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                    if ((!((source).is_null())) && (!(total_recorded != 0)))
                        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_92)).Type
                            as i32)
                            == (GameEnum_GAME_INTERNET as i32))
                    {
                        (unsafe {
                            UnitTrackerClass::Increment_Unit_Total_4(
                                &raw mut (*(*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const (*source).House)
                                }))
                                .DestroyedUnits),
                                ((*(*(this as *mut UnitClass)).Class).Type as i32),
                            )
                        });
                        total_recorded.postfix_inc();
                    }
                }
                __v if __v == (RTTIType_RTTI_VESSEL as i32) => {
                    if ((!((source).is_null())) && (!(total_recorded != 0)))
                        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_92)).Type
                            as i32)
                            == (GameEnum_GAME_INTERNET as i32))
                    {
                        (unsafe {
                            UnitTrackerClass::Increment_Unit_Total_4(
                                &raw mut (*(*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const (*source).House)
                                }))
                                .DestroyedUnits),
                                ((*(*(this as *mut VesselClass)).Class).Type as i32),
                            )
                        });
                    }
                    (*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) }))
                        .UnitsLost
                        .postfix_inc();
                    if !((source).is_null()) {
                        (*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const (*source).House)
                        }))
                        .UnitsKilled
                            [(unsafe { (*(this).cast_const()).Owner() }) as usize]
                            .postfix_inc();
                    }
                    if (unsafe {
                        MapClass::Is_Player_Names(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                        )
                    }) {
                        (unsafe {
                            MapClass::Player_Names(
                                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                                (true as i32),
                            )
                        });
                    }
                    {}
                }
                _ => {
                    {}
                }
            }
        (*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).PointTotal -=
            points;
    }
pub unsafe fn Nearby_Location(
        this: *const Self,
        mut techno: *const TechnoClass,
        mut locationmod: i32,
    ) -> i16 {
        assert!(((*this).get_IsActive() != 0));
        let mut speed: SpeedType = (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).Speed;
        if ((speed as i32) == (SpeedType_SPEED_WINGED as i32)) {
            speed = SpeedType_SPEED_TRACK;
        }
        let mut cell: i16 = 0_i16;
        if !((techno).is_null()) {
            cell = (unsafe {
                Coord_Cell_67((unsafe { ObjectClass::Center_Coord(&raw const (*(techno as *const ObjectClass))) }))
            });
        } else {
            cell = (unsafe { Coord_Cell_67((unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) })) });
        }
        return ((unsafe {
            let _cell: i16 = cell;
            let _zone: i32 = ((*(unsafe {
                MapClass::operator_index_2(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                    cell,
                )
            }))
            .Zones[((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).MZone) as usize]
                as i32);
            let _mzone: MZoneType = (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).MZone;
            MapClass::Nearby_Location_36(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                _cell,
                speed,
                _zone,
                _mzone,
                false,
                locationmod,
            )
        }) as i16);
    }
pub unsafe fn Do_Uncloak(this: *mut Self) {
        assert!(((*this).get_IsActive() != 0));
        if ((*this).get_IsCloakable() != 0)
            && ((((*this).Cloak as i32) == (CloakType_CLOAKED as i32))
                || (((*this).Cloak as i32) == (CloakType_CLOAKING as i32)))
        {
            if (((*this).Cloak as i32) == (CloakType_CLOAKED as i32)) {
                (unsafe {
                    RadarClass::Flag_To_Redraw(
                        &raw mut (*(std::cell::LazyCell::force_mut(&mut *&raw mut Map_86) as *mut MapClass as *mut RadarClass)),
                        true,
                    )
                });
            }
            (*this).Cloak = CloakType_UNCLOAKING;
            (unsafe { StageClass::Set_Stage(&raw mut (*this).CloakingDevice, 0) });
            (unsafe { StageClass::Set_Rate(&raw mut (*this).CloakingDevice, 1) });
            if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                == (RTTIType_RTTI_VESSEL as i32))
            {
                (unsafe { Sound_Effect_182(1, (*this).Coord) });
            } else {
                (unsafe { Sound_Effect_182(2, (*this).Coord) });
            }
        }
    }
pub unsafe fn Do_Cloak(this: *mut Self) {
        assert!(((*this).get_IsActive() != 0));
        if ((*this).get_IsCloakable() != 0)
            && ((((*this).Cloak as i32) == (CloakType_UNCLOAKED as i32))
                || (((*this).Cloak as i32) == (CloakType_UNCLOAKING as i32)))
        {
            (unsafe { ObjectClass::Detach_All(this as *mut ObjectClass, false) });
            if (((*this).Cloak as i32) == (CloakType_UNCLOAKED as i32)) {
                (unsafe {
                    RadarClass::Flag_To_Redraw(
                        &raw mut (*(std::cell::LazyCell::force_mut(&mut *&raw mut Map_86) as *mut MapClass as *mut RadarClass)),
                        true,
                    )
                });
            }
            (*this).Cloak = CloakType_CLOAKING;
            (unsafe { StageClass::Set_Stage(&raw mut (*this).CloakingDevice, 0) });
            (unsafe { StageClass::Set_Rate(&raw mut (*this).CloakingDevice, 1) });
            if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                == (RTTIType_RTTI_VESSEL as i32))
            {
                (unsafe { Sound_Effect_182(1, (*this).Coord) });
            } else {
                (unsafe { Sound_Effect_182(2, (*this).Coord) });
            }
        }
    }
pub unsafe fn Do_Shimmer(this: *mut Self) {
        assert!(((*this).get_IsActive() != 0));
        (unsafe { TechnoClass::Do_Uncloak(this as *mut TechnoClass) });
    }
pub unsafe fn Visual_Character(this: *const Self, mut raw_: bool) -> VisualType {
        assert!(((*this).get_IsActive() != 0));
        if ((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).get_IsInvisible() != 0) {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_92)).Type as i32)
                != (GameEnum_GAME_NORMAL as i32))
                || (unsafe { TechnoClass::Is_Owned_By_Player(this as *mut TechnoClass, std::ptr::null_mut()) })
            {
                return (VisualType_VISUAL_NORMAL);
            }
            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_50)) {
                return (VisualType_VISUAL_HIDDEN);
            }
        }
        if (((*this).Cloak as i32) == (CloakType_UNCLOAKED as i32))
            || (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_50))
        {
            return (VisualType_VISUAL_NORMAL);
        }
        if (((*this).Cloak as i32) == (CloakType_CLOAKED as i32)) {
            if (!(raw_)) && (unsafe { TechnoClass::Is_Owned_By_Player(this as *mut TechnoClass, std::ptr::null_mut()) })
            {
                return (VisualType_VISUAL_SHADOWY);
            }
            return (VisualType_VISUAL_HIDDEN);
        }
        let mut stage: i32 =
            (unsafe { StageClass::Fetch_Stage(&raw const (*this).CloakingDevice) });
        if (((*this).Cloak as i32) == (CloakType_UNCLOAKING as i32)) {
            stage = ((38) - (stage));
        }
        if ((stage) <= (0)) {
            return (VisualType_VISUAL_NORMAL);
        }
        {
            let mut __tmp_36: fixed = std::mem::zeroed();
            stage = (unsafe {
                fixed::operator_mul_16(
                    &(*{
                        fixed::construct_4(&raw mut __tmp_36, stage, 38);
                        &mut __tmp_36
                    }),
                    256,
                )
            })
        };
        if ((stage) < (64)) {
            return (VisualType_VISUAL_INDISTINCT);
        }
        if ((stage) < (128)) {
            return (VisualType_VISUAL_DARKEN);
        }
        if ((stage) < (192)) {
            return (VisualType_VISUAL_SHADOWY);
        }
        if (!(raw_)) && (unsafe { TechnoClass::Is_Owned_By_Player(this as *mut TechnoClass, std::ptr::null_mut()) }) {
            return (VisualType_VISUAL_SHADOWY);
        }
        if ((stage) < (255)) {
            return (VisualType_VISUAL_RIPPLE);
        }
        return (VisualType_VISUAL_HIDDEN);
    }
pub unsafe fn Techno_Draw_Object(
        this: *const Self,
        mut shapefile: *const c_void,
        mut shapenum: i32,
        mut x: i32,
        mut y: i32,
        mut window: WindowNumberType,
        mut rotation: DirType,
        mut scale: i32,
    ) {
        assert!(((*this).get_IsActive() != 0));
        if ((rotation as i32) != (DirType_DIR_N as i32)) || ((scale) != (256)) {
            (unsafe { Disable_Uncompressed_Shapes_190() });
        }
        if !((shapefile).is_null()) {
            let mut visual: VisualType = (unsafe { TechnoClass::Visual_Character(this as *mut TechnoClass, false) });
            let mut remap: *const c_void = (unsafe { TechnoClass::Remap_Table(this as *mut TechnoClass) });
            let mut shadow: *const c_void =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)).UnitShadow;
            if (((*this).Height) > (0)) {
                shadow = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)).UnitShadowAir;
            }
            y -= (unsafe { Lepton_To_Pixel_82((*this).Height) });
            if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                == (RTTIType_RTTI_INFANTRY as i32))
            {
                if !((*this).get_IsOwnedByPlayer() != 0) {
                    if (unsafe {
                        InfantryClass::operator_eq(
                            &raw const (*(this as *mut InfantryClass)),
                            InfantryType_INFANTRY_SPY,
                        )
                    }) {
                        remap = (unsafe {
                            HouseClass::Remap_Table_14(
                                &raw const (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_88,
                                ))
                                .cast_const()),
                            )
                        });
                    }
                }
                if ((*(*(this as *mut InfantryClass)).Class).get_IsRemapOverride() != 0) {
                    remap = (*(*(this as *mut InfantryClass)).Class).OverrideRemap;
                }
            }
            if ((unsafe {
                CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).IronCurtainCountDown)
            }) > (0_u32))
            {
                remap = (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingRed_79));
            }
            'switch: {
                match { (visual as i32) } {
                    __v if __v == (VisualType_VISUAL_NORMAL as i32) => {
                        (unsafe {
                            CC_Draw_Shape_191(
                                this,
                                shapefile,
                                shapenum,
                                x,
                                y,
                                window,
                                ((((2) | (4)) | (1)) | (16)),
                                remap,
                                shadow,
                                rotation,
                                scale,
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == (VisualType_VISUAL_INDISTINCT as i32)
                        || __v == (VisualType_VISUAL_DARKEN as i32) =>
                    {
                        (unsafe {
                            CC_Draw_Shape_192(
                                this,
                                shapefile,
                                shapenum,
                                x,
                                y,
                                window,
                                (((1) | (2)) | (4)),
                                remap,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86))
                                    .FadingShade,
                                rotation,
                                scale,
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == (VisualType_VISUAL_SHADOWY as i32)
                        || __v == (VisualType_VISUAL_RIPPLE as i32) =>
                    {
                        (unsafe {
                            CC_Draw_Shape_192(
                                this,
                                shapefile,
                                shapenum,
                                x,
                                y,
                                window,
                                ((((8) | (1)) | (2)) | (4)),
                                std::ptr::null(),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86))
                                    .FadingShade,
                                rotation,
                                scale,
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == (VisualType_VISUAL_HIDDEN as i32) => {
                        if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32)) {
                            (unsafe {
                                CC_Draw_Shape_192(
                                    this,
                                    shapefile,
                                    shapenum,
                                    x,
                                    y,
                                    window,
                                    ((((8) | (1)) | (2)) | (4)),
                                    std::ptr::null(),
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86))
                                        .FadingShade,
                                    rotation,
                                    scale,
                                )
                            });
                        }
                        break 'switch;
                    }
                    _ => {}
                }
            };
        }
        (unsafe { Enable_Uncompressed_Shapes_193() });
    }
pub unsafe fn Techno_Draw_Object_Virtual(
        this: *const Self,
        mut shapefile: *const c_void,
        mut shapenum: i32,
        mut x: i32,
        mut y: i32,
        mut window: WindowNumberType,
        mut rotation: DirType,
        mut scale: i32,
        mut shape_name: *const c_char,
    ) {
        assert!(((*this).get_IsActive() != 0));
        if ((shape_name).is_null()) || (((*shape_name) as i32) == (0)) {
            (unsafe {
                TechnoClass::Techno_Draw_Object(this as *mut TechnoClass, shapefile, shapenum, x, y, window, rotation, scale,
                )
            });
            return;
        }
        if !((shapefile).is_null()) {
            let mut visual: VisualType = (unsafe { TechnoClass::Visual_Character(this as *mut TechnoClass, false) });
            let mut remap: *const c_void = (unsafe { TechnoClass::Remap_Table(this as *mut TechnoClass) });
            let mut shadow: *const c_void =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)).UnitShadow;
            if (((*this).Height) > (0)) {
                shadow = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)).UnitShadowAir;
            }
            y -= (unsafe { Lepton_To_Pixel_82((*this).Height) });
            if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                == (RTTIType_RTTI_INFANTRY as i32))
            {
                if !((*this).get_IsOwnedByPlayer() != 0) {
                    if (unsafe {
                        InfantryClass::operator_eq(
                            &raw const (*(this as *mut InfantryClass)),
                            InfantryType_INFANTRY_SPY,
                        )
                    }) {
                        remap = (unsafe {
                            HouseClass::Remap_Table_14(
                                &raw const (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_88,
                                ))
                                .cast_const()),
                            )
                        });
                    }
                }
                if ((*(*(this as *mut InfantryClass)).Class).get_IsRemapOverride() != 0) {
                    remap = (*(*(this as *mut InfantryClass)).Class).OverrideRemap;
                }
            }
            if ((unsafe {
                CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).IronCurtainCountDown)
            }) > (0_u32))
            {
                remap = (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingRed_79));
            }
            'switch: {
                match { (visual as i32) } {
                    __v if __v == (VisualType_VISUAL_NORMAL as i32) => {
                        (unsafe {
                            CC_Draw_Shape_194(
                                this,
                                shape_name,
                                shapefile,
                                shapenum,
                                x,
                                y,
                                window,
                                ((((2) | (4)) | (1)) | (16)),
                                remap,
                                shadow,
                                rotation,
                                scale,
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == (VisualType_VISUAL_INDISTINCT as i32)
                        || __v == (VisualType_VISUAL_DARKEN as i32) =>
                    {
                        (unsafe {
                            CC_Draw_Shape_195(
                                this,
                                shape_name,
                                shapefile,
                                shapenum,
                                x,
                                y,
                                window,
                                (((1) | (2)) | (4)),
                                remap,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86))
                                    .FadingShade,
                                rotation,
                                scale,
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == (VisualType_VISUAL_SHADOWY as i32)
                        || __v == (VisualType_VISUAL_RIPPLE as i32) =>
                    {
                        (unsafe {
                            CC_Draw_Shape_195(
                                this,
                                shape_name,
                                shapefile,
                                shapenum,
                                x,
                                y,
                                window,
                                ((((8) | (1)) | (2)) | (4)),
                                std::ptr::null(),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86))
                                    .FadingShade,
                                rotation,
                                scale,
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == (VisualType_VISUAL_HIDDEN as i32) => {
                        if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32)) {
                            (unsafe {
                                CC_Draw_Shape_195(
                                    this,
                                    shape_name,
                                    shapefile,
                                    shapenum,
                                    x,
                                    y,
                                    window,
                                    ((((8) | (1)) | (2)) | (4)),
                                    std::ptr::null(),
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86))
                                        .FadingShade,
                                    rotation,
                                    scale,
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
pub unsafe fn Remap_Table(this: *const Self) -> *const c_void {
        assert!(((*this).get_IsActive() != 0));
        if ((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).get_IsRemappable() != 0) {
            return (unsafe {
                let _blushing: bool = ((*this).get_IsBlushing() != 0);
                let _remap: RemapType = (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).Remap;
                HouseClass::Remap_Table_13(
                    &raw const (*(unsafe {
                        CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                    })
                    .cast_const()),
                    _blushing,
                    _remap,
                )
            });
        }
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_81))
            [(PlayerColorType_PCOLOR_GOLD) as usize]
            .RemapTable);
    }
pub unsafe fn Detach(this: *mut Self, mut target: u16, mut all: bool) {
        assert!(((*this).get_IsActive() != 0));
        (unsafe { RadioClass::Detach(this as *mut RadioClass, target, all) });
        if (((*this).SuspendedMission as i32) != (MissionType_MISSION_NONE as i32))
            && (((*this).SuspendedTarCom as i32) == (target as i32))
        {
            (*this).SuspendedMission = MissionType_MISSION_NONE;
            (*this).SuspendedTarCom = (0_u16);
        }
        if (((*this).TarCom as i32) == (target as i32)) {
            (unsafe { TechnoClass::Assign_Target(this as *mut TechnoClass, (0_u16)) });
            (unsafe { TechnoClass::Restore_Mission(this as *mut TechnoClass) });
        }
        if ((all) && (unsafe { RadioClass::In_Radio_Contact(this as *mut RadioClass) }))
            && (((unsafe {
                ObjectClass::As_Target(
                    &raw const (*(unsafe { RadioClass::Contact_With_Whom(this as *mut RadioClass) } as *const ObjectClass)),
                )
            }) as i32)
                == (target as i32))
        {
            (unsafe { RadioClass::Transmit_Message_17(this as *mut RadioClass, RadioMessageType_RADIO_OVER_OUT) });
        }
    }
pub unsafe fn Kill_Cargo(this: *mut Self, mut source: *mut TechnoClass) {
        assert!(((*this).get_IsActive() != 0));
        'loop_: while (unsafe { CargoClass::Is_Something_Attached(this as *mut CargoClass) }) {
            let mut foot: *mut FootClass = (unsafe { CargoClass::Detach_Object(this as *mut CargoClass) });
            if !((foot).is_null()) {
                (unsafe { TechnoClass::Record_The_Kill(&raw mut (*(foot as *mut TechnoClass)), source) });
                {
                    let mut __p = foot;
                    if !__p.is_null() {

                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
        }
    }
pub unsafe fn Crew_Type(this: *const Self) -> InfantryType {
        assert!(((*this).get_IsActive() != 0));
        if !((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).get_IsCrew() != 0) {
            return (InfantryType_INFANTRY_NONE);
        }
        let mut infantry: InfantryType = InfantryType_INFANTRY_E1;
        if (((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).ActLike
            as i32)
            == (HousesType_HOUSE_NEUTRAL as i32))
        {
            infantry =
                (unsafe { Random_Pick_154(InfantryType_INFANTRY_C1, InfantryType_INFANTRY_C9) });
        } else {
            if (((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).PrimaryWeapon).is_null())
                && (unsafe { Percent_Chance_168(15) })
            {
                if (unsafe { Percent_Chance_168(50) }) {
                    infantry = InfantryType_INFANTRY_C1;
                } else {
                    infantry = InfantryType_INFANTRY_C7;
                }
            }
        }
        return (infantry);
    }
pub unsafe fn Value(this: *const Self) -> i32 {
        assert!(((*this).get_IsActive() != 0));
        let mut value: i32 = 0;
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).Diff[((*(unsafe {
            CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
        }))
        .Difficulty)
            as usize].get_IsContentScan()
            != 0)
            || (((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).IQ)
                >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).IQContentScan))
        {
            if (unsafe { CargoClass::Is_Something_Attached(this as *mut CargoClass) }) {
                let mut object: *mut FootClass = (unsafe { CargoClass::Attached_Object(this as *mut CargoClass) });
                'loop_: while !((object).is_null()) {
                    value += (unsafe { TechnoClass::Value(&raw const (*(object as *const TechnoClass))) });
                    object = ((*object).Next as *mut FootClass);
                }
            }
        }
        return (((unsafe { TechnoClass::Risk(this as *mut TechnoClass) })
            + ((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).Reward))
            + (value));
    }
pub unsafe fn Threat_Range(this: *const Self, mut control: i32) -> i32 {
        assert!(((*this).get_IsActive() != 0));
        if ((control) == (-1_i32)) {
            return (-1_i32);
        }
        if ((control) == (0)) {
            if (((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).ThreatRange as i32) != (0)) {
                return (((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).ThreatRange) as i32);
            }
            return (0);
        }
        let mut range: i32 =
            ((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).ThreatRange as i32);
        if ((range) == (0)) {
            range = (if ((unsafe { TechnoClass::Weapon_Range(this as *mut TechnoClass, 0) })
                > (unsafe { TechnoClass::Weapon_Range(this as *mut TechnoClass, 1) }))
            {
                (unsafe { TechnoClass::Weapon_Range(this as *mut TechnoClass, 0) })
            } else {
                (unsafe { TechnoClass::Weapon_Range(this as *mut TechnoClass, 1) })
            });
        }
        range *= 2;
        range = (unsafe { Bound_161(range, 0, 2560) });
        return (range);
    }
pub unsafe fn Is_In_Same_Zone(this: *const Self, mut cell: i16) -> bool {
        let mut zone: MZoneType = (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).MZone;
        return (((*(unsafe {
            MapClass::operator_index_2(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                cell,
            )
        }))
        .Zones[(zone) as usize] as i32)
            == ((*(unsafe {
                MapClass::operator_index_5(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                    (unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) }),
                )
            }))
            .Zones[(zone) as usize] as i32));
    }
pub unsafe fn Base_Is_Attacked(this: *mut Self, mut enemy: *const TechnoClass) {
        assert!(((*this).get_IsActive() != 0));
        let mut defender: [*mut FootClass; 6] = [std::ptr::null_mut(); 6];
        {
            let mut __tmp_37 = { (defender.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_37 as *mut u8;
            for offset in 0..::std::mem::size_of::<[*mut FootClass; 6]>() {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_37
        };
        let mut value: [i32; 6] = [0_i32; 6];
        {
            let mut __tmp_38 = { (value.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_38 as *mut u8;
            for offset in 0..::std::mem::size_of::<[i32; 6]>() {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_38
        };
        let mut count: i32 = 0;
        let mut weakest: i32 = 0;
        let mut desired: i32 = ((unsafe { TechnoClass::Risk(&raw const (*(enemy as *const TechnoClass))) })
            * ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) }))
                .Control
                .TechLevel));
        let mut risktotal: i32 = 0;
        let mut zone: i32 = ((*(unsafe {
            MapClass::operator_index_5(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                (unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) }),
            )
        }))
        .Zones[((*(unsafe { TechnoClass::Techno_Type_Class((this).cast_const()) })).MZone) as usize]
            as i32);
        if (((enemy).is_null())
            || (unsafe {
                HouseClass::Is_Ally_5(
                    &raw const (*(unsafe {
                        CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                    })
                    .cast_const()),
                    (enemy as *const ObjectClass),
                )
            }))
            || ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsHuman()
                != 0)
        {
            return;
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_92)).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
            && (!(((*(unsafe { TechnoClass::Techno_Type_Class((this).cast_const()) }))
                .PrimaryWeapon)
                .is_null()))
        {
            return;
        }
        if (((unsafe { AbstractClass::What_Am_I(&raw const (*(enemy as *const AbstractClass))) }) as i32)
            != (RTTIType_RTTI_INFANTRY as i32))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*(enemy as *const AbstractClass))) }) as i32)
                != (RTTIType_RTTI_UNIT as i32))
        {
            return;
        }
        if ((*(unsafe { TechnoClass::Techno_Type_Class((this).cast_const()) })).get_IsInsignificant()
            != 0)
        {
            return;
        }
        if (unsafe { ObjectClass::Is_Foot(&raw const (*(enemy as *const ObjectClass))) })
            && ((unsafe {
                TCountDownTimerClass::to_i32(
                    &raw const (*(enemy as *mut FootClass)).BaseAttackTimer,
                )
            }) != (0))
        {
            return;
        }
        (unsafe {
            TeamClass::Suspend_Teams(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).SuspendPriority,
                (unsafe { CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*this).House) }),
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_InfantryClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_98)),
                    )
                }))
                && ((desired) > (0))
            {
                'for_body: {
                    let mut infantry: *mut InfantryClass = (*(unsafe {
                        DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_98)),
                            index,
                        )
                    }));
                    if (!((infantry).is_null()))
                        && (((unsafe { (*infantry).Owner() }) as i32)
                            == ((unsafe { (*(this).cast_const()).Owner() }) as i32))
                    {
                        if (!(unsafe { TechnoClass::Is_Weapon_Equipped(&raw const (*(infantry as *const TechnoClass))) }))
                            || ((!((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MissionControl_72,
                            ))[((*infantry).Mission) as usize]
                                .IsRecruitable))
                                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_92))
                                    .Type as i32)
                                    == (GameEnum_GAME_NORMAL as i32)))
                        {
                            break 'for_body;
                        }
                        if (((*(*(*(*infantry).Class).PrimaryWeapon).WarheadPtr).Modifier
                            [((*(unsafe { TechnoClass::Techno_Type_Class(&raw const (*(enemy as *const TechnoClass))) }))
                                .Armor) as usize])
                            == (0))
                        {
                            break 'for_body;
                        }
                        if (((*(unsafe {
                            MapClass::operator_index_5(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                                (unsafe { ObjectClass::Center_Coord(&raw const (*(infantry as *const ObjectClass))) }),
                            )
                        }))
                        .Zones[((*(*infantry).Class).MZone) as usize]
                            as i32)
                            != ((*(unsafe {
                                MapClass::operator_index_5(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_86,
                                    )),
                                    (unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) }),
                                )
                            }))
                            .Zones[((*(*infantry).Class).MZone) as usize]
                                as i32))
                        {
                            break 'for_body;
                        }
                        let mut threat: i32 = (unsafe {
                            FootClass::Rescue_Mission(
                                &raw mut (*(infantry as *mut FootClass)),
                                (unsafe { ObjectClass::As_Target(&raw const (*(enemy as *const ObjectClass))) }),
                            )
                        });
                        if !(threat != 0) {
                            break 'for_body;
                        }
                        if (((*this).ArchiveTarget as i32)
                            == ((unsafe { ObjectClass::As_Target(this as *mut ObjectClass) }) as i32))
                        {
                            threat *= 100;
                        }
                        if ((threat) < (0)) {
                            desired += threat;
                            break 'for_body;
                        }
                        if ((count as usize)
                            < ((::std::mem::size_of::<[*mut FootClass; 6]>() as usize)
                                .wrapping_div((::std::mem::size_of::<*mut FootClass>() as usize))))
                        {
                            defender[(count) as usize] = (infantry as *mut FootClass);
                            value[(count) as usize] = threat;
                            count.postfix_inc();
                            break 'for_body;
                        }
                        if ((threat) > (weakest)) {
                            let mut newweakest: i32 = threat;
                            {
                                let mut lp: i32 = 0;
                                'loop__7: while ((lp) < (count)) {
                                    'for_body_6: {
                                        if ((value[(lp) as usize]) == (weakest)) {
                                            value[(lp) as usize] = threat;
                                            defender[(lp) as usize] = (infantry as *mut FootClass);
                                            break 'for_body_6;
                                        }
                                        if ((value[(lp) as usize]) < (newweakest)) {
                                            newweakest = value[(lp) as usize];
                                        }
                                    }
                                    lp.postfix_inc();
                                }
                            }
                            weakest = newweakest;
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_UnitClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_97)),
                    )
                }))
                && ((desired) > (0))
            {
                'for_body: {
                    let mut unit: *mut UnitClass = (*(unsafe {
                        DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_97)),
                            index,
                        )
                    }));
                    if (!((unit).is_null()))
                        && (((unsafe { (*unit).Owner() }) as i32)
                            == ((unsafe { (*(this).cast_const()).Owner() }) as i32))
                    {
                        if (!(unsafe { TechnoClass::Is_Weapon_Equipped(&raw const (*(unit as *const TechnoClass))) }))
                            || ((!((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MissionControl_72,
                            ))[((*unit).Mission) as usize]
                                .IsRecruitable))
                                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_92))
                                    .Type as i32)
                                    == (GameEnum_GAME_NORMAL as i32)))
                        {
                            break 'for_body;
                        }
                        if (((*(*(*(*unit).Class).PrimaryWeapon).WarheadPtr).Modifier[((*(unsafe {
                            TechnoClass::Techno_Type_Class(&raw const (*(enemy as *const TechnoClass)))
                        }))
                        .Armor)
                            as usize])
                            == (0))
                        {
                            break 'for_body;
                        }
                        if (((*(unsafe {
                            MapClass::operator_index_5(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                                (unsafe { ObjectClass::Center_Coord(&raw const (*(unit as *const ObjectClass))) }),
                            )
                        }))
                        .Zones[((*(*unit).Class).MZone) as usize]
                            as i32)
                            != ((*(unsafe {
                                MapClass::operator_index_5(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_86,
                                    )),
                                    (unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) }),
                                )
                            }))
                            .Zones[((*(*unit).Class).MZone) as usize]
                                as i32))
                        {
                            break 'for_body;
                        }
                        let mut threat: i32 = (unsafe {
                            FootClass::Rescue_Mission(
                                &raw mut (*(unit as *mut FootClass)),
                                (unsafe { ObjectClass::As_Target(&raw const (*(enemy as *const ObjectClass))) }),
                            )
                        });
                        if !(threat != 0) {
                            break 'for_body;
                        }
                        if ((threat) > (0))
                            && (((*this).ArchiveTarget as i32)
                                == ((unsafe { ObjectClass::As_Target(this as *mut ObjectClass) }) as i32))
                        {
                            threat *= 10;
                        }
                        if ((threat) < (0)) {
                            desired += threat;
                            break 'for_body;
                        }
                        if ((count as usize)
                            < ((::std::mem::size_of::<[*mut FootClass; 6]>() as usize)
                                .wrapping_div((::std::mem::size_of::<*mut FootClass>() as usize))))
                        {
                            defender[(count) as usize] = (unit as *mut FootClass);
                            value[(count) as usize] = threat;
                            count.postfix_inc();
                            break 'for_body;
                        }
                        if ((threat) > (weakest)) {
                            let mut newweakest: i32 = threat;
                            {
                                let mut lp: i32 = 0;
                                'loop__8: while ((lp) < (count)) {
                                    'for_body_7: {
                                        if ((value[(lp) as usize]) == (weakest)) {
                                            value[(lp) as usize] = threat;
                                            defender[(lp) as usize] = (unit as *mut FootClass);
                                            break 'for_body_7;
                                        }
                                        if ((value[(lp) as usize]) < (newweakest)) {
                                            newweakest = value[(lp) as usize];
                                        }
                                    }
                                    lp.postfix_inc();
                                }
                            }
                            weakest = newweakest;
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        if ((desired) > (0)) {
            {
                let mut lp: i32 = 0;
                'loop_: while ((lp) < ((count) - (1))) {
                    'for_body: {
                        {
                            let mut lp2: i32 = ((lp) + (1));
                            'loop__9: while ((lp2) < (count)) {
                                'for_body_8: {
                                    if ((value[(lp) as usize]) < (value[(lp2) as usize])) {
                                        value[(lp) as usize] ^= value[(lp2) as usize];
                                        value[(lp2) as usize] ^= value[(lp) as usize];
                                        value[(lp) as usize] ^= value[(lp2) as usize];
                                        let mut temp: *mut FootClass = std::ptr::null_mut();
                                        temp = defender[(lp) as usize];
                                        defender[(lp) as usize] = defender[(lp2) as usize];
                                        defender[(lp2) as usize] = temp;
                                    }
                                }
                                lp2.postfix_inc();
                            }
                        }
                    }
                    lp.postfix_inc();
                }
            }
            {
                let mut lp: i32 = 0;
                'loop_: while ((lp) < (count)) {
                    'for_body: {
                        if (unsafe { Percent_Chance_168(50) }) {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    &raw mut (*(defender[(lp) as usize] as *mut MissionClass)),
                                    MissionType_MISSION_RESCUE,
                                )
                            });
                        } else {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    &raw mut (*(defender[(lp) as usize] as *mut MissionClass)),
                                    MissionType_MISSION_GUARD_AREA,
                                )
                            });
                            (*defender[(lp) as usize]).ArchiveTarget =
                                (unsafe { ObjectClass::As_Target(this as *mut ObjectClass) });
                        }
                        (unsafe {
                            TechnoClass::Assign_Target(
                                &raw mut (*(defender[(lp) as usize] as *mut TechnoClass)),
                                (unsafe { ObjectClass::As_Target(&raw const (*(enemy as *const ObjectClass))) }),
                            )
                        });
                        risktotal +=
                            (unsafe { TechnoClass::Risk(&raw const (*(defender[(lp) as usize] as *const TechnoClass))) });
                        if ((risktotal) > (desired)) {
                            break 'loop_;
                        }
                    }
                    lp.postfix_inc();
                }
            }
        }
        if ((risktotal) > (desired)) && (unsafe { ObjectClass::Is_Foot(&raw const (*(enemy as *const ObjectClass))) }) {
            (unsafe {
                let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
                TCountDownTimerClass::construct(
                    &raw mut _arg0,
                    (((15) * (60))
                        * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91))
                            .BaseDefenseDelay)),
                );
                (*(enemy as *mut FootClass)).BaseAttackTimer = _arg0;
            });
        }
    }
pub unsafe fn Is_Allowed_To_Retaliate(
        this: *const Self,
        mut source: *const TechnoClass,
    ) -> bool {
        if (source).is_null() {
            return (false);
        }
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_72))
            [((*this).Mission) as usize]
            .IsRetaliate)
        {
            return (false);
        }
        if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) == (RTTIType_RTTI_AIRCRAFT as i32))
            && ((*(*(this as *mut AircraftClass)).Class).get_IsFixedWing() != 0)
        {
            return (false);
        }
        if (unsafe {
            HouseClass::Is_Ally_5(
                &raw const (*(unsafe {
                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                })
                .cast_const()),
                (source as *const ObjectClass),
            )
        }) {
            return (false);
        }
        if ((unsafe { TechnoClass::Combat_Damage(this as *mut TechnoClass, -1_i32) }) <= (0))
            || (!(unsafe { TechnoClass::Is_Weapon_Equipped(this as *mut TechnoClass) }))
        {
            return (false);
        }
        let mut ttype: *const TechnoTypeClass =
            (unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) }).cast_const();
        if (!(((*(*ttype).PrimaryWeapon).WarheadPtr).is_null()))
            && (((*(*(*ttype).PrimaryWeapon).WarheadPtr).Modifier[((*(unsafe {
                TechnoClass::Techno_Type_Class(&raw const (*(source as *const TechnoClass)))
            }))
            .Armor) as usize])
                == (0))
        {
            return (false);
        }
        if (((unsafe { AbstractClass::What_Am_I(&raw const (*(source as *const AbstractClass))) }) as i32)
            == (RTTIType_RTTI_INFANTRY as i32))
            && ((*(*(source as *mut InfantryClass)).Class).get_IsDog() != 0)
        {
            return (false);
        }
        if (((unsafe { AbstractClass::What_Am_I(&raw const (*(source as *const AbstractClass))) }) as i32)
            == (RTTIType_RTTI_AIRCRAFT as i32))
            && (!((*(*(*ttype).PrimaryWeapon).Bullet).get_IsAntiAircraft() != 0))
        {
            return (false);
        }
        if (((((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsHuman()
            != 0)
            || ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_92)).Type as i32)
                == (GameEnum_GAME_NORMAL as i32))
                && ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsPlayerControl()
                    != 0)))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*(source as *const AbstractClass))) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32)))
            && (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                == (RTTIType_RTTI_INFANTRY as i32)))
            && ((*(ttype as *const InfantryTypeClass)).get_IsBomber() != 0)
        {
            return (false);
        }
        if (((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsHuman()
            != 0)
            && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).IsSmartDefense)))
            && (((((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                != (RTTIType_RTTI_INFANTRY as i32))
                || (((unsafe {
                    InfantryClass::to_InfantryType(&raw const (*(this as *mut InfantryClass)))
                }) as i32)
                    != (InfantryType_INFANTRY_TANYA as i32)))
                || (((unsafe { AbstractClass::What_Am_I(&raw const (*(source as *const AbstractClass))) }) as i32)
                    != (RTTIType_RTTI_INFANTRY as i32)))
        {
            return (false);
        }
        if ((unsafe { ObjectClass::Is_Foot(this as *mut ObjectClass) })
            && (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const (*(this as *mut FootClass)).Team) }))
            && ((*(*(unsafe {
                CCPtr_TeamClass_::operator_arrow(&raw const (*(this as *mut FootClass)).Team)
            }))
            .Class).get_IsSuicide()
                != 0)
        {
            return (false);
        }
        if (!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsHuman()
            != 0))
            && (unsafe { Percent_Chance_168(50) })
        {
            let mut source_val: fixed = {
                let mut __v: fixed = std::mem::zeroed();
                fixed::construct_1(&raw mut __v, 0);
                __v
            };
            let mut primary: i32 = (unsafe {
                TechnoClass::What_Weapon_Should_I_Use(this as *mut TechnoClass,
                    (unsafe { ObjectClass::As_Target(&raw const (*(source as *const ObjectClass))) }),
                )
            });
            let mut weapon: *const WeaponTypeClass = if ((primary) == (0)) {
                (*(unsafe { TechnoClass::Techno_Type_Class(&raw const (*(source as *const TechnoClass))) })).PrimaryWeapon
            } else {
                (*(unsafe { TechnoClass::Techno_Type_Class(&raw const (*(source as *const TechnoClass))) })).SecondaryWeapon
            };
            if ((!((weapon).is_null())) && (!(((*weapon).WarheadPtr).is_null())))
                && (unsafe { TechnoClass::In_Range_57(this as *mut TechnoClass, (source as *const ObjectClass), primary, true) })
            {
                (unsafe {
                    let mut _arg0: fixed = std::mem::zeroed();
                    fixed::construct_1(
                        &raw mut _arg0,
                        (*(*weapon).WarheadPtr).Modifier
                            [((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).Armor) as usize],
                    );
                    source_val = _arg0;
                });
            }
            let mut current_val: fixed = {
                let mut __v: fixed = std::mem::zeroed();
                fixed::construct_1(&raw mut __v, 0);
                __v
            };
            let mut tech: *const TechnoClass =
                (unsafe { As_Techno_165((*this).TarCom) }).cast_const();
            if !((tech).is_null()) {
                primary = (unsafe {
                    TechnoClass::What_Weapon_Should_I_Use(this as *mut TechnoClass,
                        (unsafe { ObjectClass::As_Target(&raw const (*(tech as *const ObjectClass))) }),
                    )
                });
                weapon = if ((primary) == (0)) {
                    (*(unsafe { TechnoClass::Techno_Type_Class(&raw const (*(source as *const TechnoClass))) }))
                        .PrimaryWeapon
                } else {
                    (*(unsafe { TechnoClass::Techno_Type_Class(&raw const (*(source as *const TechnoClass))) }))
                        .SecondaryWeapon
                };
                if ((!((weapon).is_null())) && (!(((*weapon).WarheadPtr).is_null())))
                    && (unsafe { TechnoClass::In_Range_57(this as *mut TechnoClass, (tech as *const ObjectClass), primary, true) })
                {
                    (unsafe {
                        let mut _arg0: fixed = std::mem::zeroed();
                        fixed::construct_1(
                            &raw mut _arg0,
                            (*(*weapon).WarheadPtr).Modifier[((*(unsafe {
                                TechnoClass::Techno_Type_Class(this as *mut TechnoClass)
                            }))
                            .Armor)
                                as usize],
                        );
                        current_val = _arg0;
                    });
                }
            }
            if (unsafe {
                ((*(&raw const source_val))) <= ((current_val))
            }) {
                return (false);
            }
        }
        return (true);
    }
pub unsafe fn Get_Ownable(this: *const Self) -> i32 {
        assert!(((*this).get_IsActive() != 0));
        return (unsafe {
            TechnoTypeClass::Get_Ownable(&raw const (*(unsafe { ObjectClass::Class_Of(this as *mut ObjectClass) } as *const TechnoTypeClass)))
        });
    }
pub unsafe fn Risk(this: *const Self) -> i32 {
        assert!(((*this).get_IsActive() != 0));
        return ((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).Risk);
    }
pub unsafe fn Tiberium_Load(this: *const Self, __return: *mut fixed) {
        assert!(((*this).get_IsActive() != 0));
        __return.write({
            let mut __v: fixed = std::mem::zeroed();
            fixed::construct_1(&raw mut __v, (0));
            __v
        });
        return;
    }
pub unsafe fn Desired_Load_Dir(
        this: *const Self,
        mut _a0: *mut ObjectClass,
        moveto: *mut i16,
    ) -> DirType {
        assert!(((*this).get_IsActive() != 0));
        (*moveto) = 0_i16;
        return (DirType_DIR_N);
    }
pub unsafe fn Pip_Count(this: *const Self) -> i32 {
        assert!(((*this).get_IsActive() != 0));
        return (0);
    }
pub unsafe fn Fire_Direction(this: *const Self) -> DirType {
        assert!(((*this).get_IsActive() != 0));
        return (unsafe { TechnoClass::Turret_Facing(this as *mut TechnoClass) });
    }
pub unsafe fn Response_Select(this: *mut Self) {
        assert!(((*this).get_IsActive() != 0));
    }
pub unsafe fn Response_Move(this: *mut Self) {
        assert!(((*this).get_IsActive() != 0));
    }
pub unsafe fn Response_Attack(this: *mut Self) {
        assert!(((*this).get_IsActive() != 0));
    }
pub unsafe fn Target_Something_Nearby(this: *mut Self, mut threat: ThreatType) -> bool {
        assert!(((*this).get_IsActive() != 0));
        threat = (unsafe {
            let _a: ThreatType = threat;
            operator_bitand_3(
                _a,
                (unsafe { operator_bitor_2(ThreatType_THREAT_RANGE, ThreatType_THREAT_AREA) }),
            )
        });
        if (unsafe { Target_Legal_157((*this).TarCom) }) {
            if ((unsafe {
                let _a: ThreatType = threat;
                operator_bitand_3(_a, ThreatType_THREAT_RANGE)
            }) != 0)
            {
                let mut primary: i32 = (unsafe {
                    let _target: u16 = (*this).TarCom;
                    TechnoClass::What_Weapon_Should_I_Use((this).cast_const(), _target)
                });
                if !(unsafe {
                    let _target: u16 = (*this).TarCom;
                    TechnoClass::In_Range_56((this).cast_const(), _target, primary, true)
                }) {
                    (unsafe { TechnoClass::Assign_Target(this as *mut TechnoClass, (0_u16)) });
                }
            }
        }
        if !(unsafe { Target_Legal_157((*this).TarCom) }) {
            (unsafe {
                let _target: u16 =
                    (unsafe { TechnoClass::Greatest_Threat((this).cast_const(), threat) });
                TechnoClass::Assign_Target(this as *mut TechnoClass, _target)
            });
        }
        return (unsafe { Target_Legal_157((*this).TarCom) });
    }
pub unsafe fn Exit_Object(this: *mut Self, mut _a0: *mut TechnoClass) -> i32 {
        assert!(((*this).get_IsActive() != 0));
        return (0);
    }
pub unsafe fn Is_Ready_To_Random_Animate(this: *const Self) -> bool {
        assert!(((*this).get_IsActive() != 0));
        return ((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).IdleTimer) })
            == (0_u32));
    }
pub unsafe fn Assign_Destination(this: *mut Self, mut _a0: u16) {
        assert!(((*this).get_IsActive() != 0));
    }
pub unsafe fn Enter_Idle_Mode(this: *mut Self, mut _a0: bool) {
        assert!(((*this).get_IsActive() != 0));
    }
pub unsafe fn Draw_Pips(
        this: *const Self,
        mut x: i32,
        mut y: i32,
        mut window: WindowNumberType,
    ) {
        assert!(((*this).get_IsActive() != 0));
        let mut carrying_passengers: bool = ((unsafe {
            TechnoTypeClass::Max_Passengers(
                &raw const (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) }).cast_const()),
            )
        }) > (0))
            && (((((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                != (RTTIType_RTTI_AIRCRAFT as i32))
                || (((unsafe {
                    AircraftClass::to_AircraftType(&raw const (*(this as *mut AircraftClass)))
                }) as i32)
                    != (AircraftType_AIRCRAFT_BADGER as i32)))
                || (((*this).Mission as i32) != (MissionType_MISSION_HUNT as i32)));
        if carrying_passengers {
            let mut object: *const ObjectClass = (unsafe { CargoClass::Attached_Object(this as *mut CargoClass) } as *const ObjectClass);
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe { (*(unsafe { ObjectClass::Class_Of(this as *mut ObjectClass) })).Max_Pips() }))
                {
                    'for_body: {
                        let mut pip: PipEnum = PipEnum_PIP_EMPTY;
                        if !((object).is_null()) {
                            pip = PipEnum_PIP_FULL;
                            if (((unsafe { AbstractClass::What_Am_I(&raw const (*(object as *const AbstractClass))) })
                                as i32)
                                == (RTTIType_RTTI_INFANTRY as i32))
                            {
                                pip = (*(*(object as *mut InfantryClass)).Class).Pip;
                            }
                            object = ((*object).Next).cast_const();
                        }
                        (unsafe {
                            let _object: *const TechnoClass = this;
                            let _shapefile: *const c_void =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut PipShapes_60));
                            CC_Draw_Pip_196(
                                _object,
                                _shapefile,
                                (pip as i32),
                                ((x) + ((index) * (3))),
                                y,
                                window,
                                ((2) | (4)),
                            )
                        });
                    }
                    index.postfix_inc();
                }
            }
        } else {
            let mut pips: i32 = (unsafe { TechnoClass::Pip_Count(this as *mut TechnoClass) });
            if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) == (RTTIType_RTTI_UNIT as i32))
                && (unsafe {
                    UnitClass::operator_eq(
                        &raw const (*(this as *mut UnitClass)),
                        UnitType_UNIT_HARVESTER,
                    )
                })
            {
                let mut harv: *mut UnitClass = (this as *mut UnitClass);
                let mut iron: i32 = (*harv).Gems;
                let mut nickel: i32 = (*harv).Gold;
                let mut graypips: i32 = (unsafe {
                    let _lvalue: i32 = pips;
                    let mut _rvalue: fixed = std::mem::zeroed();
                    fixed::construct_4(
                        &raw mut _rvalue,
                        iron,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).BailCount,
                    );
                    operator_mul_17(_lvalue, &mut _rvalue)
                });
                let mut greenpips: i32 = (unsafe {
                    let _lvalue: i32 = pips;
                    let mut _rvalue: fixed = std::mem::zeroed();
                    fixed::construct_4(
                        &raw mut _rvalue,
                        nickel,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).BailCount,
                    );
                    operator_mul_17(_lvalue, &mut _rvalue)
                });
                'loop_: while (((greenpips) + (graypips)) < (pips)) {
                    let mut ironnickelmax: i32 = (if ((iron) > (nickel)) {
                        (iron)
                    } else {
                        (nickel)
                    });
                    if ((iron) > (nickel)) {
                        graypips.postfix_inc();
                    } else {
                        greenpips.postfix_inc();
                    }
                }
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe { (*(unsafe { ObjectClass::Class_Of(this as *mut ObjectClass) })).Max_Pips() }))
                    {
                        'for_body: {
                            let mut shape: i32 = (PipEnum_PIP_EMPTY as i32);
                            if ((index) < (pips)) {
                                if (greenpips != 0) {
                                    shape = (PipEnum_PIP_FULL as i32);
                                    greenpips.postfix_dec();
                                } else {
                                    shape = (PipEnum_PIP_COMMANDO as i32);
                                    graypips.postfix_dec();
                                }
                            }
                            (unsafe {
                                let _object: *const TechnoClass = this;
                                let _shapefile: *const c_void =
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PipShapes_60));
                                CC_Draw_Pip_196(
                                    _object,
                                    _shapefile,
                                    shape,
                                    ((x) + ((index) * (3))),
                                    y,
                                    window,
                                    ((2) | (4)),
                                )
                            });
                        }
                        index.postfix_inc();
                    }
                }
            } else if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                == (RTTIType_RTTI_UNIT as i32))
                && (unsafe {
                    UnitClass::operator_eq(
                        &raw const (*(this as *mut UnitClass)),
                        UnitType_UNIT_CHRONOTANK,
                    )
                })
            {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index) < (5)) {
                        'for_body: {
                            let mut shape: i32 = (PipEnum_PIP_EMPTY as i32);
                            if ((index) < (pips)) {
                                match index {
                                    __v if __v == 0 || __v == 1 => {
                                        shape = (PipEnum_PIP_COMMANDO as i32);
                                        {}
                                    }
                                    __v if __v == 2 || __v == 3 => {
                                        shape = (PipEnum_PIP_ENGINEER as i32);
                                        {}
                                    }
                                    __v if __v == 4 => {
                                        shape = (PipEnum_PIP_FULL as i32);
                                    }
                                    _ => {
                                        {}
                                    }
                                }
                            }
                            (unsafe {
                                let _object: *const TechnoClass = this;
                                let _shapefile: *const c_void =
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PipShapes_60));
                                CC_Draw_Pip_196(
                                    _object,
                                    _shapefile,
                                    shape,
                                    ((x) + ((index) * (3))),
                                    y,
                                    window,
                                    ((2) | (4)),
                                )
                            });
                        }
                        index.postfix_inc();
                    }
                }
            } else {
                let mut building: bool = false;
                let mut pip: i32 = (PipEnum_PIP_FULL as i32);
                if (!((*this).get_IsOwnedByPlayer() != 0))
                    && (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                        == (RTTIType_RTTI_BUILDING as i32))
                {
                    if (unsafe {
                        BuildingClass::operator_eq(
                            &raw const (*(this as *mut BuildingClass)),
                            StructType_STRUCT_POWER,
                        )
                    }) || (unsafe {
                        BuildingClass::operator_eq(
                            &raw const (*(this as *mut BuildingClass)),
                            StructType_STRUCT_ADVANCED_POWER,
                        )
                    }) {
                        building = true;
                        if ((unsafe {
                            HouseClass::Power_Fraction(
                                &raw const (*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                                })
                                .cast_const()),
                            )
                        }) < (1))
                        {
                            pip = (PipEnum_PIP_ENGINEER as i32);
                            if (((*(unsafe {
                                CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                            }))
                            .Drain)
                                > (((*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                                }))
                                .Power)
                                    * (2)))
                            {
                                pip = (PipEnum_PIP_COMMANDO as i32);
                            }
                        }
                    }
                }
                if (!(building)) || ((window as i32) != (WindowNumberType_WINDOW_VIRTUAL as i32)) {
                    {
                        let mut index: i32 = 0;
                        'loop_: while ((index)
                            < (if building {
                                5
                            } else {
                                (unsafe { (*(unsafe { ObjectClass::Class_Of(this as *mut ObjectClass) })).Max_Pips() })
                            }))
                        {
                            'for_body: {
                                if building {
                                    (unsafe {
                                        let _object: *const TechnoClass = this;
                                        let _shapefile: *const c_void =
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut PipShapes_60,
                                            ));
                                        CC_Draw_Pip_196(
                                            _object,
                                            _shapefile,
                                            pip,
                                            x,
                                            ((y) - ((index) * (3))),
                                            window,
                                            ((2) | (4)),
                                        )
                                    });
                                } else {
                                    (unsafe {
                                        let _object: *const TechnoClass = this;
                                        let _shapefile: *const c_void =
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut PipShapes_60,
                                            ));
                                        let _shapenum: i32 = (if ((index) < (pips)) {
                                            PipEnum_PIP_FULL
                                        } else {
                                            PipEnum_PIP_EMPTY
                                        }
                                            as i32);
                                        let _x: i32 = ((x) + ((index) * (3)));
                                        CC_Draw_Pip_196(
                                            _object,
                                            _shapefile,
                                            _shapenum,
                                            _x,
                                            y,
                                            window,
                                            ((2) | (4)),
                                        )
                                    });
                                }
                            }
                            index.postfix_inc();
                        }
                    }
                }
            }
        }
        if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) == (RTTIType_RTTI_INFANTRY as i32))
            && ((unsafe { TechnoClass::Combat_Damage(this as *mut TechnoClass, -1_i32) }) < (0))
        {
            (unsafe {
                CC_Draw_Shape_197(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PipShapes_60)),
                    (PipEnum_PIP_MEDIC as i32),
                    ((x) + (8)),
                    y,
                    window,
                    ((2) | (4)),
                )
            });
        }
        if ((*this).get_IsLeader() != 0) && ((window as i32) != (WindowNumberType_WINDOW_VIRTUAL as i32))
        {
            let mut prishape: PipEnum = PipEnum_PIP_PRIMARY;
            if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32))
            {
                if (unsafe {
                    BuildingClass::operator_eq(
                        &raw const (*(this as *mut BuildingClass)),
                        StructType_STRUCT_KENNEL,
                    )
                }) {
                    prishape = PipEnum_PIP_PRI;
                }
            }
            (unsafe {
                CC_Draw_Shape_197(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PipShapes_60)),
                    (prishape as i32),
                    ((x) - (2)),
                    ((y) - (3)),
                    window,
                    4,
                )
            });
        }
        if ((unsafe { ObjectClass::Is_Foot(this as *mut ObjectClass) })
            && (((*(this as *mut FootClass)).Group as i32) != (255)))
            && (((*(this as *mut FootClass)).Group as i32) < (10))
        {
            let mut yval: i32 = -1_i32;
            let mut group: i32 = ((*(this as *mut FootClass)).Group as i32);
            if ((unsafe { (*(unsafe { ObjectClass::Class_Of(this as *mut ObjectClass) })).Max_Pips() }) != 0) {
                yval -= 4;
            }
            if ((group) == (10)) {
                group = 0;
            }
            (unsafe {
                CC_Draw_Shape_197(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PipShapes_60)),
                    ((PipEnum_PIP_NUMBERS as i32) + (group)),
                    ((x) + (2)),
                    ((y) + (yval)),
                    window,
                    ((2) | (4)),
                )
            });
            if (((*(this as *mut FootClass)).XFormOffset as u64) != (2147483648_u64)) {
                (unsafe {
                    CC_Draw_Shape_197(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PipShapes_60)),
                        (PipEnum_PIP_LETTERF as i32),
                        ((x) + (8)),
                        ((y) + (yval)),
                        window,
                        ((2) | (4)),
                    )
                });
            }
        }
        if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) == (RTTIType_RTTI_BUILDING as i32))
        {
            let mut spiedby: i32 = (((unsafe { TechnoClass::Spied_By(this as *mut TechnoClass) })
                & (((1)
                    << (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88))).Class)
                        .House) as i32)) as u32)) as i32);
            if ((*(*(this as *mut BuildingClass)).Class).get_IsFake() != 0) {
                if (spiedby != 0) || ((*this).get_IsOwnedByPlayer() != 0) {
                    (unsafe {
                        CC_Draw_Shape_197(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut PipShapes_60)),
                            (PipEnum_PIP_DECOY as i32),
                            x,
                            ((y) - (16)),
                            window,
                            4,
                        )
                    });
                }
            }
            if (spiedby != 0) {
                if ((*(*(this as *mut BuildingClass)).Class).Capacity != 0) {
                    let mut money: i32 = (unsafe {
                        HouseClass::Available_Money(
                            &raw const (*(unsafe {
                                CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                            })
                            .cast_const()),
                        )
                    });
                    let mut digits: i32 = 0_i32;
                    let mut factor: i32 = 10;
                    digits = 1;
                    'loop_: while ((digits) < (9)) {
                        'for_body: {
                            if ((money) < (factor)) {
                                break 'loop_;
                            }
                            factor *= 10;
                        }
                        digits.postfix_inc();
                    }
                    let mut startx: i32 = (((x) + ((6) * (digits))) - (3));
                    'loop_: while (money != 0) {
                        let mut xdigit: i32 = ((money) % (10));
                        money /= 10;
                        (unsafe {
                            CC_Draw_Shape_197(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut PipShapes_60)),
                                ((PipEnum_PIP_NUMBERS as i32) + (xdigit)),
                                startx,
                                ((y) - (6)),
                                window,
                                ((2) | (4)),
                            )
                        });
                        startx -= 6;
                    }
                }
            }
        }
    }
pub unsafe fn Find_Docking_Bay(
        this: *const Self,
        mut b: StructType,
        mut friendly: bool,
    ) -> *mut BuildingClass {
        assert!(((*this).get_IsActive() != 0));
        let mut best: *mut BuildingClass = std::ptr::null_mut();
        if ((unsafe {
            HouseClass::Get_Quantity(
                &raw const (*(unsafe {
                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                })
                .cast_const()),
                b,
            )
        }) != (0))
        {
            let mut bestval: i32 = -1_i32;
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_96,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut building: *mut BuildingClass = (*(unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_96,
                                )),
                                index,
                            )
                        }));
                        if (((((!((building).is_null()))
                            && (if friendly {
                                (unsafe {
                                    HouseClass::Is_Ally_5(
                                        &raw const (*(unsafe {
                                            CCPtr_HouseClass_::operator_arrow(
                                                &raw const (*building).House,
                                            )
                                        })
                                        .cast_const()),
                                        (this as *const ObjectClass),
                                    )
                                })
                            } else {
                                (unsafe {
                                    let mut _rvalue: *const CCPtr_HouseClass_ = &(*this).House;
                                    ((*building).House.Ptr) == ((*_rvalue).Ptr)
                                })
                            }))
                            && (!((*building).get_IsInLimbo() != 0)))
                            && (unsafe { BuildingClass::operator_eq(&raw const (*building), b) }))
                            && ((((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                                == (RTTIType_RTTI_AIRCRAFT as i32))
                                || (((*(unsafe {
                                    MapClass::operator_index_5(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_86,
                                        )),
                                        (unsafe {
                                            ObjectClass::Center_Coord(&raw const (*(building as *const ObjectClass)))
                                        }),
                                    )
                                }))
                                .Zones[((*(unsafe {
                                    TechnoClass::Techno_Type_Class(this as *mut TechnoClass)
                                }))
                                .MZone) as usize] as i32)
                                    == ((*(unsafe {
                                        MapClass::operator_index_5(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_86,
                                            )),
                                            (unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) }),
                                        )
                                    }))
                                    .Zones[((*(unsafe {
                                        TechnoClass::Techno_Type_Class(this as *mut TechnoClass)
                                    }))
                                    .MZone) as usize]
                                        as i32))))
                            && (((unsafe {
                                RadioClass::Transmit_Message_16(
                                    &raw mut (*(this as *mut RadioClass)),
                                    RadioMessageType_RADIO_CAN_LOAD,
                                    (building as *mut RadioClass),
                                )
                            }) as i32)
                                == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            if (((bestval) == (-1_i32))
                                || ((unsafe { ObjectClass::Distance_22(this as *mut ObjectClass, (building as *const TechnoClass)) })
                                    < (bestval)))
                                || ((*building).get_IsLeader() != 0)
                            {
                                best = building;
                                bestval = (unsafe { ObjectClass::Distance_22(this as *mut ObjectClass, (building as *const TechnoClass)) });
                            }
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        return (best);
    }
pub unsafe fn Find_Exit_Cell(this: *const Self, mut _a0: *const TechnoClass) -> i16 {
        assert!(((*this).get_IsActive() != 0));
        return (unsafe { Coord_Cell_67((unsafe { ObjectClass::Docking_Coord(this as *mut ObjectClass) })) });
    }
pub unsafe fn Refund_Amount(this: *const Self) -> i32 {
        assert!(((*this).get_IsActive() != 0));
        let mut cost: i32 = (unsafe {
            let _lvalue: i32 = (unsafe {
                TechnoTypeClass::Raw_Cost(
                    &raw const (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) }).cast_const()),
                )
            });
            let mut _rvalue: *const fixed =
                &(*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) }))
                    .CostBias;
            operator_mul_17(_lvalue, _rvalue)
        });
        if ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const (*this).House) })).get_IsHuman()
            != 0)
        {
            cost = ((cost)
                * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_91)).RefundPercent));
        }
        return (cost);
    }
pub unsafe fn Anti_Air(this: *const Self) -> i32 {
        assert!(((*this).get_IsActive() != 0));
        if (unsafe { TechnoClass::Is_Weapon_Equipped(this as *mut TechnoClass) }) {
            let mut weapon: *const WeaponTypeClass =
                (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).PrimaryWeapon;
            let mut bullet: *const BulletTypeClass = (*weapon).Bullet;
            let mut warhead: *const WarheadTypeClass = (*weapon).WarheadPtr;
            if ((*bullet).get_IsAntiAircraft() != 0) {
                let mut value: i32 = (((((*weapon).Attack)
                    * ((*warhead).Modifier[(ArmorType_ARMOR_ALUMINUM) as usize]))
                    * ((*weapon).Range))
                    / ((*weapon).ROF));
                if (unsafe {
                    TechnoTypeClass::Is_Two_Shooter(
                        &raw const (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })
                            .cast_const()),
                    )
                }) {
                    value *= 2;
                }
                return ((value) / (50));
            }
        }
        return (0);
    }
pub unsafe fn Anti_Armor(this: *const Self) -> i32 {
        assert!(((*this).get_IsActive() != 0));
        if (unsafe { TechnoClass::Is_Weapon_Equipped(this as *mut TechnoClass) }) {
            if !((*(*(*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).PrimaryWeapon).Bullet).get_IsAntiGround()
                != 0)
            {
                return (0);
            }
            let mut weapon: *const WeaponTypeClass =
                (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).PrimaryWeapon;
            let mut bullet: *const BulletTypeClass = (*weapon).Bullet;
            let mut warhead: *const WarheadTypeClass = (*weapon).WarheadPtr;
            let mut mrange: i32 = (if (((*weapon).Range) < (1024)) {
                ((*weapon).Range)
            } else {
                (1024)
            });
            let mut value: i32 = ((((((*weapon).Attack)
                * ((*warhead).Modifier[(ArmorType_ARMOR_STEEL) as usize]))
                * (mrange))
                * ((*warhead).SpreadFactor))
                / ((*weapon).ROF));
            if (unsafe {
                TechnoTypeClass::Is_Two_Shooter(
                    &raw const (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) }).cast_const()),
                )
            }) {
                value *= 2;
            }
            if ((*bullet).get_IsInaccurate() != 0) {
                value /= 2;
            }
            return ((value) / (50));
        }
        return (0);
    }
pub unsafe fn Anti_Infantry(this: *const Self) -> i32 {
        assert!(((*this).get_IsActive() != 0));
        if (unsafe { TechnoClass::Is_Weapon_Equipped(this as *mut TechnoClass) }) {
            if !((*(*(*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).PrimaryWeapon).Bullet).get_IsAntiGround()
                != 0)
            {
                return (0);
            }
            let mut weapon: *const WeaponTypeClass =
                (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).PrimaryWeapon;
            let mut bullet: *const BulletTypeClass = (*weapon).Bullet;
            let mut warhead: *const WarheadTypeClass = (*weapon).WarheadPtr;
            let mut mrange: i32 = (if (((*weapon).Range) < (1024)) {
                ((*weapon).Range)
            } else {
                (1024)
            });
            let mut value: i32 = ((((((*weapon).Attack)
                * ((*warhead).Modifier[(ArmorType_ARMOR_NONE) as usize]))
                * (mrange))
                * ((*warhead).SpreadFactor))
                / ((*weapon).ROF));
            if (unsafe {
                TechnoTypeClass::Is_Two_Shooter(
                    &raw const (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) }).cast_const()),
                )
            }) {
                value *= 2;
            }
            if ((*bullet).get_IsInaccurate() != 0) {
                value /= 2;
            }
            return ((value) / (50));
        }
        return (0);
    }
pub unsafe fn Look(this: *mut Self, mut incremental: bool) {
        assert!(((*this).get_IsActive() != 0));
        assert!(!((*this).get_IsInLimbo() != 0));
        let mut sight_range: i32 =
            (*(unsafe { TechnoClass::Techno_Type_Class((this).cast_const()) })).SightRange;
        if (sight_range != 0) {
            (unsafe {
                let _cell: i16 = (unsafe { Coord_Cell_67((*this).Coord) });
                let _house: *mut HouseClass =
                    (unsafe { CCPtr_HouseClass_::to_pmutHouseClass(&raw const (*this).House) });
                MapClass::Sight_From(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_86)),
                    _cell,
                    sight_range,
                    _house,
                    incremental,
                )
            });
        }
    }
pub unsafe fn Is_Discovered_By_Player(this: *const Self, mut player: *mut HouseClass) -> bool {
        if (!(player).is_null()) && (!((*player).Class).is_null()) {
            let mut shift: i32 = ((*(*player).Class).House as i32);
            return if ((((*this).IsDiscoveredByPlayerMask) & (((1) << (shift)) as u32)) != 0) {
                true
            } else {
                false
            };
        } else {
            let mut shift: i32 =
                ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88))).Class).House
                    as i32);
            return if ((((*this).IsDiscoveredByPlayerMask) & (((1) << (shift)) as u32)) != 0) {
                true
            } else {
                false
            };
        }
        return false;
    }
pub unsafe fn Set_Discovered_By_Player(this: *mut Self, mut player: *mut HouseClass) {
        let mut shift: i32 = 0;
        if (!(player).is_null()) && (!((*player).Class).is_null()) {
            shift = ((*(*player).Class).House as i32);
        } else {
            shift = ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88))).Class)
                .House as i32);
        }
        (*this).IsDiscoveredByPlayerMask |= (((1) << (shift)) as u32);
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_92)).Type as i32)
            == (GameEnum_GAME_NORMAL as i32))
            && ((player) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88)))
        {
            (*this).set_IsDiscoveredByPlayer( (true as u32));
        }
    }
pub unsafe fn Clear_Discovered_By_Players(this: *mut Self) {
        (*this).IsDiscoveredByPlayerMask = 0_u32;
        (*this).set_IsDiscoveredByPlayer( (false as u32));
    }
pub unsafe fn Is_Owned_By_Player(this: *const Self, mut player: *mut HouseClass) -> bool {
        if (player).is_null() {
            return if (unsafe {
                let _lvalue: *mut HouseClass =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88));
                operator_eq_54(_lvalue, &(*this).House)
            }) {
                true
            } else {
                false
            };
        }
        return if (unsafe {
            let _lvalue: *mut HouseClass = player;
            operator_eq_54(_lvalue, &(*this).House)
        }) {
            true
        } else {
            false
        };
    }
pub unsafe fn Spied_By(this: *const Self) -> u32 {
        return (*this).SpiedBy;
    }
unsafe fn Owner(&self) -> HousesType {
        assert!((self.get_IsActive() != 0));
        return ((*(*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).Class)
            .House);
    }
unsafe fn Death_Announcement(&self, mut source: *const TechnoClass) {}
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]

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
    pub State: anon_57,
    pub Bits_IsToRedraw: u32,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Crew: CrewClass,
    pub Bits: u32,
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
    pub Bits_IsInitiated: u32,
    pub Speed: u8,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub Team: CCPtr_TeamClass_,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    pub PathDelay: TCountDownTimerClass,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: TCountDownTimerClass,
    pub HeadToCoord: u32,
    pub XFormOffset: i32,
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
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl FootClass {
    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits_IsInitiated >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits_IsInitiated >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits_IsInitiated >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits_IsInitiated >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits_IsInitiated >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits_IsInitiated >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits_IsInitiated >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits_IsInitiated >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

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
    pub State: anon_57,
    pub Bits_IsToRedraw: u32,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Crew: CrewClass,
    pub Bits: u32,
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
    pub Bits_IsInitiated: u32,
    pub Speed: u8,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub Team: CCPtr_TeamClass_,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    pub PathDelay: TCountDownTimerClass,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: TCountDownTimerClass,
    pub HeadToCoord: u32,
    pub XFormOffset: i32,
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
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl DriveClass {
    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits_IsInitiated >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits_IsInitiated >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits_IsInitiated >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits_IsInitiated >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits_IsInitiated >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits_IsInitiated >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits_IsInitiated >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits_IsInitiated >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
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
    pub fn get_IsReturning(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsReturning(&mut self, value: u32) {
        self.Bits_IsHarvesting = (self.Bits_IsHarvesting & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsTurretLockedDown(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretLockedDown(&mut self, value: u32) {
        self.Bits_IsHarvesting = (self.Bits_IsHarvesting & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsOnShortTrack(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOnShortTrack(&mut self, value: u32) {
        self.Bits_IsHarvesting = (self.Bits_IsHarvesting & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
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
    pub State: anon_57,
    pub Bits_IsToRedraw: u32,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Crew: CrewClass,
    pub Bits: u32,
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
    pub Bits_IsInitiated: u32,
    pub Speed: u8,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub Team: CCPtr_TeamClass_,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    pub PathDelay: TCountDownTimerClass,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: TCountDownTimerClass,
    pub HeadToCoord: u32,
    pub XFormOffset: i32,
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
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl TurretClass {
    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits_IsInitiated >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits_IsInitiated >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits_IsInitiated >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits_IsInitiated >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits_IsInitiated >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits_IsInitiated >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits_IsInitiated >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits_IsInitiated >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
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
    pub fn get_IsReturning(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsReturning(&mut self, value: u32) {
        self.Bits_IsHarvesting = (self.Bits_IsHarvesting & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsTurretLockedDown(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretLockedDown(&mut self, value: u32) {
        self.Bits_IsHarvesting = (self.Bits_IsHarvesting & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsOnShortTrack(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOnShortTrack(&mut self, value: u32) {
        self.Bits_IsHarvesting = (self.Bits_IsHarvesting & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

}

#[repr(C)]
#[derive(Default)]
pub struct TarComClass {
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
    pub Bits: u32,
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
    pub Bits_IsInitiated: u32,
    pub Speed: u8,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub Team: CCPtr_TeamClass_,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    pub PathDelay: TCountDownTimerClass,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: TCountDownTimerClass,
    pub HeadToCoord: u32,
    pub XFormOffset: i32,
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

impl TarComClass {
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

impl TarComClass {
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

impl TarComClass {
    #[inline]
    pub fn get_IsToRedraw(&self) -> u32 {
        (((self.Bits_IsToRedraw >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRedraw(&mut self, value: u32) {
        self.Bits_IsToRedraw = (self.Bits_IsToRedraw & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl TarComClass {
    #[inline]
    pub fn get_IsUseless(&self) -> u32 {
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl TarComClass {
    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits_IsInitiated >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits_IsInitiated >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits_IsInitiated >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits_IsInitiated >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits_IsInitiated >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits_IsInitiated >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits_IsInitiated >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits_IsInitiated >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

}

impl TarComClass {
    #[inline]
    pub fn get_IsHarvesting(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHarvesting(&mut self, value: u32) {
        self.Bits_IsHarvesting = (self.Bits_IsHarvesting & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsReturning(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsReturning(&mut self, value: u32) {
        self.Bits_IsHarvesting = (self.Bits_IsHarvesting & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsTurretLockedDown(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretLockedDown(&mut self, value: u32) {
        self.Bits_IsHarvesting = (self.Bits_IsHarvesting & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsOnShortTrack(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOnShortTrack(&mut self, value: u32) {
        self.Bits_IsHarvesting = (self.Bits_IsHarvesting & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

}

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
    pub State: anon_57,
    pub Bits_IsToRedraw: u32,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Crew: CrewClass,
    pub Bits: u32,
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
    pub Bits_IsInitiated: u32,
    pub Speed: u8,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub Team: CCPtr_TeamClass_,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    pub PathDelay: TCountDownTimerClass,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: TCountDownTimerClass,
    pub HeadToCoord: u32,
    pub XFormOffset: i32,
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
    pub Class_UnitClass: *const UnitTypeClass,
    pub Flagged: HousesType,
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
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl UnitClass {
    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits_IsInitiated >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits_IsInitiated >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits_IsInitiated >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits_IsInitiated >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits_IsInitiated >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits_IsInitiated >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits_IsInitiated >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits_IsInitiated >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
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
    pub fn get_IsReturning(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsReturning(&mut self, value: u32) {
        self.Bits_IsHarvesting = (self.Bits_IsHarvesting & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsTurretLockedDown(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretLockedDown(&mut self, value: u32) {
        self.Bits_IsHarvesting = (self.Bits_IsHarvesting & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsOnShortTrack(&self) -> u32 {
        (((self.Bits_IsHarvesting >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOnShortTrack(&mut self, value: u32) {
        self.Bits_IsHarvesting = (self.Bits_IsHarvesting & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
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
    pub State: anon_57,
    pub Bits_IsToRedraw: u32,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Crew: CrewClass,
    pub Bits: u32,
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
    pub Bits_IsInitiated: u32,
    pub Speed: u8,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub Team: CCPtr_TeamClass_,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    pub PathDelay: TCountDownTimerClass,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: TCountDownTimerClass,
    pub HeadToCoord: u32,
    pub XFormOffset: i32,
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
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl InfantryClass {
    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits_IsInitiated >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits_IsInitiated >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits_IsInitiated >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits_IsInitiated >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits_IsInitiated >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits_IsInitiated >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits_IsInitiated >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits_IsInitiated >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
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
    pub State: anon_57,
    pub Bits_IsToRedraw: u32,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Crew: CrewClass,
    pub Bits: u32,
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
    pub Bits_IsInitiated: u32,
    pub Speed: u8,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub Team: CCPtr_TeamClass_,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    pub PathDelay: TCountDownTimerClass,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: TCountDownTimerClass,
    pub HeadToCoord: u32,
    pub XFormOffset: i32,
    pub SaveLoadPadding_FootClass: [u8; 16],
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
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl AircraftClass {
    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits_IsInitiated >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits_IsInitiated >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits_IsInitiated >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits_IsInitiated >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits_IsInitiated >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits_IsInitiated >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits_IsInitiated >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits_IsInitiated >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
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
    pub State: anon_57,
    pub Bits_IsToRedraw: u32,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Crew: CrewClass,
    pub Bits: u32,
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
    pub Bits_IsInitiated: u32,
    pub Speed: u8,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub Team: CCPtr_TeamClass_,
    pub Group: u8,
    pub Member: *mut FootClass,
    pub Path: [FacingType; 9],
    pub PathDelay: TCountDownTimerClass,
    pub TryTryAgain: i32,
    pub BaseAttackTimer: TCountDownTimerClass,
    pub HeadToCoord: u32,
    pub XFormOffset: i32,
    pub SaveLoadPadding_FootClass: [u8; 16],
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
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
    }

}

impl VesselClass {
    #[inline]
    pub fn get_IsInitiated(&self) -> u32 {
        (((self.Bits_IsInitiated >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInitiated(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsNewNavCom(&self) -> u32 {
        (((self.Bits_IsInitiated >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNewNavCom(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsPlanningToLook(&self) -> u32 {
        (((self.Bits_IsInitiated >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsPlanningToLook(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsDeploying(&self) -> u32 {
        (((self.Bits_IsInitiated >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDeploying(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsFiring(&self) -> u32 {
        (((self.Bits_IsInitiated >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFiring(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsRotating(&self) -> u32 {
        (((self.Bits_IsInitiated >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRotating(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsDriving(&self) -> u32 {
        (((self.Bits_IsInitiated >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDriving(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsUnloading(&self) -> u32 {
        (((self.Bits_IsInitiated >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnloading(&mut self, value: u32) {
        self.Bits_IsInitiated = (self.Bits_IsInitiated & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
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
    pub State: anon_57,
    pub Bits_IsToRedraw: u32,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Crew: CrewClass,
    pub Bits: u32,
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
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUseless(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits >> 12) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 12)) | ((((value & 0x1u32) as u32)) << 12);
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

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WakeShapes_61_SyncCell<T>(T);
impl<T> std::ops::Deref for WakeShapes_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WakeShapes_61_SyncCell<T> {}
unsafe impl<T> Send for WakeShapes_61_SyncCell<T> {}

unsafe fn __static_init_WakeShapes_61() -> WakeShapes_61_SyncCell<*const c_void> {
    WakeShapes_61_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static WakeShapes_61: std::sync::OnceLock<WakeShapes_61_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WakeShapes_61_get() -> &'static *const c_void {
    &WakeShapes_61.get_or_init(|| unsafe { __static_init_WakeShapes_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WakeShapes_61_get_mut() -> &'static mut *const c_void {
    let cell = WakeShapes_61.get_or_init(|| unsafe { __static_init_WakeShapes_61() });
    &mut (*(cell as *const WakeShapes_61_SyncCell<*const c_void> as *mut WakeShapes_61_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TurretShapes_62_SyncCell<T>(T);
impl<T> std::ops::Deref for TurretShapes_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TurretShapes_62_SyncCell<T> {}
unsafe impl<T> Send for TurretShapes_62_SyncCell<T> {}

unsafe fn __static_init_TurretShapes_62() -> TurretShapes_62_SyncCell<*const c_void> {
    TurretShapes_62_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static TurretShapes_62: std::sync::OnceLock<TurretShapes_62_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TurretShapes_62_get() -> &'static *const c_void {
    &TurretShapes_62.get_or_init(|| unsafe { __static_init_TurretShapes_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TurretShapes_62_get_mut() -> &'static mut *const c_void {
    let cell = TurretShapes_62.get_or_init(|| unsafe { __static_init_TurretShapes_62() });
    &mut (*(cell as *const TurretShapes_62_SyncCell<*const c_void> as *mut TurretShapes_62_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SamShapes_63_SyncCell<T>(T);
impl<T> std::ops::Deref for SamShapes_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SamShapes_63_SyncCell<T> {}
unsafe impl<T> Send for SamShapes_63_SyncCell<T> {}

unsafe fn __static_init_SamShapes_63() -> SamShapes_63_SyncCell<*const c_void> {
    SamShapes_63_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static SamShapes_63: std::sync::OnceLock<SamShapes_63_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SamShapes_63_get() -> &'static *const c_void {
    &SamShapes_63.get_or_init(|| unsafe { __static_init_SamShapes_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SamShapes_63_get_mut() -> &'static mut *const c_void {
    let cell = SamShapes_63.get_or_init(|| unsafe { __static_init_SamShapes_63() });
    &mut (*(cell as *const SamShapes_63_SyncCell<*const c_void> as *mut SamShapes_63_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MGunShapes_64_SyncCell<T>(T);
impl<T> std::ops::Deref for MGunShapes_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MGunShapes_64_SyncCell<T> {}
unsafe impl<T> Send for MGunShapes_64_SyncCell<T> {}

unsafe fn __static_init_MGunShapes_64() -> MGunShapes_64_SyncCell<*const c_void> {
    MGunShapes_64_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static MGunShapes_64: std::sync::OnceLock<MGunShapes_64_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MGunShapes_64_get() -> &'static *const c_void {
    &MGunShapes_64.get_or_init(|| unsafe { __static_init_MGunShapes_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MGunShapes_64_get_mut() -> &'static mut *const c_void {
    let cell = MGunShapes_64.get_or_init(|| unsafe { __static_init_MGunShapes_64() });
    &mut (*(cell as *const MGunShapes_64_SyncCell<*const c_void> as *mut MGunShapes_64_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BodyShape_156_SyncCell<T>(T);
impl<T> std::ops::Deref for BodyShape_156_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BodyShape_156_SyncCell<T> {}
unsafe impl<T> Send for BodyShape_156_SyncCell<T> {}

unsafe fn __static_init_BodyShape_156() -> BodyShape_156_SyncCell<[i32; 32]> {
    BodyShape_156_SyncCell(unsafe {
        [
            0, 31, 30, 29, 28, 27, 26, 25, 24, 23, 22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 12, 11,
            10, 9, 8, 7, 6, 5, 4, 3, 2, 1,
        ]

    })
}

/// The static, initialised exactly once.
pub static BodyShape_156: std::sync::OnceLock<BodyShape_156_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BodyShape_156_get() -> &'static [i32; 32] {
    &BodyShape_156.get_or_init(|| unsafe { __static_init_BodyShape_156() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BodyShape_156_get_mut() -> &'static mut [i32; 32] {
    let cell = BodyShape_156.get_or_init(|| unsafe { __static_init_BodyShape_156() });
    &mut (*(cell as *const BodyShape_156_SyncCell<[i32; 32]> as *mut BodyShape_156_SyncCell<[i32; 32]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _shape_171_SyncCell<T>(T);
impl<T> std::ops::Deref for _shape_171_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _shape_171_SyncCell<T> {}
unsafe impl<T> Send for _shape_171_SyncCell<T> {}

unsafe fn __static_init__shape_171() -> _shape_171_SyncCell<[i32; 8]> {
    _shape_171_SyncCell(unsafe {  [2, 3, 1, 0, 2, 3, 1, 0]
    })
}

/// The static, initialised exactly once.
pub static _shape_171: std::sync::OnceLock<_shape_171_SyncCell<[i32; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _shape_171_get() -> &'static [i32; 8] {
    &_shape_171.get_or_init(|| unsafe { __static_init__shape_171() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _shape_171_get_mut() -> &'static mut [i32; 8] {
    let cell = _shape_171.get_or_init(|| unsafe { __static_init__shape_171() });
    &mut (*(cell as *const _shape_171_SyncCell<[i32; 8]> as *mut _shape_171_SyncCell<[i32; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _xadd_172_SyncCell<T>(T);
impl<T> std::ops::Deref for _xadd_172_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _xadd_172_SyncCell<T> {}
unsafe impl<T> Send for _xadd_172_SyncCell<T> {}

unsafe fn __static_init__xadd_172() -> _xadd_172_SyncCell<[[i32; 8]; 8]> {
    _xadd_172_SyncCell(unsafe {
    [
        [0, 8, 8, 8, 0, 0, 0, 0],
        [0, 8, 8, 8, 0, 0, 0, 0],
        [0, 8, 8, 8, 0, 0, 0, 0],
        [0, 8, 8, 8, 0, 0, 0, 0],
        [0, 8, 8, 8, 0, 0, 0, 0],
        [-8_i32, 0, 0, 0, -8_i32, -8_i32, -8_i32, -8_i32],
        [-8_i32, 0, 0, 0, -8_i32, -8_i32, -8_i32, -8_i32],
        [-8_i32, 0, 0, 0, -8_i32, -8_i32, -8_i32, -8_i32],
    ]

    })
}

/// The static, initialised exactly once.
pub static _xadd_172: std::sync::OnceLock<_xadd_172_SyncCell<[[i32; 8]; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _xadd_172_get() -> &'static [[i32; 8]; 8] {
    &_xadd_172.get_or_init(|| unsafe { __static_init__xadd_172() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _xadd_172_get_mut() -> &'static mut [[i32; 8]; 8] {
    let cell = _xadd_172.get_or_init(|| unsafe { __static_init__xadd_172() });
    &mut (*(cell as *const _xadd_172_SyncCell<[[i32; 8]; 8]> as *mut _xadd_172_SyncCell<[[i32; 8]; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _yadd_173_SyncCell<T>(T);
impl<T> std::ops::Deref for _yadd_173_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _yadd_173_SyncCell<T> {}
unsafe impl<T> Send for _yadd_173_SyncCell<T> {}

unsafe fn __static_init__yadd_173() -> _yadd_173_SyncCell<[[i32; 8]; 8]> {
    _yadd_173_SyncCell(unsafe {
    [
        [-8_i32, -8_i32, -8_i32, 0, 0, 0, -8_i32, -8_i32],
        [-8_i32, -8_i32, -8_i32, 0, 0, 0, -8_i32, -8_i32],
        [0, 0, 0, 8, 8, 8, 0, 0],
        [0, 0, 0, 8, 8, 8, 0, 0],
        [0, 0, 0, 8, 8, 8, 0, 0],
        [0, 0, 0, 8, 8, 8, 0, 0],
        [0, 0, 0, 8, 8, 8, 0, 0],
        [-8_i32, -8_i32, -8_i32, 0, 0, 0, -8_i32, -8_i32],
    ]

    })
}

/// The static, initialised exactly once.
pub static _yadd_173: std::sync::OnceLock<_yadd_173_SyncCell<[[i32; 8]; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _yadd_173_get() -> &'static [[i32; 8]; 8] {
    &_yadd_173.get_or_init(|| unsafe { __static_init__yadd_173() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _yadd_173_get_mut() -> &'static mut [[i32; 8]; 8] {
    let cell = _yadd_173.get_or_init(|| unsafe { __static_init__yadd_173() });
    &mut (*(cell as *const _yadd_173_SyncCell<[[i32; 8]; 8]> as *mut _yadd_173_SyncCell<[[i32; 8]; 8]>)).0
}

pub unsafe fn _Scale_To_256_199(mut val: i32) -> i32 {
    val = (if ((val) < (100)) { (val) } else { (100) });
    val = (if ((val) > (0)) { (val) } else { (0) });
    val = (((val) * (256)) / (100));
    val = (if ((val) < (255)) { (val) } else { (255) });
    return (val);
}

pub unsafe fn __cpp2rust_init_globals() {
    *PRECISION_16_get();
    *WakeShapes_61_get();
    *TurretShapes_62_get();
    *SamShapes_63_get();
    *MGunShapes_64_get();
    *BodyShape_156_get();
}
