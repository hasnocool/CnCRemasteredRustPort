use std::ffi::{c_char, c_void};

// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
// ---------------------------------------------------------------------------

pub static mut Frame_60: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut AllowVoice_58: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut MissionControl_82: std::cell::LazyCell<[MissionControlEntry; 64]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut StoppingCoordAbs_103: std::cell::LazyCell<[u32; 5]> =
    std::cell::LazyCell::new(|| [0x00800080, 0x00400040, 0x004000C0, 0x00C00040, 0x00C000C0]);
pub static mut Ground_122: std::cell::LazyCell<GroundTypeRecorder> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut IsTanyaDead_124: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Map_130: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PlayerPtr_132: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut ScenarioInit_134: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Rule_135: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Session_136: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Infantry_142: std::cell::LazyCell<DynamicVectorClass_InfantryClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Options_169: std::cell::LazyCell<GameOptionsClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Special_170: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTypes_183: std::cell::LazyCell<[HouseTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_184: std::cell::LazyCell<[BuildingTypeClass; 87]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_185: std::cell::LazyCell<TFixedIHeapClass_UnitTypeClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_186: std::cell::LazyCell<TFixedIHeapClass_InfantryTypeClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_187: std::cell::LazyCell<[AircraftTypeClass; 7]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_189: std::cell::LazyCell<[OverlayTypeClass; 25]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Keyboard_168: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut MPSuperWeaponDisable_125: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);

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
pub const VoxType_VOX_STRUCTURE_DESTROYED: VoxType = 7;
pub const VoxType_VOX_INSUFFICIENT_POWER: VoxType = 8;
pub const VoxType_VOX_NO_CASH: VoxType = 9;
pub const VoxType_VOX_CONTROL_EXIT: VoxType = 10;
pub const VoxType_VOX_REINFORCEMENTS: VoxType = 11;
pub const VoxType_VOX_CANCELED: VoxType = 12;
pub const VoxType_VOX_BUILDING: VoxType = 13;
pub const VoxType_VOX_LOW_POWER: VoxType = 14;
pub const VoxType_VOX_NEED_MO_MONEY: VoxType = 15;
pub const VoxType_VOX_BASE_UNDER_ATTACK: VoxType = 16;
pub const VoxType_VOX_UNABLE_TO_BUILD: VoxType = 17;
pub const VoxType_VOX_PRIMARY_SELECTED: VoxType = 18;
pub const VoxType_VOX_none3: VoxType = 19;
pub const VoxType_VOX_none4: VoxType = 20;
pub const VoxType_VOX_UNIT_LOST: VoxType = 21;
pub const VoxType_VOX_SELECT_TARGET: VoxType = 22;
pub const VoxType_VOX_PREPARE: VoxType = 23;
pub const VoxType_VOX_NEED_MO_CAPACITY: VoxType = 24;
pub const VoxType_VOX_SUSPENDED: VoxType = 25;
pub const VoxType_VOX_REPAIRING: VoxType = 26;
pub const VoxType_VOX_none5: VoxType = 27;
pub const VoxType_VOX_none6: VoxType = 28;
pub const VoxType_VOX_AIRCRAFT_LOST: VoxType = 29;
pub const VoxType_VOX_none7: VoxType = 30;
pub const VoxType_VOX_ALLIED_FORCES_APPROACHING: VoxType = 31;
pub const VoxType_VOX_ALLIED_APPROACHING: VoxType = 32;
pub const VoxType_VOX_none8: VoxType = 33;
pub const VoxType_VOX_none9: VoxType = 34;
pub const VoxType_VOX_BUILDING_INFILTRATED: VoxType = 35;
pub const VoxType_VOX_CHRONO_CHARGING: VoxType = 36;
pub const VoxType_VOX_CHRONO_READY: VoxType = 37;
pub const VoxType_VOX_CHRONO_TEST: VoxType = 38;
pub const VoxType_VOX_HQ_UNDER_ATTACK: VoxType = 39;
pub const VoxType_VOX_CENTER_DEACTIVATED: VoxType = 40;
pub const VoxType_VOX_CONVOY_APPROACHING: VoxType = 41;
pub const VoxType_VOX_CONVOY_UNIT_LOST: VoxType = 42;
pub const VoxType_VOX_EXPLOSIVE_PLACED: VoxType = 43;
pub const VoxType_VOX_MONEY_STOLEN: VoxType = 44;
pub const VoxType_VOX_SHIP_LOST: VoxType = 45;
pub const VoxType_VOX_SATALITE_LAUNCHED: VoxType = 46;
pub const VoxType_VOX_SONAR_AVAILABLE: VoxType = 47;
pub const VoxType_VOX_none10: VoxType = 48;
pub const VoxType_VOX_SOVIET_FORCES_APPROACHING: VoxType = 49;
pub const VoxType_VOX_SOVIET_REINFORCEMENTS: VoxType = 50;
pub const VoxType_VOX_TRAINING: VoxType = 51;
pub const VoxType_VOX_ABOMB_READY: VoxType = 52;
pub const VoxType_VOX_ABOMB_LAUNCH: VoxType = 53;
pub const VoxType_VOX_ALLIES_N: VoxType = 54;
pub const VoxType_VOX_ALLIES_S: VoxType = 55;
pub const VoxType_VOX_ALLIES_E: VoxType = 56;
pub const VoxType_VOX_ALLIES_W: VoxType = 57;
pub const VoxType_VOX_OBJECTIVE1: VoxType = 58;
pub const VoxType_VOX_OBJECTIVE2: VoxType = 59;
pub const VoxType_VOX_OBJECTIVE3: VoxType = 60;
pub const VoxType_VOX_IRON_CHARGING: VoxType = 61;
pub const VoxType_VOX_IRON_READY: VoxType = 62;
pub const VoxType_VOX_RESCUED: VoxType = 63;
pub const VoxType_VOX_OBJECTIVE_NOT: VoxType = 64;
pub const VoxType_VOX_SIGNAL_N: VoxType = 65;
pub const VoxType_VOX_SIGNAL_S: VoxType = 66;
pub const VoxType_VOX_SIGNAL_E: VoxType = 67;
pub const VoxType_VOX_SIGNAL_W: VoxType = 68;
pub const VoxType_VOX_SPY_PLANE: VoxType = 69;
pub const VoxType_VOX_FREED: VoxType = 70;
pub const VoxType_VOX_UPGRADE_ARMOR: VoxType = 71;
pub const VoxType_VOX_UPGRADE_FIREPOWER: VoxType = 72;
pub const VoxType_VOX_UPGRADE_SPEED: VoxType = 73;
pub const VoxType_VOX_MISSION_TIMER: VoxType = 74;
pub const VoxType_VOX_UNIT_FULL: VoxType = 75;
pub const VoxType_VOX_UNIT_REPAIRED: VoxType = 76;
pub const VoxType_VOX_TIME_40: VoxType = 77;
pub const VoxType_VOX_TIME_30: VoxType = 78;
pub const VoxType_VOX_TIME_20: VoxType = 79;
pub const VoxType_VOX_TIME_10: VoxType = 80;
pub const VoxType_VOX_TIME_5: VoxType = 81;
pub const VoxType_VOX_TIME_4: VoxType = 82;
pub const VoxType_VOX_TIME_3: VoxType = 83;
pub const VoxType_VOX_TIME_2: VoxType = 84;
pub const VoxType_VOX_TIME_1: VoxType = 85;
pub const VoxType_VOX_TIME_STOP: VoxType = 86;
pub const VoxType_VOX_UNIT_SOLD: VoxType = 87;
pub const VoxType_VOX_TIMER_STARTED: VoxType = 88;
pub const VoxType_VOX_TARGET_RESCUED: VoxType = 89;
pub const VoxType_VOX_TARGET_FREED: VoxType = 90;
pub const VoxType_VOX_TANYA_RESCUED: VoxType = 91;
pub const VoxType_VOX_STRUCTURE_SOLD: VoxType = 92;
pub const VoxType_VOX_SOVIET_FORCES_FALLEN: VoxType = 93;
pub const VoxType_VOX_SOVIET_SELECTED: VoxType = 94;
pub const VoxType_VOX_SOVIET_EMPIRE_FALLEN: VoxType = 95;
pub const VoxType_VOX_OPERATION_TERMINATED: VoxType = 96;
pub const VoxType_VOX_OBJECTIVE_REACHED: VoxType = 97;
pub const VoxType_VOX_OBJECTIVE_NOT_REACHED: VoxType = 98;
pub const VoxType_VOX_OBJECTIVE_MET: VoxType = 99;
pub const VoxType_VOX_MERCENARY_RESCUED: VoxType = 100;
pub const VoxType_VOX_MERCENARY_FREED: VoxType = 101;
pub const VoxType_VOX_KOSOYGEN_FREED: VoxType = 102;
pub const VoxType_VOX_FLARE_DETECTED: VoxType = 103;
pub const VoxType_VOX_COMMANDO_RESCUED: VoxType = 104;
pub const VoxType_VOX_COMMANDO_FREED: VoxType = 105;
pub const VoxType_VOX_BUILDING_IN_PROGRESS: VoxType = 106;
pub const VoxType_VOX_ATOM_PREPPING: VoxType = 107;
pub const VoxType_VOX_ALLIED_SELECTED: VoxType = 108;
pub const VoxType_VOX_ABOMB_PREPPING: VoxType = 109;
pub const VoxType_VOX_ATOM_LAUNCHED: VoxType = 110;
pub const VoxType_VOX_ALLIED_FORCES_FALLEN: VoxType = 111;
pub const VoxType_VOX_ABOMB_AVAILABLE: VoxType = 112;
pub const VoxType_VOX_ALLIED_REINFORCEMENTS: VoxType = 113;
pub const VoxType_VOX_SAVE1: VoxType = 114;
pub const VoxType_VOX_LOAD1: VoxType = 115;
pub const VoxType_VOX_COUNT: VoxType = 116;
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
pub type TemplateType = u16;
pub const TemplateType_TEMPLATE_CLEAR1: TemplateType = 0;
pub const TemplateType_TEMPLATE_WATER: TemplateType = 1;
pub const TemplateType_TEMPLATE_WATER2: TemplateType = 2;
pub const TemplateType_TEMPLATE_SHORE01: TemplateType = 3;
pub const TemplateType_TEMPLATE_SHORE02: TemplateType = 4;
pub const TemplateType_TEMPLATE_SHORE03: TemplateType = 5;
pub const TemplateType_TEMPLATE_SHORE04: TemplateType = 6;
pub const TemplateType_TEMPLATE_SHORE05: TemplateType = 7;
pub const TemplateType_TEMPLATE_SHORE06: TemplateType = 8;
pub const TemplateType_TEMPLATE_SHORE07: TemplateType = 9;
pub const TemplateType_TEMPLATE_SHORE08: TemplateType = 10;
pub const TemplateType_TEMPLATE_SHORE09: TemplateType = 11;
pub const TemplateType_TEMPLATE_SHORE10: TemplateType = 12;
pub const TemplateType_TEMPLATE_SHORE11: TemplateType = 13;
pub const TemplateType_TEMPLATE_SHORE12: TemplateType = 14;
pub const TemplateType_TEMPLATE_SHORE13: TemplateType = 15;
pub const TemplateType_TEMPLATE_SHORE14: TemplateType = 16;
pub const TemplateType_TEMPLATE_SHORE15: TemplateType = 17;
pub const TemplateType_TEMPLATE_SHORE16: TemplateType = 18;
pub const TemplateType_TEMPLATE_SHORE17: TemplateType = 19;
pub const TemplateType_TEMPLATE_SHORE18: TemplateType = 20;
pub const TemplateType_TEMPLATE_SHORE19: TemplateType = 21;
pub const TemplateType_TEMPLATE_SHORE20: TemplateType = 22;
pub const TemplateType_TEMPLATE_SHORE21: TemplateType = 23;
pub const TemplateType_TEMPLATE_SHORE22: TemplateType = 24;
pub const TemplateType_TEMPLATE_SHORE23: TemplateType = 25;
pub const TemplateType_TEMPLATE_SHORE24: TemplateType = 26;
pub const TemplateType_TEMPLATE_SHORE25: TemplateType = 27;
pub const TemplateType_TEMPLATE_SHORE26: TemplateType = 28;
pub const TemplateType_TEMPLATE_SHORE27: TemplateType = 29;
pub const TemplateType_TEMPLATE_SHORE28: TemplateType = 30;
pub const TemplateType_TEMPLATE_SHORE29: TemplateType = 31;
pub const TemplateType_TEMPLATE_SHORE30: TemplateType = 32;
pub const TemplateType_TEMPLATE_SHORE31: TemplateType = 33;
pub const TemplateType_TEMPLATE_SHORE32: TemplateType = 34;
pub const TemplateType_TEMPLATE_SHORE33: TemplateType = 35;
pub const TemplateType_TEMPLATE_SHORE34: TemplateType = 36;
pub const TemplateType_TEMPLATE_SHORE35: TemplateType = 37;
pub const TemplateType_TEMPLATE_SHORE36: TemplateType = 38;
pub const TemplateType_TEMPLATE_SHORE37: TemplateType = 39;
pub const TemplateType_TEMPLATE_SHORE38: TemplateType = 40;
pub const TemplateType_TEMPLATE_SHORE39: TemplateType = 41;
pub const TemplateType_TEMPLATE_SHORE40: TemplateType = 42;
pub const TemplateType_TEMPLATE_SHORE41: TemplateType = 43;
pub const TemplateType_TEMPLATE_SHORE42: TemplateType = 44;
pub const TemplateType_TEMPLATE_SHORE43: TemplateType = 45;
pub const TemplateType_TEMPLATE_SHORE44: TemplateType = 46;
pub const TemplateType_TEMPLATE_SHORE45: TemplateType = 47;
pub const TemplateType_TEMPLATE_SHORE46: TemplateType = 48;
pub const TemplateType_TEMPLATE_SHORE47: TemplateType = 49;
pub const TemplateType_TEMPLATE_SHORE48: TemplateType = 50;
pub const TemplateType_TEMPLATE_SHORE49: TemplateType = 51;
pub const TemplateType_TEMPLATE_SHORE50: TemplateType = 52;
pub const TemplateType_TEMPLATE_SHORE51: TemplateType = 53;
pub const TemplateType_TEMPLATE_SHORE52: TemplateType = 54;
pub const TemplateType_TEMPLATE_SHORE53: TemplateType = 55;
pub const TemplateType_TEMPLATE_SHORE54: TemplateType = 56;
pub const TemplateType_TEMPLATE_SHORE55: TemplateType = 57;
pub const TemplateType_TEMPLATE_SHORE56: TemplateType = 58;
pub const TemplateType_TEMPLATE_SHORECLIFF01: TemplateType = 59;
pub const TemplateType_TEMPLATE_SHORECLIFF02: TemplateType = 60;
pub const TemplateType_TEMPLATE_SHORECLIFF03: TemplateType = 61;
pub const TemplateType_TEMPLATE_SHORECLIFF04: TemplateType = 62;
pub const TemplateType_TEMPLATE_SHORECLIFF05: TemplateType = 63;
pub const TemplateType_TEMPLATE_SHORECLIFF06: TemplateType = 64;
pub const TemplateType_TEMPLATE_SHORECLIFF07: TemplateType = 65;
pub const TemplateType_TEMPLATE_SHORECLIFF08: TemplateType = 66;
pub const TemplateType_TEMPLATE_SHORECLIFF09: TemplateType = 67;
pub const TemplateType_TEMPLATE_SHORECLIFF10: TemplateType = 68;
pub const TemplateType_TEMPLATE_SHORECLIFF11: TemplateType = 69;
pub const TemplateType_TEMPLATE_SHORECLIFF12: TemplateType = 70;
pub const TemplateType_TEMPLATE_SHORECLIFF13: TemplateType = 71;
pub const TemplateType_TEMPLATE_SHORECLIFF14: TemplateType = 72;
pub const TemplateType_TEMPLATE_SHORECLIFF15: TemplateType = 73;
pub const TemplateType_TEMPLATE_SHORECLIFF16: TemplateType = 74;
pub const TemplateType_TEMPLATE_SHORECLIFF17: TemplateType = 75;
pub const TemplateType_TEMPLATE_SHORECLIFF18: TemplateType = 76;
pub const TemplateType_TEMPLATE_SHORECLIFF19: TemplateType = 77;
pub const TemplateType_TEMPLATE_SHORECLIFF20: TemplateType = 78;
pub const TemplateType_TEMPLATE_SHORECLIFF21: TemplateType = 79;
pub const TemplateType_TEMPLATE_SHORECLIFF22: TemplateType = 80;
pub const TemplateType_TEMPLATE_SHORECLIFF23: TemplateType = 81;
pub const TemplateType_TEMPLATE_SHORECLIFF24: TemplateType = 82;
pub const TemplateType_TEMPLATE_SHORECLIFF25: TemplateType = 83;
pub const TemplateType_TEMPLATE_SHORECLIFF26: TemplateType = 84;
pub const TemplateType_TEMPLATE_SHORECLIFF27: TemplateType = 85;
pub const TemplateType_TEMPLATE_SHORECLIFF28: TemplateType = 86;
pub const TemplateType_TEMPLATE_SHORECLIFF29: TemplateType = 87;
pub const TemplateType_TEMPLATE_SHORECLIFF30: TemplateType = 88;
pub const TemplateType_TEMPLATE_SHORECLIFF31: TemplateType = 89;
pub const TemplateType_TEMPLATE_SHORECLIFF32: TemplateType = 90;
pub const TemplateType_TEMPLATE_SHORECLIFF33: TemplateType = 91;
pub const TemplateType_TEMPLATE_SHORECLIFF34: TemplateType = 92;
pub const TemplateType_TEMPLATE_SHORECLIFF35: TemplateType = 93;
pub const TemplateType_TEMPLATE_SHORECLIFF36: TemplateType = 94;
pub const TemplateType_TEMPLATE_SHORECLIFF37: TemplateType = 95;
pub const TemplateType_TEMPLATE_SHORECLIFF38: TemplateType = 96;
pub const TemplateType_TEMPLATE_BOULDER1: TemplateType = 97;
pub const TemplateType_TEMPLATE_BOULDER2: TemplateType = 98;
pub const TemplateType_TEMPLATE_BOULDER3: TemplateType = 99;
pub const TemplateType_TEMPLATE_BOULDER4: TemplateType = 100;
pub const TemplateType_TEMPLATE_BOULDER5: TemplateType = 101;
pub const TemplateType_TEMPLATE_BOULDER6: TemplateType = 102;
pub const TemplateType_TEMPLATE_PATCH01: TemplateType = 103;
pub const TemplateType_TEMPLATE_PATCH02: TemplateType = 104;
pub const TemplateType_TEMPLATE_PATCH03: TemplateType = 105;
pub const TemplateType_TEMPLATE_PATCH04: TemplateType = 106;
pub const TemplateType_TEMPLATE_PATCH07: TemplateType = 107;
pub const TemplateType_TEMPLATE_PATCH08: TemplateType = 108;
pub const TemplateType_TEMPLATE_PATCH13: TemplateType = 109;
pub const TemplateType_TEMPLATE_PATCH14: TemplateType = 110;
pub const TemplateType_TEMPLATE_PATCH15: TemplateType = 111;
pub const TemplateType_TEMPLATE_RIVER01: TemplateType = 112;
pub const TemplateType_TEMPLATE_RIVER02: TemplateType = 113;
pub const TemplateType_TEMPLATE_RIVER03: TemplateType = 114;
pub const TemplateType_TEMPLATE_RIVER04: TemplateType = 115;
pub const TemplateType_TEMPLATE_RIVER05: TemplateType = 116;
pub const TemplateType_TEMPLATE_RIVER06: TemplateType = 117;
pub const TemplateType_TEMPLATE_RIVER07: TemplateType = 118;
pub const TemplateType_TEMPLATE_RIVER08: TemplateType = 119;
pub const TemplateType_TEMPLATE_RIVER09: TemplateType = 120;
pub const TemplateType_TEMPLATE_RIVER10: TemplateType = 121;
pub const TemplateType_TEMPLATE_RIVER11: TemplateType = 122;
pub const TemplateType_TEMPLATE_RIVER12: TemplateType = 123;
pub const TemplateType_TEMPLATE_RIVER13: TemplateType = 124;
pub const TemplateType_TEMPLATE_FALLS1: TemplateType = 125;
pub const TemplateType_TEMPLATE_FALLS1A: TemplateType = 126;
pub const TemplateType_TEMPLATE_FALLS2: TemplateType = 127;
pub const TemplateType_TEMPLATE_FALLS2A: TemplateType = 128;
pub const TemplateType_TEMPLATE_FORD1: TemplateType = 129;
pub const TemplateType_TEMPLATE_FORD2: TemplateType = 130;
pub const TemplateType_TEMPLATE_BRIDGE1: TemplateType = 131;
pub const TemplateType_TEMPLATE_BRIDGE1D: TemplateType = 132;
pub const TemplateType_TEMPLATE_BRIDGE2: TemplateType = 133;
pub const TemplateType_TEMPLATE_BRIDGE2D: TemplateType = 134;
pub const TemplateType_TEMPLATE_SLOPE01: TemplateType = 135;
pub const TemplateType_TEMPLATE_SLOPE02: TemplateType = 136;
pub const TemplateType_TEMPLATE_SLOPE03: TemplateType = 137;
pub const TemplateType_TEMPLATE_SLOPE04: TemplateType = 138;
pub const TemplateType_TEMPLATE_SLOPE05: TemplateType = 139;
pub const TemplateType_TEMPLATE_SLOPE06: TemplateType = 140;
pub const TemplateType_TEMPLATE_SLOPE07: TemplateType = 141;
pub const TemplateType_TEMPLATE_SLOPE08: TemplateType = 142;
pub const TemplateType_TEMPLATE_SLOPE09: TemplateType = 143;
pub const TemplateType_TEMPLATE_SLOPE10: TemplateType = 144;
pub const TemplateType_TEMPLATE_SLOPE11: TemplateType = 145;
pub const TemplateType_TEMPLATE_SLOPE12: TemplateType = 146;
pub const TemplateType_TEMPLATE_SLOPE13: TemplateType = 147;
pub const TemplateType_TEMPLATE_SLOPE14: TemplateType = 148;
pub const TemplateType_TEMPLATE_SLOPE15: TemplateType = 149;
pub const TemplateType_TEMPLATE_SLOPE16: TemplateType = 150;
pub const TemplateType_TEMPLATE_SLOPE17: TemplateType = 151;
pub const TemplateType_TEMPLATE_SLOPE18: TemplateType = 152;
pub const TemplateType_TEMPLATE_SLOPE19: TemplateType = 153;
pub const TemplateType_TEMPLATE_SLOPE20: TemplateType = 154;
pub const TemplateType_TEMPLATE_SLOPE21: TemplateType = 155;
pub const TemplateType_TEMPLATE_SLOPE22: TemplateType = 156;
pub const TemplateType_TEMPLATE_SLOPE23: TemplateType = 157;
pub const TemplateType_TEMPLATE_SLOPE24: TemplateType = 158;
pub const TemplateType_TEMPLATE_SLOPE25: TemplateType = 159;
pub const TemplateType_TEMPLATE_SLOPE26: TemplateType = 160;
pub const TemplateType_TEMPLATE_SLOPE27: TemplateType = 161;
pub const TemplateType_TEMPLATE_SLOPE28: TemplateType = 162;
pub const TemplateType_TEMPLATE_SLOPE29: TemplateType = 163;
pub const TemplateType_TEMPLATE_SLOPE30: TemplateType = 164;
pub const TemplateType_TEMPLATE_SLOPE31: TemplateType = 165;
pub const TemplateType_TEMPLATE_SLOPE32: TemplateType = 166;
pub const TemplateType_TEMPLATE_SLOPE33: TemplateType = 167;
pub const TemplateType_TEMPLATE_SLOPE34: TemplateType = 168;
pub const TemplateType_TEMPLATE_SLOPE35: TemplateType = 169;
pub const TemplateType_TEMPLATE_SLOPE36: TemplateType = 170;
pub const TemplateType_TEMPLATE_SLOPE37: TemplateType = 171;
pub const TemplateType_TEMPLATE_SLOPE38: TemplateType = 172;
pub const TemplateType_TEMPLATE_ROAD01: TemplateType = 173;
pub const TemplateType_TEMPLATE_ROAD02: TemplateType = 174;
pub const TemplateType_TEMPLATE_ROAD03: TemplateType = 175;
pub const TemplateType_TEMPLATE_ROAD04: TemplateType = 176;
pub const TemplateType_TEMPLATE_ROAD05: TemplateType = 177;
pub const TemplateType_TEMPLATE_ROAD06: TemplateType = 178;
pub const TemplateType_TEMPLATE_ROAD07: TemplateType = 179;
pub const TemplateType_TEMPLATE_ROAD08: TemplateType = 180;
pub const TemplateType_TEMPLATE_ROAD09: TemplateType = 181;
pub const TemplateType_TEMPLATE_ROAD10: TemplateType = 182;
pub const TemplateType_TEMPLATE_ROAD11: TemplateType = 183;
pub const TemplateType_TEMPLATE_ROAD12: TemplateType = 184;
pub const TemplateType_TEMPLATE_ROAD13: TemplateType = 185;
pub const TemplateType_TEMPLATE_ROAD14: TemplateType = 186;
pub const TemplateType_TEMPLATE_ROAD15: TemplateType = 187;
pub const TemplateType_TEMPLATE_ROAD16: TemplateType = 188;
pub const TemplateType_TEMPLATE_ROAD17: TemplateType = 189;
pub const TemplateType_TEMPLATE_ROAD18: TemplateType = 190;
pub const TemplateType_TEMPLATE_ROAD19: TemplateType = 191;
pub const TemplateType_TEMPLATE_ROAD20: TemplateType = 192;
pub const TemplateType_TEMPLATE_ROAD21: TemplateType = 193;
pub const TemplateType_TEMPLATE_ROAD22: TemplateType = 194;
pub const TemplateType_TEMPLATE_ROAD23: TemplateType = 195;
pub const TemplateType_TEMPLATE_ROAD24: TemplateType = 196;
pub const TemplateType_TEMPLATE_ROAD25: TemplateType = 197;
pub const TemplateType_TEMPLATE_ROAD26: TemplateType = 198;
pub const TemplateType_TEMPLATE_ROAD27: TemplateType = 199;
pub const TemplateType_TEMPLATE_ROAD28: TemplateType = 200;
pub const TemplateType_TEMPLATE_ROAD29: TemplateType = 201;
pub const TemplateType_TEMPLATE_ROAD30: TemplateType = 202;
pub const TemplateType_TEMPLATE_ROAD31: TemplateType = 203;
pub const TemplateType_TEMPLATE_ROAD32: TemplateType = 204;
pub const TemplateType_TEMPLATE_ROAD33: TemplateType = 205;
pub const TemplateType_TEMPLATE_ROAD34: TemplateType = 206;
pub const TemplateType_TEMPLATE_ROAD35: TemplateType = 207;
pub const TemplateType_TEMPLATE_ROAD36: TemplateType = 208;
pub const TemplateType_TEMPLATE_ROAD37: TemplateType = 209;
pub const TemplateType_TEMPLATE_ROAD38: TemplateType = 210;
pub const TemplateType_TEMPLATE_ROAD39: TemplateType = 211;
pub const TemplateType_TEMPLATE_ROAD40: TemplateType = 212;
pub const TemplateType_TEMPLATE_ROAD41: TemplateType = 213;
pub const TemplateType_TEMPLATE_ROAD42: TemplateType = 214;
pub const TemplateType_TEMPLATE_ROAD43: TemplateType = 215;
pub const TemplateType_TEMPLATE_ROUGH01: TemplateType = 216;
pub const TemplateType_TEMPLATE_ROUGH02: TemplateType = 217;
pub const TemplateType_TEMPLATE_ROUGH03: TemplateType = 218;
pub const TemplateType_TEMPLATE_ROUGH04: TemplateType = 219;
pub const TemplateType_TEMPLATE_ROUGH05: TemplateType = 220;
pub const TemplateType_TEMPLATE_ROUGH06: TemplateType = 221;
pub const TemplateType_TEMPLATE_ROUGH07: TemplateType = 222;
pub const TemplateType_TEMPLATE_ROUGH08: TemplateType = 223;
pub const TemplateType_TEMPLATE_ROUGH09: TemplateType = 224;
pub const TemplateType_TEMPLATE_ROUGH10: TemplateType = 225;
pub const TemplateType_TEMPLATE_ROUGH11: TemplateType = 226;
pub const TemplateType_TEMPLATE_ROAD44: TemplateType = 227;
pub const TemplateType_TEMPLATE_ROAD45: TemplateType = 228;
pub const TemplateType_TEMPLATE_RIVER14: TemplateType = 229;
pub const TemplateType_TEMPLATE_RIVER15: TemplateType = 230;
pub const TemplateType_TEMPLATE_RIVERCLIFF01: TemplateType = 231;
pub const TemplateType_TEMPLATE_RIVERCLIFF02: TemplateType = 232;
pub const TemplateType_TEMPLATE_RIVERCLIFF03: TemplateType = 233;
pub const TemplateType_TEMPLATE_RIVERCLIFF04: TemplateType = 234;
pub const TemplateType_TEMPLATE_BRIDGE_1A: TemplateType = 235;
pub const TemplateType_TEMPLATE_BRIDGE_1B: TemplateType = 236;
pub const TemplateType_TEMPLATE_BRIDGE_1C: TemplateType = 237;
pub const TemplateType_TEMPLATE_BRIDGE_2A: TemplateType = 238;
pub const TemplateType_TEMPLATE_BRIDGE_2B: TemplateType = 239;
pub const TemplateType_TEMPLATE_BRIDGE_2C: TemplateType = 240;
pub const TemplateType_TEMPLATE_BRIDGE_3A: TemplateType = 241;
pub const TemplateType_TEMPLATE_BRIDGE_3B: TemplateType = 242;
pub const TemplateType_TEMPLATE_BRIDGE_3C: TemplateType = 243;
pub const TemplateType_TEMPLATE_BRIDGE_3D: TemplateType = 244;
pub const TemplateType_TEMPLATE_BRIDGE_3E: TemplateType = 245;
pub const TemplateType_TEMPLATE_BRIDGE_3F: TemplateType = 246;
pub const TemplateType_TEMPLATE_F01: TemplateType = 247;
pub const TemplateType_TEMPLATE_F02: TemplateType = 248;
pub const TemplateType_TEMPLATE_F03: TemplateType = 249;
pub const TemplateType_TEMPLATE_F04: TemplateType = 250;
pub const TemplateType_TEMPLATE_F05: TemplateType = 251;
pub const TemplateType_TEMPLATE_F06: TemplateType = 252;
pub const TemplateType_TEMPLATE_ARRO0001: TemplateType = 253;
pub const TemplateType_TEMPLATE_ARRO0002: TemplateType = 254;
pub const TemplateType_TEMPLATE_ARRO0003: TemplateType = 255;
pub const TemplateType_TEMPLATE_ARRO0004: TemplateType = 256;
pub const TemplateType_TEMPLATE_ARRO0005: TemplateType = 257;
pub const TemplateType_TEMPLATE_ARRO0006: TemplateType = 258;
pub const TemplateType_TEMPLATE_ARRO0007: TemplateType = 259;
pub const TemplateType_TEMPLATE_ARRO0008: TemplateType = 260;
pub const TemplateType_TEMPLATE_ARRO0009: TemplateType = 261;
pub const TemplateType_TEMPLATE_ARRO0010: TemplateType = 262;
pub const TemplateType_TEMPLATE_ARRO0011: TemplateType = 263;
pub const TemplateType_TEMPLATE_ARRO0012: TemplateType = 264;
pub const TemplateType_TEMPLATE_ARRO0013: TemplateType = 265;
pub const TemplateType_TEMPLATE_ARRO0014: TemplateType = 266;
pub const TemplateType_TEMPLATE_ARRO0015: TemplateType = 267;
pub const TemplateType_TEMPLATE_FLOR0001: TemplateType = 268;
pub const TemplateType_TEMPLATE_FLOR0002: TemplateType = 269;
pub const TemplateType_TEMPLATE_FLOR0003: TemplateType = 270;
pub const TemplateType_TEMPLATE_FLOR0004: TemplateType = 271;
pub const TemplateType_TEMPLATE_FLOR0005: TemplateType = 272;
pub const TemplateType_TEMPLATE_FLOR0006: TemplateType = 273;
pub const TemplateType_TEMPLATE_FLOR0007: TemplateType = 274;
pub const TemplateType_TEMPLATE_GFLR0001: TemplateType = 275;
pub const TemplateType_TEMPLATE_GFLR0002: TemplateType = 276;
pub const TemplateType_TEMPLATE_GFLR0003: TemplateType = 277;
pub const TemplateType_TEMPLATE_GFLR0004: TemplateType = 278;
pub const TemplateType_TEMPLATE_GFLR0005: TemplateType = 279;
pub const TemplateType_TEMPLATE_GSTR0001: TemplateType = 280;
pub const TemplateType_TEMPLATE_GSTR0002: TemplateType = 281;
pub const TemplateType_TEMPLATE_GSTR0003: TemplateType = 282;
pub const TemplateType_TEMPLATE_GSTR0004: TemplateType = 283;
pub const TemplateType_TEMPLATE_GSTR0005: TemplateType = 284;
pub const TemplateType_TEMPLATE_GSTR0006: TemplateType = 285;
pub const TemplateType_TEMPLATE_GSTR0007: TemplateType = 286;
pub const TemplateType_TEMPLATE_GSTR0008: TemplateType = 287;
pub const TemplateType_TEMPLATE_GSTR0009: TemplateType = 288;
pub const TemplateType_TEMPLATE_GSTR0010: TemplateType = 289;
pub const TemplateType_TEMPLATE_GSTR0011: TemplateType = 290;
pub const TemplateType_TEMPLATE_LWAL0001: TemplateType = 291;
pub const TemplateType_TEMPLATE_LWAL0002: TemplateType = 292;
pub const TemplateType_TEMPLATE_LWAL0003: TemplateType = 293;
pub const TemplateType_TEMPLATE_LWAL0004: TemplateType = 294;
pub const TemplateType_TEMPLATE_LWAL0005: TemplateType = 295;
pub const TemplateType_TEMPLATE_LWAL0006: TemplateType = 296;
pub const TemplateType_TEMPLATE_LWAL0007: TemplateType = 297;
pub const TemplateType_TEMPLATE_LWAL0008: TemplateType = 298;
pub const TemplateType_TEMPLATE_LWAL0009: TemplateType = 299;
pub const TemplateType_TEMPLATE_LWAL0010: TemplateType = 300;
pub const TemplateType_TEMPLATE_LWAL0011: TemplateType = 301;
pub const TemplateType_TEMPLATE_LWAL0012: TemplateType = 302;
pub const TemplateType_TEMPLATE_LWAL0013: TemplateType = 303;
pub const TemplateType_TEMPLATE_LWAL0014: TemplateType = 304;
pub const TemplateType_TEMPLATE_LWAL0015: TemplateType = 305;
pub const TemplateType_TEMPLATE_LWAL0016: TemplateType = 306;
pub const TemplateType_TEMPLATE_LWAL0017: TemplateType = 307;
pub const TemplateType_TEMPLATE_LWAL0018: TemplateType = 308;
pub const TemplateType_TEMPLATE_LWAL0019: TemplateType = 309;
pub const TemplateType_TEMPLATE_LWAL0020: TemplateType = 310;
pub const TemplateType_TEMPLATE_LWAL0021: TemplateType = 311;
pub const TemplateType_TEMPLATE_LWAL0022: TemplateType = 312;
pub const TemplateType_TEMPLATE_LWAL0023: TemplateType = 313;
pub const TemplateType_TEMPLATE_LWAL0024: TemplateType = 314;
pub const TemplateType_TEMPLATE_LWAL0025: TemplateType = 315;
pub const TemplateType_TEMPLATE_LWAL0026: TemplateType = 316;
pub const TemplateType_TEMPLATE_LWAL0027: TemplateType = 317;
pub const TemplateType_TEMPLATE_STRP0001: TemplateType = 318;
pub const TemplateType_TEMPLATE_STRP0002: TemplateType = 319;
pub const TemplateType_TEMPLATE_STRP0003: TemplateType = 320;
pub const TemplateType_TEMPLATE_STRP0004: TemplateType = 321;
pub const TemplateType_TEMPLATE_STRP0005: TemplateType = 322;
pub const TemplateType_TEMPLATE_STRP0006: TemplateType = 323;
pub const TemplateType_TEMPLATE_STRP0007: TemplateType = 324;
pub const TemplateType_TEMPLATE_STRP0008: TemplateType = 325;
pub const TemplateType_TEMPLATE_STRP0009: TemplateType = 326;
pub const TemplateType_TEMPLATE_STRP0010: TemplateType = 327;
pub const TemplateType_TEMPLATE_STRP0011: TemplateType = 328;
pub const TemplateType_TEMPLATE_WALL0001: TemplateType = 329;
pub const TemplateType_TEMPLATE_WALL0002: TemplateType = 330;
pub const TemplateType_TEMPLATE_WALL0003: TemplateType = 331;
pub const TemplateType_TEMPLATE_WALL0004: TemplateType = 332;
pub const TemplateType_TEMPLATE_WALL0005: TemplateType = 333;
pub const TemplateType_TEMPLATE_WALL0006: TemplateType = 334;
pub const TemplateType_TEMPLATE_WALL0007: TemplateType = 335;
pub const TemplateType_TEMPLATE_WALL0008: TemplateType = 336;
pub const TemplateType_TEMPLATE_WALL0009: TemplateType = 337;
pub const TemplateType_TEMPLATE_WALL0010: TemplateType = 338;
pub const TemplateType_TEMPLATE_WALL0011: TemplateType = 339;
pub const TemplateType_TEMPLATE_WALL0012: TemplateType = 340;
pub const TemplateType_TEMPLATE_WALL0013: TemplateType = 341;
pub const TemplateType_TEMPLATE_WALL0014: TemplateType = 342;
pub const TemplateType_TEMPLATE_WALL0015: TemplateType = 343;
pub const TemplateType_TEMPLATE_WALL0016: TemplateType = 344;
pub const TemplateType_TEMPLATE_WALL0017: TemplateType = 345;
pub const TemplateType_TEMPLATE_WALL0018: TemplateType = 346;
pub const TemplateType_TEMPLATE_WALL0019: TemplateType = 347;
pub const TemplateType_TEMPLATE_WALL0020: TemplateType = 348;
pub const TemplateType_TEMPLATE_WALL0021: TemplateType = 349;
pub const TemplateType_TEMPLATE_WALL0022: TemplateType = 350;
pub const TemplateType_TEMPLATE_WALL0023: TemplateType = 351;
pub const TemplateType_TEMPLATE_WALL0024: TemplateType = 352;
pub const TemplateType_TEMPLATE_WALL0025: TemplateType = 353;
pub const TemplateType_TEMPLATE_WALL0026: TemplateType = 354;
pub const TemplateType_TEMPLATE_WALL0027: TemplateType = 355;
pub const TemplateType_TEMPLATE_WALL0028: TemplateType = 356;
pub const TemplateType_TEMPLATE_WALL0029: TemplateType = 357;
pub const TemplateType_TEMPLATE_WALL0030: TemplateType = 358;
pub const TemplateType_TEMPLATE_WALL0031: TemplateType = 359;
pub const TemplateType_TEMPLATE_WALL0032: TemplateType = 360;
pub const TemplateType_TEMPLATE_WALL0033: TemplateType = 361;
pub const TemplateType_TEMPLATE_WALL0034: TemplateType = 362;
pub const TemplateType_TEMPLATE_WALL0035: TemplateType = 363;
pub const TemplateType_TEMPLATE_WALL0036: TemplateType = 364;
pub const TemplateType_TEMPLATE_WALL0037: TemplateType = 365;
pub const TemplateType_TEMPLATE_WALL0038: TemplateType = 366;
pub const TemplateType_TEMPLATE_WALL0039: TemplateType = 367;
pub const TemplateType_TEMPLATE_WALL0040: TemplateType = 368;
pub const TemplateType_TEMPLATE_WALL0041: TemplateType = 369;
pub const TemplateType_TEMPLATE_WALL0042: TemplateType = 370;
pub const TemplateType_TEMPLATE_WALL0043: TemplateType = 371;
pub const TemplateType_TEMPLATE_WALL0044: TemplateType = 372;
pub const TemplateType_TEMPLATE_WALL0045: TemplateType = 373;
pub const TemplateType_TEMPLATE_WALL0046: TemplateType = 374;
pub const TemplateType_TEMPLATE_WALL0047: TemplateType = 375;
pub const TemplateType_TEMPLATE_WALL0048: TemplateType = 376;
pub const TemplateType_TEMPLATE_WALL0049: TemplateType = 377;
pub const TemplateType_TEMPLATE_BRIDGE1H: TemplateType = 378;
pub const TemplateType_TEMPLATE_BRIDGE2H: TemplateType = 379;
pub const TemplateType_TEMPLATE_BRIDGE_1AX: TemplateType = 380;
pub const TemplateType_TEMPLATE_BRIDGE_2AX: TemplateType = 381;
pub const TemplateType_TEMPLATE_BRIDGE1X: TemplateType = 382;
pub const TemplateType_TEMPLATE_BRIDGE2X: TemplateType = 383;
pub const TemplateType_TEMPLATE_XTRA0001: TemplateType = 384;
pub const TemplateType_TEMPLATE_XTRA0002: TemplateType = 385;
pub const TemplateType_TEMPLATE_XTRA0003: TemplateType = 386;
pub const TemplateType_TEMPLATE_XTRA0004: TemplateType = 387;
pub const TemplateType_TEMPLATE_XTRA0005: TemplateType = 388;
pub const TemplateType_TEMPLATE_XTRA0006: TemplateType = 389;
pub const TemplateType_TEMPLATE_XTRA0007: TemplateType = 390;
pub const TemplateType_TEMPLATE_XTRA0008: TemplateType = 391;
pub const TemplateType_TEMPLATE_XTRA0009: TemplateType = 392;
pub const TemplateType_TEMPLATE_XTRA0010: TemplateType = 393;
pub const TemplateType_TEMPLATE_XTRA0011: TemplateType = 394;
pub const TemplateType_TEMPLATE_XTRA0012: TemplateType = 395;
pub const TemplateType_TEMPLATE_XTRA0013: TemplateType = 396;
pub const TemplateType_TEMPLATE_XTRA0014: TemplateType = 397;
pub const TemplateType_TEMPLATE_XTRA0015: TemplateType = 398;
pub const TemplateType_TEMPLATE_XTRA0016: TemplateType = 399;
pub const TemplateType_TEMPLATE_HILL01: TemplateType = 400;
pub const TemplateType_TEMPLATE_COUNT: TemplateType = 401;
pub const TemplateType_TEMPLATE_NONE: TemplateType = 65535;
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
pub unsafe fn operator_bitand_4(mut a: ThreatType, mut b: i32) -> ThreatType {
    return (((a as i32) & (b)) as ThreatType);
}
pub unsafe fn operator_bitor_5(mut a: ThreatType, mut b: i32) -> ThreatType {
    return (((a as i32) | (b)) as ThreatType);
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
pub type TEventType = u8;
pub const TEventType_TEVENT_NONE: TEventType = 0;
pub const TEventType_TEVENT_PLAYER_ENTERED: TEventType = 1;
pub const TEventType_TEVENT_SPIED: TEventType = 2;
pub const TEventType_TEVENT_THIEVED: TEventType = 3;
pub const TEventType_TEVENT_DISCOVERED: TEventType = 4;
pub const TEventType_TEVENT_HOUSE_DISCOVERED: TEventType = 5;
pub const TEventType_TEVENT_ATTACKED: TEventType = 6;
pub const TEventType_TEVENT_DESTROYED: TEventType = 7;
pub const TEventType_TEVENT_ANY: TEventType = 8;
pub const TEventType_TEVENT_UNITS_DESTROYED: TEventType = 9;
pub const TEventType_TEVENT_BUILDINGS_DESTROYED: TEventType = 10;
pub const TEventType_TEVENT_ALL_DESTROYED: TEventType = 11;
pub const TEventType_TEVENT_CREDITS: TEventType = 12;
pub const TEventType_TEVENT_TIME: TEventType = 13;
pub const TEventType_TEVENT_MISSION_TIMER_EXPIRED: TEventType = 14;
pub const TEventType_TEVENT_NBUILDINGS_DESTROYED: TEventType = 15;
pub const TEventType_TEVENT_NUNITS_DESTROYED: TEventType = 16;
pub const TEventType_TEVENT_NOFACTORIES: TEventType = 17;
pub const TEventType_TEVENT_EVAC_CIVILIAN: TEventType = 18;
pub const TEventType_TEVENT_BUILD: TEventType = 19;
pub const TEventType_TEVENT_BUILD_UNIT: TEventType = 20;
pub const TEventType_TEVENT_BUILD_INFANTRY: TEventType = 21;
pub const TEventType_TEVENT_BUILD_AIRCRAFT: TEventType = 22;
pub const TEventType_TEVENT_LEAVES_MAP: TEventType = 23;
pub const TEventType_TEVENT_ENTERS_ZONE: TEventType = 24;
pub const TEventType_TEVENT_CROSS_HORIZONTAL: TEventType = 25;
pub const TEventType_TEVENT_CROSS_VERTICAL: TEventType = 26;
pub const TEventType_TEVENT_GLOBAL_SET: TEventType = 27;
pub const TEventType_TEVENT_GLOBAL_CLEAR: TEventType = 28;
pub const TEventType_TEVENT_FAKES_DESTROYED: TEventType = 29;
pub const TEventType_TEVENT_LOW_POWER: TEventType = 30;
pub const TEventType_TEVENT_ALL_BRIDGES_DESTROYED: TEventType = 31;
pub const TEventType_TEVENT_BUILDING_EXISTS: TEventType = 32;
pub const TEventType_TEVENT_COUNT: TEventType = 33;
pub const TEventType_TEVENT_FIRST: TEventType = 0;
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
pub const DoType_DO_GUN_DEATH: DoType = 11;
pub const DoType_DO_EXPLOSION_DEATH: DoType = 12;
pub const DoType_DO_EXPLOSION2_DEATH: DoType = 13;
pub const DoType_DO_GRENADE_DEATH: DoType = 14;
pub const DoType_DO_FIRE_DEATH: DoType = 15;
pub const DoType_DO_GESTURE1: DoType = 16;
pub const DoType_DO_SALUTE1: DoType = 17;
pub const DoType_DO_GESTURE2: DoType = 18;
pub const DoType_DO_SALUTE2: DoType = 19;
pub const DoType_DO_DOG_MAUL: DoType = 20;
pub const DoType_DO_COUNT: DoType = 21;
pub const DoType_DO_FIRST: DoType = 0;
pub type FearType = u8;
pub const FearType_FEAR_NONE: FearType = 0;
pub const FearType_FEAR_ANXIOUS: FearType = 10;
pub const FearType_FEAR_SCARED: FearType = 100;
pub const FearType_FEAR_PANIC: FearType = 200;
pub const FearType_FEAR_MAXIMUM: FearType = 255;
pub unsafe fn operator_post_dec_6(mut value: *mut FearType, mut _a1: i32) -> *mut FearType {
    (*value) = ((((*value) as i32) - (1)) as FearType);
    return &mut (*value);
}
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
pub type VocType = i16;
pub const VocType_VOC_NONE: VocType = -1;
pub const VocType_VOC_GIRL_OKAY: VocType = 0;
pub const VocType_VOC_GIRL_YEAH: VocType = 1;
pub const VocType_VOC_GUY_OKAY: VocType = 2;
pub const VocType_VOC_GUY_YEAH: VocType = 3;
pub const VocType_VOC_MINELAY1: VocType = 4;
pub const VocType_VOC_ACKNOWL: VocType = 5;
pub const VocType_VOC_AFFIRM: VocType = 6;
pub const VocType_VOC_AWAIT: VocType = 7;
pub const VocType_VOC_ENG_AFFIRM: VocType = 8;
pub const VocType_VOC_ENG_ENG: VocType = 9;
pub const VocType_VOC_NO_PROB: VocType = 10;
pub const VocType_VOC_READY: VocType = 11;
pub const VocType_VOC_REPORT: VocType = 12;
pub const VocType_VOC_RIGHT_AWAY: VocType = 13;
pub const VocType_VOC_ROGER: VocType = 14;
pub const VocType_VOC_UGOTIT: VocType = 15;
pub const VocType_VOC_VEHIC: VocType = 16;
pub const VocType_VOC_YESSIR: VocType = 17;
pub const VocType_VOC_SCREAM1: VocType = 18;
pub const VocType_VOC_SCREAM3: VocType = 19;
pub const VocType_VOC_SCREAM4: VocType = 20;
pub const VocType_VOC_SCREAM5: VocType = 21;
pub const VocType_VOC_SCREAM6: VocType = 22;
pub const VocType_VOC_SCREAM7: VocType = 23;
pub const VocType_VOC_SCREAM10: VocType = 24;
pub const VocType_VOC_SCREAM11: VocType = 25;
pub const VocType_VOC_YELL1: VocType = 26;
pub const VocType_VOC_CHRONO: VocType = 27;
pub const VocType_VOC_CANNON1: VocType = 28;
pub const VocType_VOC_CANNON2: VocType = 29;
pub const VocType_VOC_IRON1: VocType = 30;
pub const VocType_VOC_ENG_MOVEOUT: VocType = 31;
pub const VocType_VOC_SONAR: VocType = 32;
pub const VocType_VOC_SANDBAG: VocType = 33;
pub const VocType_VOC_MINEBLOW: VocType = 34;
pub const VocType_VOC_CHUTE1: VocType = 35;
pub const VocType_VOC_DOG_BARK: VocType = 36;
pub const VocType_VOC_DOG_WHINE: VocType = 37;
pub const VocType_VOC_DOG_GROWL2: VocType = 38;
pub const VocType_VOC_FIRE_LAUNCH: VocType = 39;
pub const VocType_VOC_FIRE_EXPLODE: VocType = 40;
pub const VocType_VOC_GRENADE_TOSS: VocType = 41;
pub const VocType_VOC_GUN_5: VocType = 42;
pub const VocType_VOC_GUN_7: VocType = 43;
pub const VocType_VOC_ENG_YES: VocType = 44;
pub const VocType_VOC_GUN_RIFLE: VocType = 45;
pub const VocType_VOC_HEAL: VocType = 46;
pub const VocType_VOC_DOOR: VocType = 47;
pub const VocType_VOC_INVULNERABLE: VocType = 48;
pub const VocType_VOC_KABOOM1: VocType = 49;
pub const VocType_VOC_KABOOM12: VocType = 50;
pub const VocType_VOC_KABOOM15: VocType = 51;
pub const VocType_VOC_SPLASH: VocType = 52;
pub const VocType_VOC_KABOOM22: VocType = 53;
pub const VocType_VOC_AACANON3: VocType = 54;
pub const VocType_VOC_TANYA_DIE: VocType = 55;
pub const VocType_VOC_GUN_5F: VocType = 56;
pub const VocType_VOC_MISSILE_1: VocType = 57;
pub const VocType_VOC_MISSILE_2: VocType = 58;
pub const VocType_VOC_MISSILE_3: VocType = 59;
pub const VocType_VOC_x6: VocType = 60;
pub const VocType_VOC_GUN_5R: VocType = 61;
pub const VocType_VOC_BEEP: VocType = 62;
pub const VocType_VOC_CLICK: VocType = 63;
pub const VocType_VOC_SILENCER: VocType = 64;
pub const VocType_VOC_CANNON6: VocType = 65;
pub const VocType_VOC_CANNON7: VocType = 66;
pub const VocType_VOC_TORPEDO: VocType = 67;
pub const VocType_VOC_CANNON8: VocType = 68;
pub const VocType_VOC_TESLA_POWER_UP: VocType = 69;
pub const VocType_VOC_TESLA_ZAP: VocType = 70;
pub const VocType_VOC_SQUISH: VocType = 71;
pub const VocType_VOC_SCOLD: VocType = 72;
pub const VocType_VOC_RADAR_ON: VocType = 73;
pub const VocType_VOC_RADAR_OFF: VocType = 74;
pub const VocType_VOC_PLACE_BUILDING_DOWN: VocType = 75;
pub const VocType_VOC_KABOOM30: VocType = 76;
pub const VocType_VOC_KABOOM25: VocType = 77;
pub const VocType_VOC_x7: VocType = 78;
pub const VocType_VOC_DOG_HURT: VocType = 79;
pub const VocType_VOC_DOG_YES: VocType = 80;
pub const VocType_VOC_CRUMBLE: VocType = 81;
pub const VocType_VOC_MONEY_UP: VocType = 82;
pub const VocType_VOC_MONEY_DOWN: VocType = 83;
pub const VocType_VOC_CONSTRUCTION: VocType = 84;
pub const VocType_VOC_GAME_CLOSED: VocType = 85;
pub const VocType_VOC_INCOMING_MESSAGE: VocType = 86;
pub const VocType_VOC_SYS_ERROR: VocType = 87;
pub const VocType_VOC_OPTIONS_CHANGED: VocType = 88;
pub const VocType_VOC_GAME_FORMING: VocType = 89;
pub const VocType_VOC_PLAYER_LEFT: VocType = 90;
pub const VocType_VOC_PLAYER_JOINED: VocType = 91;
pub const VocType_VOC_DEPTH_CHARGE: VocType = 92;
pub const VocType_VOC_CASHTURN: VocType = 93;
pub const VocType_VOC_TANYA_CHEW: VocType = 94;
pub const VocType_VOC_TANYA_ROCK: VocType = 95;
pub const VocType_VOC_TANYA_LAUGH: VocType = 96;
pub const VocType_VOC_TANYA_SHAKE: VocType = 97;
pub const VocType_VOC_TANYA_CHING: VocType = 98;
pub const VocType_VOC_TANYA_GOT: VocType = 99;
pub const VocType_VOC_TANYA_KISS: VocType = 100;
pub const VocType_VOC_TANYA_THERE: VocType = 101;
pub const VocType_VOC_TANYA_GIVE: VocType = 102;
pub const VocType_VOC_TANYA_YEA: VocType = 103;
pub const VocType_VOC_TANYA_YES: VocType = 104;
pub const VocType_VOC_TANYA_WHATS: VocType = 105;
pub const VocType_VOC_WALLKILL2: VocType = 106;
pub const VocType_VOC_x8: VocType = 107;
pub const VocType_VOC_TRIPLE_SHOT: VocType = 108;
pub const VocType_VOC_SUBSHOW: VocType = 109;
pub const VocType_VOC_E_AH: VocType = 110;
pub const VocType_VOC_E_OK: VocType = 111;
pub const VocType_VOC_E_YES: VocType = 112;
pub const VocType_VOC_TRIP_MINE: VocType = 113;
pub const VocType_VOC_SPY_COMMANDER: VocType = 114;
pub const VocType_VOC_SPY_YESSIR: VocType = 115;
pub const VocType_VOC_SPY_INDEED: VocType = 116;
pub const VocType_VOC_SPY_ONWAY: VocType = 117;
pub const VocType_VOC_SPY_KING: VocType = 118;
pub const VocType_VOC_MED_REPORTING: VocType = 119;
pub const VocType_VOC_MED_YESSIR: VocType = 120;
pub const VocType_VOC_MED_AFFIRM: VocType = 121;
pub const VocType_VOC_MED_MOVEOUT: VocType = 122;
pub const VocType_VOC_BEEP_SELECT: VocType = 123;
pub const VocType_VOC_THIEF_YEA: VocType = 124;
pub const VocType_VOC_ANTDIE: VocType = 125;
pub const VocType_VOC_ANTBITE: VocType = 126;
pub const VocType_VOC_THIEF_MOVEOUT: VocType = 127;
pub const VocType_VOC_THIEF_OKAY: VocType = 128;
pub const VocType_VOC_x11: VocType = 129;
pub const VocType_VOC_THIEF_WHAT: VocType = 130;
pub const VocType_VOC_THIEF_AFFIRM: VocType = 131;
pub const VocType_VOC_STAVCMDR: VocType = 132;
pub const VocType_VOC_STAVCRSE: VocType = 133;
pub const VocType_VOC_STAVYES: VocType = 134;
pub const VocType_VOC_STAVMOV: VocType = 135;
pub const VocType_VOC_BUZZY1: VocType = 136;
pub const VocType_VOC_RAMBO1: VocType = 137;
pub const VocType_VOC_RAMBO2: VocType = 138;
pub const VocType_VOC_RAMBO3: VocType = 139;
pub const VocType_VOC_MECHYES1: VocType = 140;
pub const VocType_VOC_MECHHOWDY1: VocType = 141;
pub const VocType_VOC_MECHRISE1: VocType = 142;
pub const VocType_VOC_MECHHUH1: VocType = 143;
pub const VocType_VOC_MECHHEAR1: VocType = 144;
pub const VocType_VOC_MECHLAFF1: VocType = 145;
pub const VocType_VOC_MECHBOSS1: VocType = 146;
pub const VocType_VOC_MECHYEEHAW1: VocType = 147;
pub const VocType_VOC_MECHHOTDIG1: VocType = 148;
pub const VocType_VOC_MECHWRENCH1: VocType = 149;
pub const VocType_VOC_STBURN1: VocType = 150;
pub const VocType_VOC_STCHRGE1: VocType = 151;
pub const VocType_VOC_STCRISP1: VocType = 152;
pub const VocType_VOC_STDANCE1: VocType = 153;
pub const VocType_VOC_STJUICE1: VocType = 154;
pub const VocType_VOC_STJUMP1: VocType = 155;
pub const VocType_VOC_STLIGHT1: VocType = 156;
pub const VocType_VOC_STPOWER1: VocType = 157;
pub const VocType_VOC_STSHOCK1: VocType = 158;
pub const VocType_VOC_STYES1: VocType = 159;
pub const VocType_VOC_CHRONOTANK1: VocType = 160;
pub const VocType_VOC_MECH_FIXIT1: VocType = 161;
pub const VocType_VOC_MAD_CHARGE: VocType = 162;
pub const VocType_VOC_MAD_EXPLODE: VocType = 163;
pub const VocType_VOC_SHOCK_TROOP1: VocType = 164;
pub const VocType_VOC_BEACON: VocType = 165;
pub const VocType_VOC_COUNT: VocType = 166;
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
pub unsafe fn operator_post_inc_7(mut value: *mut HousesType, mut _a1: i32) -> *mut HousesType {
    (*value) = ((((*value) as i32) + (1)) as HousesType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_8(mut value: *mut StructType, mut _a1: i32) -> *mut StructType {
    (*value) = ((((*value) as i32) + (1)) as StructType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_9(mut value: *mut UnitType, mut _a1: i32) -> *mut UnitType {
    (*value) = ((((*value) as i32) + (1)) as UnitType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_10(mut value: *mut InfantryType, mut _a1: i32) -> *mut InfantryType {
    (*value) = ((((*value) as i32) + (1)) as InfantryType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_11(mut value: *mut AircraftType, mut _a1: i32) -> *mut AircraftType {
    (*value) = ((((*value) as i32) + (1)) as AircraftType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_12(mut value: *mut ZoneType, mut _a1: i32) -> *mut ZoneType {
    (*value) = ((((*value) as i32) + (1)) as ZoneType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_13(mut value: *mut UrgencyType, mut _a1: i32) -> *mut UrgencyType {
    (*value) = ((((*value) as i32) + (1)) as UrgencyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_14(mut value: *mut FacingType, mut _a1: i32) -> *mut FacingType {
    (*value) = ((((*value) as i32) + (1)) as FacingType);
    return &mut (*value);
}
pub unsafe fn operator_add_15(mut a: FacingType, mut b: FacingType) -> FacingType {
    return (((a as i32) + (b as i32)) as FacingType);
}
pub unsafe fn operator_add_16(mut a: FacingType, mut b: i32) -> FacingType {
    return (((a as i32) + (b)) as FacingType);
}
pub unsafe fn operator_post_dec_17(mut value: *mut FacingType, mut _a1: i32) -> *mut FacingType {
    (*value) = ((((*value) as i32) - (1)) as FacingType);
    return &mut (*value);
}
pub unsafe fn operator_post_dec_18(mut value: *mut UrgencyType, mut _a1: i32) -> *mut UrgencyType {
    (*value) = ((((*value) as i32) - (1)) as UrgencyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_19(mut value: *mut StrategyType, mut _a1: i32) -> *mut StrategyType {
    (*value) = ((((*value) as i32) + (1)) as StrategyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_20(mut value: *mut DiffType, mut _a1: i32) -> *mut DiffType {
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
struct PRECISION_21_SyncCell<T>(T);
impl<T> std::ops::Deref for PRECISION_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PRECISION_21_SyncCell<T> {}
unsafe impl<T> Send for PRECISION_21_SyncCell<T> {}

unsafe fn __static_init_PRECISION_21() -> PRECISION_21_SyncCell<u32> {
    PRECISION_21_SyncCell(unsafe {  (((1) << (16)) as u32)
    })
}

/// The static, initialised exactly once.
pub static PRECISION_21: std::sync::OnceLock<PRECISION_21_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_21_get() -> &'static u32 {
    &PRECISION_21.get_or_init(|| unsafe { __static_init_PRECISION_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_21_get_mut() -> &'static mut u32 {
    let cell = PRECISION_21.get_or_init(|| unsafe { __static_init_PRECISION_21() });
    &mut (*(cell as *const PRECISION_21_SyncCell<u32> as *mut PRECISION_21_SyncCell<u32>)).0
}
pub unsafe fn operator_mul_22(mut lvalue: i32, rvalue: *const fixed) -> i32 {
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
pub unsafe fn operator_div_23(mut lvalue: i32, rvalue: *const fixed) -> i32 {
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
pub unsafe fn operator_add_24(mut lvalue: i32, rvalue: *const fixed) -> i32 {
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
pub unsafe fn operator_sub_25(mut lvalue: i32, rvalue: *const fixed) -> i32 {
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
pub unsafe fn operator_lt_26(mut lvalue: u32, rvalue: *const fixed) -> bool {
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
pub unsafe fn operator_gt_27(mut lvalue: u32, rvalue: *const fixed) -> bool {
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
pub unsafe fn operator_le_28(mut lvalue: u32, rvalue: *const fixed) -> bool {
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
pub unsafe fn operator_ge_29(mut lvalue: u32, rvalue: *const fixed) -> bool {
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
pub unsafe fn operator_eq_30(mut lvalue: u32, rvalue: *const fixed) -> bool {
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
pub unsafe fn operator_ne_31(mut lvalue: u32, rvalue: *const fixed) -> bool {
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
pub unsafe fn operator_mul_assign_32(lvalue: *mut i32, rvalue: *const fixed) -> i32 {
    (*lvalue) = (unsafe {
        let _lvalue: i32 = (*lvalue);
        operator_mul_22(_lvalue, rvalue)
    });
    return (*lvalue);
}
pub unsafe fn operator_div_assign_33(lvalue: *mut i32, rvalue: *const fixed) -> i32 {
    (*lvalue) = (unsafe {
        let _lvalue: i32 = (*lvalue);
        operator_div_23(_lvalue, rvalue)
    });
    return (*lvalue);
}
pub unsafe fn operator_add_assign_34(lvalue: *mut i32, rvalue: *const fixed) -> i32 {
    (*lvalue) = (unsafe {
        let _lvalue: i32 = (*lvalue);
        operator_add_24(_lvalue, rvalue)
    });
    return (*lvalue);
}
pub unsafe fn operator_sub_assign_35(lvalue: *mut i32, rvalue: *const fixed) -> i32 {
    (*lvalue) = (unsafe {
        let _lvalue: i32 = (*lvalue);
        operator_sub_25(_lvalue, rvalue)
    });
    return (*lvalue);
}
pub unsafe fn Round_Up_36(__return: *mut fixed, mut value: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Round_Up(&raw mut temp) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Round_Down_37(__return: *mut fixed, mut value: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Round_Down(&raw mut temp) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Round_38(__return: *mut fixed, mut value: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Round(&raw mut temp) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Saturate_39(__return: *mut fixed, mut value: *const fixed, mut capvalue: u32) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Saturate_43(&raw mut temp, capvalue) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Saturate_40(__return: *mut fixed, mut value: *const fixed, capvalue: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Saturate_44(&raw mut temp, capvalue) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Sub_Saturate_41(__return: *mut fixed, mut value: *const fixed, mut capvalue: u32) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Sub_Saturate_45(&raw mut temp, capvalue) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Sub_Saturate_42(__return: *mut fixed, mut value: *const fixed, capvalue: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Sub_Saturate_46(&raw mut temp, capvalue) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Inverse_43(__return: *mut fixed, mut value: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Inverse(&raw mut temp) });
    std::ptr::write(__return, temp);;
    return;
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_50 {
    pub Whole: u16,
    pub Fraction: u16,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union anon_49 {
    pub Composite: anon_50,
    pub Raw: u32,
}
impl Default for anon_49 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]

#[derive(Copy, Clone)]
pub struct fixed {
    Data: anon_49,
}
impl fixed {
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Data).write(<anon_49>::default());
        (*this).Data.Composite.Fraction = 0_u16;
        (*this).Data.Composite.Whole = (value as u16);
    }
    pub unsafe fn construct_2(this: *mut Self, mut value: u32) {
        (&raw mut (*this).Data).write(<anon_49>::default());
        (*this).Data.Composite.Fraction = 0_u16;
        (*this).Data.Composite.Whole = (value as u16);
    }
    pub unsafe fn construct_3(this: *mut Self, mut value: f32) {
        (&raw mut (*this).Data).write(<anon_49>::default());
        value += ((1_f32)
            / (((*PRECISION_21_get_mut()) << (1)) as f32));
        (*this).Data.Composite.Fraction = ((((value) - (((value as u16) as i32) as f32))
            * ((*PRECISION_21_get_mut()) as f32))
            as u16);
        (*this).Data.Composite.Whole = (value as u16);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Data.Raw as u64).wrapping_add(
            (((*PRECISION_21_get_mut()) >> (1)) as u64),
        ))
        .wrapping_div(((*PRECISION_21_get_mut()) as u64)))
            as u32);
    }
    pub unsafe fn operator_mul_assign_9(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Data.Raw = (((((*this).Data.Raw as u64).wrapping_mul(((*rvalue).Data.Raw as u64)))
            .wrapping_div(((*PRECISION_21_get_mut()) as u64)))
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
                != (*PRECISION_21_get_mut()))
        {
            (*this).Data.Raw = ((((((*this).Data.Raw as u64).wrapping_mul(
                ((*PRECISION_21_get_mut()) as u64),
            ))
            .wrapping_add(
                (((*PRECISION_21_get_mut()) >> (1)) as u64),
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
                .wrapping_mul((*PRECISION_21_get_mut()))));
    }
    pub unsafe fn operator_gt_35(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            > ((rvalue as u32)
                .wrapping_mul((*PRECISION_21_get_mut()))));
    }
    pub unsafe fn operator_le_36(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            <= ((rvalue as u32)
                .wrapping_mul((*PRECISION_21_get_mut()))));
    }
    pub unsafe fn operator_ge_37(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            >= ((rvalue as u32)
                .wrapping_mul((*PRECISION_21_get_mut()))));
    }
    pub unsafe fn operator_eq_38(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            == ((rvalue as u32)
                .wrapping_mul((*PRECISION_21_get_mut()))));
    }
    pub unsafe fn operator_ne_39(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            != ((rvalue as u32)
                .wrapping_mul((*PRECISION_21_get_mut()))));
    }
    pub unsafe fn Round_Up(this: *mut Self) {
        (*this).Data.Raw = ((*this).Data.Raw).wrapping_add(
            (((*PRECISION_21_get_mut())
                .wrapping_sub((1_u32 as u32))) as u32),
        );
        (*this).Data.Composite.Fraction = 0_u16;
    }
    pub unsafe fn Round_Down(this: *mut Self) {
        (*this).Data.Composite.Fraction = 0_u16;
    }
    pub unsafe fn Round(this: *mut Self) {
        if (((*this).Data.Composite.Fraction as u32)
            >= ((*PRECISION_21_get_mut()) >> (1)))
        {
            (unsafe { fixed::Round_Up(this) });
        }
        (unsafe { fixed::Round_Down(this) });
    }
    pub unsafe fn Saturate_43(this: *mut Self, mut capvalue: u32) {
        if (((*this).Data.Raw)
            > ((capvalue)
                .wrapping_mul((*PRECISION_21_get_mut()))))
        {
            (*this).Data.Raw = (capvalue)
                .wrapping_mul((*PRECISION_21_get_mut()));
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
                .wrapping_mul((*PRECISION_21_get_mut()))))
        {
            (*this).Data.Raw = ((capvalue)
                .wrapping_mul((*PRECISION_21_get_mut())))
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
pub unsafe fn Coord_Move_51(mut coord: u32, mut dir: DirType, mut distance: i32) -> u32 {
    return (coord);
}
pub unsafe fn Lepton_To_Cell_52(mut lepton: i32) -> i32 {
    return ((lepton) >> (8));
}
pub unsafe fn Distance_53(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) -> i32 {
    let mut dx: i32 = ((x1) - (x2));
    let mut dy: i32 = ((y1) - (y2));
    return (((dx) * (dx)) + ((dy) * (dy)));
}
pub unsafe fn Sim_Random_Pick_54(mut low: VocType, mut high: VocType) -> VocType {
    return (low);
}
pub unsafe fn Sim_Random_Pick_55(mut low: i32, mut high: i32) -> i32 {
    return (low);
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
        (*this).Started = (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_60));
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
            - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_60)) - ((*this).Started)));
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
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_60)) as u32);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_60)) as u32);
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
            .write(((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_60)) as u32));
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
            let mut value: u32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_60))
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
        (*this).Started = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_60)) as u32);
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
    pub unsafe fn operator_assign_12(
        this: *mut Self,
        mut ptr: *mut TriggerClass,
    ) -> *mut CCPtr_TriggerClass_ {
        (*this).Ptr = ptr;
        return &mut (*this);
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
pub struct CCPtr_UnitTypeClass_ {
    pub Ptr: *mut UnitTypeClass,
}
impl CCPtr_UnitTypeClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut ptr: *mut UnitTypeClass) {
        (&raw mut (*this).Ptr).write(ptr);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_InfantryTypeClass_ {
    pub Ptr: *mut InfantryTypeClass,
}
impl CCPtr_InfantryTypeClass_ {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Ptr).write(std::ptr::null_mut());
    }
    pub unsafe fn construct_2(this: *mut Self, mut ptr: *mut InfantryTypeClass) {
        (&raw mut (*this).Ptr).write(ptr);
    }
    pub unsafe fn operator_deref(this: *const Self) -> *mut InfantryTypeClass {
        return &mut (*(*this).Ptr);
    }
    pub unsafe fn operator_arrow(this: *const Self) -> *mut InfantryTypeClass {
        return ((*this).Ptr);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (!(((*this).Ptr).is_null()));
    }
}
pub type anon_61 = u32;
pub const anon_61_ANIMATION_STAGES: anon_61 = 102;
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
    pub Frame: i32,
    pub Count: u8,
    pub Jump: u8,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DoStruct {
    /// Packed bitfields: Interrupt bits 0..1, IsMobile bits 1..2, RandomStart bits 2..3.
    pub Bits_Interrupt: u32,
    pub Rate: u8,
}
impl DoStruct {
    #[inline]
    pub fn get_Interrupt(&self) -> u32 {
        (((self.Bits_Interrupt >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_Interrupt(&mut self, value: u32) {
        self.Bits_Interrupt = (self.Bits_Interrupt & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsMobile(&self) -> u32 {
        (((self.Bits_Interrupt >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMobile(&mut self, value: u32) {
        self.Bits_Interrupt = (self.Bits_Interrupt & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_RandomStart(&self) -> u32 {
        (((self.Bits_Interrupt >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_RandomStart(&mut self, value: u32) {
        self.Bits_Interrupt = (self.Bits_Interrupt & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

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
pub const LayerType_LAYER_COUNT: LayerType = 2;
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
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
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
pub type anon_62 = u32;
pub const anon_62_IS_CLOSED: anon_62 = 0;
pub const anon_62_IS_OPENING: anon_62 = 1;
pub const anon_62_IS_OPEN: anon_62 = 2;
pub const anon_62_IS_CLOSING: anon_62 = 3;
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
    pub State: anon_62,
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
        return (((*this).State as i32) == (anon_62_IS_OPEN as i32));
    }
    pub unsafe fn Is_Door_Closed(this: *const Self) -> bool {
        return (((*this).State as i32) == (anon_62_IS_CLOSED as i32));
    }
    pub unsafe fn Is_Door_Opening(this: *const Self) -> bool {
        return (((*this).State as i32) == (anon_62_IS_OPENING as i32));
    }
    pub unsafe fn Is_Door_Closing(this: *const Self) -> bool {
        return (((*this).State as i32) == (anon_62_IS_CLOSING as i32));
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
    pub State: anon_62,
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
    pub State: anon_62,
    pub Bits_IsToRedraw: u32,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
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
    pub unsafe fn As_Techno_111(this: *const Self) -> *mut TechnoClass {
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
pub type anon_64 = u32;
pub const anon_64_PATH_RETRY: anon_64 = 10;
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
    pub State: anon_62,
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
    pub State: anon_62,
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
    pub State: anon_62,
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
    pub SaveLoadPadding_UnitClass: [u8; 16],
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
    pub State: anon_62,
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
#[derive(Copy, Clone, Default)]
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
    pub DoControls: [DoInfoStruct; 21],
    pub DoControlsVirtual: [DoInfoStruct; 21],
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
pub struct DynamicVectorClass_SessionClass_SessionPlayerRecorder_ptr_ {
    Items: [*mut SessionClass_SessionPlayerRecorder; 1024],
    ActiveCount: i32,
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
pub struct DynamicVectorClass_InfantryClass_ptr_ {
    Items: [*mut InfantryClass; 1024],
    ActiveCount: i32,
}
impl DynamicVectorClass_InfantryClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Free_All(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
    pub unsafe fn Ptr_6(this: *mut Self, mut index: i32) -> *mut *mut InfantryClass {
        return &mut ((*this).Items[(index) as usize]);
    }
    pub unsafe fn ID(this: *const Self, mut object: *const c_void) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if (((&(*this).Items[(i) as usize] as *const *mut InfantryClass)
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
    pub unsafe fn Allocate(this: *mut Self) -> *mut *mut InfantryClass {
        if (((*this).ActiveCount) >= (1024)) {
            return std::ptr::null_mut();
        }
        let mut mem: *mut c_void =
            cnc_malloc(::std::mem::size_of::<InfantryClass>());
        (*this).Items[((*this).ActiveCount) as usize] = (mem as *mut InfantryClass);
        (*this).ActiveCount.postfix_inc();
        return (mem as *mut *mut InfantryClass);
    }
    pub unsafe fn Free(this: *mut Self, mut object: *mut InfantryClass) {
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
pub struct TFixedIHeapClass_InfantryTypeClass_ {
    Storage: [u8; 32768],
    ActiveCount: i32,
}
impl TFixedIHeapClass_InfantryTypeClass_ {
    pub unsafe fn operator_index_8(this: *mut Self, mut index: i32) -> *mut InfantryTypeClass {
        return &mut (*(((*this).Storage.as_mut_ptr().offset(
            ((index as usize).wrapping_mul((::std::mem::size_of::<InfantryTypeClass>() as usize)))
                as isize,
        )) as *mut InfantryTypeClass));
    }
    pub unsafe fn Ptr_10(this: *mut Self, mut index: i32) -> *mut InfantryTypeClass {
        return (((*this).Storage.as_mut_ptr().offset(
            ((index as usize).wrapping_mul((::std::mem::size_of::<InfantryTypeClass>() as usize)))
                as isize,
        )) as *mut InfantryTypeClass);
    }
}
impl Default for TFixedIHeapClass_InfantryTypeClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_InfantryTypeClass_ {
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
pub struct anon_76 {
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
    pub Occupy: anon_76,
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
        return &mut ((*this).Cells[((unsafe { Coord_Cell_77(coord) }) as u16) as usize]);
    }
    pub unsafe fn operator_index_10(this: *const Self, mut coord: u32) -> *const CellClass {
        return &((*this).Cells[((unsafe { Coord_Cell_77(coord) }) as u16) as usize]);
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
    pub InfantryDeath: i32,
    /// Packed bitfields: IsOrganic bits 0..1.
    pub Bits_IsOrganic: u32,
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

    #[inline]
    pub fn get_IsOrganic(&self) -> u32 {
        (((self.Bits_IsOrganic >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOrganic(&mut self, value: u32) {
        self.Bits_IsOrganic = (self.Bits_IsOrganic & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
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
    pub ActiveBScan: u32,
    pub ActiveUScan: u32,
    pub UScan: u32,
    pub Capacity: i32,
    pub Tiberium: i32,
    pub FlagHome: i16,
    /// Packed bitfields: IsStarted bits 0..1, IsTiberiumShort bits 1..2, IsBaseBuilding bits 2..3.
    pub Bits_IsStarted: u32,
    pub HarvestedCredits: u32,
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
    /// Packed bitfields: IsThieved bits 0..1.
    pub Bits_IsThieved: u32,
    pub RadarSpied: i32,
    pub IScan: u32,
    pub ActiveIScan: u32,
    pub ToCapture: u16,
    pub SuperWeapon: [SuperClass; 8],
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

    #[inline]
    pub fn get_IsThieved(&self) -> u32 {
        (((self.Bits_IsThieved >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsThieved(&mut self, value: u32) {
        self.Bits_IsThieved = (self.Bits_IsThieved & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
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
    pub APMineDamage: i32,
    pub BridgeStrength: i32,
    pub CloseEnoughDistance: i32,
    pub ProneDamageBias: fixed,
    pub C4Delay: fixed,
    pub RandomAnimateTime: fixed,
    pub Incoming: MPHType,
    /// Packed bitfields: IsScatter bits 0..1.
    pub Bits_IsScatter: u32,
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
    pub Waypoint: [i32; 26],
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
pub unsafe fn BStart_80(mut bench: i32) {}
pub unsafe fn BEnd_81(mut bench: i32) {}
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
pub struct DisplayClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ColorRemapEntry {
    pub RemapTable: *const c_void,
}
pub unsafe fn Lepton_To_Pixel_92(mut lepton: i32) -> i32 {
    return (lepton);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Facing32__96_SyncCell<T>(T);
impl<T> std::ops::Deref for Facing32__96_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Facing32__96_SyncCell<T> {}
unsafe impl<T> Send for Facing32__96_SyncCell<T> {}

unsafe fn __static_init_Facing32__96() -> Facing32__96_SyncCell<[u8; 256]> {
    Facing32__96_SyncCell(unsafe {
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
pub static Facing32__96: std::sync::OnceLock<Facing32__96_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Facing32__96_get() -> &'static [u8; 256] {
    &Facing32__96.get_or_init(|| unsafe { __static_init_Facing32__96() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Facing32__96_get_mut() -> &'static mut [u8; 256] {
    let cell = Facing32__96.get_or_init(|| unsafe { __static_init_Facing32__96() });
    &mut (*(cell as *const Facing32__96_SyncCell<[u8; 256]> as *mut Facing32__96_SyncCell<[u8; 256]>)).0
}
pub unsafe fn Dir_To_32_97(mut facing: DirType) -> i32 {
    return ((*Facing32__96_get_mut())[(facing as u8) as usize]
        as i32);
}
pub unsafe fn Pixel_To_Lepton_98(mut pixel: i32) -> u16 {
    return ((((((pixel) * (256)) + ((256) / (2)))
        - (if ((pixel) < (0)) { ((256) - (1)) } else { 0 }))
        / (256)) as u16);
}
pub unsafe fn Coord_Add_99(mut coord1: u32, mut coord2: u32) -> u32 {
    let mut x: i32 = ((((((coord1) >> (16)) & (65535_u32)) as i16) as i32)
        + (((((coord2) >> (16)) & (65535_u32)) as i16) as i32));
    let mut y: i32 =
        (((((coord1) & (65535_u32)) as i16) as i32) + ((((coord2) & (65535_u32)) as i16) as i32));
    return (((((x as u16) as i32) << (16)) | ((y as u16) as i32)) as u32);
}
pub unsafe fn Coord_Snap_100(mut coord: u32) -> u32 {
    return (((coord) & (4278255360_u32)) | (8388736_u32));
}
pub unsafe fn Coord_Whole_101(mut coord: u32) -> u32 {
    return ((coord) & (4278255360_u32));
}
pub unsafe fn Coord_Fraction_102(mut coord: u32) -> u32 {
    return ((coord) & (16711935_u32));
}
pub unsafe fn XYP_Coord_104(mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        let _x: i32 = ((unsafe { Pixel_To_Lepton_98(x) }) as i32);
        let _y: i32 = ((unsafe { Pixel_To_Lepton_98(y) }) as i32);
        XY_Coord_105(_x, _y)
    });
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AdjacentCoord__106_SyncCell<T>(T);
impl<T> std::ops::Deref for AdjacentCoord__106_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AdjacentCoord__106_SyncCell<T> {}
unsafe impl<T> Send for AdjacentCoord__106_SyncCell<T> {}

unsafe fn __static_init_AdjacentCoord__106() -> AdjacentCoord__106_SyncCell<[u32; 8]> {
    AdjacentCoord__106_SyncCell(unsafe {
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
pub static AdjacentCoord__106: std::sync::OnceLock<AdjacentCoord__106_SyncCell<[u32; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCoord__106_get() -> &'static [u32; 8] {
    &AdjacentCoord__106.get_or_init(|| unsafe { __static_init_AdjacentCoord__106() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCoord__106_get_mut() -> &'static mut [u32; 8] {
    let cell = AdjacentCoord__106.get_or_init(|| unsafe { __static_init_AdjacentCoord__106() });
    &mut (*(cell as *const AdjacentCoord__106_SyncCell<[u32; 8]> as *mut AdjacentCoord__106_SyncCell<[u32; 8]>)).0
}
pub unsafe fn Adjacent_Cell_107(mut coord: u32, mut dir: FacingType) -> u32 {
    return (unsafe {
        Coord_Snap_100(
            (unsafe {
                Coord_Add_99(
                    (*AdjacentCoord__106_get_mut())
                        [((dir as i32) & (7)) as usize],
                    coord,
                )
            }),
        )
    });
}
pub unsafe fn Direction256_108(mut coord1: u32, mut coord2: u32) -> DirType {
    let mut dx: i32 = ((unsafe { Coord_X_109(coord2) }) - (unsafe { Coord_X_109(coord1) }));
    let mut dy: i32 = ((unsafe { Coord_Y_110(coord2) }) - (unsafe { Coord_Y_110(coord1) }));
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
pub unsafe fn Direction_111(mut coord1: u32, mut coord2: u32) -> DirType {
    return (unsafe { Direction256_108(coord1, coord2) });
}
pub unsafe fn Direction8_112(mut coord1: u32, mut coord2: u32) -> DirType {
    return (unsafe {
        let _x1: i32 = (unsafe { Coord_X_109(coord1) });
        let _y1: i32 = (unsafe { Coord_Y_110(coord1) });
        let _x2: i32 = (unsafe { Coord_X_109(coord2) });
        let _y2: i32 = (unsafe { Coord_Y_110(coord2) });
        Desired_Facing8_113(_x1, _y1, _x2, _y2)
    });
}
pub unsafe fn Direction_114(mut cell1: i16, mut cell2: i16) -> DirType {
    return (unsafe {
        let _coord1: u32 = (unsafe { Coord_Cell_115(cell1) });
        let _coord2: u32 = (unsafe { Coord_Cell_115(cell2) });
        Direction256_108(_coord1, _coord2)
    });
}
pub unsafe fn Direction_116(mut target: u16) -> DirType {
    let mut t: *mut TechnoClass = (unsafe { As_Techno_117(target) });
    return if !(t).is_null() {
        (unsafe { Direction256_108(0_u32, (*t).Coord) })
    } else {
        ((0) as DirType)
    };
}
pub unsafe fn Direction_118(mut object: *const ObjectClass) -> DirType {
    return if !(object).is_null() {
        (unsafe { Direction256_108(0_u32, (*object).Coord) })
    } else {
        ((0) as DirType)
    };
}
pub unsafe fn Adjacent_Cell_119(mut cell: i16, mut dir: DirType) -> i16 {
    return (unsafe {
        Coord_Cell_77(
            (unsafe {
                Adjacent_Cell_107(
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Rect {
    pub X: i32,
    pub Y: i32,
    pub W: i32,
    pub H: i32,
}
impl Rect {
    pub unsafe fn construct_1(this: *mut Self, mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).W).write(w);
        (&raw mut (*this).H).write(h);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return ((((*this).W) != (0)) || (((*this).H) != (0)));
    }
}
impl Default for Rect {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Rect = std::mem::zeroed();

                __v
            }
        }
    }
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
pub struct KeyboardClass {}
impl KeyboardClass {
    pub unsafe fn Down(this: *const Self, mut key: u16) -> bool {
        return (false);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GameOptionsClass {
    pub KeyForceMove1: i32,
    pub KeyForceMove2: i32,
}
impl Default for GameOptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GameOptionsClass = std::mem::zeroed();

                __v
            }
        }
    }
}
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
pub unsafe fn Coord_X_109(mut coord: u32) -> i32 {
    return ((((coord) >> (16)) & (65535_u32)) as i32);
}
pub unsafe fn Coord_Y_110(mut coord: u32) -> i32 {
    return ((((coord) >> (0)) & (65535_u32)) as i32);
}
pub unsafe fn Cell_X_190(mut cell: i16) -> i32 {
    return (((cell as u16) as i32) & (63));
}
pub unsafe fn Cell_Y_191(mut cell: i16) -> i32 {
    return ((((cell as u16) as i32) >> (6)) & (63));
}
pub unsafe fn XY_Cell_192(mut x: i32, mut y: i32) -> i16 {
    return (((((y) & (63)) << (6)) | ((x) & (63))) as i16);
}
pub unsafe fn XY_Coord_105(mut x: i32, mut y: i32) -> u32 {
    return (((((x) & (65535)) as u32) << (16)) | (((y) & (65535)) as u32));
}
pub unsafe fn Cell_Coord_193(mut cell: i16) -> u32 {
    return (unsafe {
        let _x: i32 = (unsafe { Cell_X_190(cell) });
        let _y: i32 = (unsafe { Cell_Y_191(cell) });
        XY_Coord_105(_x, _y)
    });
}
pub unsafe fn Coord_Cell_77(mut coord: u32) -> i16 {
    let mut value: u32 = coord;
    return (((((value) >> (8)) & (255_u32)) | (((value) >> (26)) & (63_u32))) as i16);
}
pub unsafe fn Coord_Move_194(mut coord: u32, mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        let _x: i32 = ((unsafe { Coord_X_109(coord) }) + (x));
        let _y: i32 = ((unsafe { Coord_Y_110(coord) }) + (y));
        XY_Coord_105(_x, _y)
    });
}
pub unsafe fn Cell_To_Lepton_195(mut cell: i16) -> i32 {
    return (cell as i32);
}
pub unsafe fn Random_Pick_196(mut low: FacingType, mut high: FacingType) -> FacingType {
    return (low);
}
pub unsafe fn Random_Pick_197(mut low: i32, mut high: i32) -> i32 {
    return (low);
}
pub unsafe fn Sound_Effect_198(
    mut voc: VocType,
    volume: *mut fixed,
    mut variation: i32,
    mut panvalue: i16,
    mut house: HousesType,
) -> i32 {
    return (0);
}
pub unsafe fn Sound_Effect_199(
    mut voc: VocType,
    mut coord: u32,
    mut variation: i32,
    mut house: HousesType,
) {
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut type_: StructType) -> *const BuildingTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_184))
            [(type_ as i32) as usize]);
    }
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut type_: UnitType) -> *const UnitTypeClass {
        return &(*(unsafe {
            TFixedIHeapClass_UnitTypeClass_::operator_index_8(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypes_185)),
                (type_ as i32),
            )
        }));
    }
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut type_: InfantryType) -> *const InfantryTypeClass {
        return &(*(unsafe {
            TFixedIHeapClass_InfantryTypeClass_::operator_index_8(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_186)),
                (type_ as i32),
            )
        }));
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut type_: AircraftType) -> *const AircraftTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypes_187))
            [(type_ as i32) as usize]);
    }
}
impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: HousesType) -> *const HouseTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_183))
            [(house as i32) as usize]);
    }
}
impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_189))
            [(type_ as i32) as usize]);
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
    pub State: anon_62,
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
    pub IsScanLimited: u32,
    pub IsInitiated: u32,
    pub IsNewNavCom: u32,
    pub IsPlanningToLook: u32,
    pub IsDeploying: u32,
    pub IsFiring: u32,
    pub IsRotating: u32,
    pub IsDriving: u32,
    pub IsUnloading: u32,
    pub IsFormationMove: u32,
    pub IsNavQueueLoop: u32,
    pub IsScattering: u32,
    pub IsMovingOntoBridge: u32,
    pub Speed_InfantryClass: i32,
    pub SpeedBias_InfantryClass: fixed,
    pub XFormOffset_InfantryClass: i32,
    pub YFormOffset_InfantryClass: i32,
    pub NavCom_InfantryClass: u16,
    pub SuspendedNavCom_InfantryClass: u16,
    pub NavQueue_InfantryClass: [u16; 10],
    pub Team_InfantryClass: CCPtr_TeamClass_,
    pub Group_InfantryClass: u8,
    pub Member_InfantryClass: *mut FootClass,
    pub Path_InfantryClass: [FacingType; 9],
    pub PathThreshhold_InfantryClass: MoveType,
    pub PathDelay_InfantryClass: CDTimerClass_FrameTimerClass_,
    pub TryTryAgain_InfantryClass: i32,
    pub BaseAttackTimer_InfantryClass: CDTimerClass_FrameTimerClass_,
    pub FormationSpeed_InfantryClass: SpeedType,
    pub FormationMaxSpeed_InfantryClass: MPHType,
    pub HeadToCoord_InfantryClass: u32,
    pub Class: CCPtr_InfantryTypeClass_,
    pub Doing: DoType,
    pub Comment: CDTimerClass_FrameTimerClass_,
    pub Bits: u32,
    pub Fear: FearType,
    pub StopDriverFrame: i32,
    pub LookCell: i16,
    SaveLoadPadding_InfantryClass: [u8; 32],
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
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTechnician(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsStoked(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStoked(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsProne(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsProne(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsZoneCheat(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsZoneCheat(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_WasSelected(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_WasSelected(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

}

impl InfantryClass {
pub unsafe fn operator_new_2(
        mut _a0: usize,
        mut ptr: *mut c_void,
    ) -> *mut c_void {
        return (ptr);
    }
pub unsafe fn construct_3(this: *mut Self, mut classid: InfantryType, mut house: HousesType) {
        (*this).RTTI = RTTIType_RTTI_INFANTRY;
        CCPtr_InfantryTypeClass_::construct_2(
            &raw mut (*this).Class,
            (unsafe {
                TFixedIHeapClass_InfantryTypeClass_::Ptr_10(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_186)),
                    (classid as i32),
                )
            }),
        );
        (&raw mut (*this).Doing).write(DoType_DO_NOTHING);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Comment, 0_u32);
        (*this).set_IsTechnician((false as u32));
        (*this).set_IsStoked((false as u32));
        (*this).set_IsProne((false as u32));
        (*this).set_IsZoneCheat((false as u32));
        (*this).set_WasSelected((false as u32));
        (&raw mut (*this).Fear).write(FearType_FEAR_NONE);
        (&raw mut (*this).StopDriverFrame).write(-1_i32);
        (&raw mut (*this).LookCell).write(0_i16);
        (&raw mut (*this).SaveLoadPadding_InfantryClass).write([0_u8; 32]);
        (unsafe {
            let _techno: *mut TechnoClass = (this as *mut TechnoClass);
            HouseClass::Tracking_Add(
                &raw mut (*(unsafe {
                    CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                })),
                _techno,
            )
        });
        (*this).set_IsCloakable(
            (*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class) })).get_IsCloakable());
        if (unsafe {
            TechnoTypeClass::Is_Two_Shooter(
                &raw const (*((unsafe {
                    CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class)
                } as *const TechnoTypeClass))),
            )
        }) {
            (*this).set_IsSecondShot( (false as u32));
        } else {
            (*this).set_IsSecondShot( (true as u32));
        }
        (*this).Strength =
            ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .MaxStrength as i16);
        (*this).Ammo =
            (*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .MaxAmmo;
    }
pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        CCPtr_InfantryTypeClass_::construct_1(&raw mut (*this).Class, x);
        (&raw mut (*this).Doing).write((0 as c_char));
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).Comment, x);
        (*this).set_IsTechnician(0_u32);
        (*this).set_IsStoked(0_u32);
        (*this).set_IsProne(0_u32);
        (*this).set_IsZoneCheat(0_u32);
        (*this).set_WasSelected(0_u32);
        (&raw mut (*this).Fear).write(0_u8);
        (&raw mut (*this).StopDriverFrame).write(0_i32);
        (&raw mut (*this).LookCell).write(0_i16);
        (&raw mut (*this).SaveLoadPadding_InfantryClass).write([0_u8; 32]);
    }
pub unsafe fn to_InfantryType(this: *const Self) -> InfantryType {
        return (*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class) }))
            .Type;
    }
pub unsafe fn Set_Occupy_Bit_33(this: *mut Self, mut coord: u32) {
        (unsafe {
            let _cell: i16 = (unsafe { Coord_Cell_77(coord) });
            let _spot_index: i32 = (unsafe { CellClass::Spot_Index(coord) });
            InfantryClass::Set_Occupy_Bit_34(this, _cell, _spot_index)
        });
    }
pub unsafe fn Clear_Occupy_Bit_35(this: *mut Self, mut coord: u32) {
        (unsafe {
            let _cell: i16 = (unsafe { Coord_Cell_77(coord) });
            let _spot_index: i32 = (unsafe { CellClass::Spot_Index(coord) });
            InfantryClass::Clear_Occupy_Bit_36(this, _cell, _spot_index)
        });
    }
pub unsafe fn INI_Name() -> *mut c_char {
        return (c"INFANTRY".as_ptr()).cast_mut();
    }
unsafe fn Debug_Dump(&self, mono: *mut MonoClass) {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *const InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 0, 0) });
        (unsafe {
            MonoClass::Print(
                &raw mut (*mono),
                (unsafe { Text_String_243(1034) }),
                Box::new([]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 1, 11) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%3d".as_ptr(),
                Box::new([(self.Doing as i32).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 8, 11) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%3d".as_ptr(),
                Box::new([(self.Fear as i32).into()]),
            )
        });
        (unsafe {
            MonoClass::Fill_Attrib(
                &raw mut (*mono),
                66,
                13,
                12,
                1,
                (if (self.get_IsTechnician() != 0) {
                    MonoClass_MonoAttribs_INVERSE
                } else {
                    MonoClass_MonoAttribs_NORMAL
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
                (if (self.get_IsStoked() != 0) {
                    MonoClass_MonoAttribs_INVERSE
                } else {
                    MonoClass_MonoAttribs_NORMAL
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
                (if (self.get_IsProne() != 0) {
                    MonoClass_MonoAttribs_INVERSE
                } else {
                    MonoClass_MonoAttribs_NORMAL
                } as i32),
            )
        });
        (unsafe { FootClass::Debug_Dump((self as *const InfantryClass as *const FootClass).cast_const(), mono) });
    }
pub unsafe fn operator_new_1(mut _a0: usize) -> *mut c_void {
        let mut ptr: *mut c_void = ((unsafe {
            DynamicVectorClass_InfantryClass_ptr_::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
            )
        }) as *mut c_void);
        if !((ptr).is_null()) {
            (unsafe { AbstractClass::Set_Active(&raw mut (*(ptr as *mut InfantryClass as *mut AbstractClass))) });
        }
        return (ptr);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        if !((ptr).is_null()) {
            (*(ptr as *mut InfantryClass)).set_IsActive( (false as u32));
        }
        (unsafe {
            DynamicVectorClass_InfantryClass_ptr_::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                (ptr as *mut InfantryClass),
            )
        });
    }
unsafe fn Take_Damage(
        &mut self,
        mut damage: *mut i32,
        distance: i32,
        warhead: WarheadType,
        source: *mut TechnoClass,
        mut forced: bool,
    ) -> ResultType {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *mut InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        let mut res: ResultType = ResultType_RESULT_NONE;
        if (self.get_IsProne() != 0) && ((*damage) > (0)) {
            (*damage) = (unsafe {
                let _lvalue: i32 = (*damage);
                operator_mul_22(
                    _lvalue,
                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_135)).ProneDamageBias,
                )
            });
        }
        if ((!((source).is_null()))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*( source as *const AbstractClass))) }) as i32)
                == (RTTIType_RTTI_INFANTRY as i32)))
            && ((*(unsafe {
                CCPtr_InfantryTypeClass_::operator_arrow(
                    &raw const (*(source as *mut InfantryClass)).Class,
                )
            })).get_IsDog()
                != 0)
        {
            if (((*source).TarCom as i32)
                == ((unsafe { ObjectClass::As_Target((self as *mut InfantryClass as *mut ObjectClass)) }) as i32))
            {
                (*damage) = (self.Strength as i32);
            } else {
                (*damage) = 0;
            }
        }
        res = (unsafe {
            FootClass::Take_Damage((self as *mut InfantryClass as *mut FootClass),
                damage,
                distance,
                warhead,
                source,
                forced,
            )
        });
        if ((res as i32) == (ResultType_RESULT_NONE as i32)) {
            return (res);
        }
        if ((res as i32) == (ResultType_RESULT_DESTROYED as i32)) {
            if (((unsafe {
                InfantryClass::to_InfantryType(&raw const (*(self as *mut InfantryClass)))
            }) as i32)
                == (InfantryType_INFANTRY_TANYA as i32))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTanyaDead_124)) = true;
            }
            (unsafe {
                FootClass::Death_Announcement((self as *mut InfantryClass as *mut FootClass), (source).cast_const())
            });
            (unsafe { self.Stop_Driver() });
            (unsafe { FootClass::Stun((self as *mut InfantryClass as *mut FootClass)) });
            self.Mission = MissionType_MISSION_NONE;
            (unsafe {
                MissionClass::Assign_Mission((self as *mut InfantryClass as *mut MissionClass),
                    MissionType_MISSION_GUARD,
                )
            });
            (unsafe { MissionClass::Commence((self as *mut InfantryClass as *mut MissionClass)) });
            let mut sound: VocType = 0_i16;
            let mut altsound: VocType = 0_i16;
            sound = (unsafe { Sim_Random_Pick_54(VocType_VOC_SCREAM1, VocType_VOC_SCREAM11) });
            altsound = VocType_VOC_YELL1;
            if (((unsafe {
                InfantryClass::to_InfantryType(&raw const (*(self as *mut InfantryClass)))
            }) as i32)
                == (InfantryType_INFANTRY_TANYA as i32))
            {
                sound = {
                    altsound = VocType_VOC_TANYA_DIE;
                    altsound
                };
            }
            if ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsDog()
                != 0)
            {
                sound = {
                    altsound = VocType_VOC_DOG_HURT;
                    altsound
                };
            }
            let mut delthis: bool = false;
            let us: u16 = (unsafe { ObjectClass::As_Target((self as *mut InfantryClass as *mut ObjectClass)) });
            'switch: {
                match { (*(unsafe { WarheadTypeClass::As_Pointer(warhead) })).InfantryDeath } {
                    __v if __v == 1 => {
                        (unsafe { Sound_Effect_199(sound, self.Coord, 1, HousesType_HOUSE_NONE) });
                        (unsafe { self.Do_Action(DoType_DO_GUN_DEATH, true) });
                        break 'switch;
                    }
                    __v if __v == 2 => {
                        (unsafe { Sound_Effect_199(sound, self.Coord, 1, HousesType_HOUSE_NONE) });
                        (unsafe { self.Do_Action(DoType_DO_EXPLOSION_DEATH, true) });
                        break 'switch;
                    }
                    __v if __v == 3 => {
                        (unsafe { Sound_Effect_199(sound, self.Coord, 1, HousesType_HOUSE_NONE) });
                        (unsafe { self.Do_Action(DoType_DO_GRENADE_DEATH, true) });
                        break 'switch;
                    }
                    __v if __v == 4 => {
                        (unsafe {
                            Sound_Effect_199(altsound, self.Coord, 1, HousesType_HOUSE_NONE)
                        });
                        (unsafe { self.Do_Action(DoType_DO_FIRE_DEATH, true) });
                        break 'switch;
                    }
                    __v if __v == 5 => {
                        (unsafe { Sound_Effect_199(sound, self.Coord, 1, HousesType_HOUSE_NONE) });
                        let mut anim: AnimType = AnimType_ANIM_ELECT_DIE;
                        if ((*(unsafe {
                            CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class)
                        })).get_IsDog()
                            != 0)
                        {
                            anim = AnimType_ANIM_DOG_ELECT_DIE;
                        }
                        {
                            let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                            AnimClass::construct_1(__p, anim, self.Coord);
                            __p
                        };
                        delthis = true;
                        break 'switch;
                    }
                    _ => {
                        delthis = true;
                        break 'switch;
                    }
                }
            };
            if delthis {
                {
                    let mut __p = (self as *mut InfantryClass);
                    if !__p.is_null() {

                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
            return (res);
        }
        if ((res as i32) != (ResultType_RESULT_DESTROYED as i32)) {
            let source_coord: u32 = (if !(source).is_null() {
                ((*source).Coord as i64)
            } else {
                Default::default()
            } as u32);
            if ((!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsHuman()
                != 0))
                && (((unsafe {
                    InfantryClass::to_InfantryType(&raw const (*(self as *mut InfantryClass)))
                }) as i32)
                    == (InfantryType_INFANTRY_RENOVATOR as i32)))
                && (((self.Mission as i32) == (MissionType_MISSION_GUARD as i32))
                    || ((self.Mission as i32) == (MissionType_MISSION_GUARD_AREA as i32)))
            {
                (unsafe {
                    MissionClass::Assign_Mission((self as *mut InfantryClass as *mut MissionClass),
                        MissionType_MISSION_HUNT,
                    )
                });
            }
            if !((source).is_null()) {
                (unsafe { self.Scatter(source_coord, false, false) });
            }
            if (!((source).is_null())) && ((self.Fear as i32) < (FearType_FEAR_SCARED as i32)) {
                if ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFraidyCat()
                    != 0)
                {
                    self.Fear = FearType_FEAR_PANIC;
                } else {
                    self.Fear = FearType_FEAR_SCARED;
                }
            } else {
                let mut morefear: i32 = (FearType_FEAR_ANXIOUS as i32);
                if {
                    let mut __tmp_36: fixed = std::mem::zeroed();
                    (unsafe {
                        ((*{
                                (unsafe {
                                    ObjectClass::Health_Ratio((self as *mut InfantryClass as *mut ObjectClass),
                                        &raw mut __tmp_36,
                                    )
                                });
                                &mut __tmp_36
                            })) > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_135))
                                .ConditionRed)
                    })
                } {
                    morefear /= 2;
                }
                if {
                    let mut __tmp_37: fixed = std::mem::zeroed();
                    (unsafe {
                        ((*{
                                (unsafe {
                                    ObjectClass::Health_Ratio((self as *mut InfantryClass as *mut ObjectClass),
                                        &raw mut __tmp_37,
                                    )
                                });
                                &mut __tmp_37
                            })) > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_135))
                                .ConditionYellow)
                    })
                } {
                    morefear /= 2;
                }
                self.Fear =
                    ((if (((self.Fear as i32) + (morefear)) < ((FearType_FEAR_MAXIMUM) as i32)) {
                        ((self.Fear as i32) + (morefear))
                    } else {
                        ((FearType_FEAR_MAXIMUM) as i32)
                    }) as FearType);
            }
        }
        return (res);
    }
pub unsafe fn Shape_Number(this: *const Self, mut window: WindowNumberType) -> i32 {
        let mut doit: DoType = (*this).Doing;
        if ((doit as i32) == (DoType_DO_NOTHING as i32)) {
            doit = DoType_DO_STAND_READY;
        }
        if ((doit as i32) == (DoType_DO_STAND_READY as i32)) {
            if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32)) {
                if (((*this).StopDriverFrame) != (-1_i32)) {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_60))
                        - ((*this).StopDriverFrame))
                        <= (2))
                    {
                        if (((*this).Path[(0) as usize] as i32) != (FacingType_FACING_NONE as i32))
                        {
                            doit = DoType_DO_WALK;
                        }
                    }
                }
            }
        }
        let mut do_controls: *const DoInfoStruct = ((*if ((window as i32)
            == (WindowNumberType_WINDOW_VIRTUAL as i32))
        {
            (&mut (*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .DoControlsVirtual as *mut [DoInfoStruct; 21])
        } else {
            (&mut (*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class) }))
                .DoControls as *mut [DoInfoStruct; 21])
        })
        .as_mut_ptr())
        .cast_const();
        if (((window as i32) != (WindowNumberType_WINDOW_VIRTUAL as i32))
            && (!((*this).get_IsOwnedByPlayer() != 0)))
            && (((unsafe { InfantryClass::to_InfantryType(&raw const (*this)) }) as i32)
                == (InfantryType_INFANTRY_SPY as i32))
        {
            do_controls = (*(unsafe { InfantryTypeClass::As_Reference(InfantryType_INFANTRY_E1) }))
                .DoControls
                .as_ptr();
        }
        let mut shapenum: i32 = ((unsafe { StageClass::Fetch_Stage((this as *mut StageClass)) })
            % (if ((((*do_controls.offset((doit) as isize)).Count) as i32) > (1)) {
                (((*do_controls.offset((doit) as isize)).Count) as i32)
            } else {
                (1)
            }));
        if ((*do_controls.offset((doit) as isize)).Jump != 0) {
            shapenum += (((*HumanShape_200_get_mut())[(unsafe {
                Dir_To_32_97((unsafe { FacingClass::Current(&raw const (*this).PrimaryFacing) }))
            })
                as usize])
                * ((*do_controls.offset((doit) as isize)).Jump as i32));
        }
        shapenum += (*do_controls.offset((doit) as isize)).Frame;
        return (shapenum);
    }
unsafe fn Draw_It(&self, mut x: i32, mut y: i32, window: WindowNumberType) {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *const InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        let shapefile: *const c_void =
            (unsafe { InfantryClass::Get_Image_Data((self as *const InfantryClass)) });
        if (shapefile).is_null() {
            return;
        }
        y += 4;
        x -= 2;
        (unsafe {
            let _shapenum: i32 =
                (unsafe { InfantryClass::Shape_Number((self as *const InfantryClass), window) });
            let _window: WindowNumberType = window;
            TechnoClass::Techno_Draw_Object((self as *const InfantryClass as *const TechnoClass),
                shapefile,
                _shapenum,
                x,
                y,
                _window,
                DirType_DIR_N,
                256,
            )
        });
        (unsafe { TechnoClass::Draw_It((self as *const InfantryClass as *const TechnoClass), x, y, window) });
    }
unsafe fn Per_Cell_Process(&mut self, why: PCPType) {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *mut InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        (unsafe { BStart_80(8) });
        let cellptr: *mut CellClass = (&mut (*(unsafe {
            MapClass::operator_index_9(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_130)),
                self.Coord,
            )
        })) as *mut CellClass);
        if ((why as i32) == (PCPType_PCP_END as i32)) {
            if ((self.Mission as i32) == (MissionType_MISSION_CAPTURE as i32)) {
                let mut tech: *mut TechnoClass = (unsafe { CellClass::Cell_Building(&raw const (*(cellptr).cast_const())) } as *mut TechnoClass);
                if !((tech).is_null()) {
                    if ((((unsafe { ObjectClass::As_Target(&raw const (*( tech as *const ObjectClass))) }) as i32)
                        == (self.NavCom as i32))
                        || (((unsafe { ObjectClass::As_Target(&raw const (*( tech as *const ObjectClass))) }) as i32)
                            == (self.TarCom as i32)))
                        && (!(unsafe { ObjectClass::Can_Capture(&raw const (*( tech as *const ObjectClass))) }))
                    {
                        tech = std::ptr::null_mut();
                        (unsafe { self.Assign_Destination((0_u16)) });
                    }
                } else {
                    tech =
                        (unsafe { CellClass::Cell_Techno(&raw const (*(cellptr).cast_const())) });
                }
                if (!((tech).is_null()))
                    && ((((unsafe { ObjectClass::As_Target(&raw const (*( tech as *const ObjectClass))) }) as i32)
                        == (self.NavCom as i32))
                        || (((unsafe { ObjectClass::As_Target(&raw const (*( tech as *const ObjectClass))) }) as i32)
                            == (self.TarCom as i32)))
                {
                    if (((unsafe {
                        InfantryClass::to_InfantryType(&raw const (*(self as *mut InfantryClass)))
                    }) as i32)
                        == (InfantryType_INFANTRY_RENOVATOR as i32))
                    {
                        if (unsafe {
                            let _house: *const HouseClass = (unsafe {
                                CCPtr_HouseClass_::to_pmutHouseClass(&raw const self.House)
                            })
                            .cast_const();
                            HouseClass::Is_Ally_10(
                                &raw const (*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const (*tech).House)
                                })
                                .cast_const()),
                                _house,
                            )
                        }) {
                            if (unsafe {
                                CCPtr_TriggerClass_::Is_Valid(&raw const (*tech).Trigger)
                            }) {
                                (unsafe {
                                    TriggerClass::Spring_3(
                                        &raw mut (*(unsafe {
                                            CCPtr_TriggerClass_::operator_arrow(
                                                &raw const (*tech).Trigger,
                                            )
                                        })),
                                        TEventType_TEVENT_PLAYER_ENTERED,
                                        ((self as *mut InfantryClass) as *mut ObjectClass),
                                    )
                                });
                            }
                            (unsafe { TechnoClass::Renovate(&raw mut (*( tech as *mut TechnoClass))) });
                        } else {
                            let mut iscapturable: bool = false;
                            if (((unsafe { AbstractClass::What_Am_I(&raw const (*( tech as *const AbstractClass))) }) as i32)
                                == (RTTIType_RTTI_BUILDING as i32))
                            {
                                iscapturable =
                                    (unsafe { ObjectClass::Can_Capture(&raw const (*( tech as *const ObjectClass))) });
                            }
                            if ({
                                let mut __tmp_39: fixed = std::mem::zeroed();
                                (unsafe {
                                    ((*{
                                            (unsafe {
                                                ObjectClass::Health_Ratio(&raw const (*( tech as *const ObjectClass)),
                                                    &raw mut __tmp_39,
                                                )
                                            });
                                            &mut __tmp_39
                                        })) <= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_135))
                                            .ConditionRed)
                                })
                            }) && (iscapturable)
                            {
                                if (unsafe {
                                    CCPtr_TriggerClass_::Is_Valid(&raw const (*tech).Trigger)
                                }) {
                                    (unsafe {
                                        TriggerClass::Spring_3(
                                            &raw mut (*(unsafe {
                                                CCPtr_TriggerClass_::operator_arrow(
                                                    &raw const (*tech).Trigger,
                                                )
                                            })),
                                            TEventType_TEVENT_PLAYER_ENTERED,
                                            ((self as *mut InfantryClass) as *mut ObjectClass),
                                        )
                                    });
                                }
                                (*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const (*tech).House)
                                })).set_IsThieved( (true as u32));
                                (unsafe {
                                    TechnoClass::Captured(&raw mut (*( tech as *mut TechnoClass)),
                                        (unsafe {
                                            CCPtr_HouseClass_::to_pmutHouseClass(
                                                &raw const self.House,
                                            )
                                        }),
                                    )
                                });
                            } else {
                                let mut damage: i32 = (if (((((*(unsafe {
                                    TechnoClass::Techno_Type_Class(
                                        &raw const (*(tech).cast_const()),
                                    )
                                }))
                                .MaxStrength)
                                    as i32)
                                    / (3))
                                    < (((*tech).Strength as i32) - (1)))
                                {
                                    ((((*(unsafe {
                                        TechnoClass::Techno_Type_Class(
                                            &raw const (*(tech).cast_const()),
                                        )
                                    }))
                                    .MaxStrength) as i32)
                                        / (3))
                                } else {
                                    (((*tech).Strength as i32) - (1))
                                });
                                (unsafe {
                                    TechnoClass::Take_Damage(&raw mut (*( tech as *mut TechnoClass)),
                                        &mut damage,
                                        0,
                                        WarheadType_WARHEAD_HE,
                                        ((self as *mut InfantryClass) as *mut TechnoClass),
                                        true,
                                    )
                                });
                            }
                            (unsafe { BEnd_81(8) });
                            {
                                let mut __p = (self as *mut InfantryClass);
                                if !__p.is_null() {

                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                            return;
                        }
                    } else {
                        if (((unsafe {
                            InfantryClass::to_InfantryType(
                                &raw const (*(self as *mut InfantryClass)),
                            )
                        }) as i32)
                            != (InfantryType_INFANTRY_SPY as i32))
                            && (unsafe {
                                CCPtr_TriggerClass_::Is_Valid(&raw const (*tech).Trigger)
                            })
                        {
                            (unsafe {
                                TriggerClass::Spring_3(
                                    &raw mut (*(unsafe {
                                        CCPtr_TriggerClass_::operator_arrow(
                                            &raw const (*tech).Trigger,
                                        )
                                    })),
                                    TEventType_TEVENT_PLAYER_ENTERED,
                                    ((self as *mut InfantryClass) as *mut ObjectClass),
                                )
                            });
                        }
                        if (((unsafe {
                            InfantryClass::to_InfantryType(
                                &raw const (*(self as *mut InfantryClass)),
                            )
                        }) as i32)
                            == (InfantryType_INFANTRY_SPY as i32))
                        {
                            let housespy: i32 = ((1)
                                << (((*(*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                                }))
                                .Class)
                                    .House) as i32));
                            if (unsafe {
                                CCPtr_TriggerClass_::Is_Valid(&raw const (*tech).Trigger)
                            }) {
                                (unsafe {
                                    TriggerClass::Spring_3(
                                        &raw mut (*(unsafe {
                                            CCPtr_TriggerClass_::operator_arrow(
                                                &raw const (*tech).Trigger,
                                            )
                                        })),
                                        TEventType_TEVENT_SPIED,
                                        ((self as *mut InfantryClass) as *mut ObjectClass),
                                    )
                                });
                            }
                            if (self.get_IsOwnedByPlayer() != 0) {
                                (unsafe { Speak_246(VoxType_VOX_BUILDING_INFILTRATED) });
                            }
                            (unsafe {
                                TechnoClass::Mark(&raw mut (*( tech as *mut TechnoClass)), MarkType_MARK_OVERLAP_UP)
                            });
                            (*tech).SpiedBy |= (housespy as u32);
                            (unsafe {
                                TechnoClass::Mark(&raw mut (*( tech as *mut TechnoClass)), MarkType_MARK_OVERLAP_DOWN)
                            });
                            if (((unsafe { AbstractClass::What_Am_I(&raw const (*( tech as *const AbstractClass))) }) as i32)
                                == (RTTIType_RTTI_BUILDING as i32))
                            {
                                let build: StructType = (unsafe {
                                    BuildingClass::to_StructType(
                                        &raw const (*(tech as *mut BuildingClass)),
                                    )
                                });
                                if ((build as i32) == (StructType_STRUCT_RADAR as i32)) {
                                    (*(unsafe {
                                        CCPtr_HouseClass_::operator_arrow(&raw const (*tech).House)
                                    }))
                                    .RadarSpied |= housespy;
                                }
                                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_136))
                                    .Type as i32)
                                    == (GameEnum_GAME_NORMAL as i32))
                                    || (!(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPSuperWeaponDisable_125,
                                    )))
                                {
                                    if ((build as i32) == (StructType_STRUCT_SUB_PEN as i32)) {
                                        (unsafe {
                                            SuperClass::Enable(
                                                &raw mut (*(unsafe {
                                                    CCPtr_HouseClass_::operator_arrow(
                                                        &raw const self.House,
                                                    )
                                                }))
                                                .SuperWeapon
                                                    [(SpecialWeaponType_SPC_SONAR_PULSE) as usize],
                                                false,
                                                true,
                                                false,
                                            )
                                        });
                                        if (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_136,
                                        ))
                                        .Type as i32)
                                            == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                                        {
                                            if ((*(unsafe {
                                                CCPtr_HouseClass_::operator_arrow(
                                                    &raw const self.House,
                                                )
                                            })).get_IsHuman()
                                                != 0)
                                            {
                                                (unsafe {
                                                    Sidebar_Glyphx_Add_247(
                                                        RTTIType_RTTI_SPECIAL,
                                                        (SpecialWeaponType_SPC_SONAR_PULSE as i32),
                                                        (unsafe {
                                                            CCPtr_HouseClass_::to_pmutHouseClass(
                                                                &raw const self.House,
                                                            )
                                                        }),
                                                    )
                                                });
                                            }
                                        } else {
                                            if (self.get_IsOwnedByPlayer() != 0) {
                                                (unsafe {
                                                    MapClass::Add_26(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Map_130,
                                                        )),
                                                        RTTIType_RTTI_SPECIAL,
                                                        (SpecialWeaponType_SPC_SONAR_PULSE as i32),
                                                    )
                                                });
                                                (unsafe {
                                                    SidebarClass_SidebarColumn::Flag_To_Redraw(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Map_130,
                                                        ))
                                                        .Column
                                                            [(1) as usize],
                                                    )
                                                });
                                            }
                                        }
                                    }
                                    if ((build as i32) == (StructType_STRUCT_AIRSTRIP as i32)) {
                                        (unsafe {
                                            SuperClass::Enable(
                                                &raw mut (*(unsafe {
                                                    CCPtr_HouseClass_::operator_arrow(
                                                        &raw const self.House,
                                                    )
                                                }))
                                                .SuperWeapon
                                                    [(SpecialWeaponType_SPC_PARA_BOMB) as usize],
                                                true,
                                                true,
                                                false,
                                            )
                                        });
                                        if (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_136,
                                        ))
                                        .Type as i32)
                                            == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                                        {
                                            if ((*(unsafe {
                                                CCPtr_HouseClass_::operator_arrow(
                                                    &raw const self.House,
                                                )
                                            })).get_IsHuman()
                                                != 0)
                                            {
                                                (unsafe {
                                                    Sidebar_Glyphx_Add_247(
                                                        RTTIType_RTTI_SPECIAL,
                                                        (SpecialWeaponType_SPC_PARA_BOMB as i32),
                                                        (unsafe {
                                                            CCPtr_HouseClass_::to_pmutHouseClass(
                                                                &raw const self.House,
                                                            )
                                                        }),
                                                    )
                                                });
                                            }
                                        } else {
                                            if (self.get_IsOwnedByPlayer() != 0) {
                                                (unsafe {
                                                    MapClass::Add_26(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Map_130,
                                                        )),
                                                        RTTIType_RTTI_SPECIAL,
                                                        (SpecialWeaponType_SPC_PARA_BOMB as i32),
                                                    )
                                                });
                                                (unsafe {
                                                    SidebarClass_SidebarColumn::Flag_To_Redraw(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Map_130,
                                                        ))
                                                        .Column
                                                            [(1) as usize],
                                                    )
                                                });
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            if (((unsafe {
                                InfantryClass::to_InfantryType(
                                    &raw const (*(self as *mut InfantryClass)),
                                )
                            }) as i32)
                                == (InfantryType_INFANTRY_THIEF as i32))
                            {
                                (*(unsafe {
                                    CCPtr_HouseClass_::operator_arrow(&raw const (*tech).House)
                                })).set_IsThieved( (true as u32));
                                if (((unsafe { AbstractClass::What_Am_I(&raw const (*( tech as *const AbstractClass))) })
                                    as i32)
                                    == (RTTIType_RTTI_BUILDING as i32))
                                {
                                    let bldg: *mut BuildingClass = (tech as *mut BuildingClass);
                                    if ((*(*bldg).Class).Capacity != 0) {
                                        if (self.get_IsOwnedByPlayer() != 0)
                                            || ((*bldg).get_IsOwnedByPlayer() != 0)
                                        {
                                            (unsafe { Speak_246(VoxType_VOX_MONEY_STOLEN) });
                                        }
                                        let cash: i32 = ((unsafe {
                                            HouseClass::Available_Money(
                                                &raw const (*(unsafe {
                                                    CCPtr_HouseClass_::operator_arrow(
                                                        &raw const (*bldg).House,
                                                    )
                                                })
                                                .cast_const()),
                                            )
                                        }) / (2));
                                        (unsafe {
                                            HouseClass::Spend_Money(
                                                &raw mut (*(unsafe {
                                                    CCPtr_HouseClass_::operator_arrow(
                                                        &raw const (*bldg).House,
                                                    )
                                                })),
                                                (cash as u32),
                                            )
                                        });
                                        (unsafe {
                                            HouseClass::Refund_Money(
                                                &raw mut (*(unsafe {
                                                    CCPtr_HouseClass_::operator_arrow(
                                                        &raw const self.House,
                                                    )
                                                })),
                                                (cash as u32),
                                            )
                                        });
                                    }
                                }
                            }
                        }
                    }
                    (unsafe { BEnd_81(8) });
                    {
                        let mut __p = (self as *mut InfantryClass);
                        if !__p.is_null() {

                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    return;
                } else {
                    if !(unsafe { Target_Legal_202(self.NavCom) }) {
                        (unsafe { self.Enter_Idle_Mode(false) });
                        if !(unsafe {
                            CellClass::Cell_Building(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_9(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_130,
                                        )),
                                        self.Coord,
                                    )
                                })),
                            )
                        })
                        .is_null()
                        {
                            (unsafe { self.Scatter(0_u32, true, false) });
                        }
                    }
                }
            }
            let techno: *mut TechnoClass =
                (unsafe { RadioClass::Contact_With_Whom((self as *mut InfantryClass as *mut RadioClass)) });
            if ((((self.Mission as i32) == (MissionType_MISSION_ENTER as i32))
                && (!((techno).is_null())))
                && (((unsafe { Coord_Cell_77(self.Coord) }) as i32)
                    == ((unsafe { Coord_Cell_77((*techno).Coord) }) as i32)))
                && ((techno) == (unsafe { TechnoClass::As_Techno_2(self.NavCom, true) }))
            {
                if (((unsafe {
                    RadioClass::Transmit_Message_17((self as *mut InfantryClass as *mut RadioClass),
                        RadioMessageType_RADIO_IM_IN,
                    )
                }) as i32)
                    == (RadioMessageType_RADIO_ATTACH as i32))
                {
                    (unsafe { self.Limbo() });
                    (unsafe {
                        CargoClass::Attach(&raw mut (*( techno as *mut CargoClass)), (self as *mut InfantryClass as *mut FootClass))
                    });
                }
                (unsafe { BEnd_81(8) });
                return;
            }
            if ((self.Mission as i32) == (MissionType_MISSION_SABOTAGE as i32)) {
                let building: *mut BuildingClass =
                    (unsafe { CellClass::Cell_Building(&raw const (*(cellptr).cast_const())) });
                if (!((building).is_null()))
                    && (((unsafe { ObjectClass::As_Target(&raw const (*( building as *const ObjectClass))) }) as i32)
                        == (self.NavCom as i32))
                {
                    if (!((unsafe {
                        CDTimerClass_FrameTimerClass_::to_u32(
                            &raw const (*building).IronCurtainCountDown,
                        )
                    }) != 0))
                        && (((*building).Mission as i32)
                            != (MissionType_MISSION_DECONSTRUCTION as i32))
                    {
                        (*building).set_IsGoingToBlow( (true as u32));
                        (unsafe {
                            TechnoClass::Clicked_As_Target(&raw mut (*( building as *mut TechnoClass)),
                                (*(*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_132,
                                )))
                                .Class)
                                    .House,
                                ((unsafe {
                                    fixed::operator_mul_16(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Rule_135,
                                        ))
                                        .C4Delay,
                                        ((15) * (60)),
                                    )
                                }) / (2)),
                            )
                        });
                        (unsafe {
                            let _house: HousesType = (unsafe { (*building).Owner() });
                            TechnoClass::Clicked_As_Target(&raw mut (*( building as *mut TechnoClass)),
                                _house,
                                ((unsafe {
                                    fixed::operator_mul_16(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Rule_135,
                                        ))
                                        .C4Delay,
                                        ((15) * (60)),
                                    )
                                }) / (2)),
                            )
                        });
                        (unsafe {
                            CDTimerClass_FrameTimerClass_::operator_assign_6(
                                &raw mut (*building).CountDown,
                                ((unsafe {
                                    fixed::operator_mul_16(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Rule_135,
                                        ))
                                        .C4Delay,
                                        ((15) * (60)),
                                    )
                                }) as u32),
                            )
                        });
                        (*building).WhomToRepay =
                            (unsafe { ObjectClass::As_Target((self as *mut InfantryClass as *mut ObjectClass)) });
                    }
                    self.NavCom = (0_u16);
                    (unsafe { TechnoClass::Do_Uncloak((self as *mut InfantryClass as *mut TechnoClass)) });
                    (unsafe {
                        let _set: u32 = ((unsafe {
                            TechnoClass::Rearm_Delay((self as *mut InfantryClass as *mut TechnoClass), true, 0)
                        }) as u32);
                        CDTimerClass_FrameTimerClass_::operator_assign_6(&raw mut self.Arm, _set)
                    });
                    (unsafe {
                        self.Scatter(
                            (unsafe { ObjectClass::Center_Coord(&raw const (*( building as *const ObjectClass))) }),
                            true,
                            true,
                        )
                    });
                    (unsafe { BEnd_81(8) });
                    return;
                } else {
                    if (((unsafe {
                        As_Target_248(
                            (unsafe {
                                Coord_Cell_77(
                                    (unsafe {
                                        ObjectClass::Center_Coord((self as *mut InfantryClass as *mut ObjectClass))
                                    }),
                                )
                            }),
                        )
                    }) as i32)
                        == (self.NavCom as i32))
                    {
                        (unsafe {
                            let _coord: u32 = self.Coord;
                            let _source: *mut TechnoClass = (self as *mut InfantryClass as *mut TechnoClass);
                            Explosion_Damage_249(
                                _coord,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_135))
                                    .BridgeStrength,
                                _source,
                                WarheadType_WARHEAD_HE,
                            )
                        });
                        (unsafe { self.Stop_Driver() });
                        (unsafe {
                            let _threat: u32 = ((unsafe {
                                let _cell: i16 = (self.Coord as i16);
                                let _dir: DirType = (unsafe {
                                    FacingClass::to_DirType(&raw const self.PrimaryFacing)
                                });
                                Adjacent_Cell_119(_cell, _dir)
                            }) as u32);
                            self.Scatter(_threat, true, true)
                        });
                        (unsafe {
                            MissionClass::Assign_Mission((self as *mut InfantryClass as *mut MissionClass),
                                MissionType_MISSION_MOVE,
                            )
                        });
                        let cell: i16 = (unsafe {
                            Coord_Cell_77(
                                (unsafe {
                                    ObjectClass::Center_Coord((self as *mut InfantryClass as *mut ObjectClass))
                                }),
                            )
                        });
                        let cellptr: *mut CellClass = (&mut (*(unsafe {
                            MapClass::operator_index_6(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_130)),
                                cell,
                            )
                        }))
                            as *mut CellClass);
                        if (!(unsafe { Target_Legal_202(self.NavCom) }))
                            || (((unsafe {
                                CellClass::Land_Type(
                                    &raw const (*(unsafe {
                                        MapClass::operator_index_6(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_130,
                                            )),
                                            (unsafe { As_Cell_239(self.NavCom) }),
                                        )
                                    })),
                                )
                            }) as i32)
                                == (LandType_LAND_WATER as i32))
                        {
                            (unsafe {
                                FootClass::Mark((self as *mut InfantryClass as *mut FootClass), MarkType_MARK_DOWN)
                            });
                        }
                        (unsafe {
                            Explosion_Damage_249(
                                self.Coord,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_135))
                                    .BridgeStrength,
                                std::ptr::null_mut(),
                                WarheadType_WARHEAD_HE,
                            )
                        });
                        (unsafe {
                            Explosion_Damage_249(
                                self.Coord,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_135))
                                    .BridgeStrength,
                                std::ptr::null_mut(),
                                WarheadType_WARHEAD_HE,
                            )
                        });
                        if !(self.get_IsActive() != 0) {
                            (unsafe { BEnd_81(8) });
                            return;
                        }
                        (unsafe {
                            FootClass::Mark((self as *mut InfantryClass as *mut FootClass), MarkType_MARK_DOWN)
                        });
                    }
                }
            }
            if (self.get_IsTethered() != 0) {
                (unsafe {
                    RadioClass::Transmit_Message_17((self as *mut InfantryClass as *mut RadioClass),
                        RadioMessageType_RADIO_UNLOADED,
                    )
                });
                if (((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                    .ActLike as i32)
                    == (HousesType_HOUSE_USSR as i32))
                    || (((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                        .ActLike as i32)
                        == (HousesType_HOUSE_UKRAINE as i32))
                {
                    (unsafe { self.Do_Action(DoType_DO_GESTURE1, false) });
                } else {
                    (unsafe { self.Do_Action(DoType_DO_GESTURE2, false) });
                }
                if (((unsafe {
                    InfantryClass::to_InfantryType(&raw const (*(self as *mut InfantryClass)))
                }) as i32)
                    == (InfantryType_INFANTRY_TANYA as i32))
                {
                    (unsafe {
                        Sound_Effect_199(
                            VocType_VOC_TANYA_LAUGH,
                            self.Coord,
                            1,
                            HousesType_HOUSE_NONE,
                        )
                    });
                }
                if ((((*cellptr).Flag.Composite as i32) & (31)) == (31)) {
                    (unsafe { CellClass::Incoming(&raw mut (*cellptr), 0_u32, true, true) });
                }
            }
            if ((((self.MissionQueue as i32) == (MissionType_MISSION_NONE as i32))
                && (!(unsafe { Target_Legal_202(self.NavCom) })))
                && (!(unsafe { Target_Legal_202(self.TarCom) })))
                && (!(unsafe { RadioClass::In_Radio_Contact((self as *mut InfantryClass as *mut RadioClass)) }))
            {
                (unsafe { self.Enter_Idle_Mode(false) });
            }
            (unsafe { MissionClass::Commence((self as *mut InfantryClass as *mut MissionClass)) });
            let bldng: *mut BuildingClass =
                (unsafe { CellClass::Cell_Building(&raw const (*(cellptr).cast_const())) });
            if (!((bldng).is_null()))
                && (unsafe {
                    BuildingClass::operator_eq(&raw const (*bldng), StructType_STRUCT_APMINE)
                })
            {
                let blcoord: u32 = (unsafe { ObjectClass::Center_Coord(&raw const (*( bldng as *const ObjectClass))) });
                {
                    let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                    AnimClass::construct_1(
                        __p,
                        (unsafe {
                            Combat_Anim_250(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_135))
                                    .APMineDamage,
                                WarheadType_WARHEAD_HE,
                                (unsafe {
                                    CellClass::Land_Type(&raw const (*(cellptr).cast_const()))
                                }),
                            )
                        }),
                        blcoord,
                    );
                    __p
                };
                {
                    let mut __p = bldng;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                let mut damage: i32 = 0_i32;
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            DynamicVectorClass_InfantryClass_ptr_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_142,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut obj: *mut InfantryClass = (*(unsafe {
                                DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Infantry_142,
                                    )),
                                    index,
                                )
                            }));
                            if (!((obj).is_null())) && (!((*obj).get_IsInLimbo() != 0)) {
                                let dist: i32 = (unsafe { Distance_251((*obj).Coord, blcoord) });
                                if ((dist) <= (192)) {
                                    damage =
                                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_135))
                                            .APMineDamage;
                                    (unsafe {
                                        (*obj).Take_Damage(
                                            &mut damage,
                                            0,
                                            WarheadType_WARHEAD_HE,
                                            std::ptr::null_mut(),
                                            false,
                                        )
                                    });
                                }
                            }
                        }
                        index.postfix_inc();
                    }
                }
                if !(self.get_IsActive() != 0) {
                    (unsafe { BEnd_81(8) });
                    return;
                }
            }
            let cell: i16 = (unsafe { Coord_Cell_77(self.Coord) });
            if ((unsafe {
                let _x1: i32 = (unsafe { Cell_X_190(cell) });
                let _y1: i32 = (unsafe { Cell_Y_191(cell) });
                let _x2: i32 = (unsafe { Cell_X_190(self.LookCell) });
                let _y2: i32 = (unsafe { Cell_Y_191(self.LookCell) });
                Distance_53(_x1, _y1, _x2, _y2)
            }) > (1))
            {
                (unsafe { self.Look(false) });
            } else {
                (unsafe { self.Look(true) });
            }
            let land: LandType = (unsafe {
                CellClass::Land_Type(
                    &raw const (*(unsafe {
                        MapClass::operator_index_9(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_130)),
                            self.Coord,
                        )
                    })),
                )
            });
            if ((!(self.get_IsDriving() != 0))
                && (!((*(unsafe {
                    CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class)
                })).get_IsBomber()
                    != 0)))
                && ((((land as i32) == (LandType_LAND_ROCK as i32))
                    || ((land as i32) == (LandType_LAND_WATER as i32)))
                    || ((land as i32) == (8)))
            {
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
                return;
            }
        }
        if (self.get_IsActive() != 0) {
            (unsafe { FootClass::Per_Cell_Process((self as *mut InfantryClass as *mut FootClass), why) });
        }
        (unsafe { BEnd_81(8) });
    }
unsafe fn Detach(&mut self, mut target: u16, all: bool) {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *mut InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if ((self.TarCom as i32) == (target as i32)) {
            (unsafe { FootClass::Mark((self as *mut InfantryClass as *mut FootClass), MarkType_MARK_OVERLAP_UP) });self.set_IsFiring( (false as u32));
            (unsafe { FootClass::Mark((self as *mut InfantryClass as *mut FootClass), MarkType_MARK_OVERLAP_DOWN) });
        }
        (unsafe { FootClass::Detach((self as *mut InfantryClass as *mut FootClass), target, all) });
    }
pub unsafe fn Init() {
        (unsafe {
            DynamicVectorClass_InfantryClass_ptr_::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
            )
        });
    }
unsafe fn Assign_Destination(&mut self, mut target: u16) {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *mut InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (((self.get_IsDriving() != 0) && (!(self.get_IsFormationMove() != 0)))
            && (unsafe { Target_Legal_202(target) }))
            && (unsafe {
                let _speed: SpeedType =
                    (*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) }))
                        .Speed;
                CellClass::Is_Clear_To_Move_17(
                    &raw const (*(unsafe {
                        MapClass::operator_index_9(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_130)),
                            (unsafe { ObjectClass::Center_Coord((self as *mut InfantryClass as *mut ObjectClass)) }),
                        )
                    })),
                    _speed,
                    true,
                    false,
                )
            })
        {
            (unsafe { self.Stop_Driver() });
        }
        if ((((((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsHuman()
            != 0)
            && (unsafe { Target_Legal_202(target) }))
            && ((self.NavCom as i32) == (target as i32)))
            && (self.get_IsProne() != 0))
            && (!((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFraidyCat()
                != 0)))
            && (!((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsDog()
                != 0))
        {
            (unsafe { self.Do_Action(DoType_DO_GET_UP, false) });
        }
        let mut tech: *mut TechnoClass = (unsafe { TechnoClass::As_Techno_2(target, true) });
        if ((self.Mission as i32) == (MissionType_MISSION_ENTER as i32))
            || ((self.MissionQueue as i32) == (MissionType_MISSION_ENTER as i32))
        {
            if !(unsafe { RadioClass::In_Radio_Contact((self as *mut InfantryClass as *mut RadioClass)) }) {
                let techno: *mut TechnoClass = (unsafe { TechnoClass::As_Techno_2(target, true) });
                if !((techno).is_null()) {
                    if (unsafe { RadioClass::In_Radio_Contact(&raw const (*( techno as *const RadioClass))) }) {
                        self.ArchiveTarget = target;
                    } else {
                        if (((unsafe {
                            RadioClass::Transmit_Message_16((self as *mut InfantryClass as *mut RadioClass),
                                RadioMessageType_RADIO_HELLO, (techno as *mut RadioClass),
                            )
                        }) as i32)
                            == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            if (((unsafe {
                                RadioClass::Transmit_Message_17((self as *mut InfantryClass as *mut RadioClass),
                                    RadioMessageType_RADIO_DOCKING,
                                )
                            }) as i32)
                                != (RadioMessageType_RADIO_ROGER as i32))
                            {
                                (unsafe {
                                    RadioClass::Transmit_Message_17((self as *mut InfantryClass as *mut RadioClass),
                                        RadioMessageType_RADIO_OVER_OUT,
                                    )
                                });
                            } else {
                                return;
                            }
                        }
                    }
                }
            } else {
                self.Path[(0) as usize] = FacingType_FACING_NONE;
            }
        } else {
            self.Path[(0) as usize] = FacingType_FACING_NONE;
        }
        (unsafe { FootClass::Assign_Destination((self as *mut InfantryClass as *mut FootClass), target) });
    }
unsafe fn Assign_Target(&mut self, mut target: u16) {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *mut InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        self.Path[(0) as usize] = FacingType_FACING_NONE;
        if ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsDog()
            != 0)
        {
            if (!(unsafe { As_Object_240(target) }).is_null())
                && (((unsafe {
                    AbstractClass::What_Am_I(&raw const (*(unsafe { As_Object_240(target) } as *const AbstractClass)))
                }) as i32)
                    != (RTTIType_RTTI_INFANTRY as i32))
            {
                target = (0_u16);
            }
        }
        (unsafe { TechnoClass::Assign_Target((self as *mut InfantryClass as *mut TechnoClass), target) });
        if ((!(unsafe { Target_Legal_202(self.NavCom) }))
            && ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsCapture()
                != 0))
            && (!(unsafe { TechnoClass::Is_Weapon_Equipped((self as *mut InfantryClass as *mut TechnoClass)) }))
        {
            let building: *const BuildingClass =
                (unsafe { TechnoClass::As_Building(target, true) }).cast_const();
            if (!((building).is_null()))
                && (unsafe { ObjectClass::Can_Capture(&raw const (*( building as *const ObjectClass))) })
            {
                (unsafe { self.Assign_Destination(target) });
            }
        }
    }
unsafe fn AI(&mut self) {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *mut InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        (unsafe { FootClass::AI((self as *mut InfantryClass as *mut FootClass)) });
        if !(self.get_IsActive() != 0) {
            return;
        }
        if (self.get_IsUnloading() != 0) {
            (unsafe { FootClass::Mark((self as *mut InfantryClass as *mut FootClass), MarkType_MARK_CHANGE_REDRAW) });
        }
        if (((unsafe { ObjectClass::In_Which_Layer((self as *mut InfantryClass as *mut ObjectClass)) }) as i32)
            != (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { FootClass::Mark((self as *mut InfantryClass as *mut FootClass), MarkType_MARK_CHANGE) });
        }
        if (self.get_IsFiring() != 0)
            && ((unsafe { StageClass::Fetch_Rate((self as *mut InfantryClass as *mut StageClass)) }) == (0))
        {
            (unsafe { FootClass::Mark((self as *mut InfantryClass as *mut FootClass), MarkType_MARK_OVERLAP_UP) });self.set_IsFiring( (false as u32));
            (unsafe { self.Do_Action(DoType_DO_STAND_READY, false) });
            (unsafe { FootClass::Mark((self as *mut InfantryClass as *mut FootClass), MarkType_MARK_OVERLAP_DOWN) });
        }
        if (unsafe { InfantryClass::Edge_Of_World_AI((self as *mut InfantryClass)) }) {
            return;
        }
        if (((!(self.get_IsFiring() != 0)) && (!(self.get_IsFalling() != 0))) && (!(self.get_IsDriving() != 0)))
            && (((self.Doing as i32) == (DoType_DO_NOTHING as i32))
                || ((*MasterDoControls_201_get_mut())
                    [(self.Doing) as usize].get_Interrupt()
                    != 0))
        {
            if ((self.Mission as i32) == (MissionType_MISSION_NONE as i32))
                && ((self.MissionQueue as i32) == (MissionType_MISSION_NONE as i32))
            {
                (unsafe { self.Enter_Idle_Mode(false) });
            }
            (unsafe { MissionClass::Commence((self as *mut InfantryClass as *mut MissionClass)) });
        }
        if (((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsDog()
            != 0)
            && (unsafe { Target_Legal_202(self.TarCom) }))
            && (unsafe { Is_Target_Cell_241(self.TarCom) })
        {
            (unsafe { self.Assign_Target((0_u16)) });
        }
        (unsafe { InfantryClass::Fear_AI((self as *mut InfantryClass)) });
        if (((!(unsafe { Target_Legal_202(self.NavCom) })) && (!(self.get_IsProne() != 0)))
            && (self.get_IsStoked() != 0))
            && ((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const self.Comment) })
                == (0_u32))
        {
            self.set_IsStoked( (false as u32));
            (unsafe {
                self.Do_Action(
                    if (unsafe { Percent_Chance_242(50) }) {
                        DoType_DO_GESTURE1
                    } else {
                        DoType_DO_GESTURE2
                    },
                    false,
                )
            });
        }
        (unsafe { InfantryClass::Firing_AI((self as *mut InfantryClass)) });
        (unsafe { InfantryClass::Doing_AI((self as *mut InfantryClass)) });
        (unsafe { InfantryClass::Movement_AI((self as *mut InfantryClass)) });
    }
unsafe fn Can_Enter_Cell(&self, cell: i16, _a1: FacingType) -> MoveType {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *const InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if ((cell as u32) >= ((((1) << (6)) * ((1) << (6))) as u32)) {
            return (MoveType_MOVE_NO);
        }
        if ((!((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_134)) != 0))
            && (!(unsafe {
                MapClass::In_Radar_21(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_130)),
                    cell,
                )
            })))
            && (!(unsafe { FootClass::Is_Allowed_To_Leave_Map((self as *const InfantryClass as *const FootClass)) }))
        {
            return (MoveType_MOVE_NO);
        }
        let cellptr: *mut CellClass = (&mut (*(unsafe {
            MapClass::operator_index_6(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_130)),
                cell,
            )
        })) as *mut CellClass);
        if (((*cellptr).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            let otype: *const OverlayTypeClass =
                (unsafe { OverlayTypeClass::As_Reference((*cellptr).Overlay) });
            if (((*otype).get_IsCrate() != 0)
                && (!((if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_136)).Type
                    as i32)
                    == (GameEnum_GAME_NORMAL as i32))
                {
                    (*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsPlayerControl()
                } else {
                    (*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsHuman()
                }) != 0)))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_136)).Type as i32)
                    == (GameEnum_GAME_NORMAL as i32))
            {
                return (MoveType_MOVE_NO);
            }
            if ((*otype).get_IsWall() != 0) {
                if ((((*cellptr).OverlayData as i32) / (16)) != ((*otype).DamageLevels)) {
                    if (unsafe { TechnoClass::Is_Weapon_Equipped((self as *const InfantryClass as *const TechnoClass)) })
                        && (unsafe {
                            WeaponTypeClass::Is_Wall_Destroyer(
                                &raw const (*(*(unsafe {
                                    CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class)
                                }))
                                .PrimaryWeapon),
                            )
                        })
                    {
                        return (MoveType_MOVE_DESTROYABLE);
                    }
                    return (MoveType_MOVE_NO);
                }
            }
        }
        let mut retval: MoveType = MoveType_MOVE_OK;
        let mut obj: *mut ObjectClass =
            (unsafe { CellClass::Cell_Occupier(&raw const (*(cellptr).cast_const())) });
        'loop_: while !((obj).is_null()) {
            if (((obj).cast_const()) != (self as *const InfantryClass as *const ObjectClass)) {
                if (((((self.Mission as i32) == (MissionType_MISSION_ENTER as i32))
                    && (unsafe { RadioClass::In_Radio_Contact((self as *const InfantryClass as *const RadioClass)) }))
                    || ((self.Mission as i32) == (MissionType_MISSION_CAPTURE as i32)))
                    || ((self.Mission as i32) == (MissionType_MISSION_SABOTAGE as i32)))
                    && ((((unsafe { ObjectClass::As_Target(&raw const (*(obj).cast_const())) })
                        as i32)
                        == (self.NavCom as i32))
                        || (((unsafe { ObjectClass::As_Target(&raw const (*(obj).cast_const())) })
                            as i32)
                            == (self.TarCom as i32)))
                {
                    return (MoveType_MOVE_OK);
                }
                if (((self.Mission as i32) == (MissionType_MISSION_GUARD_AREA as i32))
                    && ((self.ArchiveTarget as i32)
                        == ((unsafe { ObjectClass::As_Target(&raw const (*(obj).cast_const())) })
                            as i32)))
                    && (unsafe { Is_Target_Unit_245(self.ArchiveTarget) })
                {
                    return (MoveType_MOVE_NO);
                }
                if (((unsafe { AbstractClass::What_Am_I(&raw const (*( obj as *const AbstractClass))) }) as i32)
                    == (RTTIType_RTTI_BUILDING as i32))
                {
                    if (unsafe {
                        BuildingClass::operator_eq(
                            &raw const (*(obj as *mut BuildingClass)),
                            StructType_STRUCT_AVMINE,
                        )
                    }) {
                        obj = (*obj).Next;
                        continue 'loop_;
                    } else {
                        if (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_135)).get_IsMineAware()
                            != 0))
                            || (!(unsafe {
                                let _house: *const HouseClass = (unsafe {
                                    CCPtr_HouseClass_::to_pmutHouseClass(&raw const self.House)
                                })
                                .cast_const();
                                HouseClass::Is_Ally_10(
                                    &raw const (*(unsafe {
                                        CCPtr_HouseClass_::operator_arrow(
                                            &raw const (*(obj as *mut BuildingClass)).House,
                                        )
                                    })
                                    .cast_const()),
                                    _house,
                                )
                            }))
                        {
                            if (unsafe {
                                BuildingClass::operator_eq(
                                    &raw const (*(obj as *mut BuildingClass)),
                                    StructType_STRUCT_APMINE,
                                )
                            }) {
                                obj = (*obj).Next;
                                continue 'loop_;
                            }
                        }
                    }
                }
                if (((self.Mission as i32) == (MissionType_MISSION_ENTER as i32))
                    && (((unsafe { ObjectClass::As_Target(&raw const (*(obj).cast_const())) })
                        as i32)
                        == (self.NavCom as i32)))
                    && (self.get_IsTethered() != 0)
                {
                    return (MoveType_MOVE_OK);
                }
                if (unsafe {
                    HouseClass::Is_Ally_12(
                        &raw const (*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                        })
                        .cast_const()),
                        (obj).cast_const(),
                    )
                }) || ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_134)) != 0)
                {
                    'switch: {
                        match { ((unsafe { AbstractClass::What_Am_I(&raw const (*( obj as *const AbstractClass))) }) as i32) }
                        {
                            __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                                if ((*(obj as *mut UnitClass)).get_IsDriving() != 0)
                                    || (unsafe {
                                        Target_Legal_202((*(obj as *mut UnitClass)).NavCom)
                                    })
                                {
                                    if ((retval as i32) < (MoveType_MOVE_MOVING_BLOCK as i32)) {
                                        retval = MoveType_MOVE_MOVING_BLOCK;
                                    }
                                } else {
                                    if ((retval as i32) < (MoveType_MOVE_TEMP as i32)) {
                                        retval = MoveType_MOVE_TEMP;
                                    }
                                }
                                break 'switch;
                            }
                            __v if __v == (RTTIType_RTTI_TERRAIN as i32)
                                || __v == (RTTIType_RTTI_AIRCRAFT as i32)
                                || __v == (RTTIType_RTTI_BUILDING as i32) =>
                            {
                                return (MoveType_MOVE_NO);
                            }
                            _ => {
                                break 'switch;
                            }
                        }
                    };
                } else {
                    if (!(unsafe { ObjectClass::Is_Techno(&raw const (*(obj).cast_const())) }))
                        || (!(unsafe {
                            TechnoClass::Is_Cloaked_76(
                                &raw const (*(obj as *mut TechnoClass).cast_const()), (self as *const InfantryClass as *const TechnoClass),
                                false,
                            )
                        }))
                    {
                        if ((unsafe {
                            TechnoClass::Combat_Damage((self as *const InfantryClass as *const TechnoClass), -1_i32)
                        }) <= (0))
                        {
                            return (MoveType_MOVE_NO);
                        }
                        switch!(
                            match ((unsafe { AbstractClass::What_Am_I(&raw const (*( obj as *const AbstractClass)),) }) as i32)
                            {
                                __v if __v == (RTTIType_RTTI_TERRAIN as i32) => {
                                    return (MoveType_MOVE_NO);
                                }
                                __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                                    if (((unsafe {
                                        InfantryClass::to_InfantryType(
                                            &raw const (*(obj as *mut InfantryClass)),
                                        )
                                    }) as i32)
                                        == (InfantryType_INFANTRY_SPY as i32))
                                        && (!((*(unsafe {
                                            CCPtr_InfantryTypeClass_::operator_arrow(
                                                &raw const self.Class,
                                            )
                                        })).get_IsDog()
                                            != 0))
                                    {
                                        retval = MoveType_MOVE_TEMP;
                                        break;
                                    }
                                }
                                _ => {
                                    if ((retval as i32) < (MoveType_MOVE_DESTROYABLE as i32)) {
                                        retval = MoveType_MOVE_DESTROYABLE;
                                    }
                                    break;
                                }
                            }
                        );
                    } else {
                        if ((retval as i32) < (MoveType_MOVE_CLOAK as i32)) {
                            retval = MoveType_MOVE_CLOAK;
                        }
                    }
                }
            }
            obj = (*obj).Next;
        }
        if (((retval as i32) == (MoveType_MOVE_OK as i32)) && (!(self.get_IsTethered() != 0)))
            && (((*(unsafe {
                GroundTypeRecorder::operator_index_1(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ground_122)),
                    ((unsafe { CellClass::Land_Type(&raw const (*(cellptr).cast_const())) })
                        as i32),
                )
            }))
            .Cost[(SpeedType_SPEED_FOOT) as usize])
                == (0))
        {
            return (MoveType_MOVE_NO);
        }
        if ((retval as i32) == (MoveType_MOVE_OK as i32)) && ((*cellptr).Flag.Occupy.Vehicle != 0) {
            return (MoveType_MOVE_NO);
        }
        if (((*cellptr).InfType as i32) != (HousesType_HOUSE_NONE as i32)) {
            if (unsafe {
                HouseClass::Is_Ally_13(
                    &raw const (*(unsafe {
                        CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                    })
                    .cast_const()),
                    (*cellptr).InfType,
                )
            }) {
                if ((((*cellptr).Flag.Composite as i32) & (31)) == (31)) {
                    if ((retval as i32) < (MoveType_MOVE_MOVING_BLOCK as i32)) {
                        retval = MoveType_MOVE_MOVING_BLOCK;
                    }
                }
            } else {
                if ((unsafe { TechnoClass::Combat_Damage((self as *const InfantryClass as *const TechnoClass), -1_i32) })
                    > (0))
                {
                    if ((retval as i32) < (MoveType_MOVE_DESTROYABLE as i32)) {
                        retval = MoveType_MOVE_DESTROYABLE;
                    }
                } else {
                    return (MoveType_MOVE_NO);
                }
            }
        }
        if ((retval as i32) == (MoveType_MOVE_OK as i32))
            && ((((*cellptr).Flag.Composite as i32) & (31)) == (31))
        {
            return (MoveType_MOVE_NO);
        }
        return (retval);
    }
unsafe fn Overlap_List(&self, _a0: bool) -> *const i16 {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *const InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsDog()
            != 0)
        {
            return (unsafe {
                let _coord: u32 = self.Coord;
                let _radius: i32 = (((24)
                    + (if ((self.Doing as i32) == (DoType_DO_DOG_MAUL as i32)) {
                        40
                    } else {
                        0
                    }))
                    + (if ((self.Doing as i32) >= (DoType_DO_GUN_DEATH as i32))
                        && ((self.Doing as i32) <= (DoType_DO_FIRE_DEATH as i32))
                    {
                        40
                    } else {
                        0
                    }));
                Coord_Spillage_List_203(_coord, _radius)
            });
        } else {
            return (unsafe {
                Coord_Spillage_List_205(
                    self.Coord,
                    &(*rect_204_get_mut()),
                    true,
                )
            });
        }
        panic!("ub: non-void function does not return a value")
    }
pub unsafe fn Can_Fire(&self, mut target: u16, which: i32) -> FireErrorType {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *const InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if ((unsafe { TechnoClass::Combat_Damage((self as *const InfantryClass as *const TechnoClass), -1_i32) }) < (0)) {
            let targ: *mut TechnoClass = (unsafe { TechnoClass::As_Techno_2(target, true) });
            if ((targ).is_null())
                || ({
                    let mut __tmp_38: fixed = std::mem::zeroed();
                    (unsafe {
                        ((*{
                                (unsafe {
                                    ObjectClass::Health_Ratio(&raw const (*( targ as *const ObjectClass)), &raw mut __tmp_38)
                                });
                                &mut __tmp_38
                            })) >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_135))
                                .ConditionGreen)
                    })
                })
            {
                return (FireErrorType_FIRE_ILLEGAL);
            }
        }
        if (self.get_IsDriving() != 0)
            || (((unsafe { Target_Legal_202(self.NavCom) })
                && ((self.Doing as i32) != (DoType_DO_NOTHING as i32)))
                && (!((*MasterDoControls_201_get_mut())
                    [(self.Doing) as usize].get_Interrupt()
                    != 0)))
        {
            return (FireErrorType_FIRE_MOVING);
        }
        if ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsDog()
            != 0)
        {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_InfantryClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Infantry_142,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let dog: *mut InfantryClass = (*(unsafe {
                            DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_142,
                                )),
                                index,
                            )
                        }));
                        if (((((dog).cast_const()) != (self as *const InfantryClass))
                            && ((*(unsafe {
                                CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*dog).Class)
                            })).get_IsDog()
                                != 0))
                            && (((*dog).get_IsFiring() != 0) || ((*dog).get_IsInLimbo() != 0)))
                            && (((*dog).TarCom as i32) == (target as i32))
                        {
                            return (FireErrorType_FIRE_ILLEGAL);
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        return (unsafe { TechnoClass::Can_Fire((self as *const InfantryClass as *const TechnoClass), target, which) });
    }
pub unsafe fn Fire_Coord(&self, which: i32) -> u32 {
        let mut coord: u32 =
            (unsafe { TechnoClass::Fire_Coord((self as *const InfantryClass as *const TechnoClass), which) });
        if (self.get_IsProne() != 0) {
            let tclass: *const TechnoTypeClass =
                &(*(unsafe { TechnoClass::Techno_Type_Class((self as *const InfantryClass as *const TechnoClass)) }));
            let weapon: *const WeaponTypeClass = if ((which) == (0)) {
                (*tclass).PrimaryWeapon
            } else {
                (*tclass).SecondaryWeapon
            };
            if (!(weapon).is_null()) && ((*weapon).get_IsElectric() != 0) {
                coord = (unsafe { Coord_Add_99(coord, (unsafe { XY_Coord_105(0, 48) })) });
            }
        }
        return coord;
    }
unsafe fn Enter_Idle_Mode(&mut self, _a0: bool) {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *mut InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        let mut order: MissionType = MissionType_MISSION_GUARD;
        if (unsafe { Target_Legal_202(self.TarCom) }) {
            order = MissionType_MISSION_ATTACK;
            if ((self.Mission as i32) == (MissionType_MISSION_SABOTAGE as i32)) {
                order = MissionType_MISSION_SABOTAGE;
            }
            if ((self.Mission as i32) == (MissionType_MISSION_CAPTURE as i32)) {
                order = MissionType_MISSION_CAPTURE;
            }
        } else {
            (unsafe { FootClass::Handle_Navigation_List((self as *mut InfantryClass as *mut FootClass)) });
            if (unsafe { Target_Legal_202(self.NavCom) }) {
                order = MissionType_MISSION_MOVE;
                if ((self.Mission as i32) == (MissionType_MISSION_CAPTURE as i32)) {
                    order = MissionType_MISSION_CAPTURE;
                }
                if ((self.Mission as i32) == (MissionType_MISSION_SABOTAGE as i32)) {
                    order = MissionType_MISSION_SABOTAGE;
                }
            } else {
                if ((((self.Mission as i32) == (MissionType_MISSION_GUARD as i32))
                    || ((self.Mission as i32) == (MissionType_MISSION_GUARD_AREA as i32)))
                    || ((*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_82))
                        [(self.Mission) as usize].get_IsZombie()
                        != 0))
                    || ((*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_82))
                        [(self.Mission) as usize].get_IsParalyzed()
                        != 0)
                {
                    return;
                }
                if ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsDog()
                    != 0)
                {
                    if ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsHuman()
                        != 0)
                        || (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) })
                    {
                        order = MissionType_MISSION_GUARD;
                    } else {
                        order = MissionType_MISSION_GUARD_AREA;
                        self.ArchiveTarget = (unsafe {
                            As_Target_248(
                                (unsafe {
                                    Coord_Cell_77(
                                        (unsafe {
                                            ObjectClass::Center_Coord((self as *mut InfantryClass as *mut ObjectClass))
                                        }),
                                    )
                                }),
                            )
                        });
                    }
                } else {
                    if ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsHuman()
                        != 0)
                        || (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) })
                    {
                        order = MissionType_MISSION_GUARD;
                    } else {
                        if (((*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                        }))
                        .IQ) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_135))
                            .IQGuardArea))
                        {
                            order = MissionType_MISSION_GUARD;
                        } else {
                            if (unsafe {
                                TechnoClass::Is_Weapon_Equipped((self as *mut InfantryClass as *mut TechnoClass))
                            }) {
                                order = MissionType_MISSION_GUARD_AREA;
                            } else {
                                order = MissionType_MISSION_GUARD;
                            }
                        }
                    }
                }
            }
        }
        (unsafe { MissionClass::Assign_Mission((self as *mut InfantryClass as *mut MissionClass), order) });
    }
unsafe fn Random_Animate(&mut self) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *mut InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (unsafe { self.Is_Ready_To_Random_Animate() }) {
            (unsafe {
                CDTimerClass_FrameTimerClass_::operator_assign_6(
                    &raw mut self.IdleTimer,
                    ((unsafe {
                        let _low: i32 = (unsafe {
                            fixed::operator_mul_16(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Rule_135,
                                ))
                                .RandomAnimateTime,
                                (((15) * (60)) / (2)),
                            )
                        });
                        let _high: i32 = (unsafe {
                            fixed::operator_mul_16(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Rule_135,
                                ))
                                .RandomAnimateTime,
                                (((15) * (60)) * (2)),
                            )
                        });
                        Random_Pick_197(_low, _high)
                    }) as u32),
                )
            });
            if (((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFraidyCat()
                != 0)
                && (!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsHuman()
                    != 0)))
                && ((self.Fear as i32) > (FearType_FEAR_ANXIOUS as i32))
            {
                (unsafe { self.Scatter((0_u32), true, false) });
                return (true);
            }
            switch!(match (unsafe { Random_Pick_197(0, 10,) }) {
                __v if __v == 0 => {
                    if ((*(unsafe {
                        CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class)
                    })).get_IsDog()
                        != 0)
                    {
                        (unsafe { self.Do_Action(DoType_DO_IDLE1, false) });
                    }
                    break;
                }
                __v if __v == 1 => {
                    (unsafe { self.Do_Action(DoType_DO_SALUTE1, false) });
                    break;
                }
                __v if __v == 2 => {
                    (unsafe { self.Do_Action(DoType_DO_SALUTE2, false) });
                    break;
                }
                __v if __v == 3 => {
                    (unsafe { self.Do_Action(DoType_DO_GESTURE1, false) });
                    break;
                }
                __v if __v == 4 => {
                    (unsafe { self.Do_Action(DoType_DO_GESTURE2, false) });
                    break;
                }
                __v if __v == 5 => {
                    (unsafe { self.Do_Action(DoType_DO_IDLE1, false) });
                    break;
                }
                __v if __v == 6 => {
                    (unsafe {
                        FootClass::Mark((self as *mut InfantryClass as *mut FootClass), MarkType_MARK_CHANGE_REDRAW)
                    });
                    (unsafe {
                        FacingClass::Set(
                            &raw mut self.PrimaryFacing,
                            (unsafe {
                                Facing_Dir_244(
                                    ((unsafe {
                                        Random_Pick_196(FacingType_FACING_N, FacingType_FACING_NW)
                                    }) as i32),
                                )
                            }),
                        )
                    });
                    (unsafe {
                        FootClass::Mark((self as *mut InfantryClass as *mut FootClass), MarkType_MARK_CHANGE_REDRAW)
                    });
                    break;
                }
                __v if __v == 7 => {
                    (unsafe { self.Do_Action(DoType_DO_IDLE2, false) });
                    (unsafe {
                        FootClass::Mark((self as *mut InfantryClass as *mut FootClass), MarkType_MARK_CHANGE_REDRAW)
                    });
                    (unsafe {
                        FacingClass::Set(
                            &raw mut self.PrimaryFacing,
                            (unsafe {
                                Facing_Dir_244(
                                    ((unsafe {
                                        Random_Pick_196(FacingType_FACING_N, FacingType_FACING_NW)
                                    }) as i32),
                                )
                            }),
                        )
                    });
                    (unsafe {
                        FootClass::Mark((self as *mut InfantryClass as *mut FootClass), MarkType_MARK_CHANGE_REDRAW)
                    });
                    if (((!(unsafe {
                        ObjectClass::Is_Selected_By_Player((self as *mut InfantryClass as *mut ObjectClass))
                    })) && (self.get_IsOwnedByPlayer() != 0))
                        && (((unsafe {
                            InfantryClass::to_InfantryType(
                                &raw const (*(self as *mut InfantryClass)),
                            )
                        }) as i32)
                            == (InfantryType_INFANTRY_TANYA as i32)))
                        && ((unsafe { Sim_Random_Pick_55(0, 2) }) == (0))
                    {
                        (unsafe {
                            Sound_Effect_199(
                                VocType_VOC_TANYA_SHAKE,
                                self.Coord,
                                1,
                                HousesType_HOUSE_NONE,
                            )
                        });
                    }
                    break;
                }
                __v if __v == 8 => {
                    (unsafe {
                        FootClass::Mark((self as *mut InfantryClass as *mut FootClass), MarkType_MARK_CHANGE_REDRAW)
                    });
                    (unsafe {
                        FacingClass::Set(
                            &raw mut self.PrimaryFacing,
                            (unsafe {
                                Facing_Dir_244(
                                    ((unsafe {
                                        Random_Pick_196(FacingType_FACING_N, FacingType_FACING_NW)
                                    }) as i32),
                                )
                            }),
                        )
                    });
                    (unsafe {
                        FootClass::Mark((self as *mut InfantryClass as *mut FootClass), MarkType_MARK_CHANGE_REDRAW)
                    });
                    if (!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsHuman()
                        != 0))
                        && ((*(unsafe {
                            CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class)
                        })).get_IsFraidyCat()
                            != 0)
                    {
                        (unsafe { self.Scatter((0_u32), true, false) });
                    }
                    break;
                }
                __v if __v == 9 || __v == 10 => {
                    (unsafe {
                        FootClass::Mark((self as *mut InfantryClass as *mut FootClass), MarkType_MARK_CHANGE_REDRAW)
                    });
                    (unsafe {
                        FacingClass::Set(
                            &raw mut self.PrimaryFacing,
                            (unsafe {
                                Facing_Dir_244(
                                    ((unsafe {
                                        Random_Pick_196(FacingType_FACING_N, FacingType_FACING_NW)
                                    }) as i32),
                                )
                            }),
                        )
                    });
                    (unsafe {
                        FootClass::Mark((self as *mut InfantryClass as *mut FootClass), MarkType_MARK_CHANGE_REDRAW)
                    });
                }
                _ => {}
            });
            return (true);
        }
        return (false);
    }
unsafe fn Scatter(&mut self, mut threat: u32, mut forced: bool, nokidding: bool) {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *mut InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (self.get_IsDriving() != 0) {
            forced = false;
        }
        if (!((*std::cell::LazyCell::force_mut(&mut *&raw mut MissionControl_82))
            [(self.Mission) as usize].get_IsScatter()
            != 0))
            && (!(forced))
        {
            return;
        }
        if ((!((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFraidyCat()
            != 0))
            && (unsafe { Target_Legal_202(self.TarCom) }))
            && (!(forced))
        {
            return;
        }
        if ((self.Doing as i32) != (DoType_DO_NOTHING as i32))
            && (!((*MasterDoControls_201_get_mut())
                [(self.Doing) as usize].get_Interrupt()
                != 0))
        {
            return;
        }
        if ((((!((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_135)).get_IsScatter() != 0))
            && (!(nokidding)))
            && ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsHuman()
                != 0))
            && (!(forced)))
            && (!(unsafe { CCPtr_TeamClass_::Is_Valid(&raw const self.Team) }))
        {
            return;
        }
        if (forced)
            || ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFraidyCat()
                != 0)
        {
            let mut toface: FacingType = (0 as c_char);
            if (threat != 0) {
                toface =
                    (unsafe { Dir_Facing_252((unsafe { Direction8_112(threat, self.Coord) })) });
                toface = (unsafe {
                    let _a: FacingType = toface;
                    operator_add_15(
                        _a,
                        (((unsafe { Random_Pick_197(0, 4) }) - (2)) as FacingType),
                    )
                });
            } else {
                let mut coord: u32 = (unsafe {
                    Coord_Fraction_102(
                        (unsafe { ObjectClass::Center_Coord((self as *mut InfantryClass as *mut ObjectClass)) }),
                    )
                });
                if ((coord as i64) != (8388736_i64)) {
                    toface = (unsafe {
                        Dir_Facing_252(
                            (unsafe {
                                let _x2: i32 = (unsafe { Coord_X_109(coord) });
                                let _y2: i32 = (unsafe { Coord_Y_110(coord) });
                                Desired_Facing8_113(128, 128, _x2, _y2)
                            }),
                        )
                    });
                } else {
                    toface = (unsafe {
                        Dir_Facing_252(
                            (unsafe { FacingClass::Current(&raw const self.PrimaryFacing) }),
                        )
                    });
                }
                toface = (unsafe {
                    let _a: FacingType = toface;
                    operator_add_15(
                        _a,
                        (((unsafe { Random_Pick_197(0, 4) }) - (2)) as FacingType),
                    )
                });
            }
            let mut newcell: i16 = 0_i16;
            let mut altcell: i16 = 0_i16;
            let mut face: FacingType = (0 as c_char);
            face = FacingType_FACING_N;
            'loop_: while ((face as i32) < (FacingType_FACING_COUNT as i32)) {
                'for_body: {
                    let newface: FacingType = (unsafe {
                        let _a: FacingType = toface;
                        operator_add_15(_a, face)
                    });
                    newcell = ((unsafe {
                        Adjacent_Cell_107(((unsafe { Coord_Cell_77(self.Coord) }) as u32), newface)
                    }) as i16);
                    if (unsafe {
                        MapClass::In_Radar_21(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_130)),
                            newcell,
                        )
                    }) && (((unsafe { self.Can_Enter_Cell(newcell, FacingType_FACING_NONE) })
                        as i32)
                        == (MoveType_MOVE_OK as i32))
                    {
                        if ((altcell as i32) == (0)) {
                            altcell = newcell;
                        }
                        if !(unsafe {
                            CellClass::Is_Bridge_Here(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_6(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_130,
                                        )),
                                        newcell,
                                    )
                                })),
                            )
                        }) {
                            break 'loop_;
                        }
                    }
                }
                (unsafe {
                    let _value: *mut FacingType = &mut face;
                    operator_post_inc_14(_value, 0)
                });
            }
            if ((face as i32) == (FacingType_FACING_COUNT as i32)) {
                newcell = 0_i16;
            }
            if ((newcell as i32) == (0)) {
                newcell = altcell;
            }
            if ((newcell as i32) != (0)) {
                (unsafe {
                    MissionClass::Assign_Mission((self as *mut InfantryClass as *mut MissionClass),
                        MissionType_MISSION_MOVE,
                    )
                });
                (unsafe { self.Assign_Destination((unsafe { As_Target_248(newcell) })) });
            }
        }
    }
unsafe fn Look(&mut self, incremental: bool) {
        self.LookCell = (unsafe { Coord_Cell_77(self.Coord) });
        (unsafe { TechnoClass::Look((self as *mut InfantryClass as *mut TechnoClass), incremental) });
    }
pub unsafe fn Do_Action(&mut self, mut todo: DoType, force: bool) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *mut InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if ((todo as i32) == (DoType_DO_NOTHING as i32))
            || (((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) }))
                .DoControls[(todo) as usize]
                .Count as i32)
                == (0))
        {
            return (false);
        }
        if (((unsafe { InfantryClass::to_InfantryType(&raw const (*(self as *mut InfantryClass))) })
            as i32)
            == (InfantryType_INFANTRY_SPY as i32))
            && ((todo as i32) >= (DoType_DO_GESTURE1 as i32))
        {
            todo = (((DoType_DO_IDLE1 as i32) + (unsafe { Random_Pick_197(0, 1) })) as DoType);
        }
        if ((todo as i32) != (self.Doing as i32))
            && ((((self.Doing as i32) == (DoType_DO_NOTHING as i32)) || (force))
                || ((*MasterDoControls_201_get_mut())
                    [(self.Doing) as usize].get_Interrupt()
                    != 0))
        {
            (unsafe { FootClass::Mark((self as *mut InfantryClass as *mut FootClass), MarkType_MARK_OVERLAP_UP) });
            self.Doing = todo;
            (unsafe { FootClass::Mark((self as *mut InfantryClass as *mut FootClass), MarkType_MARK_OVERLAP_DOWN) });
            if ((todo as i32) == (DoType_DO_IDLE1 as i32))
                || ((todo as i32) == (DoType_DO_IDLE2 as i32))
            {
                (unsafe {
                    let _rate: i32 = (unsafe {
                        GameOptionsClass::Normalize_Delay(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_169)),
                            ((*MasterDoControls_201_get_mut())
                                [(self.Doing) as usize]
                                .Rate as i32),
                        )
                    });
                    StageClass::Set_Rate((self as *mut InfantryClass as *mut StageClass), _rate)
                });
            } else {
                (unsafe {
                    let _rate: i32 =
                        ((*MasterDoControls_201_get_mut())
                            [(self.Doing) as usize]
                            .Rate as i32);
                    StageClass::Set_Rate((self as *mut InfantryClass as *mut StageClass), _rate)
                });
            }
            (unsafe { StageClass::Set_Stage((self as *mut InfantryClass as *mut StageClass), 0) });
            if ((self.Strength as i32) == (0)) {
                (unsafe { self.Stop_Driver() });
            }
            if ((todo as i32) == (DoType_DO_DOG_MAUL as i32)) {
                (unsafe { self.Stop_Driver() });
                (unsafe { self.Assign_Destination((0_u16)) });
            }
            'switch: {
                match { (todo as i32) } {
                    __v if __v == (DoType_DO_LIE_DOWN as i32) => {
                        self.set_IsProne( (true as u32));
                        break 'switch;
                    }
                    __v if __v == (DoType_DO_GET_UP as i32) => {
                        self.set_IsProne( (false as u32));
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            return (true);
        }
        return (false);
    }
unsafe fn Stop_Driver(&mut self) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *mut InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if ((unsafe { FootClass::Head_To_Coord((self as *mut InfantryClass as *const FootClass)) }) != 0) {
            (unsafe {
                let _coord: u32 =
                    (unsafe { FootClass::Head_To_Coord((self as *mut InfantryClass as *const FootClass)) });
                InfantryClass::Clear_Occupy_Bit_35((self as *mut InfantryClass), _coord)
            });
        }
        (unsafe {
            let _coord: u32 = self.Coord;
            InfantryClass::Set_Occupy_Bit_33((self as *mut InfantryClass), _coord)
        });
        if ((self.Doing as i32) != (DoType_DO_STAND_READY as i32)) {
            self.StopDriverFrame = (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_60));
        }
        if ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsDog()
            != 0)
        {
            (unsafe { self.Do_Action(DoType_DO_STAND_READY, false) });
        } else {
            if (self.get_IsProne() != 0) {
                (unsafe { self.Do_Action(DoType_DO_PRONE, false) });
            } else {
                (unsafe { self.Do_Action(DoType_DO_STAND_READY, false) });
            }
        }
        if (((unsafe {
            let _cell: i16 = (unsafe { Coord_Cell_77(self.Coord) });
            self.Can_Enter_Cell(_cell, FacingType_FACING_NONE)
        }) as i32)
            == (MoveType_MOVE_OK as i32))
        {
            self.set_IsZoneCheat( (false as u32));
        } else {
            self.set_IsZoneCheat( (true as u32));
        }
        return (unsafe { FootClass::Stop_Driver((self as *mut InfantryClass as *mut FootClass)) });
    }
unsafe fn Start_Driver(&mut self, headto: *mut u32) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *mut InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        let old: u32 = (*headto);
        (*headto) = (unsafe {
            let _coord: u32 = (unsafe {
                let _coord: u32 = (*headto);
                let _dir: DirType = (unsafe {
                    let _a: DirType = (unsafe { Direction_116(((*headto) as u16)) });
                    operator_add_121(_a, DirType_DIR_S)
                });
                Coord_Move_51(_coord, _dir, 124)
            });
            CellClass::Closest_Free_Spot(
                &raw const (*(unsafe {
                    MapClass::operator_index_9(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_130)),
                        (*headto),
                    )
                })),
                _coord,
                false,
            )
        });
        if (!((*headto) != 0))
            && (((unsafe {
                self.Can_Enter_Cell((unsafe { Coord_Cell_77(old) }), FacingType_FACING_NONE)
            }) as i32)
                == (MoveType_MOVE_OK as i32))
        {
            (*headto) = (unsafe {
                let _coord: u32 = (unsafe {
                    Coord_Move_51(
                        old,
                        (unsafe {
                            let _a: DirType = (unsafe { Direction_116(((*headto) as u16)) });
                            operator_add_121(_a, DirType_DIR_S)
                        }),
                        128,
                    )
                });
                CellClass::Closest_Free_Spot(
                    &raw const (*(unsafe {
                        MapClass::operator_index_9(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_130)),
                            old,
                        )
                    })),
                    _coord,
                    true,
                )
            });
        }
        if ((*headto) != 0)
            && (unsafe { FootClass::Start_Driver((self as *mut InfantryClass as *mut FootClass), headto) })
        {
            if !(self.get_IsActive() != 0) {
                return (false);
            }
            (unsafe {
                let _coord: u32 = self.Coord;
                InfantryClass::Clear_Occupy_Bit_35((self as *mut InfantryClass), _coord)
            });
            (unsafe { InfantryClass::Set_Occupy_Bit_33((self as *mut InfantryClass), (*headto)) });
            return (true);
        }
        return (false);
    }
pub unsafe fn Limbo(&mut self) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *mut InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if !(self.get_IsInLimbo() != 0) {
            (unsafe { self.Stop_Driver() });
            (unsafe {
                let _coord: u32 = self.Coord;
                InfantryClass::Clear_Occupy_Bit_35((self as *mut InfantryClass), _coord)
            });
        }
        return (unsafe { RadioClass::Limbo((self as *mut InfantryClass as *mut RadioClass)) });
    }
unsafe fn Fire_At(&mut self, mut target: u16, which: i32) -> *mut BulletClass {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *mut InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        (unsafe { FootClass::Mark((self as *mut InfantryClass as *mut FootClass), MarkType_MARK_OVERLAP_UP) });self.set_IsFiring( (false as u32));
        (unsafe { FootClass::Mark((self as *mut InfantryClass as *mut FootClass), MarkType_MARK_OVERLAP_DOWN) });
        let bullet: *mut BulletClass =
            (unsafe { TechnoClass::Fire_At((self as *mut InfantryClass as *mut TechnoClass), target, which) });
        if (!((bullet).is_null())) && (!(self.get_IsInLimbo() != 0)) {
            if ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFraidyCat()
                != 0)
                && (!(self.Ammo != 0))
            {
                self.Fear = FearType_FEAR_MAXIMUM;
                if ((self.Mission as i32) == (MissionType_MISSION_ATTACK as i32))
                    || ((self.Mission as i32) == (MissionType_MISSION_HUNT as i32))
                {
                    (unsafe {
                        MissionClass::Assign_Mission((self as *mut InfantryClass as *mut MissionClass),
                            MissionType_MISSION_GUARD,
                        )
                    });
                }
            }
        }
        return (bullet);
    }
unsafe fn Unlimbo(&mut self, mut coord: u32, facing: DirType) -> bool {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *mut InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        coord = (unsafe {
            let _coord: u32 = coord;
            CellClass::Closest_Free_Spot(
                &raw const (*(unsafe {
                    MapClass::operator_index_9(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_130)),
                        coord,
                    )
                })),
                _coord,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_134)) != 0),
            )
        });
        if (coord == 0) {
            return (false);
        }
        if (unsafe { FootClass::Unlimbo((self as *mut InfantryClass as *mut FootClass), coord, facing) }) {
            match (
                {
                    ((1_i64)
                        << ((*(unsafe {
                            CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .Type as i32))
                },
                &mut ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                    .IScan),
            ) {
                (__tmp_29, __tmp_30) => {
                    (*__tmp_30) = (((*__tmp_30) as i64) | __tmp_29) as u32;
                }
            };
            match (
                {
                    ((1_i64)
                        << ((*(unsafe {
                            CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .Type as i32))
                },
                &mut ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                    .ActiveIScan),
            ) {
                (__tmp_31, __tmp_32) => {
                    (*__tmp_32) = (((*__tmp_32) as i64) | __tmp_31) as u32;
                }
            };
            if (((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) }))
                .SightRange)
                == (0))
            {self.set_IsDiscoveredByPlayer( (false as u32));
            }
            (unsafe { InfantryClass::Set_Occupy_Bit_33((self as *mut InfantryClass), coord) });
            return (true);
        }
        return (false);
    }
unsafe fn Greatest_Threat(&self, mut threat: ThreatType) -> u16 {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *const InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if ((!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsHuman()
            != 0))
            && ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsCapture()
                != 0))
            && (!(unsafe { TechnoClass::Is_Weapon_Equipped((self as *const InfantryClass as *const TechnoClass)) }))
        {
            if (((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).ToCapture
                as i32)
                != ((0_u16) as i32))
                && ((unsafe {
                    let _coord: u32 =
                        ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                            .ToCapture as u32);
                    ObjectClass::Distance_27((self as *const InfantryClass as *const ObjectClass), _coord)
                }) < (3840))
            {
                return ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) }))
                    .ToCapture);
            }
            threat = (unsafe {
                let _a: ThreatType = threat;
                operator_bitor_2(_a, ThreatType_THREAT_CAPTURE)
            });
        }
        if !(unsafe { TechnoClass::Is_Weapon_Equipped((self as *const InfantryClass as *const TechnoClass)) }) {
            if (((!((*(unsafe {
                CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class)
            })).get_IsCapture()
                != 0))
                && (((unsafe {
                    InfantryClass::to_InfantryType(&raw const (*(self as *const InfantryClass)))
                }) as i32)
                    != (InfantryType_INFANTRY_RENOVATOR as i32)))
                && (((unsafe {
                    InfantryClass::to_InfantryType(&raw const (*(self as *const InfantryClass)))
                }) as i32)
                    != (InfantryType_INFANTRY_SPY as i32)))
                && (((unsafe {
                    InfantryClass::to_InfantryType(&raw const (*(self as *const InfantryClass)))
                }) as i32)
                    != (InfantryType_INFANTRY_THIEF as i32))
            {
                return (0_u16);
            }
        }
        if (((unsafe {
            InfantryClass::to_InfantryType(&raw const (*(self as *const InfantryClass)))
        }) as i32)
            == (InfantryType_INFANTRY_TANYA as i32))
            && ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsHuman()
                != 0)
        {
            return (0_u16);
        }
        if !(((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) }))
            .PrimaryWeapon)
            .is_null())
        {
            threat = (unsafe {
                let _a: ThreatType = threat;
                operator_bitor_2(
                    _a,
                    (unsafe {
                        WeaponTypeClass::Allowed_Threats(
                            &raw const (*(*(unsafe {
                                CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .PrimaryWeapon),
                        )
                    }),
                )
            });
        }
        if !(((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) }))
            .SecondaryWeapon)
            .is_null())
        {
            threat = (unsafe {
                let _a: ThreatType = threat;
                operator_bitor_2(
                    _a,
                    (unsafe {
                        WeaponTypeClass::Allowed_Threats(
                            &raw const (*(*(unsafe {
                                CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class)
                            }))
                            .SecondaryWeapon),
                        )
                    }),
                )
            });
        }
        if (unsafe { TechnoClass::Is_Weapon_Equipped((self as *const InfantryClass as *const TechnoClass)) })
            && ((*(*(*(unsafe {
                CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class)
            }))
            .PrimaryWeapon)
                .WarheadPtr).get_IsOrganic()
                != 0)
        {
            threat = (unsafe {
                let _a: ThreatType = threat;
                operator_bitand_4(
                    _a,
                    !((unsafe {
                        let _a: ThreatType = (unsafe {
                            let _a: ThreatType = (unsafe {
                                operator_bitor_2(
                                    ThreatType_THREAT_BUILDINGS,
                                    ThreatType_THREAT_VEHICLES,
                                )
                            });
                            operator_bitor_2(_a, ThreatType_THREAT_BOATS)
                        });
                        operator_bitor_2(_a, ThreatType_THREAT_AIR)
                    }) as i32),
                )
            });
        }
        if (unsafe { TechnoClass::Is_Weapon_Equipped((self as *const InfantryClass as *const TechnoClass)) })
            && ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsHuman()
                != 0)
        {
            threat = (unsafe {
                let _a: ThreatType = threat;
                operator_bitand_4(_a, !(ThreatType_THREAT_BUILDINGS as i32))
            });
        }
        if ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsBomber()
            != 0)
            && (!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsHuman()
                != 0))
        {
            threat = (unsafe {
                let _a: ThreatType = threat;
                operator_bitor_2(_a, ThreatType_THREAT_BUILDINGS)
            });
        }
        if (((unsafe {
            InfantryClass::to_InfantryType(&raw const (*(self as *const InfantryClass)))
        }) as i32)
            == (InfantryType_INFANTRY_THIEF as i32))
        {
            threat = (unsafe {
                let _a: ThreatType = (unsafe {
                    let _a: ThreatType = threat;
                    operator_bitor_2(_a, ThreatType_THREAT_CAPTURE)
                });
                operator_bitor_2(_a, ThreatType_THREAT_TIBERIUM)
            });
        }
        return (unsafe {
            FootClass::Greatest_Threat((self as *const InfantryClass as *const FootClass).cast_const(), threat)
        });
    }
unsafe fn Response_Select(&mut self) {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *mut InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_58)) {
            return;
        }
        if ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsCivilian()
            != 0)
            && (((unsafe {
                InfantryClass::to_InfantryType(&raw const (*(self as *mut InfantryClass)))
            }) as i32)
                != (InfantryType_INFANTRY_EINSTEIN as i32))
        {
            let mut response: VocType = VocType_VOC_NONE;
            if ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFemale()
                != 0)
            {
                response = VocType_VOC_GIRL_YEAH;
            } else {
                response = VocType_VOC_GUY_YEAH;
            }
            (unsafe {
                let mut _volume: fixed = {
                    let mut __v: fixed = std::mem::zeroed();
                    fixed::construct_1(&raw mut __v, 1);
                    __v
                };
                Sound_Effect_198(
                    response,
                    &mut _volume,
                    ((self.ID) + (1)),
                    0_i16,
                    HousesType_HOUSE_NONE,
                )
            });
        } else {
            let mut size: i32 = 0;
            let mut response: *mut VocType = std::ptr::null_mut();
            let mut house: HousesType =
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_132))).ActLike;
            'switch: {
                match {
                    ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) }))
                        .Type as i32)
                } {
                    __v if __v == (InfantryType_INFANTRY_GENERAL as i32) => {
                        if ((house as i32) != (HousesType_HOUSE_USSR as i32))
                            && ((house as i32) != (HousesType_HOUSE_BAD as i32))
                        {
                            response =
                                (*_stavros_214_get_mut())
                                    .as_mut_ptr();
                            size = (((::std::mem::size_of::<[VocType; 2]>() as usize)
                                .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                                as i32);
                        } else {
                            response = (*_default_response_213_get_mut())
                            .as_mut_ptr();
                            size = (((::std::mem::size_of::<[VocType; 7]>() as usize)
                                .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                                as i32);
                        }
                        house = HousesType_HOUSE_USSR;
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_DOG as i32) => {
                        response =
                            (*_dog_response_208_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 1]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_EINSTEIN as i32) => {
                        response =
                            (*_ein_response_207_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 1]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_SPY as i32) => {
                        response =
                            (*_spy_response_209_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 2]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        if ((house as i32) == (HousesType_HOUSE_USSR as i32)) {
                            response = (*_default_response_213_get_mut())
                            .as_mut_ptr();
                            size = (((::std::mem::size_of::<[VocType; 7]>() as usize)
                                .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                                as i32);
                        }
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_MEDIC as i32) => {
                        response =
                            (*_medic_response_210_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 2]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_MECHANIC as i32) => {
                        response = (*_mechanic_response_215_get_mut())
                        .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 3]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_SHOCK as i32) => {
                        response =
                            (*_shock_response_216_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 3]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_TANYA as i32) => {
                        response =
                            (*_tanya_response_211_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 3]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_THIEF as i32) => {
                        response =
                            (*_thief_response_212_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 2]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_RENOVATOR as i32) => {
                        response =
                            (*_eng_response_206_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 2]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    _ => {
                        response =
                            (*_default_response_213_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 7]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                }
            };
            if !((response).is_null()) {
                (unsafe {
                    let mut _volume: fixed = {
                        let mut __v: fixed = std::mem::zeroed();
                        fixed::construct_1(&raw mut __v, 1);
                        __v
                    };
                    Sound_Effect_198(
                        (*response
                            .offset((unsafe { Sim_Random_Pick_55(0, ((size) - (1))) }) as isize)),
                        &mut _volume,
                        ((self.ID) + (1)),
                        0_i16,
                        house,
                    )
                });
            }
        }
    }
unsafe fn Response_Move(&mut self) {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *mut InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_58)) {
            return;
        }
        if ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsCivilian()
            != 0)
            && (((unsafe {
                InfantryClass::to_InfantryType(&raw const (*(self as *mut InfantryClass)))
            }) as i32)
                != (InfantryType_INFANTRY_EINSTEIN as i32))
        {
            let mut response: VocType = 0_i16;
            if ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFemale()
                != 0)
            {
                response = VocType_VOC_GIRL_OKAY;
            } else {
                response = VocType_VOC_GUY_OKAY;
            }
            (unsafe {
                let mut _volume: fixed = {
                    let mut __v: fixed = std::mem::zeroed();
                    fixed::construct_1(&raw mut __v, 1);
                    __v
                };
                Sound_Effect_198(
                    response,
                    &mut _volume,
                    ((self.ID) + (1)),
                    0_i16,
                    HousesType_HOUSE_NONE,
                )
            });
        } else {
            let mut size: i32 = 0;
            let mut response: *mut VocType = std::ptr::null_mut();
            let mut house: HousesType =
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_132))).ActLike;
            'switch: {
                match {
                    ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) }))
                        .Type as i32)
                } {
                    __v if __v == (InfantryType_INFANTRY_GENERAL as i32) => {
                        if ((house as i32) != (HousesType_HOUSE_USSR as i32))
                            && ((house as i32) != (HousesType_HOUSE_BAD as i32))
                        {
                            response =
                                (*_stavros_225_get_mut())
                                    .as_mut_ptr();
                            size = (((::std::mem::size_of::<[VocType; 2]>() as usize)
                                .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                                as i32);
                        } else {
                            response = (*_default_response_224_get_mut())
                            .as_mut_ptr();
                            size = (((::std::mem::size_of::<[VocType; 5]>() as usize)
                                .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                                as i32);
                        }
                        house = HousesType_HOUSE_USSR;
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_DOG as i32) => {
                        response =
                            (*_dog_response_219_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 1]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_EINSTEIN as i32) => {
                        response =
                            (*_ein_response_218_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 2]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_RENOVATOR as i32) => {
                        response =
                            (*_eng_response_217_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 2]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_SPY as i32) => {
                        response =
                            (*_spy_response_220_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 3]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        if ((house as i32) == (HousesType_HOUSE_USSR as i32)) {
                            response = (*_default_response_224_get_mut())
                            .as_mut_ptr();
                            size = (((::std::mem::size_of::<[VocType; 5]>() as usize)
                                .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                                as i32);
                        }
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_MEDIC as i32) => {
                        response =
                            (*_medic_response_221_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 2]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_MECHANIC as i32) => {
                        response = (*_mechanic_226_get_mut())
                            .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 4]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_SHOCK as i32) => {
                        response = (*_shock_227_get_mut())
                            .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 3]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_TANYA as i32) => {
                        response =
                            (*_tanya_response_222_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 2]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_THIEF as i32) => {
                        response =
                            (*_thief_response_223_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 3]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    _ => {
                        response =
                            (*_default_response_224_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 5]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                }
            };
            if !((response).is_null()) {
                (unsafe {
                    let mut _volume: fixed = {
                        let mut __v: fixed = std::mem::zeroed();
                        fixed::construct_1(&raw mut __v, 1);
                        __v
                    };
                    Sound_Effect_198(
                        (*response
                            .offset((unsafe { Sim_Random_Pick_55(0, ((size) - (1))) }) as isize)),
                        &mut _volume,
                        ((self.ID) + (1)),
                        0_i16,
                        house,
                    )
                });
            }
        }
    }
unsafe fn Response_Attack(&mut self) {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *mut InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_58)) {
            return;
        }
        if ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsCivilian()
            != 0)
            && (((unsafe {
                InfantryClass::to_InfantryType(&raw const (*(self as *mut InfantryClass)))
            }) as i32)
                != (InfantryType_INFANTRY_EINSTEIN as i32))
        {
            let mut response: VocType = 0_i16;
            if ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsFemale()
                != 0)
            {
                response = VocType_VOC_GIRL_OKAY;
            } else {
                response = VocType_VOC_GUY_OKAY;
            }
            (unsafe {
                let mut _volume: fixed = {
                    let mut __v: fixed = std::mem::zeroed();
                    fixed::construct_1(&raw mut __v, 1);
                    __v
                };
                Sound_Effect_198(
                    response,
                    &mut _volume,
                    ((self.ID) + (1)),
                    0_i16,
                    HousesType_HOUSE_NONE,
                )
            });
        } else {
            let mut size: i32 = 0;
            let mut response: *mut VocType = std::ptr::null_mut();
            let mut house: HousesType =
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_132))).ActLike;
            'switch: {
                match {
                    ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) }))
                        .Type as i32)
                } {
                    __v if __v == (InfantryType_INFANTRY_GENERAL as i32) => {
                        if ((house as i32) != (HousesType_HOUSE_USSR as i32))
                            && ((house as i32) != (HousesType_HOUSE_BAD as i32))
                        {
                            response =
                                (*_stavros_236_get_mut())
                                    .as_mut_ptr();
                            size = (((::std::mem::size_of::<[VocType; 1]>() as usize)
                                .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                                as i32);
                        } else {
                            response = (*_default_response_235_get_mut())
                            .as_mut_ptr();
                            size = (((::std::mem::size_of::<[VocType; 8]>() as usize)
                                .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                                as i32);
                        }
                        house = HousesType_HOUSE_USSR;
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_DOG as i32) => {
                        response =
                            (*_dog_response_229_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 1]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_SPY as i32) => {
                        response =
                            (*_spy_response_231_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 3]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        if ((house as i32) == (HousesType_HOUSE_USSR as i32)) {
                            response = (*_default_response_235_get_mut())
                            .as_mut_ptr();
                            size = (((::std::mem::size_of::<[VocType; 8]>() as usize)
                                .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                                as i32);
                        }
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_EINSTEIN as i32) => {
                        response =
                            (*_ein_response_230_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 2]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_RENOVATOR as i32) => {
                        response =
                            (*_eng_response_228_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 2]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_MEDIC as i32) => {
                        response =
                            (*_medic_response_232_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 2]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_MECHANIC as i32) => {
                        response = (*_mechanic_237_get_mut())
                            .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 3]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_SHOCK as i32) => {
                        response = (*_shock_238_get_mut())
                            .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 4]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_TANYA as i32) => {
                        response =
                            (*_tanya_response_233_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 4]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    __v if __v == (InfantryType_INFANTRY_THIEF as i32) => {
                        response =
                            (*_thief_response_234_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 1]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                    _ => {
                        response =
                            (*_default_response_235_get_mut())
                                .as_mut_ptr();
                        size = (((::std::mem::size_of::<[VocType; 8]>() as usize)
                            .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                            as i32);
                        break 'switch;
                    }
                }
            };
            if !((response).is_null()) {
                (unsafe {
                    let mut _volume: fixed = {
                        let mut __v: fixed = std::mem::zeroed();
                        fixed::construct_1(&raw mut __v, 1);
                        __v
                    };
                    Sound_Effect_198(
                        (*response
                            .offset((unsafe { Sim_Random_Pick_55(0, ((size) - (1))) }) as isize)),
                        &mut _volume,
                        ((self.ID) + (1)),
                        0_i16,
                        house,
                    )
                });
            }
        }
    }
unsafe fn What_Action_26(&self, object: *const ObjectClass) -> ActionType {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *const InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        assert!(!((object).is_null()));
        let mut action: ActionType =
            (unsafe { TechnoClass::What_Action_23((self as *const InfantryClass as *const TechnoClass), object) });
        if ((((unsafe {
            InfantryClass::to_InfantryType(&raw const (*(self as *const InfantryClass)))
        }) as i32)
            == (InfantryType_INFANTRY_RENOVATOR as i32))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*( object as *const AbstractClass))) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32)))
            && ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsPlayerControl()
                != 0)
        {
            let bldg: *const BuildingClass = (object as *mut BuildingClass).cast_const();
            if ((*(*bldg).Class).get_IsRepairable() != 0) {
                if (unsafe {
                    HouseClass::Is_Ally_11(
                        &raw const (*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                        })
                        .cast_const()),
                        (bldg as *const TechnoClass),
                    )
                }) {
                    if {
                        let mut __tmp_33: fixed = std::mem::zeroed();
                        (unsafe {
                            fixed::operator_eq_38(
                                &(*{
                                    (unsafe {
                                        ObjectClass::Health_Ratio(&raw const (*( bldg as *const ObjectClass)),
                                            &raw mut __tmp_33,
                                        )
                                    });
                                    &mut __tmp_33
                                }),
                                1,
                            )
                        })
                    } {
                        return (ActionType_ACTION_NO_GREPAIR);
                    }
                    return (ActionType_ACTION_GREPAIR);
                } else {
                    if (unsafe { ObjectClass::Can_Capture(&raw const (*( bldg as *const ObjectClass))) }) {
                        if {
                            let mut __tmp_34: fixed = std::mem::zeroed();
                            (unsafe {
                                ((*{
                                        (unsafe {
                                            ObjectClass::Health_Ratio(&raw const (*( bldg as *const ObjectClass)),
                                                &raw mut __tmp_34,
                                            )
                                        });
                                        &mut __tmp_34
                                    })) <= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_135))
                                        .ConditionRed)
                            })
                        } {
                            return (ActionType_ACTION_CAPTURE);
                        }
                        return (ActionType_ACTION_DAMAGE);
                    }
                }
            }
        }
        if ((unsafe { TechnoClass::Combat_Damage((self as *const InfantryClass as *const TechnoClass), -1_i32) }) < (0))
            && ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsPlayerControl()
                != 0)
        {
            if (unsafe {
                HouseClass::Is_Ally_12(
                    &raw const (*(unsafe {
                        CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                    })
                    .cast_const()),
                    object,
                )
            }) {
                if (((((unsafe { AbstractClass::What_Am_I(&raw const (*( object as *const AbstractClass))) }) as i32)
                    == (RTTIType_RTTI_INFANTRY as i32))
                    && ((object) != (self as *const InfantryClass as *const ObjectClass)))
                    && (((unsafe {
                        InfantryClass::to_InfantryType(&raw const (*(self as *const InfantryClass)))
                    }) as i32)
                        == (InfantryType_INFANTRY_MEDIC as i32)))
                    || ((((unsafe {
                        InfantryClass::to_InfantryType(&raw const (*(self as *const InfantryClass)))
                    }) as i32)
                        == (InfantryType_INFANTRY_MECHANIC as i32))
                        && ((((unsafe { AbstractClass::What_Am_I(&raw const (*( object as *const AbstractClass))) }) as i32)
                            == (RTTIType_RTTI_UNIT as i32))
                            || (((unsafe { AbstractClass::What_Am_I(&raw const (*( object as *const AbstractClass))) })
                                as i32)
                                == (RTTIType_RTTI_AIRCRAFT as i32))))
                {
                    if {
                        let mut __tmp_35: fixed = std::mem::zeroed();
                        (unsafe {
                            ((*{
                                    (unsafe {
                                        ObjectClass::Health_Ratio(&raw const (*( object as *const ObjectClass)),
                                            &raw mut __tmp_35,
                                        )
                                    });
                                    &mut __tmp_35
                                })) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_135))
                                    .ConditionGreen)
                        })
                    } {
                        if (((((unsafe {
                            InfantryClass::to_InfantryType(
                                &raw const (*(self as *const InfantryClass)),
                            )
                        }) as i32)
                            == (InfantryType_INFANTRY_MECHANIC as i32))
                            && (((unsafe { AbstractClass::What_Am_I(&raw const (*( object as *const AbstractClass))) })
                                as i32)
                                == (RTTIType_RTTI_UNIT as i32)))
                            && (unsafe {
                                UnitClass::operator_eq(
                                    &raw const (*(object as *mut UnitClass)),
                                    UnitType_UNIT_APC,
                                )
                            }))
                            && ((unsafe {
                                KeyboardClass::Down(
                                    &raw const (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Keyboard_168,
                                    ))
                                    .cast_const()),
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_169))
                                        .KeyForceMove1 as u16),
                                )
                            }) || (unsafe {
                                KeyboardClass::Down(
                                    &raw const (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Keyboard_168,
                                    ))
                                    .cast_const()),
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_169))
                                        .KeyForceMove2 as u16),
                                )
                            }))
                        {
                        } else {
                            return (ActionType_ACTION_HEAL);
                        }
                    }
                }
                if (!(unsafe { ObjectClass::Is_Techno(&raw const (*object)) }))
                    || (!((unsafe {
                        TechnoTypeClass::Max_Passengers(
                            &raw const (*(unsafe {
                                TechnoClass::Techno_Type_Class(
                                    &raw const (*(object as *mut TechnoClass).cast_const()),
                                )
                            })
                            .cast_const()),
                        )
                    }) != 0))
                {
                    if ((action as i32) == (ActionType_ACTION_GUARD_AREA as i32))
                        || ((action as i32) == (ActionType_ACTION_MOVE as i32))
                    {
                        return (action);
                    }
                    return (if ((action as i32) == (ActionType_ACTION_TOGGLE_SELECT as i32)) {
                        ActionType_ACTION_TOGGLE_SELECT
                    } else {
                        ActionType_ACTION_SELECT
                    });
                }
            } else {
                return (ActionType_ACTION_NOMOVE);
            }
        }
        if (((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsDog()
            != 0)
            && ((action as i32) == (ActionType_ACTION_ATTACK as i32)))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*( object as *const AbstractClass))) }) as i32)
                != (RTTIType_RTTI_INFANTRY as i32))
        {
            action = ActionType_ACTION_NONE;
        }
        if (((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsBomber()
            != 0)
            && ((action as i32) == (ActionType_ACTION_ATTACK as i32)))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*( object as *const AbstractClass))) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32))
        {
            let mut obj: *const BuildingClass = (object as *mut BuildingClass).cast_const();
            if ((*(*obj).Class).get_IsRepairable() != 0) {
                return (ActionType_ACTION_SABOTAGE);
            } else {
                return (ActionType_ACTION_ATTACK);
            }
        }
        if (((action as i32) == (ActionType_ACTION_NONE as i32))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*( object as *const AbstractClass))) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32)))
            && ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsPlayerControl()
                != 0)
        {
            let blah: StructType = (unsafe {
                BuildingClass::to_StructType(&raw const (*(object as *mut BuildingClass)))
            });
            if ((blah as i32) == (StructType_STRUCT_AVMINE as i32))
                || ((blah as i32) == (StructType_STRUCT_APMINE as i32))
            {
                return (ActionType_ACTION_MOVE);
            }
        }
        if ((action as i32) == (ActionType_ACTION_SELF as i32)) {
            action = ActionType_ACTION_NONE;
        }
        if ((unsafe {
            HouseClass::Is_Ally_12(
                &raw const (*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })
                    .cast_const()),
                object,
            )
        }) && ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsPlayerControl()
            != 0))
            && (unsafe { ObjectClass::Is_Techno(&raw const (*object)) })
        {
            'switch: {
                match {
                    ((unsafe {
                        RadioClass::Transmit_Message_16(((self as *const InfantryClass).cast_mut() as *mut RadioClass),
                            RadioMessageType_RADIO_CAN_LOAD, (object as *mut TechnoClass as *mut RadioClass),
                        )
                    }) as i32)
                } {
                    __v if __v == (RadioMessageType_RADIO_ROGER as i32) => {
                        action = ActionType_ACTION_ENTER;
                        break 'switch;
                    }
                    __v if __v == (RadioMessageType_RADIO_NEGATIVE as i32) => {
                        action = ActionType_ACTION_NO_ENTER;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
        }
        if ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsCapture()
            != 0)
            && ((action as i32) == (ActionType_ACTION_ATTACK as i32))
        {
            if (!(unsafe {
                HouseClass::Is_Ally_12(
                    &raw const (*(unsafe {
                        CCPtr_HouseClass_::operator_arrow(&raw const self.House)
                    })
                    .cast_const()),
                    object,
                )
            })) && ((((unsafe { AbstractClass::What_Am_I(&raw const (*( object as *const AbstractClass))) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32))
                && (unsafe { ObjectClass::Can_Capture(&raw const (*( object as *const ObjectClass))) }))
            {
                if (((unsafe {
                    InfantryClass::to_InfantryType(&raw const (*(self as *const InfantryClass)))
                }) as i32)
                    == (InfantryType_INFANTRY_THIEF as i32))
                    && ((((unsafe { AbstractClass::What_Am_I(&raw const (*( object as *const AbstractClass))) }) as i32)
                        == (RTTIType_RTTI_BUILDING as i32))
                        && (((*(*(object as *mut BuildingClass)).Class).Capacity) == (0_u32)))
                {
                    action = ActionType_ACTION_NONE;
                } else {
                    action = ActionType_ACTION_CAPTURE;
                    if (((unsafe { AbstractClass::What_Am_I(&raw const (*( object as *const AbstractClass))) }) as i32)
                        == (RTTIType_RTTI_BUILDING as i32))
                    {
                        let cell: i16 = (unsafe {
                            As_Cell_239((unsafe { ObjectClass::As_Target(&raw const (*( object as *const ObjectClass))) }))
                        });
                        let targzone: i32 = ((*(unsafe {
                            MapClass::operator_index_6(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_130)),
                                (unsafe {
                                    As_Cell_239(
                                        (unsafe {
                                            ObjectClass::As_Target((self as *const InfantryClass as *const ObjectClass))
                                        }),
                                    )
                                }),
                            )
                        }))
                        .Zones[((*(unsafe {
                            CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class)
                        }))
                        .MZone) as usize] as i32);
                        let mut list: *const i16 = (unsafe {
                            ObjectTypeClass::Occupy_List(
                                ((*(object as *mut BuildingClass)).Class as *const ObjectTypeClass),
                                false,
                            )
                        });
                        let mut found: bool = false;
                        'loop_: while (((*list) as i32) != (-1_i32)) && (!(found)) {
                            let mut newcell: i16 =
                                (((cell as i32) + ((*list.postfix_inc()) as i32)) as i16);
                            {
                                let mut i: FacingType = FacingType_FACING_N;
                                'loop__2: while ((i as i32) < (FacingType_FACING_COUNT as i32)) {
                                    'for_body: {
                                        let adjcell: i16 =
                                            ((unsafe { Adjacent_Cell_107((newcell as u32), i) })
                                                as i16);
                                        if ((adjcell as u32)
                                            >= ((((1) << (6)) * ((1) << (6))) as u32))
                                        {
                                            break 'for_body;
                                        }
                                        if (((*(unsafe {
                                            MapClass::operator_index_6(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_130,
                                                )),
                                                adjcell,
                                            )
                                        }))
                                        .Zones[((*(unsafe {
                                            CCPtr_InfantryTypeClass_::operator_arrow(
                                                &raw const self.Class,
                                            )
                                        }))
                                        .MZone)
                                            as usize]
                                            as i32)
                                            == (targzone))
                                        {
                                            found = true;
                                            break 'loop__2;
                                        }
                                    }
                                    (unsafe {
                                        let _value: *mut FacingType = &mut i;
                                        operator_post_inc_14(_value, 0)
                                    });
                                }
                            }
                        }
                        if !(found) {
                            action = ActionType_ACTION_NONE;
                        }
                    }
                }
            } else {
                if !(unsafe { TechnoClass::Is_Weapon_Equipped((self as *const InfantryClass as *const TechnoClass)) }) {
                    action = ActionType_ACTION_NONE;
                }
            }
        }
        if ((action as i32) == (ActionType_ACTION_NONE as i32)) {
            action = ActionType_ACTION_NOMOVE;
        }
        return (action);
    }
unsafe fn Active_Click_With_24(&mut self, mut action: ActionType, object: *mut ObjectClass) {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *mut InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        action = (unsafe { self.What_Action_26((object).cast_const()) });
        'switch: {
            match { (action as i32) } {
                __v if __v == (ActionType_ACTION_GREPAIR as i32)
                    || __v == (ActionType_ACTION_DAMAGE as i32)
                    || __v == (ActionType_ACTION_CAPTURE as i32) =>
                {
                    action = ActionType_ACTION_CAPTURE;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_HEAL as i32) => {
                    action = ActionType_ACTION_ATTACK;
                    break 'switch;
                }
                __v if __v == (ActionType_ACTION_SABOTAGE as i32)
                    || __v == (ActionType_ACTION_ATTACK as i32)
                    || __v == (ActionType_ACTION_GUARD_AREA as i32)
                    || __v == (ActionType_ACTION_MOVE as i32) =>
                {
                    action = action;
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        (unsafe { FootClass::Active_Click_With_19((self as *mut InfantryClass as *mut FootClass), action, object) });
    }
pub unsafe fn Set_Occupy_Bit_34(this: *mut Self, mut cell: i16, mut spot_index: i32) {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        assert!(((*this).get_IsActive() != 0));
        match (
            { ((1) << (spot_index)) },
            &mut ((*(unsafe {
                MapClass::operator_index_6(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_130)),
                    cell,
                )
            }))
            .Flag
            .Composite),
        ) {
            (__tmp_51, __tmp_52) => {
                (*__tmp_52) = (((*__tmp_52) as i32) | __tmp_51) as u8;
            }
        };
        (*(unsafe {
            MapClass::operator_index_6(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_130)),
                cell,
            )
        }))
        .InfType = (unsafe { (*this).Owner() });
    }
pub unsafe fn Clear_Occupy_Bit_36(this: *mut Self, mut cell: i16, mut spot_index: i32) {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    (this as *const c_void),
                )
            }) == ((*this).ID))
        );
        assert!(((*this).get_IsActive() != 0));
        match (
            { !((1) << (spot_index)) },
            &mut ((*(unsafe {
                MapClass::operator_index_6(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_130)),
                    cell,
                )
            }))
            .Flag
            .Composite),
        ) {
            (__tmp_53, __tmp_54) => {
                (*__tmp_54) = (((*__tmp_54) as i32) & __tmp_53) as u8;
            }
        };
        if !((((*(unsafe {
            MapClass::operator_index_6(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_130)),
                cell,
            )
        }))
        .Flag
        .Composite as i32)
            & (31))
            != 0)
        {
            (*(unsafe {
                MapClass::operator_index_6(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_130)),
                    cell,
                )
            }))
            .InfType = HousesType_HOUSE_NONE;
        }
    }
pub unsafe fn Full_Name(&self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *const InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if (self.get_IsTechnician() != 0) {
            return (306);
        }
        if (((unsafe {
            InfantryClass::to_InfantryType(&raw const (*(self as *const InfantryClass)))
        }) as i32)
            == (InfantryType_INFANTRY_SPY as i32))
            && (!((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsPlayerControl()
                != 0))
        {
            return (72);
        }
        return (unsafe {
            InfantryTypeClass::Full_Name(
                &raw const (*(unsafe {
                    CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class)
                })
                .cast_const()),
            )
        });
    }
pub unsafe fn Mission_Attack(&mut self) -> i32 {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *mut InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        if ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsBomber()
            != 0)
            && (!(unsafe { TechnoClass::As_Building(self.TarCom, true) }).is_null())
        {
            (unsafe {
                let _target: u16 = self.TarCom;
                self.Assign_Destination(_target)
            });
            (unsafe {
                MissionClass::Assign_Mission((self as *mut InfantryClass as *mut MissionClass),
                    MissionType_MISSION_SABOTAGE,
                )
            });
            return (1);
        }
        if (((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsCapture()
            != 0)
            && (!((unsafe { TechnoClass::As_Building(self.TarCom, true) }).is_null())))
            && (unsafe {
                ObjectClass::Can_Capture(
                    &raw const (*(unsafe { TechnoClass::As_Building(self.TarCom, true) } as *const ObjectClass)),
                )
            })
        {
            (unsafe {
                let _target: u16 = self.TarCom;
                self.Assign_Destination(_target)
            });
            (unsafe {
                MissionClass::Assign_Mission((self as *mut InfantryClass as *mut MissionClass),
                    MissionType_MISSION_CAPTURE,
                )
            });
            return (1);
        }
        return (unsafe { FootClass::Mission_Attack((self as *mut InfantryClass as *mut FootClass)) });
    }
unsafe fn What_Action_27(&self, cell: i16) -> ActionType {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *const InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        let mut action: ActionType =
            (unsafe { TechnoClass::What_Action_22((self as *const InfantryClass as *const TechnoClass), cell) });
        if ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsDog()
            != 0)
            && ((action as i32) == (ActionType_ACTION_ATTACK as i32))
        {
            action = ActionType_ACTION_NONE;
        }
        if ((unsafe { TechnoClass::Combat_Damage((self as *const InfantryClass as *const TechnoClass), -1_i32) }) < (0))
            && ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsPlayerControl()
                != 0)
        {
            if ((action as i32) == (ActionType_ACTION_ATTACK as i32)) {
                action = ActionType_ACTION_NOMOVE;
            }
        }
        if (((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const self.Class) })).get_IsBomber()
            != 0)
            && ((action as i32) == (ActionType_ACTION_MOVE as i32)))
            && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_170)).get_IsCaptureTheFlag()
                != 0))
        {
            'switch: {
                match {
                    ((*(unsafe {
                        MapClass::operator_index_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_130)),
                            cell,
                        )
                    }))
                    .TType as i32)
                } {
                    __v if __v == (TemplateType_TEMPLATE_BRIDGE1 as i32)
                        || __v == (TemplateType_TEMPLATE_BRIDGE2 as i32)
                        || __v == (TemplateType_TEMPLATE_BRIDGE1H as i32)
                        || __v == (TemplateType_TEMPLATE_BRIDGE2H as i32)
                        || __v == (TemplateType_TEMPLATE_BRIDGE_1A as i32)
                        || __v == (TemplateType_TEMPLATE_BRIDGE_1B as i32)
                        || __v == (TemplateType_TEMPLATE_BRIDGE_2A as i32)
                        || __v == (TemplateType_TEMPLATE_BRIDGE_2B as i32) =>
                    {
                        return (ActionType_ACTION_SABOTAGE);
                    }
                    _ => {}
                }
            };
        }
        return (action);
    }
unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        assert!(
            ((unsafe {
                DynamicVectorClass_InfantryClass_ptr_::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    ((self as *const InfantryClass) as *const c_void),
                )
            }) == (self.ID))
        );
        assert!((self.get_IsActive() != 0));
        return &(*(unsafe { CCPtr_InfantryTypeClass_::operator_deref(&raw const self.Class) } as *const ObjectTypeClass));
    }
pub unsafe fn Read_INI(ini: *mut CCINIClass) {
        let mut infantry: *mut InfantryClass = std::ptr::null_mut();
        let mut inhouse: HousesType = (0 as c_char);
        let mut classid: InfantryType = (0 as c_char);
        let mut buf: [c_char; 128] = [(0 as c_char); 128];
        let mut validation: *mut c_char = std::ptr::null_mut();
        let mut dir: DirType = 0_u8;
        let mut tp: *mut TriggerTypeClass = std::ptr::null_mut();
        let mut len: i32 = (unsafe {
            CCINIClass::Entry_Count(
                &raw mut (*ini),
                (unsafe { InfantryClass::INI_Name() }).cast_const(),
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (len)) {
                'for_body: {
                    let mut entry: *const c_char = (unsafe {
                        CCINIClass::Get_Entry(
                            &raw mut (*ini),
                            (unsafe { InfantryClass::INI_Name() }).cast_const(),
                            index,
                        )
                    });
                    (unsafe {
                        let _buffer: *mut c_char = buf.as_mut_ptr();
                        let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
                        CCINIClass::Get_String_16(
                            &raw mut (*ini),
                            (unsafe { InfantryClass::INI_Name() }).cast_const(),
                            entry,
                            std::ptr::null(),
                            _buffer,
                            _size,
                        )
                    });
                    inhouse = (unsafe {
                        HouseTypeClass::From_Name(
                            (unsafe { strtok_253(buf.as_mut_ptr(), c",\n\r".as_ptr()) })
                                .cast_const(),
                        )
                    });
                    if ((inhouse as i32) != (HousesType_HOUSE_NONE as i32)) {
                        classid = (unsafe {
                            InfantryTypeClass::From_Name(
                                (unsafe { strtok_253(std::ptr::null_mut(), c",\n\r".as_ptr()) })
                                    .cast_const(),
                            )
                        });
                        if ((classid as i32) != (InfantryType_INFANTRY_NONE as i32)) {
                            if !((unsafe { HouseClass::As_Pointer(inhouse) }).is_null()) {
                                infantry = {
                                    let mut __p: *mut InfantryClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    InfantryClass::construct_3(__p, classid, inhouse);
                                    __p
                                };
                                if !((infantry).is_null()) {
                                    let mut strength: i32 = (unsafe {
                                        cnc_atoi(
                                            (unsafe {
                                                strtok_253(std::ptr::null_mut(), c",\n\r".as_ptr())
                                            })
                                            .cast_const(),
                                        )
                                    });
                                    let mut cell: i16 = ((unsafe {
                                        cnc_atoi(
                                            (unsafe {
                                                strtok_253(std::ptr::null_mut(), c",\n\r".as_ptr())
                                            })
                                            .cast_const(),
                                        )
                                    })
                                        as i16);
                                    let mut coord: u32 = (unsafe { Cell_Coord_193(cell) });
                                    let mut sub: i32 = (unsafe {
                                        cnc_atoi(
                                            (unsafe {
                                                strtok_253(std::ptr::null_mut(), c",".as_ptr())
                                            })
                                            .cast_const(),
                                        )
                                    });
                                    coord = (unsafe {
                                        Coord_Add_99(
                                            (unsafe { Coord_Whole_101(coord) }),
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut StoppingCoordAbs_103,
                                            ))[(sub) as usize],
                                        )
                                    });
                                    let mut mission: MissionType = (unsafe {
                                        MissionClass::Mission_From_Name(
                                            (unsafe {
                                                strtok_253(std::ptr::null_mut(), c",\n\r".as_ptr())
                                            })
                                            .cast_const(),
                                        )
                                    });
                                    validation = (unsafe {
                                        strtok_253(std::ptr::null_mut(), c",\n\r".as_ptr())
                                    });
                                    if !(validation).is_null() {
                                        dir = ((unsafe { cnc_atoi((validation).cast_const()) })
                                            as DirType);
                                        validation = (unsafe {
                                            strtok_253(std::ptr::null_mut(), c",\n\r".as_ptr())
                                        });
                                        if !(validation).is_null() {
                                            tp = (unsafe {
                                                TriggerTypeClass::From_Name(
                                                    (validation).cast_const(),
                                                )
                                            });
                                        } else {
                                            tp = std::ptr::null_mut();
                                        }
                                    } else {
                                        dir = ((0) as DirType);
                                        tp = std::ptr::null_mut();
                                    }
                                    (unsafe {
                                        CCPtr_TriggerClass_::operator_assign_12(
                                            &raw mut (*infantry).Trigger,
                                            std::ptr::null_mut(),
                                        )
                                    });
                                    if !((tp).is_null()) {
                                        let mut tt: *mut TriggerClass =
                                            (unsafe { Find_Or_Make_255(tp) });
                                        if !((tt).is_null()) {
                                            (*tt).AttachCount.postfix_inc();
                                            (unsafe {
                                                CCPtr_TriggerClass_::operator_assign_12(
                                                    &raw mut (*infantry).Trigger,
                                                    tt,
                                                )
                                            });
                                        }
                                    }
                                    if (unsafe { (*infantry).Unlimbo(coord, dir) }) {
                                        (*infantry).Strength = ((unsafe {
                                            let _lvalue: i32 = ((*(unsafe {
                                                (*(infantry).cast_const()).Class_Of()
                                            }))
                                            .MaxStrength
                                                as i32);
                                            let mut _rvalue: fixed = std::mem::zeroed();
                                            fixed::construct_4(&raw mut _rvalue, strength, 256);
                                            operator_mul_22(_lvalue, &mut _rvalue)
                                        })
                                            as i16);
                                        if (((*infantry).Strength as i32)
                                            > (((*(unsafe {
                                                CCPtr_InfantryTypeClass_::operator_arrow(
                                                    &raw const (*infantry).Class,
                                                )
                                            }))
                                            .MaxStrength
                                                as i32)
                                                - (3)))
                                        {
                                            (*infantry).Strength = ((*(unsafe {
                                                CCPtr_InfantryTypeClass_::operator_arrow(
                                                    &raw const (*infantry).Class,
                                                )
                                            }))
                                            .MaxStrength
                                                as i16);
                                        }
                                        if (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_136,
                                        ))
                                        .Type as i32)
                                            == (GameEnum_GAME_NORMAL as i32))
                                            || ((*(unsafe {
                                                CCPtr_HouseClass_::operator_arrow(
                                                    &raw const (*infantry).House,
                                                )
                                            })).get_IsHuman()
                                                != 0)
                                        {
                                            (unsafe {
                                                MissionClass::Assign_Mission(&raw mut (*( infantry as *mut MissionClass)),
                                                    mission,
                                                )
                                            });
                                            (unsafe {
                                                MissionClass::Commence(&raw mut (*( infantry as *mut MissionClass)))
                                            });
                                        } else {
                                            (unsafe { (*infantry).Enter_Idle_Mode(false) });
                                        }
                                    } else {
                                        {
                                            let mut __p = infantry;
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
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Write_INI(ini: *mut CCINIClass) {
        (unsafe {
            CCINIClass::Clear(
                &raw mut (*ini),
                (unsafe { InfantryClass::INI_Name() }).cast_const(),
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_InfantryClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                    )
                }))
            {
                'for_body: {
                    let mut infantry: *mut InfantryClass = (*(unsafe {
                        DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142)),
                            index,
                        )
                    }));
                    if !((*infantry).get_IsInLimbo() != 0) {
                        let mut uname: [c_char; 10] = [(0 as c_char); 10];
                        let mut buf: [c_char; 128] = [(0 as c_char); 128];
                        (unsafe {
                            cnc_sprintf(
                                uname.as_mut_ptr(),
                                c"%d".as_ptr(),
                                Box::new([(index).into()]),
                            )
                        });
                        {
                            let mut __tmp_55: fixed = std::mem::zeroed();
                            (unsafe {
                                cnc_sprintf(
                                    buf.as_mut_ptr(),
                                    c"%s,%s,%d,%u,%d,%s,%d,%s".as_ptr(),
                                    Box::new([
                                        CrtArg::Str(((*(*(unsafe {
                                            CCPtr_HouseClass_::operator_arrow(
                                                &raw const (*infantry).House,
                                            )
                                        }))
                                        .Class)
                                            .IniName).cast_const()),
                                        CrtArg::Str(((*(unsafe {
                                            CCPtr_InfantryTypeClass_::operator_arrow(
                                                &raw const (*infantry).Class,
                                            )
                                        }))
                                        .IniName
                                        .as_mut_ptr()).cast_const()),
                                        (unsafe {
                                            fixed::operator_mul_16(
                                                &(*{
                                                    (unsafe {
                                                        ObjectClass::Health_Ratio(&raw const (*( infantry as *const ObjectClass)),
                                                            &raw mut __tmp_55,
                                                        )
                                                    });
                                                    &mut __tmp_55
                                                }),
                                                256,
                                            )
                                        })
                                        .into(),
                                        ((unsafe { Coord_Cell_77((*infantry).Coord) }) as i32)
                                            .into(),
                                        (unsafe { CellClass::Spot_Index((*infantry).Coord) })
                                            .into(),
                                        CrtArg::Str((unsafe {
                                            MissionClass::Mission_Name(
                                                if (((*infantry).Mission as i32)
                                                    == (MissionType_MISSION_NONE as i32))
                                                {
                                                    (*infantry).MissionQueue
                                                } else {
                                                    (*infantry).Mission
                                                },
                                            )
                                        })),
                                        ((unsafe {
                                            FacingClass::Current(
                                                &raw const (*infantry).PrimaryFacing,
                                            )
                                        }) as i32)
                                            .into(),
                                        CrtArg::Str((if (unsafe {
                                            CCPtr_TriggerClass_::Is_Valid(
                                                &raw const (*infantry).Trigger,
                                            )
                                        }) {
                                            (*(*(unsafe {
                                                CCPtr_TriggerClass_::operator_arrow(
                                                    &raw const (*infantry).Trigger,
                                                )
                                            }))
                                            .Class)
                                                .IniName
                                                .as_ptr()
                                        } else {
                                            c"None".as_ptr()
                                        }).cast_const()),
                                    ]),
                                )
                            })
                        };
                        (unsafe {
                            CCINIClass::Put_String(
                                &raw mut (*ini),
                                (unsafe { InfantryClass::INI_Name() }).cast_const(),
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
pub unsafe fn Fear_AI(this: *mut Self) {
        if (((*this).Fear as i32) > (0)) {
            (unsafe {
                let _value: *mut FearType = &mut (*this).Fear;
                operator_post_dec_6(_value, 0)
            });
            if ((((*this).Fear as i32) == (0)) && (((*this).Ammo) == (0)))
                && (unsafe { TechnoClass::Is_Weapon_Equipped((this as *mut TechnoClass)) })
            {
                (*this).Ammo = (*(unsafe {
                    CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class)
                }))
                .MaxAmmo;
            }
            if ((*this).get_IsProne() != 0) {
                if (((*this).Fear as i32) < (FearType_FEAR_ANXIOUS as i32)) {
                    (unsafe { (*this).Do_Action(DoType_DO_GET_UP, false) });
                }
            } else {
                if (((!((*(unsafe {
                    CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class)
                })).get_IsDog()
                    != 0))
                    && (((*this).Height) == (0)))
                    && (((*this).Fear as i32) >= (FearType_FEAR_ANXIOUS as i32)))
                    && ((!(unsafe { Target_Legal_202((*this).NavCom_InfantryClass) }))
                        && (!((*this).get_IsDriving() != 0)))
                {
                    (unsafe { (*this).Do_Action(DoType_DO_LIE_DOWN, false) });
                }
            }
        }
        if (((((*(unsafe {
            CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class)
        })).get_IsFraidyCat()
            != 0)
            && (((*this).Fear as i32) > (FearType_FEAR_ANXIOUS as i32)))
            && (!((*this).get_IsFalling() != 0)))
            && (!((*this).get_IsDriving() != 0)))
            && (!(unsafe { Target_Legal_202((*this).NavCom_InfantryClass) }))
        {
            (unsafe { (*this).Scatter(0_u32, true, false) });
        }
    }
pub unsafe fn Edge_Of_World_AI(this: *mut Self) -> bool {
        if (unsafe { CCPtr_TeamClass_::Is_Valid(&raw const (*this).Team_InfantryClass) })
            && ((*this).get_IsLocked() != 0)
        {
            (*(unsafe { CCPtr_TeamClass_::operator_arrow(&raw const (*this).Team_InfantryClass) })).set_IsLeaveMap(
                (true as u32));
        }
        if ((!(unsafe { CCPtr_TeamClass_::Is_Valid(&raw const (*this).Team_InfantryClass) }))
            && (((*this).Mission as i32) == (MissionType_MISSION_GUARD as i32)))
            && (!(unsafe {
                MapClass::In_Radar_21(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_130)),
                    (unsafe { Coord_Cell_77((*this).Coord) }),
                )
            }))
        {
            (unsafe { FootClass::Stun((this as *mut FootClass)) });
            {
                let mut __p = this;
                if !__p.is_null() {

                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            return (true);
        }
        return (false);
    }
pub unsafe fn Firing_AI(this: *mut Self) {
        if (unsafe { Target_Legal_202((*this).TarCom) }) {
            let mut primary: i32 = (unsafe {
                let _target: u16 = (*this).TarCom;
                TechnoClass::What_Weapon_Should_I_Use((this as *mut TechnoClass), _target)
            });
            if !((*this).get_IsFiring() != 0) {
                'switch: {
                    match {
                        ((unsafe {
                            let _target: u16 = (*this).TarCom;
                            (*(this).cast_const()).Can_Fire(_target, primary)
                        }) as i32)
                    } {
                        __v if __v == (FireErrorType_FIRE_ILLEGAL as i32) => {
                            if ((unsafe { TechnoClass::Combat_Damage((this as *mut TechnoClass), primary) }) < (0)) {
                                let mut targ: *mut ObjectClass =
                                    (unsafe { As_Object_240((*this).TarCom) });
                                if !(targ).is_null() {
                                    if ((((unsafe { AbstractClass::What_Am_I(&raw const (*( targ as *const AbstractClass))) })
                                        as i32)
                                        == (RTTIType_RTTI_INFANTRY as i32))
                                        && (((unsafe {
                                            InfantryClass::to_InfantryType(&raw const (*this))
                                        }) as i32)
                                            == (InfantryType_INFANTRY_MEDIC as i32)))
                                        || ((((unsafe {
                                            InfantryClass::to_InfantryType(&raw const (*this))
                                        }) as i32)
                                            == (InfantryType_INFANTRY_MECHANIC as i32))
                                            && ((((unsafe {
                                                AbstractClass::What_Am_I(&raw const (*( targ as *const AbstractClass)))
                                            })
                                                as i32)
                                                == (RTTIType_RTTI_AIRCRAFT as i32))
                                                || (((unsafe {
                                                    AbstractClass::What_Am_I(&raw const (*( targ as *const AbstractClass)))
                                                })
                                                    as i32)
                                                    == (RTTIType_RTTI_UNIT as i32))))
                                    {
                                        if {
                                            let mut __tmp_56: fixed = std::mem::zeroed();
                                            (unsafe {
                                                ((*{
                                                        (unsafe {
                                                            ObjectClass::Health_Ratio(
                                                                &raw const (*(targ).cast_const()),
                                                                &raw mut __tmp_56,
                                                            )
                                                        });
                                                        &mut __tmp_56
                                                    })) >= ((*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Rule_135,
                                                    ))
                                                    .ConditionGreen)
                                            })
                                        } {
                                            (unsafe { (*this).Assign_Target((0_u16)) });
                                        }
                                    }
                                } else {
                                    (unsafe { (*this).Assign_Target((0_u16)) });
                                }
                            } else if ((*(unsafe {
                                CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class)
                            })).get_IsDog()
                                != 0)
                            {
                                (unsafe { (*this).Assign_Target((0_u16)) });
                            }
                            break 'switch;
                        }
                        __v if __v == (FireErrorType_FIRE_CLOAKED as i32) => {
                            (unsafe { TechnoClass::Do_Uncloak((this as *mut TechnoClass)) });
                            break 'switch;
                        }
                        __v if __v == (FireErrorType_FIRE_OK as i32) => {
                            if ((*this).get_IsProne() != 0) {
                                (unsafe { (*this).Do_Action(DoType_DO_FIRE_PRONE, false) });
                            } else {
                                (unsafe { (*this).Do_Action(DoType_DO_FIRE_WEAPON, false) });
                            }
                            (unsafe { FootClass::Mark((this as *mut FootClass), MarkType_MARK_OVERLAP_UP) });
                            (*this).set_IsFiring( (true as u32));
                            (unsafe { FootClass::Mark((this as *mut FootClass), MarkType_MARK_OVERLAP_DOWN) });
                            (unsafe {
                                let _facing: DirType = (unsafe {
                                    let _coord1: u32 = (unsafe { ObjectClass::Center_Coord((this as *mut ObjectClass)) });
                                    let _coord2: u32 = (unsafe { As_Coord_257((*this).TarCom) });
                                    Direction8_112(_coord1, _coord2)
                                });
                                FacingClass::Set(&raw mut (*this).PrimaryFacing, _facing)
                            });
                            if (((*this).TarCom as i32) == ((*this).NavCom as i32)) {
                                (*this).NavCom = (0_u16);
                                (*this).Path[(0) as usize] = FacingType_FACING_NONE;
                            }
                            break 'switch;
                        }
                        _ => {}
                    }
                };
            }
            let mut firestage: i32 =
                ((*(unsafe { CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class) }))
                    .FireLaunch as i32);
            if ((*this).get_IsProne() != 0) {
                firestage = ((*(unsafe {
                    CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class)
                }))
                .ProneLaunch as i32);
            }
            if ((*this).get_IsFiring() != 0)
                && ((unsafe { StageClass::Fetch_Stage((this as *mut StageClass)) }) == (firestage))
            {
                if (((unsafe {
                    let _target: u16 = (*this).TarCom;
                    (*(this).cast_const()).Can_Fire(_target, primary)
                }) as i32)
                    == (FireErrorType_FIRE_OK as i32))
                {
                    (unsafe {
                        let _target: u16 = (*this).TarCom;
                        (*this).Fire_At(_target, primary)
                    });
                    if (((*(*(unsafe {
                        CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class)
                    }))
                    .PrimaryWeapon)
                        .MaxSpeed)
                        < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_135)).Incoming
                            as i32))
                    {
                        (unsafe {
                            let _threat: u32 = (*this).Coord;
                            CellClass::Incoming(
                                &raw mut (*(unsafe {
                                    MapClass::operator_index_6(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_130,
                                        )),
                                        (unsafe { As_Cell_239((*this).TarCom) }),
                                    )
                                })),
                                _threat,
                                true,
                                false,
                            )
                        });
                    }
                    if ((*(unsafe {
                        CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class)
                    })).get_IsDog()
                        != 0)
                    {
                        (*this).set_WasSelected( (*this).get_IsSelected());
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_134))
                            .postfix_inc();
                        (unsafe { (*this).Limbo() });
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_134))
                            .postfix_dec();
                    }
                } else {
                    (unsafe { FootClass::Mark((this as *mut FootClass), MarkType_MARK_OVERLAP_UP) });
                    (*this).set_IsFiring( (false as u32));
                    (unsafe { FootClass::Mark((this as *mut FootClass), MarkType_MARK_OVERLAP_DOWN) });
                }
            }
        } else {
            if ((*this).get_IsFiring() != 0) {
                (unsafe { FootClass::Mark((this as *mut FootClass), MarkType_MARK_OVERLAP_UP) });
                (*this).set_IsFiring( (false as u32));
                (unsafe { FootClass::Mark((this as *mut FootClass), MarkType_MARK_OVERLAP_DOWN) });
            }
        }
    }
pub unsafe fn Doing_AI(this: *mut Self) {
        if (((*this).Doing as i32) == (DoType_DO_NOTHING as i32))
            || ((unsafe { StageClass::Fetch_Stage((this as *mut StageClass)) })
                >= ((*(unsafe {
                    CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class)
                }))
                .DoControls[((*this).Doing) as usize]
                    .Count as i32))
        {
            switch!(match ((*this).Doing as i32) {
                _ => {
                    if ((*this).get_IsDriving() != 0) {
                        if ((*(unsafe {
                            CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class)
                        })).get_IsDog()
                            != 0)
                        {
                            if (unsafe { Target_Legal_202((*this).TarCom) }) {
                                (unsafe { (*this).Do_Action(DoType_DO_CRAWL, true) });
                            } else {
                                (unsafe { (*this).Do_Action(DoType_DO_WALK, true) });
                            }
                        } else {
                            if ((*this).get_IsProne() != 0) {
                                (unsafe { (*this).Do_Action(DoType_DO_CRAWL, true) });
                            } else {
                                (unsafe { (*this).Do_Action(DoType_DO_WALK, true) });
                            }
                        }
                    } else {
                        if ((*(unsafe {
                            CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class)
                        })).get_IsDog()
                            != 0)
                        {
                            (unsafe { (*this).Do_Action(DoType_DO_STAND_READY, true) });
                        } else {
                            if ((*this).get_IsProne() != 0) {
                                (unsafe { (*this).Do_Action(DoType_DO_PRONE, true) });
                            } else {
                                (unsafe { (*this).Do_Action(DoType_DO_STAND_READY, true) });
                            }
                        }
                    }
                    break;
                }
                __v if __v == (DoType_DO_DOG_MAUL as i32) => {
                    (unsafe { (*this).Do_Action(DoType_DO_STAND_READY, true) });
                    break;
                }
                __v if __v == (DoType_DO_GUN_DEATH as i32)
                    || __v == (DoType_DO_EXPLOSION_DEATH as i32)
                    || __v == (DoType_DO_EXPLOSION2_DEATH as i32)
                    || __v == (DoType_DO_GRENADE_DEATH as i32)
                    || __v == (DoType_DO_FIRE_DEATH as i32) =>
                {
                    if ((unsafe { StageClass::Fetch_Stage((this as *mut StageClass)) })
                        >= ((*(unsafe {
                            CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class)
                        }))
                        .DoControls[((*this).Doing) as usize]
                            .Count as i32))
                    {
                        let mut anim: *mut AnimClass = std::ptr::null_mut();
                        let mut land: LandType = (unsafe {
                            CellClass::Land_Type(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_9(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_130,
                                        )),
                                        (unsafe { ObjectClass::Center_Coord((this as *mut ObjectClass)) }),
                                    )
                                })),
                            )
                        });
                        if (((land as i32) != (LandType_LAND_ROCK as i32))
                            && ((land as i32) != (LandType_LAND_WATER as i32)))
                            && ((land as i32) != (8))
                        {
                            if ((((*this).Doing as i32) == (DoType_DO_GUN_DEATH as i32))
                                && (!((*(unsafe {
                                    CCPtr_InfantryTypeClass_::operator_arrow(
                                        &raw const (*this).Class,
                                    )
                                })).get_IsDog()
                                    != 0)))
                                && (((*this).Height) == (0))
                            {
                                anim = {
                                    let mut __p: *mut AnimClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    AnimClass::construct_1(
                                        __p,
                                        AnimType_ANIM_CORPSE1,
                                        (unsafe {
                                            Coord_Add_99(
                                                (unsafe { ObjectClass::Center_Coord((this as *mut ObjectClass)) }),
                                                (unsafe { XYP_Coord_104(-2_i32, 4) }),
                                            )
                                        }),
                                    );
                                    __p
                                };
                            }
                            if ((((*this).Doing as i32) == (DoType_DO_GRENADE_DEATH as i32))
                                && (!((*(unsafe {
                                    CCPtr_InfantryTypeClass_::operator_arrow(
                                        &raw const (*this).Class,
                                    )
                                })).get_IsDog()
                                    != 0)))
                                && (((*this).Height) == (0))
                            {
                                anim = {
                                    let mut __p: *mut AnimClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    AnimClass::construct_1(
                                        __p,
                                        AnimType_ANIM_CORPSE1,
                                        (unsafe {
                                            Coord_Add_99(
                                                (unsafe { ObjectClass::Center_Coord((this as *mut ObjectClass)) }),
                                                (unsafe { XYP_Coord_104(-10_i32, 3) }),
                                            )
                                        }),
                                    );
                                    __p
                                };
                            }
                            if ((((*this).Doing as i32) == (DoType_DO_EXPLOSION_DEATH as i32))
                                && (!((*(unsafe {
                                    CCPtr_InfantryTypeClass_::operator_arrow(
                                        &raw const (*this).Class,
                                    )
                                })).get_IsDog()
                                    != 0)))
                                && (((*this).Height) == (0))
                            {
                                anim = {
                                    let mut __p: *mut AnimClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    AnimClass::construct_1(
                                        __p,
                                        AnimType_ANIM_CORPSE3,
                                        (unsafe {
                                            Coord_Add_99(
                                                (unsafe { ObjectClass::Center_Coord((this as *mut ObjectClass)) }),
                                                (unsafe { XYP_Coord_104(-2_i32, 4) }),
                                            )
                                        }),
                                    );
                                    __p
                                };
                            }
                            if ((((*this).Doing as i32) == (DoType_DO_EXPLOSION2_DEATH as i32))
                                && (!((*(unsafe {
                                    CCPtr_InfantryTypeClass_::operator_arrow(
                                        &raw const (*this).Class,
                                    )
                                })).get_IsDog()
                                    != 0)))
                                && (((*this).Height) == (0))
                            {
                                anim = {
                                    let mut __p: *mut AnimClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    AnimClass::construct_1(
                                        __p,
                                        AnimType_ANIM_CORPSE2,
                                        (unsafe { ObjectClass::Center_Coord((this as *mut ObjectClass)) }),
                                    );
                                    __p
                                };
                            }
                        }
                        if !((anim).is_null()) {
                            (unsafe {
                                AnimClass::Set_Owner(
                                    &raw mut (*anim),
                                    (*(*(unsafe {
                                        CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                                    }))
                                    .Class)
                                        .House,
                                )
                            });
                        }
                        {
                            let mut __p = this;
                            if !__p.is_null() {

                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                        return;
                    }
                }
            });
        }
    }
pub unsafe fn Movement_AI(this: *mut Self) {
        if (((*this).Mission as i32) == (MissionType_MISSION_MOVE as i32))
            && (!(unsafe { Target_Legal_202((*this).NavCom_InfantryClass) }))
        {
            (unsafe { (*this).Enter_Idle_Mode(false) });
        }
        if ((!((*this).get_IsFiring() != 0)) && (!((*this).get_IsFalling() != 0)))
            && (((*this).Doing as i32) != (DoType_DO_DOG_MAUL as i32))
        {
            if !((*this).get_IsDriving() != 0) {
                if ((((*this).Mission as i32) == (MissionType_MISSION_GUARD as i32))
                    && (((*this).MissionQueue as i32) == (MissionType_MISSION_NONE as i32)))
                    && (unsafe { Target_Legal_202((*this).NavCom_InfantryClass) })
                {
                    (unsafe { (*this).Assign_Destination((0_u16)) });
                }
                if (((!((*this).get_IsTethered() != 0))
                    && ((((*this).Mission as i32) == (MissionType_MISSION_GUARD as i32))
                        || (((*this).Mission as i32) == (MissionType_MISSION_GUARD_AREA as i32))))
                    && (((*this).MissionQueue as i32) == (MissionType_MISSION_NONE as i32)))
                    && (!((unsafe {
                        CellClass::Cell_Building(
                            &raw const (*(unsafe {
                                MapClass::operator_index_9(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_130,
                                    )),
                                    (*this).Coord,
                                )
                            })),
                        )
                    })
                    .is_null()))
                {
                    (unsafe { (*this).Scatter(0_u32, true, true) });
                }
                if ((((((!((*this).get_IsZoneCheat() != 0))
                    || (((unsafe {
                        let _cell: i16 = (unsafe { Coord_Cell_77((*this).Coord) });
                        (*(this).cast_const()).Can_Enter_Cell(_cell, FacingType_FACING_NONE)
                    }) as i32)
                        != (MoveType_MOVE_NO as i32)))
                    && (!((*this).get_IsDriving() != 0)))
                    && (!((*this).get_IsTethered() != 0)))
                    && (unsafe { Target_Legal_202((*this).NavCom_InfantryClass) }))
                    && ((*this).get_IsLocked() != 0))
                    && (((*(unsafe {
                        MapClass::operator_index_9(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_130)),
                            (*this).Coord,
                        )
                    }))
                    .Zones[((*(unsafe {
                        CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class)
                    }))
                    .MZone) as usize] as i32)
                        != ((*(unsafe {
                            MapClass::operator_index_6(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_130)),
                                (unsafe { As_Cell_239((*this).NavCom_InfantryClass) }),
                            )
                        }))
                        .Zones[((*(unsafe {
                            CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class)
                        }))
                        .MZone) as usize] as i32))
                {
                    if (!((*(unsafe {
                        CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class)
                    })).get_IsCapture()
                        != 0))
                        && (((*this).Mission as i32) != (MissionType_MISSION_ENTER as i32))
                    {
                        (unsafe { (*this).Assign_Destination((0_u16)) });
                    }
                }
                if ((unsafe { Target_Legal_202((*this).NavCom_InfantryClass) }) && ((*this).Strength != 0))
                    && (((*this).Mission as i32) != (MissionType_MISSION_GUARD as i32))
                {
                    if (((*this).Path[(0) as usize] as i32) != (FacingType_FACING_NONE as i32))
                        && (((unsafe {
                            let _cell: i16 = ((unsafe {
                                let _coord: u32 = ((unsafe {
                                    Coord_Cell_77((unsafe { ObjectClass::Center_Coord((this as *mut ObjectClass)) }))
                                }) as u32);
                                let _dir: FacingType = (*this).Path[(0) as usize];
                                Adjacent_Cell_107(_coord, _dir)
                            }) as i16);
                            (*(this).cast_const()).Can_Enter_Cell(_cell, FacingType_FACING_NONE)
                        }) as i32)
                            != (MoveType_MOVE_OK as i32))
                    {
                        (*this).Path[(0) as usize] = FacingType_FACING_NONE;
                    }
                    let mut d: i32 = (unsafe {
                        Lepton_To_Cell_52(
                            (unsafe {
                                let _coord: u32 = ((*this).NavCom as u32);
                                ObjectClass::Distance_27((this as *mut ObjectClass), _coord)
                            }),
                        )
                    });
                    if ((d) < (9)) {
                        (*this).Path[(d) as usize] = FacingType_FACING_NONE;
                    }
                    if (((*this).Path[(0) as usize] as i32) == (FacingType_FACING_NONE as i32)) {
                        if ((unsafe {
                            CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).PathDelay_InfantryClass)
                        }) != (0_u32))
                        {
                            return;
                        }
                        if !(unsafe { FootClass::Basic_Path((this as *mut FootClass)) }) {
                            if (!((*(unsafe {
                                CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                            })).get_IsHuman()
                                != 0))
                                && (((*this).Mission as i32) == (MissionType_MISSION_HUNT as i32))
                            {
                                (unsafe { (*this).Assign_Destination((0_u16)) });
                                (unsafe { (*this).Assign_Target((0_u16)) });
                            } else {
                                if ((unsafe {
                                    let _coord: u32 = ((*this).NavCom as u32);
                                    ObjectClass::Distance_27((this as *mut ObjectClass), _coord)
                                }) < ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Rule_135,
                                ))
                                .CloseEnoughDistance))
                                    && (!((*this).get_IsTethered() != 0))
                                {
                                    (unsafe { (*this).Assign_Destination((0_u16)) });
                                } else {
                                    if ((*this).TryTryAgain != 0) {
                                        (*this).TryTryAgain.postfix_dec();
                                    } else {
                                        if ((*this).get_IsNewNavCom() != 0) {
                                            (unsafe {
                                                let mut _volume: fixed = {
                                                    let mut __v: fixed = std::mem::zeroed();
                                                    fixed::construct_1(&raw mut __v, 1);
                                                    __v
                                                };
                                                Sound_Effect_198(
                                                    VocType_VOC_SCOLD,
                                                    &mut _volume,
                                                    1,
                                                    0_i16,
                                                    HousesType_HOUSE_NONE,
                                                )
                                            });
                                        }
                                        (*this).set_IsNewNavCom( (false as u32));
                                        if (((*this).Mission as i32)
                                            == (MissionType_MISSION_ENTER as i32))
                                        {
                                            (*this).Mission = MissionType_MISSION_NONE;
                                            (unsafe {
                                                MissionClass::Assign_Mission((this as *mut MissionClass),
                                                    MissionType_MISSION_GUARD,
                                                )
                                            });
                                            (unsafe { MissionClass::Commence((this as *mut MissionClass)) });
                                            (unsafe {
                                                RadioClass::Transmit_Message_17((this as *mut RadioClass),
                                                    RadioMessageType_RADIO_OVER_OUT,
                                                )
                                            });
                                        }
                                        if ((((!((*this).get_IsZoneCheat() != 0))
                                            || (((unsafe {
                                                let _cell: i16 =
                                                    (unsafe { Coord_Cell_77((*this).Coord) });
                                                (*(this).cast_const())
                                                    .Can_Enter_Cell(_cell, FacingType_FACING_NONE)
                                            })
                                                as i32)
                                                != (MoveType_MOVE_NO as i32)))
                                            && ((*this).get_IsLocked() != 0))
                                            && (unsafe { Target_Legal_202((*this).NavCom_InfantryClass) }))
                                            && (((*(unsafe {
                                                MapClass::operator_index_6(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Map_130,
                                                    )),
                                                    (unsafe { As_Cell_239((*this).NavCom_InfantryClass) }),
                                                )
                                            }))
                                            .Zones
                                                [((*(unsafe {
                                                    CCPtr_InfantryTypeClass_::operator_arrow(
                                                        &raw const (*this).Class,
                                                    )
                                                }))
                                                .MZone)
                                                    as usize]
                                                as i32)
                                                != ((*(unsafe {
                                                    MapClass::operator_index_9(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Map_130,
                                                        )),
                                                        (*this).Coord,
                                                    )
                                                }))
                                                .Zones
                                                    [((*(unsafe {
                                                        CCPtr_InfantryTypeClass_::operator_arrow(
                                                            &raw const (*this).Class,
                                                        )
                                                    }))
                                                    .MZone)
                                                        as usize]
                                                    as i32))
                                        {
                                            (unsafe { (*this).Assign_Destination((0_u16)) });
                                        }
                                        if (((*this).get_IsLocked() != 0)
                                            && (unsafe { Target_Legal_202((*this).TarCom) }))
                                            && (((*(unsafe {
                                                MapClass::operator_index_6(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Map_130,
                                                    )),
                                                    (unsafe { As_Cell_239((*this).TarCom) }),
                                                )
                                            }))
                                            .Zones
                                                [((*(unsafe {
                                                    CCPtr_InfantryTypeClass_::operator_arrow(
                                                        &raw const (*this).Class,
                                                    )
                                                }))
                                                .MZone)
                                                    as usize]
                                                as i32)
                                                != ((*(unsafe {
                                                    MapClass::operator_index_9(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Map_130,
                                                        )),
                                                        (*this).Coord,
                                                    )
                                                }))
                                                .Zones
                                                    [((*(unsafe {
                                                        CCPtr_InfantryTypeClass_::operator_arrow(
                                                            &raw const (*this).Class,
                                                        )
                                                    }))
                                                    .MZone)
                                                        as usize]
                                                    as i32))
                                        {
                                            (unsafe { (*this).Assign_Target((0_u16)) });
                                        }
                                    }
                                }
                            }
                            (unsafe { (*this).Stop_Driver() });
                            return;
                        }
                        (*this).TryTryAgain = (anon_64_PATH_RETRY as i32);
                    }
                    let mut acoord: u32 = (unsafe {
                        let _coord: u32 = (*this).Coord;
                        let _dir: FacingType = (*this).Path[(0) as usize];
                        Adjacent_Cell_107(_coord, _dir)
                    });
                    let mut acell: i16 = (unsafe { Coord_Cell_77(acoord) });
                    if (((unsafe {
                        (*(this).cast_const()).Can_Enter_Cell(acell, FacingType_FACING_NONE)
                    }) as i32)
                        != (MoveType_MOVE_OK as i32))
                    {
                        if (((((*this).Mission as i32) == (MissionType_MISSION_MOVE as i32))
                            || (((*this).Mission as i32) == (MissionType_MISSION_ENTER as i32)))
                            && (!((*this).get_IsTethered() != 0)))
                            && ((unsafe {
                                let _coord: u32 = ((*this).NavCom as u32);
                                ObjectClass::Distance_27((this as *mut ObjectClass), _coord)
                            }) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_135))
                                .CloseEnoughDistance))
                        {
                            (unsafe { (*this).Assign_Destination((0_u16)) });
                        } else {
                            if (((unsafe {
                                (*(this).cast_const()).Can_Enter_Cell(acell, FacingType_FACING_NONE)
                            }) as i32)
                                == (MoveType_MOVE_DESTROYABLE as i32))
                            {
                                if !(unsafe {
                                    CellClass::Cell_Object(
                                        &raw const (*(unsafe {
                                            MapClass::operator_index_6(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_130,
                                                )),
                                                acell,
                                            )
                                        })),
                                        0,
                                        0,
                                    )
                                })
                                .is_null()
                                {
                                    if !(unsafe {
                                        HouseClass :: Is_Ally_12 ( &raw const ( * ( ( unsafe { CCPtr_HouseClass_ :: operator_arrow ( &raw const ( * this ) . House , ) } ) ) .cast_const() ) , ( ( unsafe { CellClass :: Cell_Object ( &raw const ( * ( unsafe { MapClass :: operator_index_6 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_130)) , acell , ) } ) ) , 0 , 0 , ) } ) ) .cast_const() , )
                                    }) {
                                        (unsafe {
                                            FootClass::Override_Mission((this as *mut FootClass),
                                                MissionType_MISSION_ATTACK,
                                                (unsafe {
                                                    ObjectClass :: As_Target ( &raw const ( * ( ( unsafe { CellClass :: Cell_Object ( &raw const ( * ( unsafe { MapClass :: operator_index_6 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_130)) , acell , ) } ) ) , 0 , 0 , ) } ) ) .cast_const() ) , )
                                                }),
                                                (0_u16),
                                            )
                                        });
                                    }
                                } else {
                                    if (((*(unsafe {
                                        MapClass::operator_index_6(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_130,
                                            )),
                                            acell,
                                        )
                                    }))
                                    .Overlay as i32)
                                        != (OverlayType_OVERLAY_NONE as i32))
                                        && ((*(unsafe {
                                            OverlayTypeClass::As_Reference(
                                                (*(unsafe {
                                                    MapClass::operator_index_6(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Map_130,
                                                        )),
                                                        acell,
                                                    )
                                                }))
                                                .Overlay,
                                            )
                                        })).get_IsWall()
                                            != 0)
                                    {
                                        (unsafe {
                                            FootClass::Override_Mission((this as *mut FootClass),
                                                MissionType_MISSION_ATTACK,
                                                (unsafe { As_Target_248(acell) }),
                                                (0_u16),
                                            )
                                        });
                                    }
                                }
                            }
                        }
                        (*this).Path[(0) as usize] = FacingType_FACING_NONE;
                        (unsafe { (*this).Stop_Driver() });
                        if ((*this).get_IsNewNavCom() != 0) {
                            (unsafe {
                                let mut _volume: fixed = {
                                    let mut __v: fixed = std::mem::zeroed();
                                    fixed::construct_1(&raw mut __v, 1);
                                    __v
                                };
                                Sound_Effect_198(
                                    VocType_VOC_SCOLD,
                                    &mut _volume,
                                    1,
                                    0_i16,
                                    HousesType_HOUSE_NONE,
                                )
                            });
                        }
                        (*this).set_IsNewNavCom( (false as u32));
                    } else {
                        if (unsafe { (*this).Start_Driver(&mut acoord) }) {
                            if !((*this).get_IsActive() != 0) {
                                return;
                            }
                            (unsafe {
                                let _facing: DirType = (unsafe {
                                    let _coord1: u32 = (unsafe { ObjectClass::Center_Coord((this as *mut ObjectClass)) });
                                    let _coord2: u32 = (unsafe { FootClass::Head_To_Coord((this as *const FootClass)) });
                                    Direction8_112(_coord1, _coord2)
                                });
                                FacingClass::Set(&raw mut (*this).PrimaryFacing, _facing)
                            });
                            if ((*this).get_IsFormationMove() != 0) {
                                (unsafe {
                                    let _speed: i32  = ( ( ( * ( unsafe { GroundTypeRecorder :: operator_index_1 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ground_122)) , ( ( unsafe { CellClass :: Land_Type ( &raw const ( * ( unsafe { MapClass :: operator_index_9 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_130)) , ( * this ) . Coord , ) } ) ) , ) } ) as i32 ) , ) } ) ) . Cost [ ( ( * this ) . FormationSpeed ) as usize ] ) * ( 255 ) ) ;
                                    FootClass::Set_Speed((this as *mut FootClass), _speed)
                                });
                            } else {
                                (unsafe { FootClass::Set_Speed((this as *mut FootClass), 255) });
                            }
                            if ((*(unsafe {
                                CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class)
                            })).get_IsDog()
                                != 0)
                            {
                                if (unsafe { Target_Legal_202((*this).TarCom) }) {
                                    (unsafe { (*this).Do_Action(DoType_DO_CRAWL, false) });
                                } else {
                                    (unsafe { (*this).Do_Action(DoType_DO_WALK, false) });
                                }
                            } else {
                                if ((*this).get_IsProne() != 0) {
                                    (unsafe { (*this).Do_Action(DoType_DO_CRAWL, false) });
                                } else {
                                    (unsafe { (*this).Do_Action(DoType_DO_WALK, false) });
                                }
                            }
                        }
                    }
                }
            } else {
                (unsafe { FootClass::Mark((this as *mut FootClass), MarkType_MARK_UP) });
                if ((unsafe {
                    let _coord: u32 = (unsafe { FootClass::Head_To_Coord((this as *const FootClass)) });
                    ObjectClass::Distance_27((this as *mut ObjectClass), _coord)
                }) < (16))
                {
                    {
                        let mut __tmp_57 = {
                            ((&mut (*this).Path[(0) as usize] as *mut FacingType)
                                as *mut c_void)
                        };
                        let mut __tmp_58 = {
                            ((&mut (*this).Path[(1) as usize] as *mut FacingType)
                                as *const c_void)
                        };
                        if (::std::mem::size_of::<[FacingType; 9]>() as usize)
                            .wrapping_sub((::std::mem::size_of::<FacingType>() as usize))
                            != 0
                        {
                            ::std::ptr::copy_nonoverlapping(
                                __tmp_58,
                                __tmp_57,
                                (::std::mem::size_of::<[FacingType; 9]>() as usize)
                                    .wrapping_sub((::std::mem::size_of::<FacingType>() as usize)),
                            )
                        }
                        __tmp_57
                    };
                    (*this).Path[((((::std::mem::size_of::<[FacingType; 9]>() as usize)
                        .wrapping_div((::std::mem::size_of::<FacingType>() as usize)))
                        as usize)
                        .wrapping_sub(1_usize))] = FacingType_FACING_NONE;
                    (*this).Coord = (unsafe { FootClass::Head_To_Coord((this as *const FootClass)) });
                    (unsafe { (*this).Per_Cell_Process(PCPType_PCP_END) });
                    if (!((*this).get_IsActive() != 0)) || ((*this).get_IsInLimbo() != 0) {
                        return;
                    }
                    (unsafe { (*this).Stop_Driver() });
                    if (!((*this).get_IsActive() != 0)) || ((*this).get_IsInLimbo() != 0) {
                        return;
                    }
                    if (((unsafe { Coord_Cell_77((*this).Coord) }) as i32)
                        == ((unsafe { As_Cell_239((*this).NavCom_InfantryClass) }) as i32))
                    {
                        (*this).NavCom = (0_u16);
                        if (((*this).Mission as i32) == (MissionType_MISSION_MOVE as i32)) {
                            (unsafe { (*this).Enter_Idle_Mode(false) });
                        }
                        (*this).Path[(0) as usize] = FacingType_FACING_NONE;
                    }
                } else {
                    let mut movespeed: i32 = (*this).Speed;
                    if ((*(unsafe {
                        CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class)
                    })).get_IsDog()
                        != 0)
                        && (unsafe { Target_Legal_202((*this).TarCom) })
                    {
                        movespeed *= 2;
                    }
                    if ((*this).get_IsProne() != 0)
                        && (!((*(unsafe {
                            CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class)
                        })).get_IsDog()
                            != 0))
                    {
                        if (((*(unsafe {
                            CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class)
                        })).get_IsFraidyCat()
                            != 0)
                            && (!((*(unsafe {
                                CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class)
                            })).get_IsCrawling()
                                != 0)))
                        {
                            movespeed = (((*this).Speed_InfantryClass) * (2));
                        } else {
                            movespeed = (((*this).Speed_InfantryClass) / (2));
                        }
                    }
                    if ((*this).get_IsTethered() != 0) {
                        (unsafe {
                            RadioClass::Transmit_Message_17((this as *mut RadioClass), RadioMessageType_RADIO_REDRAW)
                        });
                    }
                    let mut maxspeed: MPHType = ((if ((unsafe {
                        let _lvalue: i32 = (unsafe {
                            let _lvalue: i32 = ((*(unsafe {
                                CCPtr_InfantryTypeClass_::operator_arrow(&raw const (*this).Class)
                            }))
                            .MaxSpeed as i32);
                            let mut _rvalue: *const fixed = &(*this).SpeedBias;
                            operator_mul_22(_lvalue, _rvalue)
                        });
                        let mut _rvalue: *const fixed = &(*(unsafe {
                            CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                        }))
                        .GroundspeedBias;
                        operator_mul_22(_lvalue, _rvalue)
                    }) < ((MPHType_MPH_LIGHT_SPEED) as i32))
                    {
                        (unsafe {
                            let _lvalue: i32 = (unsafe {
                                let _lvalue: i32 = ((*(unsafe {
                                    CCPtr_InfantryTypeClass_::operator_arrow(
                                        &raw const (*this).Class,
                                    )
                                }))
                                .MaxSpeed
                                    as i32);
                                let mut _rvalue: *const fixed = &(*this).SpeedBias;
                                operator_mul_22(_lvalue, _rvalue)
                            });
                            let mut _rvalue: *const fixed = &(*(unsafe {
                                CCPtr_HouseClass_::operator_arrow(&raw const (*this).House)
                            }))
                            .GroundspeedBias;
                            operator_mul_22(_lvalue, _rvalue)
                        })
                    } else {
                        ((MPHType_MPH_LIGHT_SPEED) as i32)
                    }) as MPHType);
                    if ((*this).get_IsFormationMove() != 0) {
                        maxspeed = (*this).FormationMaxSpeed;
                    }
                    (*this).Coord = (unsafe {
                        let _coord: u32 = (*this).Coord;
                        let _dir: DirType = (unsafe {
                            Direction_116(((unsafe { FootClass::Head_To_Coord((this as *const FootClass)) }) as u16))
                        });
                        Coord_Move_51(
                            _coord,
                            _dir,
                            (unsafe {
                                let _lvalue: i32 = (maxspeed as i32);
                                let mut _rvalue: fixed = std::mem::zeroed();
                                fixed::construct_4(&raw mut _rvalue, movespeed, 256);
                                operator_mul_22(_lvalue, &mut _rvalue)
                            }),
                        )
                    });
                }
                (unsafe { FootClass::Mark((this as *mut FootClass), MarkType_MARK_DOWN) });
            }
            (*this).set_IsNewNavCom( (false as u32));
        }
    }
pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        if (!((*this).get_IsOwnedByPlayer() != 0))
            && (((unsafe { InfantryClass::to_InfantryType(&raw const (*this)) }) as i32)
                == (InfantryType_INFANTRY_SPY as i32))
        {
            return (unsafe { MFCD::Retrieve(c"E1.SHP".as_ptr()) });
        }
        return (unsafe { TechnoClass::Get_Image_Data((this as *const TechnoClass)) });
    }
pub unsafe fn Is_Ready_To_Random_Animate(&self) -> bool {
        if !(unsafe { TechnoClass::Is_Ready_To_Random_Animate((self as *const InfantryClass as *const TechnoClass)) }) {
            return (false);
        }
        if ((self.Height) > (0)) {
            return (false);
        }
        if (self.get_IsDriving() != 0) {
            return (false);
        }
        if (self.get_IsProne() != 0) {
            return (false);
        }
        if (self.get_IsFiring() != 0) {
            return (false);
        }
        if ((self.Doing as i32) != (DoType_DO_STAND_GUARD as i32))
            && ((self.Doing as i32) != (DoType_DO_STAND_READY as i32))
        {
            return (false);
        }
        return (true);
    }
unsafe fn Paradrop(&mut self, mut coord: u32) -> bool {
        if (unsafe { FootClass::Paradrop((self as *mut InfantryClass as *mut FootClass), coord) }) {
            if ((*(unsafe { CCPtr_HouseClass_::operator_arrow(&raw const self.House) })).get_IsHuman()
                != 0)
            {
                (unsafe {
                    MissionClass::Assign_Mission((self as *mut InfantryClass as *mut MissionClass),
                        MissionType_MISSION_GUARD,
                    )
                });
            } else {
                (unsafe {
                    MissionClass::Assign_Mission((self as *mut InfantryClass as *mut MissionClass),
                        MissionType_MISSION_HUNT,
                    )
                });
            }
            return (true);
        }
        return (false);
    }
unsafe fn Active_Click_With_25(&mut self, mut action: ActionType, cell: i16) {
        (unsafe { FootClass::Active_Click_With_20((self as *mut InfantryClass as *mut FootClass), action, cell) });
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct rect_204_SyncCell<T>(T);
impl<T> std::ops::Deref for rect_204_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for rect_204_SyncCell<T> {}
unsafe impl<T> Send for rect_204_SyncCell<T> {}

unsafe fn __static_init_rect_204() -> rect_204_SyncCell<Rect> {
    rect_204_SyncCell(unsafe {
    {
        let mut __v: Rect = std::mem::zeroed();
        Rect::construct_1(&raw mut __v, -16_i32, -24_i32, 32, 36);
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static rect_204: std::sync::OnceLock<rect_204_SyncCell<Rect>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn rect_204_get() -> &'static Rect {
    &rect_204.get_or_init(|| unsafe { __static_init_rect_204() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn rect_204_get_mut() -> &'static mut Rect {
    let cell = rect_204.get_or_init(|| unsafe { __static_init_rect_204() });
    &mut (*(cell as *const rect_204_SyncCell<Rect> as *mut rect_204_SyncCell<Rect>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _eng_response_206_SyncCell<T>(T);
impl<T> std::ops::Deref for _eng_response_206_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _eng_response_206_SyncCell<T> {}
unsafe impl<T> Send for _eng_response_206_SyncCell<T> {}

unsafe fn __static_init__eng_response_206() -> _eng_response_206_SyncCell<[VocType; 2]> {
    _eng_response_206_SyncCell(unsafe {  [VocType_VOC_ENG_YES, VocType_VOC_ENG_ENG]
    })
}

/// The static, initialised exactly once.
pub static _eng_response_206: std::sync::OnceLock<_eng_response_206_SyncCell<[VocType; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _eng_response_206_get() -> &'static [VocType; 2] {
    &_eng_response_206.get_or_init(|| unsafe { __static_init__eng_response_206() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _eng_response_206_get_mut() -> &'static mut [VocType; 2] {
    let cell = _eng_response_206.get_or_init(|| unsafe { __static_init__eng_response_206() });
    &mut (*(cell as *const _eng_response_206_SyncCell<[VocType; 2]> as *mut _eng_response_206_SyncCell<[VocType; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _ein_response_207_SyncCell<T>(T);
impl<T> std::ops::Deref for _ein_response_207_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _ein_response_207_SyncCell<T> {}
unsafe impl<T> Send for _ein_response_207_SyncCell<T> {}

unsafe fn __static_init__ein_response_207() -> _ein_response_207_SyncCell<[VocType; 1]> {
    _ein_response_207_SyncCell(unsafe {  [VocType_VOC_E_AH]
    })
}

/// The static, initialised exactly once.
pub static _ein_response_207: std::sync::OnceLock<_ein_response_207_SyncCell<[VocType; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _ein_response_207_get() -> &'static [VocType; 1] {
    &_ein_response_207.get_or_init(|| unsafe { __static_init__ein_response_207() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _ein_response_207_get_mut() -> &'static mut [VocType; 1] {
    let cell = _ein_response_207.get_or_init(|| unsafe { __static_init__ein_response_207() });
    &mut (*(cell as *const _ein_response_207_SyncCell<[VocType; 1]> as *mut _ein_response_207_SyncCell<[VocType; 1]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _dog_response_208_SyncCell<T>(T);
impl<T> std::ops::Deref for _dog_response_208_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _dog_response_208_SyncCell<T> {}
unsafe impl<T> Send for _dog_response_208_SyncCell<T> {}

unsafe fn __static_init__dog_response_208() -> _dog_response_208_SyncCell<[VocType; 1]> {
    _dog_response_208_SyncCell(unsafe {  [VocType_VOC_DOG_YES]
    })
}

/// The static, initialised exactly once.
pub static _dog_response_208: std::sync::OnceLock<_dog_response_208_SyncCell<[VocType; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _dog_response_208_get() -> &'static [VocType; 1] {
    &_dog_response_208.get_or_init(|| unsafe { __static_init__dog_response_208() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _dog_response_208_get_mut() -> &'static mut [VocType; 1] {
    let cell = _dog_response_208.get_or_init(|| unsafe { __static_init__dog_response_208() });
    &mut (*(cell as *const _dog_response_208_SyncCell<[VocType; 1]> as *mut _dog_response_208_SyncCell<[VocType; 1]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _spy_response_209_SyncCell<T>(T);
impl<T> std::ops::Deref for _spy_response_209_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _spy_response_209_SyncCell<T> {}
unsafe impl<T> Send for _spy_response_209_SyncCell<T> {}

unsafe fn __static_init__spy_response_209() -> _spy_response_209_SyncCell<[VocType; 2]> {
    _spy_response_209_SyncCell(unsafe {  [VocType_VOC_SPY_COMMANDER, VocType_VOC_SPY_YESSIR]
    })
}

/// The static, initialised exactly once.
pub static _spy_response_209: std::sync::OnceLock<_spy_response_209_SyncCell<[VocType; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _spy_response_209_get() -> &'static [VocType; 2] {
    &_spy_response_209.get_or_init(|| unsafe { __static_init__spy_response_209() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _spy_response_209_get_mut() -> &'static mut [VocType; 2] {
    let cell = _spy_response_209.get_or_init(|| unsafe { __static_init__spy_response_209() });
    &mut (*(cell as *const _spy_response_209_SyncCell<[VocType; 2]> as *mut _spy_response_209_SyncCell<[VocType; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _medic_response_210_SyncCell<T>(T);
impl<T> std::ops::Deref for _medic_response_210_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _medic_response_210_SyncCell<T> {}
unsafe impl<T> Send for _medic_response_210_SyncCell<T> {}

unsafe fn __static_init__medic_response_210() -> _medic_response_210_SyncCell<[VocType; 2]> {
    _medic_response_210_SyncCell(unsafe {  [VocType_VOC_MED_REPORTING, VocType_VOC_MED_YESSIR]
    })
}

/// The static, initialised exactly once.
pub static _medic_response_210: std::sync::OnceLock<_medic_response_210_SyncCell<[VocType; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _medic_response_210_get() -> &'static [VocType; 2] {
    &_medic_response_210.get_or_init(|| unsafe { __static_init__medic_response_210() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _medic_response_210_get_mut() -> &'static mut [VocType; 2] {
    let cell = _medic_response_210.get_or_init(|| unsafe { __static_init__medic_response_210() });
    &mut (*(cell as *const _medic_response_210_SyncCell<[VocType; 2]> as *mut _medic_response_210_SyncCell<[VocType; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _tanya_response_211_SyncCell<T>(T);
impl<T> std::ops::Deref for _tanya_response_211_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _tanya_response_211_SyncCell<T> {}
unsafe impl<T> Send for _tanya_response_211_SyncCell<T> {}

unsafe fn __static_init__tanya_response_211() -> _tanya_response_211_SyncCell<[VocType; 3]> {
    _tanya_response_211_SyncCell(unsafe {
        [
            VocType_VOC_TANYA_YEA,
            VocType_VOC_TANYA_YES,
            VocType_VOC_TANYA_WHATS,
        ]

    })
}

/// The static, initialised exactly once.
pub static _tanya_response_211: std::sync::OnceLock<_tanya_response_211_SyncCell<[VocType; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _tanya_response_211_get() -> &'static [VocType; 3] {
    &_tanya_response_211.get_or_init(|| unsafe { __static_init__tanya_response_211() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _tanya_response_211_get_mut() -> &'static mut [VocType; 3] {
    let cell = _tanya_response_211.get_or_init(|| unsafe { __static_init__tanya_response_211() });
    &mut (*(cell as *const _tanya_response_211_SyncCell<[VocType; 3]> as *mut _tanya_response_211_SyncCell<[VocType; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _thief_response_212_SyncCell<T>(T);
impl<T> std::ops::Deref for _thief_response_212_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _thief_response_212_SyncCell<T> {}
unsafe impl<T> Send for _thief_response_212_SyncCell<T> {}

unsafe fn __static_init__thief_response_212() -> _thief_response_212_SyncCell<[VocType; 2]> {
    _thief_response_212_SyncCell(unsafe {  [VocType_VOC_THIEF_YEA, VocType_VOC_THIEF_WHAT]
    })
}

/// The static, initialised exactly once.
pub static _thief_response_212: std::sync::OnceLock<_thief_response_212_SyncCell<[VocType; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _thief_response_212_get() -> &'static [VocType; 2] {
    &_thief_response_212.get_or_init(|| unsafe { __static_init__thief_response_212() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _thief_response_212_get_mut() -> &'static mut [VocType; 2] {
    let cell = _thief_response_212.get_or_init(|| unsafe { __static_init__thief_response_212() });
    &mut (*(cell as *const _thief_response_212_SyncCell<[VocType; 2]> as *mut _thief_response_212_SyncCell<[VocType; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _default_response_213_SyncCell<T>(T);
impl<T> std::ops::Deref for _default_response_213_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _default_response_213_SyncCell<T> {}
unsafe impl<T> Send for _default_response_213_SyncCell<T> {}

unsafe fn __static_init__default_response_213() -> _default_response_213_SyncCell<[VocType; 7]> {
    _default_response_213_SyncCell(unsafe {
        [
            VocType_VOC_ACKNOWL,
            VocType_VOC_REPORT,
            VocType_VOC_REPORT,
            VocType_VOC_YESSIR,
            VocType_VOC_YESSIR,
            VocType_VOC_READY,
            VocType_VOC_AWAIT,
        ]

    })
}

/// The static, initialised exactly once.
pub static _default_response_213: std::sync::OnceLock<_default_response_213_SyncCell<[VocType; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _default_response_213_get() -> &'static [VocType; 7] {
    &_default_response_213.get_or_init(|| unsafe { __static_init__default_response_213() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _default_response_213_get_mut() -> &'static mut [VocType; 7] {
    let cell = _default_response_213.get_or_init(|| unsafe { __static_init__default_response_213() });
    &mut (*(cell as *const _default_response_213_SyncCell<[VocType; 7]> as *mut _default_response_213_SyncCell<[VocType; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _stavros_214_SyncCell<T>(T);
impl<T> std::ops::Deref for _stavros_214_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _stavros_214_SyncCell<T> {}
unsafe impl<T> Send for _stavros_214_SyncCell<T> {}

unsafe fn __static_init__stavros_214() -> _stavros_214_SyncCell<[VocType; 2]> {
    _stavros_214_SyncCell(unsafe {  [VocType_VOC_STAVCMDR, VocType_VOC_STAVYES]
    })
}

/// The static, initialised exactly once.
pub static _stavros_214: std::sync::OnceLock<_stavros_214_SyncCell<[VocType; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _stavros_214_get() -> &'static [VocType; 2] {
    &_stavros_214.get_or_init(|| unsafe { __static_init__stavros_214() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _stavros_214_get_mut() -> &'static mut [VocType; 2] {
    let cell = _stavros_214.get_or_init(|| unsafe { __static_init__stavros_214() });
    &mut (*(cell as *const _stavros_214_SyncCell<[VocType; 2]> as *mut _stavros_214_SyncCell<[VocType; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _mechanic_response_215_SyncCell<T>(T);
impl<T> std::ops::Deref for _mechanic_response_215_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _mechanic_response_215_SyncCell<T> {}
unsafe impl<T> Send for _mechanic_response_215_SyncCell<T> {}

unsafe fn __static_init__mechanic_response_215() -> _mechanic_response_215_SyncCell<[VocType; 3]> {
    _mechanic_response_215_SyncCell(unsafe {
        [
            VocType_VOC_MECHHOWDY1,
            VocType_VOC_MECHHUH1,
            VocType_VOC_MECHLAFF1,
        ]

    })
}

/// The static, initialised exactly once.
pub static _mechanic_response_215: std::sync::OnceLock<_mechanic_response_215_SyncCell<[VocType; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _mechanic_response_215_get() -> &'static [VocType; 3] {
    &_mechanic_response_215.get_or_init(|| unsafe { __static_init__mechanic_response_215() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _mechanic_response_215_get_mut() -> &'static mut [VocType; 3] {
    let cell = _mechanic_response_215.get_or_init(|| unsafe { __static_init__mechanic_response_215() });
    &mut (*(cell as *const _mechanic_response_215_SyncCell<[VocType; 3]> as *mut _mechanic_response_215_SyncCell<[VocType; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _shock_response_216_SyncCell<T>(T);
impl<T> std::ops::Deref for _shock_response_216_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _shock_response_216_SyncCell<T> {}
unsafe impl<T> Send for _shock_response_216_SyncCell<T> {}

unsafe fn __static_init__shock_response_216() -> _shock_response_216_SyncCell<[VocType; 3]> {
    _shock_response_216_SyncCell(unsafe {
        [
            VocType_VOC_STYES1,
            VocType_VOC_STJUMP1,
            VocType_VOC_STJUICE1,
        ]

    })
}

/// The static, initialised exactly once.
pub static _shock_response_216: std::sync::OnceLock<_shock_response_216_SyncCell<[VocType; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _shock_response_216_get() -> &'static [VocType; 3] {
    &_shock_response_216.get_or_init(|| unsafe { __static_init__shock_response_216() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _shock_response_216_get_mut() -> &'static mut [VocType; 3] {
    let cell = _shock_response_216.get_or_init(|| unsafe { __static_init__shock_response_216() });
    &mut (*(cell as *const _shock_response_216_SyncCell<[VocType; 3]> as *mut _shock_response_216_SyncCell<[VocType; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _eng_response_217_SyncCell<T>(T);
impl<T> std::ops::Deref for _eng_response_217_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _eng_response_217_SyncCell<T> {}
unsafe impl<T> Send for _eng_response_217_SyncCell<T> {}

unsafe fn __static_init__eng_response_217() -> _eng_response_217_SyncCell<[VocType; 2]> {
    _eng_response_217_SyncCell(unsafe {  [VocType_VOC_ENG_AFFIRM, VocType_VOC_ENG_AFFIRM]
    })
}

/// The static, initialised exactly once.
pub static _eng_response_217: std::sync::OnceLock<_eng_response_217_SyncCell<[VocType; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _eng_response_217_get() -> &'static [VocType; 2] {
    &_eng_response_217.get_or_init(|| unsafe { __static_init__eng_response_217() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _eng_response_217_get_mut() -> &'static mut [VocType; 2] {
    let cell = _eng_response_217.get_or_init(|| unsafe { __static_init__eng_response_217() });
    &mut (*(cell as *const _eng_response_217_SyncCell<[VocType; 2]> as *mut _eng_response_217_SyncCell<[VocType; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _ein_response_218_SyncCell<T>(T);
impl<T> std::ops::Deref for _ein_response_218_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _ein_response_218_SyncCell<T> {}
unsafe impl<T> Send for _ein_response_218_SyncCell<T> {}

unsafe fn __static_init__ein_response_218() -> _ein_response_218_SyncCell<[VocType; 2]> {
    _ein_response_218_SyncCell(unsafe {  [VocType_VOC_E_OK, VocType_VOC_E_YES]
    })
}

/// The static, initialised exactly once.
pub static _ein_response_218: std::sync::OnceLock<_ein_response_218_SyncCell<[VocType; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _ein_response_218_get() -> &'static [VocType; 2] {
    &_ein_response_218.get_or_init(|| unsafe { __static_init__ein_response_218() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _ein_response_218_get_mut() -> &'static mut [VocType; 2] {
    let cell = _ein_response_218.get_or_init(|| unsafe { __static_init__ein_response_218() });
    &mut (*(cell as *const _ein_response_218_SyncCell<[VocType; 2]> as *mut _ein_response_218_SyncCell<[VocType; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _dog_response_219_SyncCell<T>(T);
impl<T> std::ops::Deref for _dog_response_219_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _dog_response_219_SyncCell<T> {}
unsafe impl<T> Send for _dog_response_219_SyncCell<T> {}

unsafe fn __static_init__dog_response_219() -> _dog_response_219_SyncCell<[VocType; 1]> {
    _dog_response_219_SyncCell(unsafe {  [VocType_VOC_DOG_BARK]
    })
}

/// The static, initialised exactly once.
pub static _dog_response_219: std::sync::OnceLock<_dog_response_219_SyncCell<[VocType; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _dog_response_219_get() -> &'static [VocType; 1] {
    &_dog_response_219.get_or_init(|| unsafe { __static_init__dog_response_219() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _dog_response_219_get_mut() -> &'static mut [VocType; 1] {
    let cell = _dog_response_219.get_or_init(|| unsafe { __static_init__dog_response_219() });
    &mut (*(cell as *const _dog_response_219_SyncCell<[VocType; 1]> as *mut _dog_response_219_SyncCell<[VocType; 1]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _spy_response_220_SyncCell<T>(T);
impl<T> std::ops::Deref for _spy_response_220_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _spy_response_220_SyncCell<T> {}
unsafe impl<T> Send for _spy_response_220_SyncCell<T> {}

unsafe fn __static_init__spy_response_220() -> _spy_response_220_SyncCell<[VocType; 3]> {
    _spy_response_220_SyncCell(unsafe {
        [
            VocType_VOC_SPY_ONWAY,
            VocType_VOC_SPY_KING,
            VocType_VOC_SPY_INDEED,
        ]

    })
}

/// The static, initialised exactly once.
pub static _spy_response_220: std::sync::OnceLock<_spy_response_220_SyncCell<[VocType; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _spy_response_220_get() -> &'static [VocType; 3] {
    &_spy_response_220.get_or_init(|| unsafe { __static_init__spy_response_220() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _spy_response_220_get_mut() -> &'static mut [VocType; 3] {
    let cell = _spy_response_220.get_or_init(|| unsafe { __static_init__spy_response_220() });
    &mut (*(cell as *const _spy_response_220_SyncCell<[VocType; 3]> as *mut _spy_response_220_SyncCell<[VocType; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _medic_response_221_SyncCell<T>(T);
impl<T> std::ops::Deref for _medic_response_221_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _medic_response_221_SyncCell<T> {}
unsafe impl<T> Send for _medic_response_221_SyncCell<T> {}

unsafe fn __static_init__medic_response_221() -> _medic_response_221_SyncCell<[VocType; 2]> {
    _medic_response_221_SyncCell(unsafe {  [VocType_VOC_MED_AFFIRM, VocType_VOC_MED_MOVEOUT]
    })
}

/// The static, initialised exactly once.
pub static _medic_response_221: std::sync::OnceLock<_medic_response_221_SyncCell<[VocType; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _medic_response_221_get() -> &'static [VocType; 2] {
    &_medic_response_221.get_or_init(|| unsafe { __static_init__medic_response_221() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _medic_response_221_get_mut() -> &'static mut [VocType; 2] {
    let cell = _medic_response_221.get_or_init(|| unsafe { __static_init__medic_response_221() });
    &mut (*(cell as *const _medic_response_221_SyncCell<[VocType; 2]> as *mut _medic_response_221_SyncCell<[VocType; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _tanya_response_222_SyncCell<T>(T);
impl<T> std::ops::Deref for _tanya_response_222_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _tanya_response_222_SyncCell<T> {}
unsafe impl<T> Send for _tanya_response_222_SyncCell<T> {}

unsafe fn __static_init__tanya_response_222() -> _tanya_response_222_SyncCell<[VocType; 2]> {
    _tanya_response_222_SyncCell(unsafe {  [VocType_VOC_TANYA_THERE, VocType_VOC_TANYA_GIVE]
    })
}

/// The static, initialised exactly once.
pub static _tanya_response_222: std::sync::OnceLock<_tanya_response_222_SyncCell<[VocType; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _tanya_response_222_get() -> &'static [VocType; 2] {
    &_tanya_response_222.get_or_init(|| unsafe { __static_init__tanya_response_222() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _tanya_response_222_get_mut() -> &'static mut [VocType; 2] {
    let cell = _tanya_response_222.get_or_init(|| unsafe { __static_init__tanya_response_222() });
    &mut (*(cell as *const _tanya_response_222_SyncCell<[VocType; 2]> as *mut _tanya_response_222_SyncCell<[VocType; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _thief_response_223_SyncCell<T>(T);
impl<T> std::ops::Deref for _thief_response_223_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _thief_response_223_SyncCell<T> {}
unsafe impl<T> Send for _thief_response_223_SyncCell<T> {}

unsafe fn __static_init__thief_response_223() -> _thief_response_223_SyncCell<[VocType; 3]> {
    _thief_response_223_SyncCell(unsafe {
        [
            VocType_VOC_THIEF_MOVEOUT,
            VocType_VOC_THIEF_OKAY,
            VocType_VOC_THIEF_AFFIRM,
        ]

    })
}

/// The static, initialised exactly once.
pub static _thief_response_223: std::sync::OnceLock<_thief_response_223_SyncCell<[VocType; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _thief_response_223_get() -> &'static [VocType; 3] {
    &_thief_response_223.get_or_init(|| unsafe { __static_init__thief_response_223() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _thief_response_223_get_mut() -> &'static mut [VocType; 3] {
    let cell = _thief_response_223.get_or_init(|| unsafe { __static_init__thief_response_223() });
    &mut (*(cell as *const _thief_response_223_SyncCell<[VocType; 3]> as *mut _thief_response_223_SyncCell<[VocType; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _default_response_224_SyncCell<T>(T);
impl<T> std::ops::Deref for _default_response_224_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _default_response_224_SyncCell<T> {}
unsafe impl<T> Send for _default_response_224_SyncCell<T> {}

unsafe fn __static_init__default_response_224() -> _default_response_224_SyncCell<[VocType; 5]> {
    _default_response_224_SyncCell(unsafe {
        [
            VocType_VOC_ROGER,
            VocType_VOC_RIGHT_AWAY,
            VocType_VOC_UGOTIT,
            VocType_VOC_AFFIRM,
            VocType_VOC_AFFIRM,
        ]

    })
}

/// The static, initialised exactly once.
pub static _default_response_224: std::sync::OnceLock<_default_response_224_SyncCell<[VocType; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _default_response_224_get() -> &'static [VocType; 5] {
    &_default_response_224.get_or_init(|| unsafe { __static_init__default_response_224() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _default_response_224_get_mut() -> &'static mut [VocType; 5] {
    let cell = _default_response_224.get_or_init(|| unsafe { __static_init__default_response_224() });
    &mut (*(cell as *const _default_response_224_SyncCell<[VocType; 5]> as *mut _default_response_224_SyncCell<[VocType; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _stavros_225_SyncCell<T>(T);
impl<T> std::ops::Deref for _stavros_225_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _stavros_225_SyncCell<T> {}
unsafe impl<T> Send for _stavros_225_SyncCell<T> {}

unsafe fn __static_init__stavros_225() -> _stavros_225_SyncCell<[VocType; 2]> {
    _stavros_225_SyncCell(unsafe {  [VocType_VOC_STAVMOV, VocType_VOC_STAVCRSE]
    })
}

/// The static, initialised exactly once.
pub static _stavros_225: std::sync::OnceLock<_stavros_225_SyncCell<[VocType; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _stavros_225_get() -> &'static [VocType; 2] {
    &_stavros_225.get_or_init(|| unsafe { __static_init__stavros_225() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _stavros_225_get_mut() -> &'static mut [VocType; 2] {
    let cell = _stavros_225.get_or_init(|| unsafe { __static_init__stavros_225() });
    &mut (*(cell as *const _stavros_225_SyncCell<[VocType; 2]> as *mut _stavros_225_SyncCell<[VocType; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _mechanic_226_SyncCell<T>(T);
impl<T> std::ops::Deref for _mechanic_226_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _mechanic_226_SyncCell<T> {}
unsafe impl<T> Send for _mechanic_226_SyncCell<T> {}

unsafe fn __static_init__mechanic_226() -> _mechanic_226_SyncCell<[VocType; 4]> {
    _mechanic_226_SyncCell(unsafe {
    [
        VocType_VOC_MECHYES1,
        VocType_VOC_MECHRISE1,
        VocType_VOC_MECHHEAR1,
        VocType_VOC_MECHBOSS1,
    ]

    })
}

/// The static, initialised exactly once.
pub static _mechanic_226: std::sync::OnceLock<_mechanic_226_SyncCell<[VocType; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _mechanic_226_get() -> &'static [VocType; 4] {
    &_mechanic_226.get_or_init(|| unsafe { __static_init__mechanic_226() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _mechanic_226_get_mut() -> &'static mut [VocType; 4] {
    let cell = _mechanic_226.get_or_init(|| unsafe { __static_init__mechanic_226() });
    &mut (*(cell as *const _mechanic_226_SyncCell<[VocType; 4]> as *mut _mechanic_226_SyncCell<[VocType; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _shock_227_SyncCell<T>(T);
impl<T> std::ops::Deref for _shock_227_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _shock_227_SyncCell<T> {}
unsafe impl<T> Send for _shock_227_SyncCell<T> {}

unsafe fn __static_init__shock_227() -> _shock_227_SyncCell<[VocType; 3]> {
    _shock_227_SyncCell(unsafe {
    [
        VocType_VOC_STPOWER1,
        VocType_VOC_STDANCE1,
        VocType_VOC_STCHRGE1,
    ]

    })
}

/// The static, initialised exactly once.
pub static _shock_227: std::sync::OnceLock<_shock_227_SyncCell<[VocType; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _shock_227_get() -> &'static [VocType; 3] {
    &_shock_227.get_or_init(|| unsafe { __static_init__shock_227() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _shock_227_get_mut() -> &'static mut [VocType; 3] {
    let cell = _shock_227.get_or_init(|| unsafe { __static_init__shock_227() });
    &mut (*(cell as *const _shock_227_SyncCell<[VocType; 3]> as *mut _shock_227_SyncCell<[VocType; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _eng_response_228_SyncCell<T>(T);
impl<T> std::ops::Deref for _eng_response_228_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _eng_response_228_SyncCell<T> {}
unsafe impl<T> Send for _eng_response_228_SyncCell<T> {}

unsafe fn __static_init__eng_response_228() -> _eng_response_228_SyncCell<[VocType; 2]> {
    _eng_response_228_SyncCell(unsafe {  [VocType_VOC_ENG_AFFIRM, VocType_VOC_ENG_AFFIRM]
    })
}

/// The static, initialised exactly once.
pub static _eng_response_228: std::sync::OnceLock<_eng_response_228_SyncCell<[VocType; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _eng_response_228_get() -> &'static [VocType; 2] {
    &_eng_response_228.get_or_init(|| unsafe { __static_init__eng_response_228() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _eng_response_228_get_mut() -> &'static mut [VocType; 2] {
    let cell = _eng_response_228.get_or_init(|| unsafe { __static_init__eng_response_228() });
    &mut (*(cell as *const _eng_response_228_SyncCell<[VocType; 2]> as *mut _eng_response_228_SyncCell<[VocType; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _dog_response_229_SyncCell<T>(T);
impl<T> std::ops::Deref for _dog_response_229_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _dog_response_229_SyncCell<T> {}
unsafe impl<T> Send for _dog_response_229_SyncCell<T> {}

unsafe fn __static_init__dog_response_229() -> _dog_response_229_SyncCell<[VocType; 1]> {
    _dog_response_229_SyncCell(unsafe {  [VocType_VOC_DOG_GROWL2]
    })
}

/// The static, initialised exactly once.
pub static _dog_response_229: std::sync::OnceLock<_dog_response_229_SyncCell<[VocType; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _dog_response_229_get() -> &'static [VocType; 1] {
    &_dog_response_229.get_or_init(|| unsafe { __static_init__dog_response_229() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _dog_response_229_get_mut() -> &'static mut [VocType; 1] {
    let cell = _dog_response_229.get_or_init(|| unsafe { __static_init__dog_response_229() });
    &mut (*(cell as *const _dog_response_229_SyncCell<[VocType; 1]> as *mut _dog_response_229_SyncCell<[VocType; 1]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _ein_response_230_SyncCell<T>(T);
impl<T> std::ops::Deref for _ein_response_230_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _ein_response_230_SyncCell<T> {}
unsafe impl<T> Send for _ein_response_230_SyncCell<T> {}

unsafe fn __static_init__ein_response_230() -> _ein_response_230_SyncCell<[VocType; 2]> {
    _ein_response_230_SyncCell(unsafe {  [VocType_VOC_E_OK, VocType_VOC_E_YES]
    })
}

/// The static, initialised exactly once.
pub static _ein_response_230: std::sync::OnceLock<_ein_response_230_SyncCell<[VocType; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _ein_response_230_get() -> &'static [VocType; 2] {
    &_ein_response_230.get_or_init(|| unsafe { __static_init__ein_response_230() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _ein_response_230_get_mut() -> &'static mut [VocType; 2] {
    let cell = _ein_response_230.get_or_init(|| unsafe { __static_init__ein_response_230() });
    &mut (*(cell as *const _ein_response_230_SyncCell<[VocType; 2]> as *mut _ein_response_230_SyncCell<[VocType; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _spy_response_231_SyncCell<T>(T);
impl<T> std::ops::Deref for _spy_response_231_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _spy_response_231_SyncCell<T> {}
unsafe impl<T> Send for _spy_response_231_SyncCell<T> {}

unsafe fn __static_init__spy_response_231() -> _spy_response_231_SyncCell<[VocType; 3]> {
    _spy_response_231_SyncCell(unsafe {
        [
            VocType_VOC_SPY_ONWAY,
            VocType_VOC_SPY_KING,
            VocType_VOC_SPY_INDEED,
        ]

    })
}

/// The static, initialised exactly once.
pub static _spy_response_231: std::sync::OnceLock<_spy_response_231_SyncCell<[VocType; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _spy_response_231_get() -> &'static [VocType; 3] {
    &_spy_response_231.get_or_init(|| unsafe { __static_init__spy_response_231() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _spy_response_231_get_mut() -> &'static mut [VocType; 3] {
    let cell = _spy_response_231.get_or_init(|| unsafe { __static_init__spy_response_231() });
    &mut (*(cell as *const _spy_response_231_SyncCell<[VocType; 3]> as *mut _spy_response_231_SyncCell<[VocType; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _medic_response_232_SyncCell<T>(T);
impl<T> std::ops::Deref for _medic_response_232_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _medic_response_232_SyncCell<T> {}
unsafe impl<T> Send for _medic_response_232_SyncCell<T> {}

unsafe fn __static_init__medic_response_232() -> _medic_response_232_SyncCell<[VocType; 2]> {
    _medic_response_232_SyncCell(unsafe {  [VocType_VOC_MED_AFFIRM, VocType_VOC_MED_MOVEOUT]
    })
}

/// The static, initialised exactly once.
pub static _medic_response_232: std::sync::OnceLock<_medic_response_232_SyncCell<[VocType; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _medic_response_232_get() -> &'static [VocType; 2] {
    &_medic_response_232.get_or_init(|| unsafe { __static_init__medic_response_232() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _medic_response_232_get_mut() -> &'static mut [VocType; 2] {
    let cell = _medic_response_232.get_or_init(|| unsafe { __static_init__medic_response_232() });
    &mut (*(cell as *const _medic_response_232_SyncCell<[VocType; 2]> as *mut _medic_response_232_SyncCell<[VocType; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _tanya_response_233_SyncCell<T>(T);
impl<T> std::ops::Deref for _tanya_response_233_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _tanya_response_233_SyncCell<T> {}
unsafe impl<T> Send for _tanya_response_233_SyncCell<T> {}

unsafe fn __static_init__tanya_response_233() -> _tanya_response_233_SyncCell<[VocType; 4]> {
    _tanya_response_233_SyncCell(unsafe {
        [
            VocType_VOC_TANYA_CHEW,
            VocType_VOC_TANYA_CHING,
            VocType_VOC_TANYA_LAUGH,
            VocType_VOC_TANYA_ROCK,
        ]

    })
}

/// The static, initialised exactly once.
pub static _tanya_response_233: std::sync::OnceLock<_tanya_response_233_SyncCell<[VocType; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _tanya_response_233_get() -> &'static [VocType; 4] {
    &_tanya_response_233.get_or_init(|| unsafe { __static_init__tanya_response_233() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _tanya_response_233_get_mut() -> &'static mut [VocType; 4] {
    let cell = _tanya_response_233.get_or_init(|| unsafe { __static_init__tanya_response_233() });
    &mut (*(cell as *const _tanya_response_233_SyncCell<[VocType; 4]> as *mut _tanya_response_233_SyncCell<[VocType; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _thief_response_234_SyncCell<T>(T);
impl<T> std::ops::Deref for _thief_response_234_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _thief_response_234_SyncCell<T> {}
unsafe impl<T> Send for _thief_response_234_SyncCell<T> {}

unsafe fn __static_init__thief_response_234() -> _thief_response_234_SyncCell<[VocType; 1]> {
    _thief_response_234_SyncCell(unsafe {  [VocType_VOC_NONE]
    })
}

/// The static, initialised exactly once.
pub static _thief_response_234: std::sync::OnceLock<_thief_response_234_SyncCell<[VocType; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _thief_response_234_get() -> &'static [VocType; 1] {
    &_thief_response_234.get_or_init(|| unsafe { __static_init__thief_response_234() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _thief_response_234_get_mut() -> &'static mut [VocType; 1] {
    let cell = _thief_response_234.get_or_init(|| unsafe { __static_init__thief_response_234() });
    &mut (*(cell as *const _thief_response_234_SyncCell<[VocType; 1]> as *mut _thief_response_234_SyncCell<[VocType; 1]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _default_response_235_SyncCell<T>(T);
impl<T> std::ops::Deref for _default_response_235_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _default_response_235_SyncCell<T> {}
unsafe impl<T> Send for _default_response_235_SyncCell<T> {}

unsafe fn __static_init__default_response_235() -> _default_response_235_SyncCell<[VocType; 8]> {
    _default_response_235_SyncCell(unsafe {
        [
            VocType_VOC_RIGHT_AWAY,
            VocType_VOC_AFFIRM,
            VocType_VOC_AFFIRM,
            VocType_VOC_UGOTIT,
            VocType_VOC_NO_PROB,
            VocType_VOC_YESSIR,
            VocType_VOC_YESSIR,
            VocType_VOC_YESSIR,
        ]

    })
}

/// The static, initialised exactly once.
pub static _default_response_235: std::sync::OnceLock<_default_response_235_SyncCell<[VocType; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _default_response_235_get() -> &'static [VocType; 8] {
    &_default_response_235.get_or_init(|| unsafe { __static_init__default_response_235() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _default_response_235_get_mut() -> &'static mut [VocType; 8] {
    let cell = _default_response_235.get_or_init(|| unsafe { __static_init__default_response_235() });
    &mut (*(cell as *const _default_response_235_SyncCell<[VocType; 8]> as *mut _default_response_235_SyncCell<[VocType; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _stavros_236_SyncCell<T>(T);
impl<T> std::ops::Deref for _stavros_236_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _stavros_236_SyncCell<T> {}
unsafe impl<T> Send for _stavros_236_SyncCell<T> {}

unsafe fn __static_init__stavros_236() -> _stavros_236_SyncCell<[VocType; 1]> {
    _stavros_236_SyncCell(unsafe {  [VocType_VOC_STAVCRSE]
    })
}

/// The static, initialised exactly once.
pub static _stavros_236: std::sync::OnceLock<_stavros_236_SyncCell<[VocType; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _stavros_236_get() -> &'static [VocType; 1] {
    &_stavros_236.get_or_init(|| unsafe { __static_init__stavros_236() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _stavros_236_get_mut() -> &'static mut [VocType; 1] {
    let cell = _stavros_236.get_or_init(|| unsafe { __static_init__stavros_236() });
    &mut (*(cell as *const _stavros_236_SyncCell<[VocType; 1]> as *mut _stavros_236_SyncCell<[VocType; 1]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _mechanic_237_SyncCell<T>(T);
impl<T> std::ops::Deref for _mechanic_237_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _mechanic_237_SyncCell<T> {}
unsafe impl<T> Send for _mechanic_237_SyncCell<T> {}

unsafe fn __static_init__mechanic_237() -> _mechanic_237_SyncCell<[VocType; 3]> {
    _mechanic_237_SyncCell(unsafe {
    [
        VocType_VOC_MECHYEEHAW1,
        VocType_VOC_MECHHOTDIG1,
        VocType_VOC_MECHWRENCH1,
    ]

    })
}

/// The static, initialised exactly once.
pub static _mechanic_237: std::sync::OnceLock<_mechanic_237_SyncCell<[VocType; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _mechanic_237_get() -> &'static [VocType; 3] {
    &_mechanic_237.get_or_init(|| unsafe { __static_init__mechanic_237() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _mechanic_237_get_mut() -> &'static mut [VocType; 3] {
    let cell = _mechanic_237.get_or_init(|| unsafe { __static_init__mechanic_237() });
    &mut (*(cell as *const _mechanic_237_SyncCell<[VocType; 3]> as *mut _mechanic_237_SyncCell<[VocType; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _shock_238_SyncCell<T>(T);
impl<T> std::ops::Deref for _shock_238_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _shock_238_SyncCell<T> {}
unsafe impl<T> Send for _shock_238_SyncCell<T> {}

unsafe fn __static_init__shock_238() -> _shock_238_SyncCell<[VocType; 4]> {
    _shock_238_SyncCell(unsafe {
    [
        VocType_VOC_STLIGHT1,
        VocType_VOC_STBURN1,
        VocType_VOC_STCRISP1,
        VocType_VOC_STSHOCK1,
    ]

    })
}

/// The static, initialised exactly once.
pub static _shock_238: std::sync::OnceLock<_shock_238_SyncCell<[VocType; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _shock_238_get() -> &'static [VocType; 4] {
    &_shock_238.get_or_init(|| unsafe { __static_init__shock_238() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _shock_238_get_mut() -> &'static mut [VocType; 4] {
    let cell = _shock_238.get_or_init(|| unsafe { __static_init__shock_238() });
    &mut (*(cell as *const _shock_238_SyncCell<[VocType; 4]> as *mut _shock_238_SyncCell<[VocType; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HumanShape_200_SyncCell<T>(T);
impl<T> std::ops::Deref for HumanShape_200_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HumanShape_200_SyncCell<T> {}
unsafe impl<T> Send for HumanShape_200_SyncCell<T> {}

unsafe fn __static_init_HumanShape_200() -> HumanShape_200_SyncCell<[i32; 32]> {
    HumanShape_200_SyncCell(unsafe {
        [
            0, 0, 7, 7, 7, 7, 6, 6, 6, 6, 5, 5, 5, 5, 5, 4, 4, 4, 3, 3, 3, 3, 2, 2, 2, 2, 1, 1, 1,
            1, 1, 0,
        ]

    })
}

/// The static, initialised exactly once.
pub static HumanShape_200: std::sync::OnceLock<HumanShape_200_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HumanShape_200_get() -> &'static [i32; 32] {
    &HumanShape_200.get_or_init(|| unsafe { __static_init_HumanShape_200() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HumanShape_200_get_mut() -> &'static mut [i32; 32] {
    let cell = HumanShape_200.get_or_init(|| unsafe { __static_init_HumanShape_200() });
    &mut (*(cell as *const HumanShape_200_SyncCell<[i32; 32]> as *mut HumanShape_200_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MasterDoControls_201_SyncCell<T>(T);
impl<T> std::ops::Deref for MasterDoControls_201_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MasterDoControls_201_SyncCell<T> {}
unsafe impl<T> Send for MasterDoControls_201_SyncCell<T> {}

unsafe fn __static_init_MasterDoControls_201() -> MasterDoControls_201_SyncCell<[DoStruct; 21]> {
    MasterDoControls_201_SyncCell(unsafe {
        [
            DoStruct {
                Bits_Interrupt: 1_u32,

                Rate: 0_u8,
            },
            DoStruct {
                Bits_Interrupt: 1_u32,

                Rate: 0_u8,
            },
            DoStruct {
                Bits_Interrupt: 1_u32,

                Rate: 0_u8,
            },
            DoStruct {
                Bits_Interrupt: 7_u32,

                Rate: 2_u8,
            },
            DoStruct {
                Bits_Interrupt: 1_u32,

                Rate: 1_u8,
            },
            DoStruct {
                Bits_Interrupt: 2_u32,

                Rate: 2_u8,
            },
            DoStruct {
                Bits_Interrupt: 7_u32,

                Rate: 2_u8,
            },
            DoStruct {
                Bits_Interrupt: 0_u32,

                Rate: 3_u8,
            },
            DoStruct {
                Bits_Interrupt: 1_u32,

                Rate: 1_u8,
            },
            DoStruct {
                Bits_Interrupt: 1_u32,

                Rate: 2_u8,
            },
            DoStruct {
                Bits_Interrupt: 1_u32,

                Rate: 2_u8,
            },
            DoStruct {
                Bits_Interrupt: 0_u32,

                Rate: 2_u8,
            },
            DoStruct {
                Bits_Interrupt: 0_u32,

                Rate: 2_u8,
            },
            DoStruct {
                Bits_Interrupt: 0_u32,

                Rate: 2_u8,
            },
            DoStruct {
                Bits_Interrupt: 0_u32,

                Rate: 2_u8,
            },
            DoStruct {
                Bits_Interrupt: 0_u32,

                Rate: 2_u8,
            },
            DoStruct {
                Bits_Interrupt: 0_u32,

                Rate: 2_u8,
            },
            DoStruct {
                Bits_Interrupt: 0_u32,

                Rate: 2_u8,
            },
            DoStruct {
                Bits_Interrupt: 0_u32,

                Rate: 2_u8,
            },
            DoStruct {
                Bits_Interrupt: 0_u32,

                Rate: 2_u8,
            },
            DoStruct {
                Bits_Interrupt: 0_u32,

                Rate: 2_u8,
            },
        ]

    })
}

/// The static, initialised exactly once.
pub static MasterDoControls_201: std::sync::OnceLock<MasterDoControls_201_SyncCell<[DoStruct; 21]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MasterDoControls_201_get() -> &'static [DoStruct; 21] {
    &MasterDoControls_201.get_or_init(|| unsafe { __static_init_MasterDoControls_201() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MasterDoControls_201_get_mut() -> &'static mut [DoStruct; 21] {
    let cell = MasterDoControls_201.get_or_init(|| unsafe { __static_init_MasterDoControls_201() });
    &mut (*(cell as *const MasterDoControls_201_SyncCell<[DoStruct; 21]> as *mut MasterDoControls_201_SyncCell<[DoStruct; 21]>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *PRECISION_21_get();
    *Facing32__96_get();
    *AdjacentCoord__106_get();
    *HumanShape_200_get();
    *MasterDoControls_201_get();
}
