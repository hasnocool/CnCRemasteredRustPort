use std::ffi::{c_char, c_void};

// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
// ---------------------------------------------------------------------------

pub static mut Frame_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BodyShape_18: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| [0; 32]);
pub static mut SelectShapes_19: std::cell::LazyCell<*const c_void> =
    std::cell::LazyCell::new(|| std::ptr::null());
pub static mut OutList_25: std::cell::LazyCell<DynamicVectorClass_EventClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Map_26: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PlayerPtr_28: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut ScenarioInit_30: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Buildings_36: std::cell::LazyCell<DynamicVectorClass_BuildingClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut GameToPlay_40: std::cell::LazyCell<GameEnum> =
    std::cell::LazyCell::new(|| 0);
pub static mut IsV107_43: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Factories_60: std::cell::LazyCell<DynamicVectorClass_FactoryClass_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Options_64: std::cell::LazyCell<GameOptionsClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Special_65: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Base_74: std::cell::LazyCell<BaseClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTypes_78: std::cell::LazyCell<[HouseTypeClass; 10]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_79: std::cell::LazyCell<[BuildingTypeClass; 65]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_80: std::cell::LazyCell<[UnitTypeClass; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_81: std::cell::LazyCell<[InfantryTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_82: std::cell::LazyCell<[AircraftTypeClass; 5]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_84: std::cell::LazyCell<[OverlayTypeClass; 30]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut IsTheaterShape_95: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Scenario_96: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| 0);
pub static mut SabotagedType_97: std::cell::LazyCell<StructType> =
    std::cell::LazyCell::new(|| 0);
pub static mut TempleIoned_98: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Debug_Map_100: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut ShapeBufferSize_101: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 4096);
pub static mut WarFactoryOverlay_103: std::cell::LazyCell<*const c_void> =
    std::cell::LazyCell::new(|| std::ptr::null());
pub static mut Weapons_104: std::cell::LazyCell<[WeaponTypeClass; 64]> =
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
pub const RTTIType_RTTI_INFANTRY: RTTIType = 1;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 2;
pub const RTTIType_RTTI_UNIT: RTTIType = 3;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 4;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 5;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BUILDING: RTTIType = 7;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 8;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 9;
pub const RTTIType_RTTI_ABSTRACTTYPE: RTTIType = 10;
pub const RTTIType_RTTI_ANIM: RTTIType = 11;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 12;
pub const RTTIType_RTTI_BULLET: RTTIType = 13;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 14;
pub const RTTIType_RTTI_OVERLAY: RTTIType = 15;
pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 16;
pub const RTTIType_RTTI_SMUDGE: RTTIType = 17;
pub const RTTIType_RTTI_SMUDGETYPE: RTTIType = 18;
pub const RTTIType_RTTI_TEAM: RTTIType = 19;
pub const RTTIType_RTTI_TEMPLATE: RTTIType = 20;
pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 21;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 22;
pub const RTTIType_RTTI_OBJECT: RTTIType = 23;
pub const RTTIType_RTTI_SPECIAL: RTTIType = 24;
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
pub const HousesType_HOUSE_GOOD: HousesType = 0;
pub const HousesType_HOUSE_BAD: HousesType = 1;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 2;
pub const HousesType_HOUSE_JP: HousesType = 3;
pub const HousesType_HOUSE_MULTI1: HousesType = 4;
pub const HousesType_HOUSE_MULTI2: HousesType = 5;
pub const HousesType_HOUSE_MULTI3: HousesType = 6;
pub const HousesType_HOUSE_MULTI4: HousesType = 7;
pub const HousesType_HOUSE_MULTI5: HousesType = 8;
pub const HousesType_HOUSE_MULTI6: HousesType = 9;
pub const HousesType_HOUSE_COUNT: HousesType = 10;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type PlayerColorType = c_char;
pub const PlayerColorType_REMAP_NONE: PlayerColorType = -1;
pub const PlayerColorType_REMAP_GOLD: PlayerColorType = 0;
pub const PlayerColorType_REMAP_FIRST: PlayerColorType = 0;
pub const PlayerColorType_REMAP_LTBLUE: PlayerColorType = 1;
pub const PlayerColorType_REMAP_RED: PlayerColorType = 2;
pub const PlayerColorType_REMAP_GREEN: PlayerColorType = 3;
pub const PlayerColorType_REMAP_ORANGE: PlayerColorType = 4;
pub const PlayerColorType_REMAP_BLUE: PlayerColorType = 5;
pub const PlayerColorType_REMAP_LAST: PlayerColorType = 5;
pub const PlayerColorType_REMAP_COUNT: PlayerColorType = 6;
pub type StructType = c_char;
pub const StructType_STRUCT_NONE: StructType = -1;
pub const StructType_STRUCT_WEAP: StructType = 0;
pub const StructType_STRUCT_GTOWER: StructType = 1;
pub const StructType_STRUCT_ATOWER: StructType = 2;
pub const StructType_STRUCT_OBELISK: StructType = 3;
pub const StructType_STRUCT_RADAR: StructType = 4;
pub const StructType_STRUCT_TURRET: StructType = 5;
pub const StructType_STRUCT_CONST: StructType = 6;
pub const StructType_STRUCT_REFINERY: StructType = 7;
pub const StructType_STRUCT_STORAGE: StructType = 8;
pub const StructType_STRUCT_HELIPAD: StructType = 9;
pub const StructType_STRUCT_SAM: StructType = 10;
pub const StructType_STRUCT_AIRSTRIP: StructType = 11;
pub const StructType_STRUCT_POWER: StructType = 12;
pub const StructType_STRUCT_ADVANCED_POWER: StructType = 13;
pub const StructType_STRUCT_HOSPITAL: StructType = 14;
pub const StructType_STRUCT_BARRACKS: StructType = 15;
pub const StructType_STRUCT_TANKER: StructType = 16;
pub const StructType_STRUCT_REPAIR: StructType = 17;
pub const StructType_STRUCT_BIO_LAB: StructType = 18;
pub const StructType_STRUCT_HAND: StructType = 19;
pub const StructType_STRUCT_TEMPLE: StructType = 20;
pub const StructType_STRUCT_EYE: StructType = 21;
pub const StructType_STRUCT_MISSION: StructType = 22;
pub const StructType_STRUCT_V01: StructType = 23;
pub const StructType_STRUCT_V02: StructType = 24;
pub const StructType_STRUCT_V03: StructType = 25;
pub const StructType_STRUCT_V04: StructType = 26;
pub const StructType_STRUCT_V05: StructType = 27;
pub const StructType_STRUCT_V06: StructType = 28;
pub const StructType_STRUCT_V07: StructType = 29;
pub const StructType_STRUCT_V08: StructType = 30;
pub const StructType_STRUCT_V09: StructType = 31;
pub const StructType_STRUCT_V10: StructType = 32;
pub const StructType_STRUCT_V11: StructType = 33;
pub const StructType_STRUCT_V12: StructType = 34;
pub const StructType_STRUCT_V13: StructType = 35;
pub const StructType_STRUCT_V14: StructType = 36;
pub const StructType_STRUCT_V15: StructType = 37;
pub const StructType_STRUCT_V16: StructType = 38;
pub const StructType_STRUCT_V17: StructType = 39;
pub const StructType_STRUCT_V18: StructType = 40;
pub const StructType_STRUCT_PUMP: StructType = 41;
pub const StructType_STRUCT_V20: StructType = 42;
pub const StructType_STRUCT_V21: StructType = 43;
pub const StructType_STRUCT_V22: StructType = 44;
pub const StructType_STRUCT_V23: StructType = 45;
pub const StructType_STRUCT_V24: StructType = 46;
pub const StructType_STRUCT_V25: StructType = 47;
pub const StructType_STRUCT_V26: StructType = 48;
pub const StructType_STRUCT_V27: StructType = 49;
pub const StructType_STRUCT_V28: StructType = 50;
pub const StructType_STRUCT_V29: StructType = 51;
pub const StructType_STRUCT_V30: StructType = 52;
pub const StructType_STRUCT_V31: StructType = 53;
pub const StructType_STRUCT_V32: StructType = 54;
pub const StructType_STRUCT_V33: StructType = 55;
pub const StructType_STRUCT_V34: StructType = 56;
pub const StructType_STRUCT_V35: StructType = 57;
pub const StructType_STRUCT_V36: StructType = 58;
pub const StructType_STRUCT_V37: StructType = 59;
pub const StructType_STRUCT_SANDBAG_WALL: StructType = 60;
pub const StructType_STRUCT_CYCLONE_WALL: StructType = 61;
pub const StructType_STRUCT_BRICK_WALL: StructType = 62;
pub const StructType_STRUCT_BARBWIRE_WALL: StructType = 63;
pub const StructType_STRUCT_WOOD_WALL: StructType = 64;
pub const StructType_STRUCT_COUNT: StructType = 65;
pub const StructType_STRUCT_FIRST: StructType = 0;
pub type OverlayType = c_char;
pub const OverlayType_OVERLAY_NONE: OverlayType = -1;
pub const OverlayType_OVERLAY_CONCRETE: OverlayType = 0;
pub const OverlayType_OVERLAY_SANDBAG_WALL: OverlayType = 1;
pub const OverlayType_OVERLAY_CYCLONE_WALL: OverlayType = 2;
pub const OverlayType_OVERLAY_BRICK_WALL: OverlayType = 3;
pub const OverlayType_OVERLAY_BARBWIRE_WALL: OverlayType = 4;
pub const OverlayType_OVERLAY_WOOD_WALL: OverlayType = 5;
pub const OverlayType_OVERLAY_TIBERIUM1: OverlayType = 6;
pub const OverlayType_OVERLAY_TIBERIUM2: OverlayType = 7;
pub const OverlayType_OVERLAY_TIBERIUM3: OverlayType = 8;
pub const OverlayType_OVERLAY_TIBERIUM4: OverlayType = 9;
pub const OverlayType_OVERLAY_TIBERIUM5: OverlayType = 10;
pub const OverlayType_OVERLAY_TIBERIUM6: OverlayType = 11;
pub const OverlayType_OVERLAY_TIBERIUM7: OverlayType = 12;
pub const OverlayType_OVERLAY_TIBERIUM8: OverlayType = 13;
pub const OverlayType_OVERLAY_TIBERIUM9: OverlayType = 14;
pub const OverlayType_OVERLAY_TIBERIUM10: OverlayType = 15;
pub const OverlayType_OVERLAY_TIBERIUM11: OverlayType = 16;
pub const OverlayType_OVERLAY_TIBERIUM12: OverlayType = 17;
pub const OverlayType_OVERLAY_ROAD: OverlayType = 18;
pub const OverlayType_OVERLAY_SQUISH: OverlayType = 19;
pub const OverlayType_OVERLAY_V12: OverlayType = 20;
pub const OverlayType_OVERLAY_V13: OverlayType = 21;
pub const OverlayType_OVERLAY_V14: OverlayType = 22;
pub const OverlayType_OVERLAY_V15: OverlayType = 23;
pub const OverlayType_OVERLAY_V16: OverlayType = 24;
pub const OverlayType_OVERLAY_V17: OverlayType = 25;
pub const OverlayType_OVERLAY_V18: OverlayType = 26;
pub const OverlayType_OVERLAY_FLAG_SPOT: OverlayType = 27;
pub const OverlayType_OVERLAY_WOOD_CRATE: OverlayType = 28;
pub const OverlayType_OVERLAY_STEEL_CRATE: OverlayType = 29;
pub const OverlayType_OVERLAY_COUNT: OverlayType = 30;
pub const OverlayType_OVERLAY_FIRST: OverlayType = 0;
pub type InfantryType = c_char;
pub const InfantryType_INFANTRY_NONE: InfantryType = -1;
pub const InfantryType_INFANTRY_E1: InfantryType = 0;
pub const InfantryType_INFANTRY_E2: InfantryType = 1;
pub const InfantryType_INFANTRY_E3: InfantryType = 2;
pub const InfantryType_INFANTRY_E4: InfantryType = 3;
pub const InfantryType_INFANTRY_E5: InfantryType = 4;
pub const InfantryType_INFANTRY_E7: InfantryType = 5;
pub const InfantryType_INFANTRY_RAMBO: InfantryType = 6;
pub const InfantryType_INFANTRY_C1: InfantryType = 7;
pub const InfantryType_INFANTRY_C2: InfantryType = 8;
pub const InfantryType_INFANTRY_C3: InfantryType = 9;
pub const InfantryType_INFANTRY_C4: InfantryType = 10;
pub const InfantryType_INFANTRY_C5: InfantryType = 11;
pub const InfantryType_INFANTRY_C6: InfantryType = 12;
pub const InfantryType_INFANTRY_C7: InfantryType = 13;
pub const InfantryType_INFANTRY_C8: InfantryType = 14;
pub const InfantryType_INFANTRY_C9: InfantryType = 15;
pub const InfantryType_INFANTRY_C10: InfantryType = 16;
pub const InfantryType_INFANTRY_MOEBIUS: InfantryType = 17;
pub const InfantryType_INFANTRY_DELPHI: InfantryType = 18;
pub const InfantryType_INFANTRY_CHAN: InfantryType = 19;
pub const InfantryType_INFANTRY_COUNT: InfantryType = 20;
pub const InfantryType_INFANTRY_FIRST: InfantryType = 0;
pub type UnitType = c_char;
pub const UnitType_UNIT_NONE: UnitType = -1;
pub const UnitType_UNIT_HTANK: UnitType = 0;
pub const UnitType_UNIT_MTANK: UnitType = 1;
pub const UnitType_UNIT_LTANK: UnitType = 2;
pub const UnitType_UNIT_STANK: UnitType = 3;
pub const UnitType_UNIT_FTANK: UnitType = 4;
pub const UnitType_UNIT_VICE: UnitType = 5;
pub const UnitType_UNIT_APC: UnitType = 6;
pub const UnitType_UNIT_MLRS: UnitType = 7;
pub const UnitType_UNIT_JEEP: UnitType = 8;
pub const UnitType_UNIT_BUGGY: UnitType = 9;
pub const UnitType_UNIT_HARVESTER: UnitType = 10;
pub const UnitType_UNIT_ARTY: UnitType = 11;
pub const UnitType_UNIT_MSAM: UnitType = 12;
pub const UnitType_UNIT_HOVER: UnitType = 13;
pub const UnitType_UNIT_MHQ: UnitType = 14;
pub const UnitType_UNIT_GUNBOAT: UnitType = 15;
pub const UnitType_UNIT_MCV: UnitType = 16;
pub const UnitType_UNIT_BIKE: UnitType = 17;
pub const UnitType_UNIT_TRIC: UnitType = 18;
pub const UnitType_UNIT_TREX: UnitType = 19;
pub const UnitType_UNIT_RAPT: UnitType = 20;
pub const UnitType_UNIT_STEG: UnitType = 21;
pub const UnitType_UNIT_COUNT: UnitType = 22;
pub const UnitType_UNIT_FIRST: UnitType = 0;
pub type AircraftType = c_char;
pub const AircraftType_AIRCRAFT_TRANSPORT: AircraftType = 0;
pub const AircraftType_AIRCRAFT_A10: AircraftType = 1;
pub const AircraftType_AIRCRAFT_HELICOPTER: AircraftType = 2;
pub const AircraftType_AIRCRAFT_CARGO: AircraftType = 3;
pub const AircraftType_AIRCRAFT_ORCA: AircraftType = 4;
pub const AircraftType_AIRCRAFT_COUNT: AircraftType = 5;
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
pub unsafe fn operator_post_inc_2(value: *mut HousesType, mut _a1: i32) -> *mut HousesType {
    (*value) = ((((*value) as i32) + (1)) as HousesType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_3(value: *mut StructType, mut _a1: i32) -> *mut StructType {
    (*value) = ((((*value) as i32) + (1)) as StructType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_4(value: *mut UnitType, mut _a1: i32) -> *mut UnitType {
    (*value) = ((((*value) as i32) + (1)) as UnitType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_5(value: *mut InfantryType, mut _a1: i32) -> *mut InfantryType {
    (*value) = ((((*value) as i32) + (1)) as InfantryType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_6(value: *mut AircraftType, mut _a1: i32) -> *mut AircraftType {
    (*value) = ((((*value) as i32) + (1)) as AircraftType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_7(value: *mut ZoneType, mut _a1: i32) -> *mut ZoneType {
    (*value) = ((((*value) as i32) + (1)) as ZoneType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_8(value: *mut UrgencyType, mut _a1: i32) -> *mut UrgencyType {
    (*value) = ((((*value) as i32) + (1)) as UrgencyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_9(value: *mut FacingType, mut _a1: i32) -> *mut FacingType {
    (*value) = ((((*value) as i32) + (1)) as FacingType);
    return &mut (*value);
}
pub unsafe fn operator_post_dec_10(value: *mut FacingType, mut _a1: i32) -> *mut FacingType {
    (*value) = ((((*value) as i32) - (1)) as FacingType);
    return &mut (*value);
}
pub unsafe fn operator_post_dec_11(value: *mut UrgencyType, mut _a1: i32) -> *mut UrgencyType {
    (*value) = ((((*value) as i32) - (1)) as UrgencyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_12(value: *mut StrategyType, mut _a1: i32) -> *mut StrategyType {
    (*value) = ((((*value) as i32) + (1)) as StrategyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_13(value: *mut DiffType, mut _a1: i32) -> *mut DiffType {
    (*value) = ((((*value) as i32) + (1)) as DiffType);
    return &mut (*value);
}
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
pub unsafe fn operator_bitor_14(mut a: ThreatType, mut b: ThreatType) -> ThreatType {
    return (((a as i32) | (b as i32)) as ThreatType);
}
pub unsafe fn operator_bitand_15(mut a: ThreatType, mut b: ThreatType) -> ThreatType {
    return (((a as i32) & (b as i32)) as ThreatType);
}
pub unsafe fn operator_bitnot_16(mut a: ThreatType) -> ThreatType {
    return ((!(a as i32)) as ThreatType);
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
pub const ActionType_ACTION_ION: ActionType = 16;
pub const ActionType_ACTION_NUKE_BOMB: ActionType = 17;
pub const ActionType_ACTION_AIR_STRIKE: ActionType = 18;
pub const ActionType_ACTION_GUARD_AREA: ActionType = 19;
pub const ActionType_ACTION_TOGGLE_PRIMARY: ActionType = 20;
pub const ActionType_ACTION_NO_DEPLOY: ActionType = 21;
pub const ActionType_ACTION_COUNT: ActionType = 22;
pub type ResultType = u8;
pub const ResultType_RESULT_NONE: ResultType = 0;
pub const ResultType_RESULT_LIGHT: ResultType = 1;
pub const ResultType_RESULT_HALF: ResultType = 2;
pub const ResultType_RESULT_MAJOR: ResultType = 3;
pub const ResultType_RESULT_DESTROYED: ResultType = 4;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_ERROR: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 2;
pub const WindowNumberType_WINDOW_MENU: WindowNumberType = 3;
pub const WindowNumberType_WINDOW_SIDEBAR: WindowNumberType = 4;
pub const WindowNumberType_WINDOW_EDITOR: WindowNumberType = 5;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 6;
pub const WindowNumberType_WINDOW_VIRTUAL: WindowNumberType = 7;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FireDataType {
    pub Center: u32,
    pub Distance: i32,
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
        (*this).Started = (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_17));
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
            - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_17)) - ((*this).Started)));
        if ((remain) < (0)) {
            remain = 0;
        }
        return (remain);
    }
}
pub type SuperClass_TimerAnimEnum = u32;
pub const SuperClass_TimerAnimEnum_ANIMATION_STAGES: SuperClass_TimerAnimEnum = 102;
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
                let mut __tmp_0 =
                    { ((*this).Data.offset(((*this).Position) as isize) as *const c_void) };
                let mut __tmp_1 = { (size as usize) };
                if __tmp_1 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_0, buffer, __tmp_1)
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
                let mut __tmp_2 =
                    { ((*this).Data.offset(((*this).Position) as isize) as *mut c_void) };
                let mut __tmp_3 = { (size as usize) };
                if __tmp_3 != 0 {
                    ::std::ptr::copy_nonoverlapping(buffer, __tmp_2, __tmp_3)
                }
                __tmp_2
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
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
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
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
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
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl ObjectClass {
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
#[derive(Clone)]
pub struct MissionClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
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
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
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
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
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
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl RadioClass {
    pub unsafe fn Is_Building(this: *const Self) -> bool {
        return (false);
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
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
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
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 10],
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
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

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
    pub unsafe fn As_Techno_4(this: *const Self) -> *mut TechnoClass {
        return (this as *mut TechnoClass);
    }
    pub unsafe fn Class_Of(this: *const Self) -> *const TechnoTypeClass {
        return &(*(*this).ClassOf);
    }
    pub unsafe fn Techno_Type_Class(this: *const Self) -> *const TechnoTypeClass {
        return ((*this).ClassOf);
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
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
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
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub Bits_IsInitiated: u32,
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
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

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

pub type DriveClass_DriveTrackEnum = u32;
pub const DriveClass_DriveTrackEnum_OUT_OF_REFINERY: DriveClass_DriveTrackEnum = 0;
pub const DriveClass_DriveTrackEnum_OUT_OF_WEAPON_FACTORY: DriveClass_DriveTrackEnum = 1;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DriveClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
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
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub Bits_IsInitiated: u32,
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
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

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
#[derive(Clone)]
pub struct TurretClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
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
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub Bits_IsInitiated: u32,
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
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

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
#[derive(Copy, Clone, Default)]
pub struct TarComClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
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
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub Bits_IsInitiated: u32,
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
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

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
#[derive(Clone)]
pub struct UnitClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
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
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub Bits_IsInitiated: u32,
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
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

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
}
#[repr(C)]
#[derive(Clone)]
pub struct InfantryClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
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
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub Bits_IsInitiated: u32,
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
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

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
}
#[repr(C)]
#[derive(Clone)]
pub struct AircraftClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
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
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub Bits_IsInitiated: u32,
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
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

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
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SmudgeClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Type: SmudgeType,
}
impl SmudgeClass {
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

impl SmudgeClass {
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
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl SmudgeClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: SmudgeType) {
        (&raw mut (*this).Type).write(type_);
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut type_: SmudgeType,
        mut coord: u32,
        mut house: HousesType,
    ) {
        (&raw mut (*this).Type).write(type_);
    }
    pub unsafe fn construct_3(this: *mut Self, mut type_: SmudgeType, mut coord: u32) {
        (&raw mut (*this).Type).write(type_);
    }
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
pub struct OverlayClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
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
pub struct WeaponTypeClass {
    pub Damage: i32,
    pub Projectile: i32,
    pub Sound: VocType,
    pub Fires: BulletType,
    pub IniName: [c_char; 9],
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
pub struct AnimClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub RTTI: RTTIType,
    pub Id: i32,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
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
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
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

pub type TriggerClass_TriggerActionEnum = u32;
pub const TriggerClass_TriggerActionEnum_ACTION_WINLOSE: TriggerClass_TriggerActionEnum = 0;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerClass {
    pub House: HousesType,
    pub Event: EventType,
    pub Action: c_char,
    pub Name: [c_char; 20],
    pub AttachCount: i32,
}
impl TriggerClass {
    pub unsafe fn Get_Name(this: *const Self) -> *const c_char {
        return ((*this).Name).as_ptr();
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

}

impl TechnoTypeClass {
    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsLeader >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsScanner(&self) -> u32 {
        (((self.Bits_IsLeader >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScanner(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsNominal(&self) -> u32 {
        (((self.Bits_IsLeader >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNominal(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsTheater(&self) -> u32 {
        (((self.Bits_IsLeader >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTheater(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsTurretEquipped(&self) -> u32 {
        (((self.Bits_IsLeader >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretEquipped(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsTwoShooter(&self) -> u32 {
        (((self.Bits_IsLeader >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTwoShooter(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsRepairable(&self) -> u32 {
        (((self.Bits_IsLeader >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairable(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsBuildable(&self) -> u32 {
        (((self.Bits_IsLeader >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBuildable(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsCrew(&self) -> u32 {
        (((self.Bits_IsLeader >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrew(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsTransporter(&self) -> u32 {
        (((self.Bits_IsLeader >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTransporter(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

}

impl TechnoTypeClass {
    pub unsafe fn Cost_Of(this: *const Self) -> i32 {
        return ((*this).Cost);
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
    pub Anims: [BuildingTypeClass_AnimControlType; 6],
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

}

impl BuildingTypeClass {
    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsLeader >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsScanner(&self) -> u32 {
        (((self.Bits_IsLeader >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScanner(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsNominal(&self) -> u32 {
        (((self.Bits_IsLeader >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNominal(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsTheater(&self) -> u32 {
        (((self.Bits_IsLeader >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTheater(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsTurretEquipped(&self) -> u32 {
        (((self.Bits_IsLeader >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretEquipped(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsTwoShooter(&self) -> u32 {
        (((self.Bits_IsLeader >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTwoShooter(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsRepairable(&self) -> u32 {
        (((self.Bits_IsLeader >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairable(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsBuildable(&self) -> u32 {
        (((self.Bits_IsLeader >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBuildable(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsCrew(&self) -> u32 {
        (((self.Bits_IsLeader >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrew(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsTransporter(&self) -> u32 {
        (((self.Bits_IsLeader >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTransporter(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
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
    pub fn get_IsWall(&self) -> u32 {
        (((self.Bits_IsBibbed >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsWall(&mut self, value: u32) {
        self.Bits_IsBibbed = (self.Bits_IsBibbed & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsFactory(&self) -> u32 {
        (((self.Bits_IsBibbed >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFactory(&mut self, value: u32) {
        self.Bits_IsBibbed = (self.Bits_IsBibbed & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsSimpleDamage(&self) -> u32 {
        (((self.Bits_IsBibbed >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSimpleDamage(&mut self, value: u32) {
        self.Bits_IsBibbed = (self.Bits_IsBibbed & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSturdy(&self) -> u32 {
        (((self.Bits_IsBibbed >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSturdy(&mut self, value: u32) {
        self.Bits_IsBibbed = (self.Bits_IsBibbed & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsCaptureable(&self) -> u32 {
        (((self.Bits_IsBibbed >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCaptureable(&mut self, value: u32) {
        self.Bits_IsBibbed = (self.Bits_IsBibbed & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsRegulated(&self) -> u32 {
        (((self.Bits_IsBibbed >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRegulated(&mut self, value: u32) {
        self.Bits_IsBibbed = (self.Bits_IsBibbed & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsUnsellable(&self) -> u32 {
        (((self.Bits_IsBibbed >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnsellable(&mut self, value: u32) {
        self.Bits_IsBibbed = (self.Bits_IsBibbed & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

}

impl BuildingTypeClass {
pub unsafe fn Get_Buildup_Data(this: *const Self) -> *const c_void {
        return ((*this).BuildupData);
    }
pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return ((*this).ImageData);
    }
pub unsafe fn Raw_Cost(this: *const Self) -> i32 {
        return ((*this).Cost);
    }
pub unsafe fn As_Reference(mut type_: StructType) -> *const BuildingTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_79))
            [(type_ as i32) as usize]);
    }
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
    pub Bits_IsCrateGoodie: u32,
    pub Type: UnitType,
    pub Speed: SpeedType,
    pub ROT: u8,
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

}

impl UnitTypeClass {
    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsLeader >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsScanner(&self) -> u32 {
        (((self.Bits_IsLeader >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScanner(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsNominal(&self) -> u32 {
        (((self.Bits_IsLeader >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNominal(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsTheater(&self) -> u32 {
        (((self.Bits_IsLeader >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTheater(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsTurretEquipped(&self) -> u32 {
        (((self.Bits_IsLeader >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretEquipped(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsTwoShooter(&self) -> u32 {
        (((self.Bits_IsLeader >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTwoShooter(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsRepairable(&self) -> u32 {
        (((self.Bits_IsLeader >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairable(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsBuildable(&self) -> u32 {
        (((self.Bits_IsLeader >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBuildable(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsCrew(&self) -> u32 {
        (((self.Bits_IsLeader >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrew(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsTransporter(&self) -> u32 {
        (((self.Bits_IsLeader >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTransporter(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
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

}

impl InfantryTypeClass {
    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsLeader >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsScanner(&self) -> u32 {
        (((self.Bits_IsLeader >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScanner(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsNominal(&self) -> u32 {
        (((self.Bits_IsLeader >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNominal(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsTheater(&self) -> u32 {
        (((self.Bits_IsLeader >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTheater(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsTurretEquipped(&self) -> u32 {
        (((self.Bits_IsLeader >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretEquipped(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsTwoShooter(&self) -> u32 {
        (((self.Bits_IsLeader >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTwoShooter(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsRepairable(&self) -> u32 {
        (((self.Bits_IsLeader >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairable(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsBuildable(&self) -> u32 {
        (((self.Bits_IsLeader >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBuildable(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsCrew(&self) -> u32 {
        (((self.Bits_IsLeader >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrew(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsTransporter(&self) -> u32 {
        (((self.Bits_IsLeader >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTransporter(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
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
    pub Bits_IsFixedWing: u32,
    pub Type: AircraftType,
    pub ROT: u8,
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

}

impl AircraftTypeClass {
    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsLeader >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsScanner(&self) -> u32 {
        (((self.Bits_IsLeader >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScanner(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsNominal(&self) -> u32 {
        (((self.Bits_IsLeader >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNominal(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsTheater(&self) -> u32 {
        (((self.Bits_IsLeader >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTheater(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsTurretEquipped(&self) -> u32 {
        (((self.Bits_IsLeader >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTurretEquipped(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsTwoShooter(&self) -> u32 {
        (((self.Bits_IsLeader >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTwoShooter(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsRepairable(&self) -> u32 {
        (((self.Bits_IsLeader >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairable(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsBuildable(&self) -> u32 {
        (((self.Bits_IsLeader >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBuildable(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsCrew(&self) -> u32 {
        (((self.Bits_IsLeader >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrew(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsTransporter(&self) -> u32 {
        (((self.Bits_IsLeader >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTransporter(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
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
    pub Bits_IsAntiAircraft: u32,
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

}

impl BulletTypeClass {
    #[inline]
    pub fn get_IsAntiAircraft(&self) -> u32 {
        (((self.Bits_IsAntiAircraft >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAntiAircraft(&mut self, value: u32) {
        self.Bits_IsAntiAircraft = (self.Bits_IsAntiAircraft & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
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
        let mut mem: *mut c_void =
            cnc_malloc(::std::mem::size_of::<BuildingClass>());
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
pub struct DynamicVectorClass_FactoryClass_ {
    Items: [FactoryClass; 1024],
    ActiveCount: i32,
}
impl DynamicVectorClass_FactoryClass_ {
    pub unsafe fn Raw_Ptr_8(this: *mut Self, mut index: i32) -> *mut FactoryClass {
        return (&mut (*this).Items[(index) as usize] as *mut FactoryClass);
    }
}
impl Default for DynamicVectorClass_FactoryClass_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_FactoryClass_ {
                Items: [<FactoryClass>::default(); 1024],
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
pub struct anon_21 {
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
pub union anon_20 {
    pub Occupy: anon_21,
    pub Composite: u8,
}
impl Default for anon_20 {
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
    pub Flag: anon_20,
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
    pub unsafe fn operator_index_5(this: *const Self, mut cell: i32) -> *const CellClass {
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
    pub fn get_IsContentScan(&self) -> u32 {
        (((self.Bits_IsBuildSlowdown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsContentScan(&mut self, value: u32) {
        self.Bits_IsBuildSlowdown = (self.Bits_IsBuildSlowdown & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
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
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub NukeDest: i16,
    pub JustBuilt: StructType,
    pub AircraftFactory: i32,
    pub InfantryFactory: i32,
    pub UnitFactory: i32,
    pub BuildingFactory: i32,
    pub SpecialFactory: i32,
    pub CapturedBuildings: *mut UnitTrackerClass,
    pub Class: *const HouseTypeClass,
    pub ActLike: HousesType,
    /// Packed bitfields: IsHuman bits 0..1, IsStarted bits 1..2, IsToDie bits 2..3, IsRecalcNeeded bits 3..4.
    pub Bits_IsHuman: u32,
    pub Tiberium: i32,
    pub Capacity: i32,
    pub Credits: i32,
    pub Power: i32,
    pub Drain: i32,
    pub BScan: u32,
    pub ActiveBScan: u32,
    pub CurBuildings: u32,
    pub AircraftFactories: i32,
    pub InfantryFactories: i32,
    pub UnitFactories: i32,
    pub BuildingFactories: i32,
    pub BuildStructure: StructType,
    pub BuildingTotals: *mut UnitTrackerClass,
    pub SaveLoadPadding: [u8; 32],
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
    pub fn get_IsStarted(&self) -> u32 {
        (((self.Bits_IsHuman >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStarted(&mut self, value: u32) {
        self.Bits_IsHuman = (self.Bits_IsHuman & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToDie(&self) -> u32 {
        (((self.Bits_IsHuman >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDie(&mut self, value: u32) {
        self.Bits_IsHuman = (self.Bits_IsHuman & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsRecalcNeeded(&self) -> u32 {
        (((self.Bits_IsHuman >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecalcNeeded(&mut self, value: u32) {
        self.Bits_IsHuman = (self.Bits_IsHuman & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

}

impl HouseClass {
    pub unsafe fn to_HousesType(this: *const Self) -> HousesType {
        return (if !((*this).Class).is_null() {
            (*(*this).Class).House
        } else {
            HousesType_HOUSE_NONE
        });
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PRIMARY_22_SyncCell<T>(T);
impl<T> std::ops::Deref for PRIMARY_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PRIMARY_22_SyncCell<T> {}
unsafe impl<T> Send for PRIMARY_22_SyncCell<T> {}

unsafe fn __static_init_PRIMARY_22() -> PRIMARY_22_SyncCell<i32> {
    PRIMARY_22_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PRIMARY_22: std::sync::OnceLock<PRIMARY_22_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PRIMARY_22_get() -> &'static i32 {
    &PRIMARY_22.get_or_init(|| unsafe { __static_init_PRIMARY_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PRIMARY_22_get_mut() -> &'static mut i32 {
    let cell = PRIMARY_22.get_or_init(|| unsafe { __static_init_PRIMARY_22() });
    &mut (*(cell as *const PRIMARY_22_SyncCell<i32> as *mut PRIMARY_22_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ARCHIVE_23_SyncCell<T>(T);
impl<T> std::ops::Deref for ARCHIVE_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ARCHIVE_23_SyncCell<T> {}
unsafe impl<T> Send for ARCHIVE_23_SyncCell<T> {}

unsafe fn __static_init_ARCHIVE_23() -> ARCHIVE_23_SyncCell<i32> {
    ARCHIVE_23_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static ARCHIVE_23: std::sync::OnceLock<ARCHIVE_23_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ARCHIVE_23_get() -> &'static i32 {
    &ARCHIVE_23.get_or_init(|| unsafe { __static_init_ARCHIVE_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ARCHIVE_23_get_mut() -> &'static mut i32 {
    let cell = ARCHIVE_23.get_or_init(|| unsafe { __static_init_ARCHIVE_23() });
    &mut (*(cell as *const ARCHIVE_23_SyncCell<i32> as *mut ARCHIVE_23_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SELL_24_SyncCell<T>(T);
impl<T> std::ops::Deref for SELL_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SELL_24_SyncCell<T> {}
unsafe impl<T> Send for SELL_24_SyncCell<T> {}

unsafe fn __static_init_SELL_24() -> SELL_24_SyncCell<i32> {
    SELL_24_SyncCell(unsafe {  2
    })
}

/// The static, initialised exactly once.
pub static SELL_24: std::sync::OnceLock<SELL_24_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SELL_24_get() -> &'static i32 {
    &SELL_24.get_or_init(|| unsafe { __static_init_SELL_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SELL_24_get_mut() -> &'static mut i32 {
    let cell = SELL_24.get_or_init(|| unsafe { __static_init_SELL_24() });
    &mut (*(cell as *const SELL_24_SyncCell<i32> as *mut SELL_24_SyncCell<i32>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EventClass {
    pub Type: i32,
    pub Param1: u16,
    pub Param2: u16,
    pub Param3: i32,
}
impl EventClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: i32, mut param1: u16) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Param1).write(param1);
        (&raw mut (*this).Param2).write(0_u16);
        (&raw mut (*this).Param3).write(0);
    }
    pub unsafe fn construct_2(this: *mut Self, mut type_: i32, mut param1: u16, mut param2: u16) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Param1).write(param1);
        (&raw mut (*this).Param2).write(param2);
        (&raw mut (*this).Param3).write(0);
    }
    pub unsafe fn construct_3(
        this: *mut Self,
        mut type_: i32,
        mut house: HousesType,
        mut coord: u32,
        mut param3: i32,
    ) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Param1).write((house as u16));
        (&raw mut (*this).Param2).write((coord as u16));
        (&raw mut (*this).Param3).write(param3);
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
pub struct MPlayerScoreType {
    pub Name: [c_char; 12],
    pub Wins: i32,
    pub Kills: [i32; 4],
    pub Color: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GameOptionsClass {
    pub IsDeathAnnounce: bool,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialClass {
    /// Packed bitfields: IsJurassic bits 0..1, IsCaptureTheFlag bits 1..2, IsVisceroids bits 2..3, IsEarlyWin bits 3..4, IsMCVDeploy bits 4..5, IsSmartDefense bits 5..6.
    pub Bits_IsJurassic: u32,
    pub IsScatter: bool,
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
    pub fn get_IsMCVDeploy(&self) -> u32 {
        (((self.Bits_IsJurassic >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMCVDeploy(&mut self, value: u32) {
        self.Bits_IsJurassic = (self.Bits_IsJurassic & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsSmartDefense(&self) -> u32 {
        (((self.Bits_IsJurassic >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSmartDefense(&mut self, value: u32) {
        self.Bits_IsJurassic = (self.Bits_IsJurassic & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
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
pub unsafe fn Coord_X_85(mut coord: u32) -> i32 {
    return ((((coord) >> (16)) & (65535_u32)) as i32);
}
pub unsafe fn Coord_Y_86(mut coord: u32) -> i32 {
    return ((((coord) >> (0)) & (65535_u32)) as i32);
}
pub unsafe fn Cell_X_87(mut cell: i16) -> i32 {
    return (((cell as u16) as i32) & (63));
}
pub unsafe fn Cell_Y_88(mut cell: i16) -> i32 {
    return ((((cell as u16) as i32) >> (6)) & (63));
}
pub unsafe fn XY_Cell_89(mut x: i32, mut y: i32) -> i16 {
    return (((((y) & (63)) << (6)) | ((x) & (63))) as i16);
}
pub unsafe fn XY_Coord_90(mut x: i32, mut y: i32) -> u32 {
    return (((((x) & (65535)) as u32) << (16)) | (((y) & (65535)) as u32));
}
pub unsafe fn Cell_Coord_91(mut cell: i16) -> u32 {
    return (unsafe {
        let _x: i32 = (unsafe { Cell_X_87(cell) });
        let _y: i32 = (unsafe { Cell_Y_88(cell) });
        XY_Coord_90(_x, _y)
    });
}
pub unsafe fn Coord_Cell_92(mut coord: u32) -> i16 {
    let mut value: u32 = coord;
    return (((((value) >> (8)) & (255_u32)) | (((value) >> (26)) & (63_u32))) as i16);
}
pub unsafe fn Coord_Move_93(mut coord: u32, mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        let _x: i32 = ((unsafe { Coord_X_85(coord) }) + (x));
        let _y: i32 = ((unsafe { Coord_Y_86(coord) }) + (y));
        XY_Coord_90(_x, _y)
    });
}
pub unsafe fn Cell_To_Lepton_94(mut cell: i16) -> i32 {
    return (cell as i32);
}
pub unsafe fn XYP_COORD_102(mut x: i32, mut y: i32) -> u32 {
    return ((((x) as u32) << (16)) | (((y) as u32) & (65535_u32)));
}
pub unsafe fn Random_Pick_105(mut low: SmudgeType, mut high: SmudgeType) -> SmudgeType {
    return (low);
}
pub unsafe fn Random_Pick_106(mut low: DirType, mut high: DirType) -> DirType {
    return (low);
}
pub unsafe fn Random_Pick_107(mut low: i32, mut high: i32) -> i32 {
    return (low);
}

impl UnitTypeClass {
    pub unsafe fn As_Reference(mut type_: UnitType) -> *const UnitTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypes_80))
            [(type_ as i32) as usize]);
    }
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut type_: InfantryType) -> *const InfantryTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_81))
            [(type_ as i32) as usize]);
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut type_: AircraftType) -> *const AircraftTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypes_82))
            [(type_ as i32) as usize]);
    }
}
impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: HousesType) -> *const HouseTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_78))
            [(house as i32) as usize]);
    }
}

impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_84))
            [(type_ as i32) as usize]);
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
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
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
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub SaveLoadPadding_TechnoClass: [u8; 16],
    pub LastMessage_BuildingClass: RadioMessageType,
    pub Radio_BuildingClass: *mut RadioClass,
    pub ClassOf_BuildingClass: *const TechnoTypeClass,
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
    pub FlashCountPerPlayer_BuildingClass: [u32; 10],
    pub Class: *const BuildingTypeClass,
    pub Factory: *mut FactoryClass,
    pub ActLike: HousesType,
    pub Bits: u32,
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
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits_IsTickedOff >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits_IsTickedOff = (self.Bits_IsTickedOff & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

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
    pub fn get_IsReadyToCommence(&self) -> u32 {
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsReadyToCommence(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRepairing(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairing(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsWrenchVisible(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsWrenchVisible(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsGoingToBlow(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsGoingToBlow(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSurvivorless(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSurvivorless(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsCharging(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCharging(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsCharged(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCharged(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsCaptured(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCaptured(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

}

impl BuildingClass {
pub unsafe fn to_StructType(this: *const Self) -> StructType {
        return (*(*this).Class).Type;
    }
pub unsafe fn construct_1(this: *mut Self, mut type_: StructType, mut house: HousesType) {
        (&raw mut (*this).Class).write((unsafe { BuildingTypeClass::As_Reference(type_) }));
        (&raw mut (*this).Factory).write(std::ptr::null_mut());
        (&raw mut (*this).ActLike).write((0 as c_char));
        (*this).set_IsReadyToCommence(0_u32);
        (*this).set_IsRepairing(0_u32);
        (*this).set_IsWrenchVisible(0_u32);
        (*this).set_IsGoingToBlow(0_u32);
        (*this).set_IsSurvivorless(0_u32);
        (*this).set_IsCharging(0_u32);
        (*this).set_IsCharged(0_u32);
        (*this).set_IsCaptured(0_u32);
        TCountDownTimerClass::construct(&raw mut (*this).CountDown, 0);
        (&raw mut (*this).BState).write((0 as c_char));
        (&raw mut (*this).QueueBState).write((0 as c_char));
        (&raw mut (*this).WhoLastHurtMe).write((0 as c_char));
        (&raw mut (*this).WhomToRepay).write(0_u16);
        (&raw mut (*this).LastStrength).write(0_i32);
        TCountDownTimerClass::construct(&raw mut (*this).PlacementDelay, 0);
        (&raw mut (*this).SaveLoadPadding_BuildingClass).write([0_u8; 32]);
        (unsafe {
            let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
            TCountDownTimerClass::construct(&raw mut _arg0, 0);
            (*this).PlacementDelay = _arg0;
        });
        (*this).LastStrength = 0;
        (*this).ActLike = (*(*this).House).ActLike;
        (*this).BState = BStateType_BSTATE_NONE;
        (unsafe { TCountDownTimerClass::Set(&raw mut (*this).CountDown, 0) });
        (*this).Factory = std::ptr::null_mut();
        (*this).WhomToRepay = (0_u16);
        (*this).set_IsCaptured( (false as u32));
        (*this).set_IsCharged( (false as u32));
        (*this).set_IsCharging( (false as u32));
        (*this).set_IsSurvivorless( (false as u32));
        (*this).set_IsGoingToBlow( (false as u32));
        (*this).set_IsReadyToCommence( (false as u32));
        (*this).set_IsRepairing( (false as u32));
        (*this).set_IsSecondShot( (!((*(*this).Class).get_IsTwoShooter() != 0) as u32));
        (*this).set_IsWrenchVisible( (false as u32));
        (*this).QueueBState = BStateType_BSTATE_NONE;
        (*this).Strength = ((*(*this).Class).MaxStrength as i16);
        (*this).WhoLastHurtMe = house;
        (*this).Ammo = (*(*this).Class).MaxAmmo;
        if (((type_ as i32) == (StructType_STRUCT_AIRSTRIP as i32))
            || ((type_ as i32) == (StructType_STRUCT_HAND as i32)))
            && ((house as i32) != (HousesType_HOUSE_BAD as i32))
        {
            (*this).ActLike = HousesType_HOUSE_BAD;
            (*this).set_IsCaptured( (true as u32));
        }
        if (((type_ as i32) == (StructType_STRUCT_WEAP as i32))
            || ((type_ as i32) == (StructType_STRUCT_BARRACKS as i32)))
            && ((house as i32) != (HousesType_HOUSE_GOOD as i32))
        {
            (*this).ActLike = HousesType_HOUSE_GOOD;
            (*this).set_IsCaptured( (true as u32));
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_40)) as i32)
            == (GameEnum_GAME_INTERNET as i32))
        {
            (unsafe {
                UnitTrackerClass::Increment_Unit_Total_4(
                    &raw mut (*(*(*this).House).BuildingTotals),
                    (type_ as i32),
                )
            });
        }
        (unsafe {
            let _techno: *mut TechnoClass = (this as *mut TechnoClass);
            HouseClass::Tracking_Add(&raw mut (*(*this).House), _techno)
        });
    }
pub unsafe fn Fetch_Anim_Control(this: *mut Self) -> *const BuildingTypeClass_AnimControlType {
        return (&(*(*this).Class).Anims[((*this).BState) as usize]
            as *const BuildingTypeClass_AnimControlType);
    }
pub unsafe fn INI_Name() -> *mut c_char {
        return (c"STRUCTURES".as_ptr()).cast_mut();
    }
pub unsafe fn Validate(this: *const Self) -> i32 {
        let mut num: i32 = 0_i32;
        num = (unsafe {
            DynamicVectorClass_BuildingClass_ptr_::ID(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_36)),
                (this as *const c_void),
            )
        });
        if ((num) < (0)) || ((num) >= (500)) {
            (unsafe { Validate_Error_177(c"BUILDING".as_ptr()) });
            return (0);
        } else {
            return (1);
        }
        panic!("ub: non-void function does not return a value")
    }
unsafe fn Receive_Message(
        &mut self,
        from: *mut RadioClass,
        message: RadioMessageType,
        param: *mut i32,
    ) -> RadioMessageType {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        'switch: {
            match { (message as i32) } {
                __v if __v == (RadioMessageType_RADIO_HELLO as i32) => {
                    if ((self.Mission as i32) == (MissionType_MISSION_HARVEST as i32)) {
                        return (RadioMessageType_RADIO_NEGATIVE);
                    }
                    break 'switch;
                }
                __v if __v == (RadioMessageType_RADIO_CAN_LOAD as i32) => {
                    (unsafe {
                        RadioClass::Receive_Message(
                            ((self as *mut BuildingClass) as *mut RadioClass),
                            from,
                            message,
                            param,
                        )
                    });
                    if ((self.BState as i32) == (BStateType_BSTATE_CONSTRUCTION as i32))
                        || (((!((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut ScenarioInit_30,
                        )) != 0))
                            && (((*self.Class).Type as i32)
                                != (StructType_STRUCT_REFINERY as i32)))
                            && (unsafe {
                                RadioClass::In_Radio_Contact(((self as *mut BuildingClass) as *mut RadioClass))
                            }))
                    {
                        return (RadioMessageType_RADIO_NEGATIVE);
                    }
                    'switch_2: {
                        match { ((*self.Class).Type as i32) } {
                            __v if __v == (StructType_STRUCT_AIRSTRIP as i32) => {
                                if (((unsafe { AbstractClass::What_Am_I(&raw const (*(from as *const AbstractClass))) })
                                    as i32)
                                    == (RTTIType_RTTI_AIRCRAFT as i32))
                                    && (unsafe {
                                        AircraftClass::operator_eq(
                                            &raw const (*(from as *const AircraftClass)),
                                            AircraftType_AIRCRAFT_CARGO,
                                        )
                                    })
                                {
                                    return (RadioMessageType_RADIO_ROGER);
                                }
                                break 'switch_2;
                            }
                            __v if __v == (StructType_STRUCT_HELIPAD as i32) => {
                                if (((unsafe { AbstractClass::What_Am_I(&raw const (*(from as *const AbstractClass))) })
                                    as i32)
                                    == (RTTIType_RTTI_AIRCRAFT as i32))
                                    && (!((*(*(from as *const AircraftClass)).Class).get_IsFixedWing()
                                        != 0))
                                {
                                    return (RadioMessageType_RADIO_ROGER);
                                }
                                break 'switch_2;
                            }
                            __v if __v == (StructType_STRUCT_REPAIR as i32) => {
                                if (((unsafe { AbstractClass::What_Am_I(&raw const (*(from as *const AbstractClass))) })
                                    as i32)
                                    == (RTTIType_RTTI_UNIT as i32))
                                    || (((unsafe { AbstractClass::What_Am_I(&raw const (*(from as *const AbstractClass))) })
                                        as i32)
                                        == (RTTIType_RTTI_AIRCRAFT as i32))
                                {
                                    return (RadioMessageType_RADIO_ROGER);
                                }
                                return (RadioMessageType_RADIO_NEGATIVE);
                            }
                            __v if __v == (StructType_STRUCT_REFINERY as i32) => {
                                if ((((unsafe { AbstractClass::What_Am_I(&raw const (*(from as *const AbstractClass))) })
                                    as i32)
                                    == (RTTIType_RTTI_UNIT as i32))
                                    && (unsafe {
                                        UnitClass::operator_eq(
                                            &raw const (*(from as *mut UnitClass)),
                                            UnitType_UNIT_HARVESTER,
                                        )
                                    }))
                                    && (((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_30,
                                    )) != 0)
                                        || (!(unsafe {
                                            RadioClass::Is_Something_Attached(
                                                ((self as *mut BuildingClass) as *mut RadioClass),
                                            )
                                        })))
                                {
                                    return (if ((unsafe {
                                        RadioClass::Contact_With_Whom(((self as *mut BuildingClass) as *mut RadioClass))
                                    }) != ((from as *mut TechnoClass)))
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
                    return (RadioMessageType_RADIO_NEGATIVE);
                }
                __v if __v == (RadioMessageType_RADIO_IM_IN as i32) => {
                    if ((self.Mission as i32) == (MissionType_MISSION_DECONSTRUCTION as i32)) {
                        return (RadioMessageType_RADIO_NEGATIVE);
                    }
                    'switch_3: {
                        match { ((*self.Class).Type as i32) } {
                            __v if __v == (StructType_STRUCT_REPAIR as i32) => {
                                self.set_IsReadyToCommence( (true as u32));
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
                            __v if __v == (StructType_STRUCT_HELIPAD as i32) => {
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
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30))
                                    .postfix_inc();
                                (unsafe {
                                    BuildingClass::Begin_Mode(
                                        (self as *mut BuildingClass),
                                        BStateType_BSTATE_ACTIVE,
                                    )
                                });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30))
                                    .postfix_dec();
                                (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        ((self as *mut BuildingClass) as *mut MissionClass),
                                        MissionType_MISSION_HARVEST,
                                    )
                                });
                                return (RadioMessageType_RADIO_ATTACH);
                            }
                            _ => {}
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
                    if ((((unsafe {
                        BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                    }) as i32)
                        == (StructType_STRUCT_REFINERY as i32))
                        && ((self.BState as i32) != (BStateType_BSTATE_FULL as i32)))
                        && ((self.Mission as i32) != (MissionType_MISSION_HARVEST as i32))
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
                            RadioClass::Contact_With_Whom(((self as *mut BuildingClass) as *mut RadioClass))
                        }) != ((from as *mut TechnoClass)))
                        {
                            if ((unsafe {
                                TechnoClass::Transmit_Message_21(
                                    ((self as *mut BuildingClass) as *mut TechnoClass),
                                    RadioMessageType_RADIO_ON_DEPOT,
                                )
                            }) == (RadioMessageType_RADIO_ROGER as i32))
                            {
                                if ((unsafe {
                                    TechnoClass::Transmit_Message_21(
                                        ((self as *mut BuildingClass) as *mut TechnoClass),
                                        RadioMessageType_RADIO_NEED_REPAIR,
                                    )
                                }) == (RadioMessageType_RADIO_NEGATIVE as i32))
                                {
                                    (unsafe {
                                        TechnoClass::Transmit_Message_21(
                                            ((self as *mut BuildingClass) as *mut TechnoClass),
                                            RadioMessageType_RADIO_RUN_AWAY,
                                        )
                                    });
                                    (unsafe {
                                        TechnoClass::Transmit_Message_21(
                                            ((self as *mut BuildingClass) as *mut TechnoClass),
                                            RadioMessageType_RADIO_OVER_OUT,
                                        )
                                    });
                                    return (RadioMessageType_RADIO_ROGER);
                                }
                            }
                        }
                    }
                    if !(unsafe { RadioClass::In_Radio_Contact(((self as *mut BuildingClass) as *mut RadioClass)) }) {
                        (unsafe {
                            TechnoClass::Transmit_Message_20(
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                RadioMessageType_RADIO_HELLO,
                                from,
                            )
                        });
                    }
                    if ((unsafe {
                        TechnoClass::Transmit_Message_21(
                            ((self as *mut BuildingClass) as *mut TechnoClass),
                            RadioMessageType_RADIO_NEED_TO_MOVE,
                        )
                    }) == (RadioMessageType_RADIO_ROGER as i32))
                    {
                        if (((unsafe {
                            BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                        }) as i32)
                            == (StructType_STRUCT_HELIPAD as i32))
                        {
                            (*param) = ((unsafe { self.As_Target() }) as i32);
                        } else {
                            if (((unsafe {
                                BuildingClass::to_StructType(
                                    &raw const (*(self as *mut BuildingClass)),
                                )
                            }) as i32)
                                == (StructType_STRUCT_REPAIR as i32))
                            {
                                (unsafe {
                                    TechnoClass::Transmit_Message_21(
                                        ((self as *mut BuildingClass) as *mut TechnoClass),
                                        RadioMessageType_RADIO_TETHER,
                                    )
                                });
                                (*param) = ((unsafe {
                                    As_Target_125(
                                        (unsafe {
                                            Coord_Cell_92((unsafe { self.Center_Coord() }))
                                        }),
                                    )
                                }) as i32);
                            } else {
                                (*param) = ((unsafe {
                                    As_Target_125(
                                        (unsafe {
                                            Coord_Cell_92(
                                                ((unsafe {
                                                    Adjacent_Cell_122(
                                                        (unsafe { self.Center_Coord() }),
                                                        DirType_DIR_SW,
                                                    )
                                                })
                                                    as u32),
                                            )
                                        }),
                                    )
                                }) as i32);
                            }
                        }
                        if ((unsafe {
                            TechnoClass::Transmit_Message_22(
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                RadioMessageType_RADIO_MOVE_HERE,
                                (*param),
                            )
                        }) == (RadioMessageType_RADIO_YEA_NOW_WHAT as i32))
                        {
                            (unsafe {
                                TechnoClass::Transmit_Message_21(
                                    ((self as *mut BuildingClass) as *mut TechnoClass),
                                    RadioMessageType_RADIO_TETHER,
                                )
                            });
                            if (((unsafe {
                                BuildingClass::to_StructType(
                                    &raw const (*(self as *mut BuildingClass)),
                                )
                            }) as i32)
                                == (StructType_STRUCT_REFINERY as i32))
                                && ((unsafe {
                                    TechnoClass::Transmit_Message_20(
                                        ((self as *mut BuildingClass) as *mut TechnoClass),
                                        RadioMessageType_RADIO_BACKUP_NOW,
                                        from,
                                    )
                                }) != (RadioMessageType_RADIO_ROGER as i32))
                            {
                                (unsafe {
                                    RadioClass::Scatter_9(
                                        &raw mut (*(from as *mut RadioClass)),
                                        (0_u32),
                                        true,
                                    )
                                });
                            }
                        }
                    }
                    return (RadioMessageType_RADIO_ROGER);
                }
                __v if __v == (RadioMessageType_RADIO_ARE_REFINERY as i32) => {
                    if ((((unsafe {
                        RadioClass::Is_Something_Attached(((self as *mut BuildingClass) as *mut RadioClass))
                    }) || (unsafe {
                        RadioClass::In_Radio_Contact(((self as *mut BuildingClass) as *mut RadioClass))
                    })) || (self.get_IsInLimbo() != 0))
                        || (((*(*self.House).Class).House as i32)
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
                                (from).cast_const(),
                            )
                        }) < (384))
                        {
                            return (RadioMessageType_RADIO_ROGER);
                        }
                    }
                    if (((unsafe {
                        BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                    }) as i32)
                        == (StructType_STRUCT_REFINERY as i32))
                    {
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_IDLE,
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
                _ => {}
            }
        };
        return (unsafe {
            RadioClass::Receive_Message(((self as *mut BuildingClass) as *mut RadioClass), from, message, param)
        });
    }
unsafe fn Debug_Dump(&self, mono: *mut MonoClass) {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 0, 0) });
        (unsafe {
            MonoClass :: Print ( &raw mut ( * mono ) , c"\xdaName:\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc2Mission:\xc4\xc4\xc4\xc2TarCom:\xc2\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc2Radio:\xc2Coord:\xc4\xc4\xc2\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc2St:\xc4\xbf\n\xb3                   \xb3           \xb3       \xb3       \xb3      \xb3        \xb3        \xb3    \xb3\n\xc3\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc2N\xc2Y\xc2Health:\xc4\xc2\xc4\xc4\xc4\xc1\xc4\xc2Turret:\xc2\xc4\xc4\xc4\xc4\xc4\xc1\xc2\xc4Building:\xc4\xc4\xc2Cargo:\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xb4\n\xb3Active........\xb3 \xb3 \xb3        \xb3     \xb3       \xb3      \xb3            \xb3               \xb3\n\xb3Limbo.........\xb3 \xb3 \xc3\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xb4\n\xb3Owned.........\xb3 \xb3 \xb3Last Message:                                             \xb3\n\xb3Discovered....\xb3 \xb3 \xc3Timer:\xc2Arm:\xc2\xc4\xc4\xc4\xc4\xc4\xc4\xc2Tiberium:\xc2Flash:\xc2Stage:\xc2\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xd9\n\xb3Selected......\xb3 \xb3 \xb3      \xb3    \xb3      \xb3         \xb3      \xb3      \xb3                \n\xb3Teathered.....\xb3 \xb3 \xc3\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xd9                \n\xb3Locked on Map.\xb3 \xb3 \xb3                                                           \n\xb3Is A Loaner...\xb3 \xb3 \xb3                                                           \n\xb3              \xb3 \xb3 \xb3                                                           \n\xb3              \xb3 \xb3 \xb3                                                           \n\xb3              \xb3 \xb3 \xb3                                                           \n\xb3Repairing.....\xb3 \xb3 \xb3                                                           \n\xb3              \xb3 \xb3 \xb3                                                           \n\xb3              \xb3 \xb3 \xb3                                                           \n\xb3Recoiling.....\xb3 \xb3 \xb3                                                           \n\xb3To Display....\xb3 \xb3 \xb3                                                           \n\xc0\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc1\xc4\xd9                                                           \n" .as_ptr() , Box::new ( [ ] ) )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 1, 1) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%s:%s".as_ptr(),
                Box::new([
                    CrtArg::Str(((*(*self.House).Class).IniName).cast_const()),
                    CrtArg::Str(((*self.Class).IniName.as_ptr()).cast_const()),
                ]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 35, 3) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%02X:%02X".as_ptr(),
                Box::new([
                    ((unsafe { FacingClass::Current(&raw const self.PrimaryFacing) }) as i32)
                        .into(),
                    ((unsafe { FacingClass::Desired(&raw const self.PrimaryFacing) }) as i32)
                        .into(),
                ]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 50, 3) });
        if !(self.Factory).is_null() {
            (unsafe {
                MonoClass::Printf(
                    &raw mut (*mono),
                    (*(unsafe {
                        TechnoClass::Class_Of(
                            &raw const (*(unsafe {
                                FactoryClass::Get_Object(&raw const (*(self.Factory).cast_const()))
                            })
                            .cast_const()),
                        )
                    }))
                    .IniName
                    .as_ptr(),
                    Box::new([]),
                )
            });
            (unsafe { MonoClass::Printf(&raw mut (*mono), c" ".as_ptr(), Box::new([])) });
            (unsafe {
                MonoClass::Printf(
                    &raw mut (*mono),
                    c"%d%%".as_ptr(),
                    Box::new([
                        (unsafe { FactoryClass::Completion(&raw mut (*self.Factory)) }).into(),
                    ]),
                )
            });
        } else {
            (unsafe { MonoClass::Printf(&raw mut (*mono), c"(empty)".as_ptr(), Box::new([])) });
        }
        (unsafe {
            MonoClass::Text_Print(
                &raw mut (*mono),
                c"X".as_ptr(),
                ((16) + (if (self.get_IsRepairing() != 0) { 2 } else { 0 })),
                14,
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 34, 1) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%04X".as_ptr(),
                Box::new([(self.TarCom as i32).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 28, 7) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%2d".as_ptr(),
                Box::new([(self.Arm as i32).into()]),
            )
        });
        (unsafe { TechnoClass::Debug_Dump(((self as *const BuildingClass) as *const TechnoClass).cast_const(), mono) });
    }
unsafe fn Draw_It(&mut self, x: i32, y: i32, window: WindowNumberType) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        let mut shapefile: *const c_void = std::ptr::null();
        let mut shapenum: i32 = 0_i32;
        shapenum = (unsafe { TechnoClass::Fetch_Stage(((self as *mut BuildingClass) as *mut TechnoClass)) });
        if ((self.BState as i32) == (BStateType_BSTATE_CONSTRUCTION as i32)) {
            shapefile = (unsafe { BuildingTypeClass::Get_Buildup_Data(&raw const (*self.Class)) });
            if ((self.Mission as i32) == (MissionType_MISSION_DECONSTRUCTION as i32)) {
                shapenum = (((((*self.Class).Anims[(self.BState) as usize].Start)
                    + ((*self.Class).Anims[(self.BState) as usize].Count))
                    - (1))
                    - (shapenum));
            }
        } else {
            shapefile = (unsafe { BuildingTypeClass::Get_Image_Data(&raw const (*self.Class)) });
            if (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_OBELISK as i32))
            {
                if (self.get_IsCharged() != 0) {
                    shapenum = 3;
                } else {
                    if (self.get_IsCharging() != 0) {
                        shapenum =
                            (unsafe { TechnoClass::Fetch_Stage(((self as *mut BuildingClass) as *mut TechnoClass)) });
                    } else {
                        shapenum = 0;
                    }
                }
            }
            if ((*self.Class).get_IsTurretEquipped() != 0) {
                shapenum = (*std::cell::LazyCell::force_mut(&mut *&raw mut BodyShape_18))[(unsafe {
                    Facing_To_32_127(
                        (unsafe { FacingClass::Current(&raw const self.PrimaryFacing) }),
                    )
                })
                    as usize];
                if (((unsafe {
                    BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                }) as i32)
                    == (StructType_STRUCT_SAM as i32))
                {
                    if (((((self.Status as i32) == (SAMState_SAM_READY as i32))
                        || ((self.Status as i32) == (SAMState_SAM_FIRING as i32)))
                        || ((self.Status as i32) == (SAMState_SAM_READY2 as i32)))
                        || ((self.Status as i32) == (SAMState_SAM_FIRING2 as i32)))
                        || ((self.Status as i32) == (SAMState_SAM_LOCKING as i32))
                    {
                        shapenum += 16;
                    } else {
                        shapenum =
                            (unsafe { TechnoClass::Fetch_Stage(((self as *mut BuildingClass) as *mut TechnoClass)) });
                    }
                } else {
                    if (self.get_IsInRecoilState() != 0) {
                        shapenum += 32;
                    }
                }
                if ((unsafe { TechnoClass::Health_Ratio(((self as *mut BuildingClass) as *mut TechnoClass)) })
                    < (128_u32))
                {
                    shapenum += 64;
                }
            } else {
                if ((self.Strength as i32) <= (1)) {
                    shapenum = (((unsafe { Get_Build_Frame_Count_128(shapefile) }) as i32) - (1));
                } else {
                    if (((unsafe {
                        BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                    }) as i32)
                        == (StructType_STRUCT_WEAP as i32))
                    {
                        shapenum = 0;
                        if ((unsafe { TechnoClass::Health_Ratio(((self as *mut BuildingClass) as *mut TechnoClass)) })
                            < (128_u32))
                        {
                            shapenum = 1;
                        }
                    } else {
                        if (((unsafe {
                            BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                        }) as i32)
                            == (StructType_STRUCT_STORAGE as i32))
                        {
                            let mut level: i32 = 0;
                            if ((*self.House).Capacity != 0) {
                                level =
                                    ((((*self.House).Tiberium) * (5)) / ((*self.House).Capacity));
                            }
                            shapenum += (unsafe { Bound_129(level, 0, 4) });
                            if ((unsafe {
                                TechnoClass::Health_Ratio(((self as *mut BuildingClass) as *mut TechnoClass))
                            }) < (128_u32))
                            {
                                shapenum += 5;
                            }
                        } else {
                            if ((unsafe {
                                TechnoClass::Health_Ratio(((self as *mut BuildingClass) as *mut TechnoClass))
                            }) < (128_u32))
                            {
                                if !((*self.Class).get_IsSimpleDamage() != 0) {
                                    let last1: i32 = (((*self.Class).Anims
                                        [(BStateType_BSTATE_IDLE) as usize]
                                        .Start)
                                        + ((*self.Class).Anims[(BStateType_BSTATE_IDLE) as usize]
                                            .Count));
                                    let mut last2: i32 = (((*self.Class).Anims
                                        [(BStateType_BSTATE_ACTIVE) as usize]
                                        .Start)
                                        + ((*self.Class).Anims
                                            [(BStateType_BSTATE_ACTIVE) as usize]
                                            .Count));
                                    let mut largest: i32 = (if ((last1) > (last2)) {
                                        (last1)
                                    } else {
                                        (last2)
                                    });
                                    last2 = (((*self.Class).Anims
                                        [(BStateType_BSTATE_AUX1) as usize]
                                        .Start)
                                        + ((*self.Class).Anims[(BStateType_BSTATE_AUX1) as usize]
                                            .Count));
                                    largest = (if ((largest) > (last2)) {
                                        (largest)
                                    } else {
                                        (last2)
                                    });
                                    last2 = (((*self.Class).Anims
                                        [(BStateType_BSTATE_AUX2) as usize]
                                        .Start)
                                        + ((*self.Class).Anims[(BStateType_BSTATE_AUX2) as usize]
                                            .Count));
                                    largest = (if ((largest) > (last2)) {
                                        (largest)
                                    } else {
                                        (last2)
                                    });
                                    shapenum += largest;
                                } else {
                                    shapenum = (((unsafe { Get_Build_Frame_Count_128(shapefile) })
                                        as i32)
                                        - (2));
                                }
                            }
                        }
                    }
                }
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_95)) =
            ((*self.Class).get_IsTheater() != 0);
        (unsafe {
            TechnoClass::Techno_Draw_Object(
                ((self as *mut BuildingClass) as *mut TechnoClass),
                shapefile,
                shapenum,
                x,
                y,
                window,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_95)) = false;
        if ((self.BState as i32) != (BStateType_BSTATE_CONSTRUCTION as i32)) {
            if (((((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_WEAP as i32))
                && (self.get_IsTethered() != 0))
                && (unsafe { RadioClass::In_Radio_Contact(((self as *mut BuildingClass) as *mut RadioClass)) }))
                && (!((*(unsafe { RadioClass::Contact_With_Whom(((self as *mut BuildingClass) as *mut RadioClass)) })).get_IsInLimbo()
                    != 0))
            {
                let contact: *mut TechnoClass =
                    (unsafe { RadioClass::Contact_With_Whom(((self as *mut BuildingClass) as *mut RadioClass)) });
                assert!(((*contact).get_IsActive() != 0));
                let xxx: i32 = ((x)
                    + ((unsafe {
                        Lepton_To_Pixel_130(
                            (unsafe {
                                Coord_X_85(
                                    (unsafe {
                                        TechnoClass::Render_Coord(
                                            &raw const (*(contact).cast_const()),
                                        )
                                    }),
                                )
                            }),
                        )
                    }) - (unsafe {
                        Lepton_To_Pixel_130(
                            (unsafe {
                                Coord_X_85(
                                    (unsafe {
                                        TechnoClass::Render_Coord(((self as *mut BuildingClass) as *mut TechnoClass))
                                    }),
                                )
                            }),
                        )
                    })));
                let yyy: i32 = ((y)
                    + ((unsafe {
                        Lepton_To_Pixel_130(
                            (unsafe {
                                Coord_Y_86(
                                    (unsafe {
                                        TechnoClass::Render_Coord(
                                            &raw const (*(contact).cast_const()),
                                        )
                                    }),
                                )
                            }),
                        )
                    }) - (unsafe {
                        Lepton_To_Pixel_130(
                            (unsafe {
                                Coord_Y_86(
                                    (unsafe {
                                        TechnoClass::Render_Coord(((self as *mut BuildingClass) as *mut TechnoClass))
                                    }),
                                )
                            }),
                        )
                    })));
                (unsafe { TechnoClass::Draw_It(&raw mut (*(contact as *mut TechnoClass)), xxx, yyy, window) });
                (*contact).set_IsToDisplay( (false as u32));
            }
            if (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_WEAP as i32))
                && ((self.Strength as i32) > (1))
            {
                shapenum = (unsafe { TechnoClass::Door_Stage(((self as *mut BuildingClass) as *mut TechnoClass)) });
                if ((unsafe { TechnoClass::Health_Ratio(((self as *mut BuildingClass) as *mut TechnoClass)) })
                    < (128_u32))
                {
                    shapenum += 10;
                }
                (unsafe {
                    TechnoClass::Techno_Draw_Object_Virtual(
                        ((self as *mut BuildingClass) as *mut TechnoClass),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut WarFactoryOverlay_103)),
                        shapenum,
                        x,
                        y,
                        window,
                        c"WEAP2".as_ptr(),
                    )
                });
            }
            if (self.get_IsRepairing() != 0) && (self.get_IsWrenchVisible() != 0) {
                (unsafe {
                    CC_Draw_Shape_131(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SelectShapes_19)),
                        0,
                        x,
                        y,
                        window,
                        ((1) | (2)),
                        std::ptr::null(),
                        std::ptr::null(),
                    )
                });
            }
        }
        (unsafe { TechnoClass::Draw_It(((self as *mut BuildingClass) as *mut TechnoClass), x, y, window) });
    }
unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (unsafe { TechnoClass::Mark(((self as *mut BuildingClass) as *mut TechnoClass), mark) }) {
            let mut offset: *const i16 =
                (unsafe { TechnoClass::Overlap_List(((self as *mut BuildingClass) as *mut TechnoClass)) });
            let occupy: *const i16 =
                (unsafe { TechnoClass::Occupy_List_77(((self as *mut BuildingClass) as *mut TechnoClass)) });
            let mut cell: i16 = (unsafe { Coord_Cell_92(self.Coord) });
            let mut bib: SmudgeType = (0 as c_char);
            'switch: {
                match { (mark as i32) } {
                    __v if __v == (MarkType_MARK_UP as i32) => {
                        (unsafe {
                            MapClass::Pick_Up(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                                cell,
                                ((self as *mut BuildingClass) as *mut ObjectClass),
                            )
                        });
                        if (unsafe {
                            BuildingTypeClass::Bib_And_Offset(
                                &raw const (*self.Class),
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
                            if !(smudge).is_null() {
                                (unsafe { SmudgeClass::Disown(&raw mut (*smudge), cell) });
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
                        if ((*self.Class).get_IsWall() != 0) {
                            'switch_4: {
                                match { ((*self.Class).Type as i32) } {
                                    __v if __v == (StructType_STRUCT_BRICK_WALL as i32) => {
                                        {
                                            let mut __p: *mut OverlayClass =
                                                Box::leak(Box::new(std::mem::zeroed()));
                                            OverlayClass::construct_1(
                                                __p,
                                                OverlayType_OVERLAY_BRICK_WALL,
                                                cell,
                                                (*(*self.House).Class).House,
                                            );
                                            __p
                                        };
                                        break 'switch_4;
                                    }
                                    __v if __v == (StructType_STRUCT_BARBWIRE_WALL as i32) => {
                                        {
                                            let mut __p: *mut OverlayClass =
                                                Box::leak(Box::new(std::mem::zeroed()));
                                            OverlayClass::construct_1(
                                                __p,
                                                OverlayType_OVERLAY_BARBWIRE_WALL,
                                                cell,
                                                (*(*self.House).Class).House,
                                            );
                                            __p
                                        };
                                        break 'switch_4;
                                    }
                                    __v if __v == (StructType_STRUCT_SANDBAG_WALL as i32) => {
                                        {
                                            let mut __p: *mut OverlayClass =
                                                Box::leak(Box::new(std::mem::zeroed()));
                                            OverlayClass::construct_1(
                                                __p,
                                                OverlayType_OVERLAY_SANDBAG_WALL,
                                                cell,
                                                (*(*self.House).Class).House,
                                            );
                                            __p
                                        };
                                        break 'switch_4;
                                    }
                                    __v if __v == (StructType_STRUCT_WOOD_WALL as i32) => {
                                        {
                                            let mut __p: *mut OverlayClass =
                                                Box::leak(Box::new(std::mem::zeroed()));
                                            OverlayClass::construct_1(
                                                __p,
                                                OverlayType_OVERLAY_WOOD_WALL,
                                                cell,
                                                (*(*self.House).Class).House,
                                            );
                                            __p
                                        };
                                        break 'switch_4;
                                    }
                                    __v if __v == (StructType_STRUCT_CYCLONE_WALL as i32) => {
                                        {
                                            let mut __p: *mut OverlayClass =
                                                Box::leak(Box::new(std::mem::zeroed()));
                                            OverlayClass::construct_1(
                                                __p,
                                                OverlayType_OVERLAY_CYCLONE_WALL,
                                                cell,
                                                (*(*self.House).Class).House,
                                            );
                                            __p
                                        };
                                        break 'switch_4;
                                    }
                                    _ => {}
                                }
                            };
                            (unsafe {
                                TechnoClass::Transmit_Message_21(
                                    ((self as *mut BuildingClass) as *mut TechnoClass),
                                    RadioMessageType_RADIO_OVER_OUT,
                                )
                            });
                            (unsafe { AbstractClass::Delete_This(((self as *mut BuildingClass) as *mut AbstractClass)) });
                        } else {
                            if (((unsafe { self.Can_Enter_Cell(cell, FacingType_FACING_NONE) })
                                as i32)
                                == (MoveType_MOVE_OK as i32))
                            {
                                let mut newcell: i16 = cell;
                                if (unsafe {
                                    BuildingTypeClass::Bib_And_Offset(
                                        &raw const (*self.Class),
                                        &mut bib,
                                        &mut newcell,
                                    )
                                }) {
                                    {
                                        let mut __p: *mut SmudgeClass =
                                            Box::leak(Box::new(std::mem::zeroed()));
                                        SmudgeClass::construct_2(
                                            __p,
                                            bib,
                                            (unsafe { Cell_Coord_91(newcell) }),
                                            (*(*self.House).Class).House,
                                        );
                                        __p
                                    };
                                }
                                (unsafe {
                                    MapClass::Place_Down(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_26,
                                        )),
                                        cell,
                                        ((self as *mut BuildingClass) as *mut ObjectClass),
                                    )
                                });
                            } else {
                                return (false);
                            }
                        }
                        break 'switch;
                    }
                    _ => {
                        (unsafe {
                            MapClass::Refresh_Cells(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                                cell,
                                offset,
                            )
                        });
                        (unsafe {
                            MapClass::Refresh_Cells(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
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
unsafe fn Fire_At(&mut self, mut target: u16, which: i32) -> *mut BulletClass {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        let mut bullet: *mut BulletClass = std::ptr::null_mut();
        let weapon: *const WeaponTypeClass = (if ((which) == (0)) {
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_104))
                [((*self.Class).Primary) as usize] as *mut WeaponTypeClass)
        } else {
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_104))
                [((*self.Class).Secondary) as usize] as *mut WeaponTypeClass)
        })
        .cast_const();
        bullet = (unsafe { TechnoClass::Fire_At(((self as *mut BuildingClass) as *mut TechnoClass), target, which) });
        if !(bullet).is_null() {
            if (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_SAM as i32))
            {
                let mut anim: *mut AnimClass = {
                    let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                    AnimClass::construct_1(
                        __p,
                        (((AnimType_ANIM_SAM_N as i32)
                            + (unsafe {
                                Dir_Facing_176(
                                    (unsafe {
                                        FacingClass::Current(&raw const self.PrimaryFacing)
                                    }),
                                )
                            })) as AnimType),
                        (unsafe { self.Center_Coord() }),
                        0,
                        0,
                    );
                    __p
                };
                if !(anim).is_null() {
                    (unsafe {
                        AnimClass::Attach_To_5(&raw mut (*anim), ((self as *mut BuildingClass) as *mut ObjectClass))
                    });
                }
                (unsafe { Sound_Effect_137(((*weapon).Sound as i32), self.Coord) });
            } else {
                (unsafe { Sound_Effect_137(((*weapon).Sound as i32), self.Coord) });
                let mut anim: *mut AnimClass = std::ptr::null_mut();
                if (((*weapon).Fires as i32) == (BulletType_BULLET_BULLET as i32)) {
                    anim = {
                        let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                        AnimClass::construct_1(
                            __p,
                            (((AnimType_ANIM_GUN_N as i32)
                                + (unsafe {
                                    Dir_Facing_176(
                                        (unsafe {
                                            FacingClass::Current(&raw const self.PrimaryFacing)
                                        }),
                                    )
                                })) as AnimType),
                            (unsafe { self.Fire_Coord(which) }),
                            0,
                            0,
                        );
                        __p
                    };
                } else {
                    'switch: {
                        match { ((*weapon).Fires as i32) } {
                            __v if __v == (BulletType_BULLET_SPREADFIRE as i32) => {
                                break 'switch;
                            }
                            __v if __v == (BulletType_BULLET_LASER as i32) => {
                                self.set_IsCharging( (false as u32));
                                self.set_IsCharged( (false as u32));
                                (unsafe {
                                    TechnoClass::Set_Stage(((self as *mut BuildingClass) as *mut TechnoClass), 0)
                                });
                                (unsafe { TechnoClass::Set_Rate(((self as *mut BuildingClass) as *mut TechnoClass), 0) });
                                break 'switch;
                            }
                            _ => {
                                anim = {
                                    let mut __p: *mut AnimClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    AnimClass::construct_1(
                                        __p,
                                        AnimType_ANIM_MUZZLE_FLASH,
                                        (unsafe { self.Fire_Coord(which) }),
                                        0,
                                        0,
                                    );
                                    __p
                                };
                                break 'switch;
                            }
                        }
                    };
                }
                if !((anim).is_null()) {
                    (unsafe {
                        AnimClass::Attach_To_5(&raw mut (*anim), ((self as *mut BuildingClass) as *mut ObjectClass))
                    });
                }
                (unsafe { self.Mark(MarkType_MARK_CHANGE) });
            }
        }
        return (bullet);
    }
unsafe fn AI(&mut self) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        let stagechange: bool =
            (unsafe { TechnoClass::Graphic_Logic_23(((self as *mut BuildingClass) as *mut TechnoClass)) });
        let mut toloop: bool = false;
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_SAM as i32))
            && (stagechange)
        {
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
        }
        if (((!((*self.Class).get_IsTurretEquipped() != 0))
            && (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
            }) as i32)
                != (StructType_STRUCT_OBELISK as i32)))
            || ((self.Mission as i32) == (MissionType_MISSION_CONSTRUCTION as i32)))
            || ((self.Mission as i32) == (MissionType_MISSION_DECONSTRUCTION as i32))
        {
            if stagechange {
                let ctrl: *const BuildingTypeClass_AnimControlType =
                    (unsafe { BuildingClass::Fetch_Anim_Control((self as *mut BuildingClass)) });
                if ((unsafe { TechnoClass::Fetch_Stage(((self as *mut BuildingClass) as *mut TechnoClass)) })
                    == ((((*ctrl).Start) + ((*ctrl).Count)) - (1)))
                    || (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_65)).get_IsMCVDeploy()
                        != 0)
                        && (((unsafe {
                            BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                        }) as i32)
                            == (StructType_STRUCT_CONST as i32)))
                        && ((self.Mission as i32) == (MissionType_MISSION_DECONSTRUCTION as i32)))
                        && ((unsafe { TechnoClass::Fetch_Stage(((self as *mut BuildingClass) as *mut TechnoClass)) })
                            == ((42) - (19))))
                {
                    self.set_IsReadyToCommence( (true as u32));
                }
                if ((unsafe { TechnoClass::Fetch_Stage(((self as *mut BuildingClass) as *mut TechnoClass)) })
                    >= (((*ctrl).Start) + ((*ctrl).Count)))
                {
                    toloop = true;
                }
                (unsafe { self.Mark(MarkType_MARK_CHANGE) });
            } else {
                if ((self.BState as i32) == (BStateType_BSTATE_NONE as i32))
                    || ((unsafe { TechnoClass::Fetch_Rate(((self as *mut BuildingClass) as *mut TechnoClass)) }) == (0))
                {
                    self.set_IsReadyToCommence( (true as u32));
                }
            }
        }
        if (unsafe { TechnoClass::Time_To_Redraw(((self as *mut BuildingClass) as *mut TechnoClass)) }) {
            (unsafe { TechnoClass::Clear_Redraw_Flag(((self as *mut BuildingClass) as *mut TechnoClass)) });
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
        }
        if toloop {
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
                                    &mut *&raw mut Options_64,
                                )),
                                (*ctrl).Rate,
                            )
                        }),
                    )
                });
            } else {
                (unsafe { TechnoClass::Set_Rate(((self as *mut BuildingClass) as *mut TechnoClass), (*ctrl).Rate) });
            }
            (unsafe { TechnoClass::Set_Stage(((self as *mut BuildingClass) as *mut TechnoClass), (*ctrl).Start) });
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
        }
        if (self.get_IsReadyToCommence() != 0)
            && ((self.BState as i32) != (BStateType_BSTATE_CONSTRUCTION as i32))
        {
            if (unsafe { MissionClass::Commence(((self as *mut BuildingClass) as *mut MissionClass)) }) {
                self.set_IsReadyToCommence( (false as u32));
            }
        }
        (unsafe { TechnoClass::AI(((self as *mut BuildingClass) as *mut TechnoClass)) });
        if (self.get_IsReadyToCommence() != 0) {
            if (unsafe { MissionClass::Commence(((self as *mut BuildingClass) as *mut MissionClass)) }) {
                self.set_IsReadyToCommence( (false as u32));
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
                                        &mut *&raw mut Options_64,
                                    )),
                                    (*ctrl).Rate,
                                )
                            }),
                        )
                    });
                } else {
                    (unsafe { TechnoClass::Set_Rate(((self as *mut BuildingClass) as *mut TechnoClass), (*ctrl).Rate) });
                }
                (unsafe { TechnoClass::Set_Stage(((self as *mut BuildingClass) as *mut TechnoClass), (*ctrl).Start) });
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
        if !(self.Strength != 0) {
            if ((unsafe { TCountDownTimerClass::Expired(&raw const self.CountDown) }) != 0) {
                (unsafe { self.Limbo() });
                (unsafe {
                    let _source: u16 = self.WhomToRepay;
                    BuildingClass::Drop_Debris((self as *mut BuildingClass), _source)
                });
                (unsafe { AbstractClass::Delete_This(((self as *mut BuildingClass) as *mut AbstractClass)) });
            };
            return;
        }
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_OBELISK as i32))
            && ((self.BState as i32) != (BStateType_BSTATE_CONSTRUCTION as i32))
        {
            if (unsafe { Target_Legal_114(self.TarCom) })
                && ((unsafe {
                    HouseClass::Power_Fraction(&raw const (*(self.House).cast_const()))
                }) >= (256))
            {
                if !(self.get_IsCharged() != 0) {
                    if (self.get_IsCharging() != 0) {
                        if stagechange {
                            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                            if ((unsafe { TechnoClass::Fetch_Stage(((self as *mut BuildingClass) as *mut TechnoClass)) })
                                >= (4))
                            {
                                self.set_IsCharged( (true as u32));
                                self.set_IsCharging( (false as u32));
                                (unsafe { TechnoClass::Set_Rate(((self as *mut BuildingClass) as *mut TechnoClass), 0) });
                            }
                        }
                    } else {
                        self.set_IsCharged( (false as u32));
                        self.set_IsCharging( (true as u32));
                        (unsafe { TechnoClass::Set_Stage(((self as *mut BuildingClass) as *mut TechnoClass), 0) });
                        (unsafe { TechnoClass::Set_Rate(((self as *mut BuildingClass) as *mut TechnoClass), 15) });
                        (unsafe { Sound_Effect_137((VocType_VOC_LASER_POWER as i32), self.Coord) });
                    }
                }
            } else {
                if (self.get_IsCharging() != 0) || (self.get_IsCharged() != 0) {
                    (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                    self.set_IsCharging( (false as u32));
                    self.set_IsCharged( (false as u32));
                    (unsafe { TechnoClass::Set_Stage(((self as *mut BuildingClass) as *mut TechnoClass), 0) });
                    (unsafe { TechnoClass::Set_Rate(((self as *mut BuildingClass) as *mut TechnoClass), 0) });
                }
            }
        }
        if (self.get_IsRepairing() != 0) {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_17)) % (15)) == (0)) {
                self.set_IsWrenchVisible( (((self.get_IsWrenchVisible() as i32) == (false as i32)) as u32));
                (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                let mut cost: i32 =
                    (unsafe { BuildingTypeClass::Repair_Cost(&raw const (*self.Class)) });
                let step: i32 =
                    (unsafe { BuildingTypeClass::Repair_Step(&raw const (*self.Class)) });
                if ((unsafe {
                    HouseClass::Available_Money(&raw const (*(self.House).cast_const()))
                }) >= (cost))
                {
                    (unsafe { HouseClass::Spend_Money(&raw mut (*self.House), (cost as u32)) });
                    self.Strength = ((self.Strength as i32) + step) as i16;
                    if ((self.Strength as i32) >= ((*self.Class).MaxStrength as i32)) {
                        self.Strength = ((*self.Class).MaxStrength as i16);
                        self.set_IsRepairing( (false as u32));
                    }
                } else {
                    self.set_IsRepairing( (false as u32));
                }
            }
        }
        if ((!(self.Factory).is_null())
            && (unsafe { FactoryClass::Has_Completed(&raw mut (*self.Factory)) }))
            && ((unsafe { TCountDownTimerClass::Expired(&raw const self.PlacementDelay) }) != 0)
        {
            'switch: {
                match {
                    (unsafe {
                        let _base: *mut TechnoClass = (unsafe {
                            FactoryClass::Get_Object(&raw const (*(self.Factory).cast_const()))
                        });
                        self.Exit_Object(_base)
                    })
                } {
                    __v if __v == 0 => {
                        (unsafe { FactoryClass::Abandon(&raw mut (*self.Factory)) });
                        {
                            let mut __p = self.Factory;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                        self.Factory = std::ptr::null_mut();
                        break 'switch;
                    }
                    __v if __v == 1 => {
                        (unsafe {
                            let mut _arg0: TCountDownTimerClass =
                                std::mem::zeroed();
                            TCountDownTimerClass::construct(&raw mut _arg0, ((15) * (3)));
                            self.PlacementDelay = _arg0;
                        });
                        break 'switch;
                    }
                    __v if __v == 2 => {
                        (unsafe { FactoryClass::Completed(&raw mut (*self.Factory)) });
                        {
                            let mut __p = self.Factory;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                        self.Factory = std::ptr::null_mut();
                        break 'switch;
                    }
                    _ => {}
                }
            };
        }
        if ((!((*self.House).get_IsHuman() != 0))
            && ((self.Mission as i32) != (MissionType_MISSION_CONSTRUCTION as i32)))
            && ((self.Mission as i32) != (MissionType_MISSION_DECONSTRUCTION as i32))
        {
            let mut ratio: i32 = 64;
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_96)) > (6_u32)) {
                ratio = 128;
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_96)) > (10_u32)) {
                ratio = 192;
            }
            if ((*self.Class).get_IsRepairable() != 0)
                && ((unsafe { TechnoClass::Health_Ratio(((self as *mut BuildingClass) as *mut TechnoClass)) })
                    <= (ratio as u32))
            {
                if ((unsafe {
                    HouseClass::Available_Money(&raw const (*(self.House).cast_const()))
                }) >= (1000))
                {
                    (unsafe { self.Repair(1) });
                } else {
                    if (((self.get_IsTickedOff() != 0)
                        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_96))
                            as i32)
                            > (2)))
                        && ((unsafe { Random_Pick_107(0, 50) })
                            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_96))
                                as i32)))
                        && (!(!(self.Trigger).is_null()))
                    {
                        if (((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_40))
                            as i32)
                            != (GameEnum_GAME_NORMAL as i32))
                            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_96))
                                != (15_u32)))
                            || (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_28)))
                                .ActLike as i32)
                                != (HousesType_HOUSE_GOOD as i32)))
                            || (((unsafe {
                                BuildingClass::to_StructType(
                                    &raw const (*(self as *mut BuildingClass)),
                                )
                            }) as i32)
                                != (StructType_STRUCT_TEMPLE as i32))
                        {
                            (unsafe { self.Sell_Back(1) });
                        }
                    }
                }
            }
            if (((*self.Class).ToBuild as i32) != (RTTIType_RTTI_NONE as i32)) {
                if !(self.Factory).is_null() {
                    if ((unsafe { TCountDownTimerClass::Expired(&raw const self.PlacementDelay) })
                        != 0)
                        && (!(unsafe {
                            FactoryClass::Is_Building(&raw const (*(self.Factory).cast_const()))
                        }))
                    {
                        (unsafe { FactoryClass::Abandon(&raw mut (*self.Factory)) });
                        {
                            let mut __p = self.Factory;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                        self.Factory = std::ptr::null_mut();
                    }
                } else {
                    if ((*self.House).get_IsStarted() != 0)
                        && ((unsafe {
                            HouseClass::Available_Money(&raw const (*(self.House).cast_const()))
                        }) > (10))
                    {
                        let techno: *const TechnoTypeClass = (unsafe {
                            let _objecttype: RTTIType = (*self.Class).ToBuild;
                            HouseClass::Suggest_New_Object(
                                &raw const (*(self.House).cast_const()),
                                _objecttype,
                            )
                        });
                        if !(techno).is_null() {
                            self.Factory = {
                                let mut __p: *mut FactoryClass =
                                    Box::leak(Box::new(std::mem::zeroed()));

                                __p
                            };
                            if !(self.Factory).is_null() {
                                if !(unsafe {
                                    let _house: *mut HouseClass = &mut (*self.House);
                                    FactoryClass::Set_6(
                                        &raw mut (*self.Factory),
                                        &(*techno),
                                        _house,
                                    )
                                }) {
                                    {
                                        let mut __p = self.Factory;
                                        if !__p.is_null() {
                                            ::std::mem::drop(Box::from_raw(__p))
                                        }
                                    };
                                    self.Factory = std::ptr::null_mut();
                                } else {
                                    (unsafe {
                                        let _techno: *mut TechnoClass = (unsafe {
                                            FactoryClass::Get_Object(
                                                &raw const (*(self.Factory).cast_const()),
                                            )
                                        });
                                        HouseClass::Production_Begun(
                                            &raw mut (*self.House),
                                            _techno,
                                        )
                                    });
                                    (unsafe { FactoryClass::Start(&raw mut (*self.Factory)) });
                                }
                            }
                        }
                    }
                }
            }
        }
        if (self.get_IsGoingToBlow() != 0)
            && ((unsafe { TCountDownTimerClass::Expired(&raw const self.CountDown) }) != 0)
        {
            let object_type: *const TechnoTypeClass =
                (unsafe { TechnoClass::Techno_Type_Class(((self as *mut BuildingClass) as *mut TechnoClass)) });
            if !(object_type).is_null() {
                let saboteur: *mut TechnoClass =
                    (unsafe { TechnoClass::As_Techno_15(self.WhomToRepay, true) });
                if (((!(saboteur).is_null()) && ((*saboteur).get_IsActive() != 0))
                    && (!((*saboteur).House).is_null()))
                    && ((*(*saboteur).House).get_IsHuman() != 0)
                {
                    (unsafe {
                        On_Achievement_Event_140(
                            (*saboteur).House,
                            c"BUILDING_DESTROYED_C4".as_ptr(),
                            (*object_type).IniName.as_ptr(),
                        )
                    });
                }
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SabotagedType_97)) = (*self.Class).Type;
            let mut damage: i32 = 5000;
            (unsafe {
                let _source: *mut TechnoClass =
                    (unsafe { TechnoClass::As_Techno_15(self.WhomToRepay, true) });
                self.Take_Damage(&mut damage, 0, WarheadType_WARHEAD_FIRE, _source)
            });
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
        }
        if (self.get_IsInRecoilState() != 0) {self.set_IsInRecoilState( (false as u32));
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
        }
        if (((*self.Class).get_IsTurretEquipped() != 0)
            && ((self.Mission as i32) != (MissionType_MISSION_CONSTRUCTION as i32)))
            && ((self.Mission as i32) != (MissionType_MISSION_DECONSTRUCTION as i32))
        {
            if ((unsafe { FacingClass::Is_Rotating(&raw const self.PrimaryFacing) }) != 0) {
                if (((unsafe {
                    BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                }) as i32)
                    == (StructType_STRUCT_SAM as i32))
                {
                    if ((unsafe { FacingClass::Rotation_Adjust(&raw mut self.PrimaryFacing, 15) })
                        != 0)
                    {
                        (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                    }
                } else {
                    if ((unsafe { FacingClass::Rotation_Adjust(&raw mut self.PrimaryFacing, 12) })
                        != 0)
                    {
                        (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                    }
                }
            }
        }
    }
unsafe fn Unlimbo(&mut self, mut coord: u32, dir: DirType) -> bool {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if ((*self.Class).get_IsWall() != 0) {
            if (((unsafe {
                self.Can_Enter_Cell((unsafe { Coord_Cell_92(coord) }), FacingType_FACING_NONE)
            }) as i32)
                == (MoveType_MOVE_OK as i32))
            {
                let mut otype: OverlayType = OverlayType_OVERLAY_NONE;
                'switch: {
                    match { ((*self.Class).Type as i32) } {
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
                        _ => {}
                    }
                };
                if ((otype as i32) != (OverlayType_OVERLAY_NONE as i32)) {
                    let o: *mut ObjectClass = (unsafe {
                        OverlayTypeClass::Create_One_Of(
                            &raw const (*(unsafe { OverlayTypeClass::As_Reference(otype) })),
                            self.House,
                        )
                    });
                    if (!(o).is_null()) && (unsafe { ObjectClass::Unlimbo_4(&raw mut (*(o as *mut ObjectClass)), coord) })
                    {
                        (*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                                (unsafe { Coord_Cell_92(coord) }),
                            )
                        }))
                        .Owner = (*(*self.House).Class).House;
                        (unsafe {
                            TechnoClass::Transmit_Message_21(
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                RadioMessageType_RADIO_OVER_OUT,
                            )
                        });
                        (unsafe { AbstractClass::Delete_This(((self as *mut BuildingClass) as *mut AbstractClass)) });
                        return (true);
                    }
                }
            }
            return (false);
        }
        if (unsafe { ObjectClass::Unlimbo_5(((self as *mut BuildingClass) as *mut ObjectClass), coord, dir) }) {
            (*self.House).BScan =
                (((*self.House).BScan as i64) | ((1_i64) << ((*self.Class).Type as i32))) as u32;
            (*self.House).ActiveBScan = (((*self.House).ActiveBScan as i64)
                | ((1_i64) << ((*self.Class).Type as i32)))
                as u32;
            (unsafe { HouseClass::Recalc_Center(&raw mut (*self.House)) });
            'switch: {
                match { ((*self.Class).ToBuild as i32) } {
                    __v if __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32) => {
                        (*self.House).AircraftFactories.postfix_inc();
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32) => {
                        (*self.House).InfantryFactories.postfix_inc();
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                        (*self.House).UnitFactories.postfix_inc();
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_BUILDINGTYPE as i32) => {
                        (*self.House).BuildingFactories.postfix_inc();
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            (*self.House).set_IsRecalcNeeded( (true as u32));
            self.LastStrength = 0;
            if ((!(unsafe {
                let _house: *mut HouseClass = self.House;
                TechnoClass::Is_Discovered_By_Player_31(((self as *mut BuildingClass) as *mut TechnoClass), _house)
            })) && (unsafe {
                CellClass::Is_Visible(
                    &raw const (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                            (unsafe { Coord_Cell_92(coord) }),
                        )
                    })),
                    self.House,
                )
            })) || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_40)) as i32)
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
            if (unsafe { TechnoClass::Is_Owned_By_Player(((self as *mut BuildingClass) as *mut TechnoClass)) }) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)).set_IsToRedraw( 1);
                (unsafe {
                    MapClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                        false,
                    )
                });
            }
            return (true);
        }
        return (false);
    }
pub unsafe fn Take_Damage(
        &mut self,
        damage: *mut i32,
        distance: i32,
        warhead: WarheadType,
        source: *mut TechnoClass,
    ) -> ResultType {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        let mut res: ResultType = ResultType_RESULT_NONE;
        let mut shakes: i32 = 0_i32;
        if (((self as *mut BuildingClass) as *mut TechnoClass) != (source)) {
            if !(source).is_null() {
                (unsafe { Base_Is_Attacked_136(source) });
            }
            let mut offset: *const i16 =
                (unsafe { TechnoClass::Occupy_List_77(((self as *mut BuildingClass) as *mut TechnoClass)) });
            if (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_SAM as i32))
                && ((self.Status as i32) == (SAMState_SAM_UNDERGROUND as i32))
            {
                (*damage) /= 2;
                (*damage).postfix_inc();
            }
            if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_40)) as i32)
                == (GameEnum_GAME_NORMAL as i32))
                && (((unsafe {
                    BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                }) as i32)
                    == (StructType_STRUCT_TEMPLE as i32)))
                && ((warhead as i32) == (WarheadType_WARHEAD_PB as i32))
            {
                (*damage) += ((*damage) / (2));
            }
            res = (unsafe {
                TechnoClass::Take_Damage(
                    ((self as *mut BuildingClass) as *mut TechnoClass),
                    damage,
                    distance,
                    warhead,
                    source,
                    false,
                )
            });
            switch!(match (res as i32) {
                __v if __v == (ResultType_RESULT_DESTROYED as i32) => {
                    'loop_: while !(unsafe {
                        TechnoClass::Attached_Object(((self as *mut BuildingClass) as *mut TechnoClass))
                    })
                    .is_null()
                    {
                        let obj: *mut FootClass =
                            (unsafe { TechnoClass::Detach_Object(((self as *mut BuildingClass) as *mut TechnoClass)) });
                        (unsafe { self.Detach_All(true) });
                        {
                            let mut __p = obj;
                            if !__p.is_null() {

                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                    (unsafe { Sound_Effect_137((VocType_VOC_XPLOBIG4 as i32), self.Coord) });
                    'loop_: while (((*offset) as i32) != (32767)) {
                        let mut cell: i16 = ((((unsafe { Coord_Cell_92(self.Coord) }) as i32)
                            + ((*offset.postfix_inc()) as i32))
                            as i16);
                        {
                            let mut __p: *mut SmudgeClass =
                                Box::leak(Box::new(std::mem::zeroed()));
                            SmudgeClass::construct_3(
                                __p,
                                (unsafe {
                                    Random_Pick_105(
                                        SmudgeType_SMUDGE_CRATER1,
                                        SmudgeType_SMUDGE_CRATER6,
                                    )
                                }),
                                (unsafe { Cell_Coord_91(cell) }),
                            );
                            __p
                        };
                        if ((unsafe { Random_Pick_107(0, 1) }) == (0)) {
                            {
                                let mut __p: *mut AnimClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                AnimClass::construct_1(
                                    __p,
                                    AnimType_ANIM_FIRE_SMALL,
                                    (unsafe {
                                        Coord_Scatter_138((unsafe { Cell_Coord_91(cell) }), 128)
                                    }),
                                    (unsafe { Random_Pick_107(0, 7) }),
                                    (unsafe { Random_Pick_107(1, 3) }),
                                );
                                __p
                            };
                            if ((unsafe { Random_Pick_107(0, 1) }) == (0)) {
                                {
                                    let mut __p: *mut AnimClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    AnimClass::construct_1(
                                        __p,
                                        AnimType_ANIM_FIRE_MED,
                                        (unsafe {
                                            Coord_Scatter_138((unsafe { Cell_Coord_91(cell) }), 64)
                                        }),
                                        (unsafe { Random_Pick_107(0, 7) }),
                                        (unsafe { Random_Pick_107(1, 3) }),
                                    );
                                    __p
                                };
                            }
                        }
                        {
                            let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                            AnimClass::construct_1(
                                __p,
                                AnimType_ANIM_FBALL1,
                                (unsafe {
                                    Coord_Scatter_138((unsafe { Cell_Coord_91(cell) }), 64)
                                }),
                                (unsafe { Random_Pick_107(0, 3) }),
                                0,
                            );
                            __p
                        };
                    }
                    shakes =
                        ((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(self.Class as *const TechnoTypeClass))) }) / (400));
                    if (shakes != 0) {
                        (unsafe { Shake_The_Screen_139(shakes, (unsafe { self.Owner() })) });
                        if (!(source).is_null())
                            && (((unsafe { self.Owner() }) as i32)
                                != ((unsafe { (*(source).cast_const()).Owner() }) as i32))
                        {
                            (unsafe {
                                Shake_The_Screen_139(
                                    shakes,
                                    (unsafe { (*(source).cast_const()).Owner() }),
                                )
                            });
                        }
                    }
                    (unsafe { Sound_Effect_137((VocType_VOC_CRUMBLE as i32), self.Coord) });
                    if ((self.Mission as i32) == (MissionType_MISSION_DECONSTRUCTION as i32)) {
                        (unsafe {
                            let mut _arg0: TCountDownTimerClass =
                                std::mem::zeroed();
                            TCountDownTimerClass::construct(&raw mut _arg0, 0);
                            self.CountDown = _arg0;
                        });
                        (unsafe { TechnoClass::Set_Rate(((self as *mut BuildingClass) as *mut TechnoClass), 0) });
                    } else {
                        (unsafe {
                            let mut _arg0: TCountDownTimerClass =
                                std::mem::zeroed();
                            TCountDownTimerClass::construct(&raw mut _arg0, 8);
                            self.CountDown = _arg0;
                        });
                    }
                    if (((unsafe {
                        BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                    }) as i32)
                        == (StructType_STRUCT_TEMPLE as i32))
                        && ((warhead as i32) == (WarheadType_WARHEAD_PB as i32))
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut TempleIoned_98)) = true;
                        if ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_40))
                            as i32)
                            == (GameEnum_GAME_NORMAL as i32))
                            && (!((*self.House).get_IsHuman() != 0)))
                            && (!(source).is_null()))
                            && (!((*source).House).is_null()))
                            && ((*(*source).House).get_IsHuman() != 0)
                        {
                            let object_type: *const TechnoTypeClass = (unsafe {
                                TechnoClass::Techno_Type_Class(((self as *mut BuildingClass) as *mut TechnoClass))
                            });
                            if !(object_type).is_null() {
                                (unsafe {
                                    On_Achievement_Event_140(
                                        (*source).House,
                                        c"ION_DESTROYS_TEMPLE".as_ptr(),
                                        (*object_type).IniName.as_ptr(),
                                    )
                                });
                            }
                        }
                    } else {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut TempleIoned_98)) = false;
                    }
                    if !(self.House).is_null() {
                        (unsafe { HouseClass::Check_Pertinent_Structures(&raw mut (*self.House)) });
                    }
                    {}
                }
                __v if __v == (ResultType_RESULT_HALF as i32) => {
                    if (((unsafe {
                        BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                    }) as i32)
                        == (StructType_STRUCT_PUMP as i32))
                    {
                        let mut anim: *mut AnimClass = {
                            let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                            AnimClass::construct_1(
                                __p,
                                AnimType_ANIM_OILFIELD_BURN,
                                (unsafe { Coord_Add_113(self.Coord, 4194608_i32) }),
                                1,
                                0,
                            );
                            __p
                        };
                        if !(anim).is_null() {
                            (unsafe {
                                AnimClass::Attach_To_5(
                                    &raw mut (*anim),
                                    ((self as *mut BuildingClass) as *mut ObjectClass),
                                )
                            });
                        }
                    }
                }
                __v if __v == (ResultType_RESULT_MAJOR as i32) => {
                    (unsafe { Sound_Effect_137((VocType_VOC_XPLOBIG4 as i32), self.Coord) });
                    'loop_: while (((*offset) as i32) != (32767)) {
                        let mut cell: i16 = ((((unsafe { Coord_Cell_92(self.Coord) }) as i32)
                            + ((*offset.postfix_inc()) as i32))
                            as i16);
                        let mut anim: *mut AnimClass = std::ptr::null_mut();
                        if ((warhead as i32) == (WarheadType_WARHEAD_FIRE as i32)) {
                            'switch: {
                                match { (unsafe { Random_Pick_107(0, 13) }) } {
                                    __v if __v == 0
                                        || __v == 1
                                        || __v == 2
                                        || __v == 3
                                        || __v == 4 =>
                                    {
                                        anim = {
                                            let mut __p: *mut AnimClass =
                                                Box::leak(Box::new(std::mem::zeroed()));
                                            AnimClass::construct_1(
                                                __p,
                                                AnimType_ANIM_ON_FIRE_SMALL,
                                                (unsafe {
                                                    Coord_Scatter_138(
                                                        (unsafe { Cell_Coord_91(cell) }),
                                                        96,
                                                    )
                                                }),
                                                0,
                                                (unsafe { Random_Pick_107(1, 3) }),
                                            );
                                            __p
                                        };
                                        break 'switch;
                                    }
                                    __v if __v == 5 || __v == 6 || __v == 7 => {
                                        anim = {
                                            let mut __p: *mut AnimClass =
                                                Box::leak(Box::new(std::mem::zeroed()));
                                            AnimClass::construct_1(
                                                __p,
                                                AnimType_ANIM_ON_FIRE_MED,
                                                (unsafe {
                                                    Coord_Scatter_138(
                                                        (unsafe { Cell_Coord_91(cell) }),
                                                        96,
                                                    )
                                                }),
                                                0,
                                                (unsafe { Random_Pick_107(1, 3) }),
                                            );
                                            __p
                                        };
                                        break 'switch;
                                    }
                                    __v if __v == 8 => {
                                        anim = {
                                            let mut __p: *mut AnimClass =
                                                Box::leak(Box::new(std::mem::zeroed()));
                                            AnimClass::construct_1(
                                                __p,
                                                AnimType_ANIM_ON_FIRE_BIG,
                                                (unsafe {
                                                    Coord_Scatter_138(
                                                        (unsafe { Cell_Coord_91(cell) }),
                                                        96,
                                                    )
                                                }),
                                                0,
                                                1,
                                            );
                                            __p
                                        };
                                        break 'switch;
                                    }
                                    __v if __v == 9
                                        || __v == 10
                                        || __v == 11
                                        || __v == 12
                                        || __v == 13 =>
                                    {
                                        break 'switch;
                                    }
                                    _ => {}
                                }
                            };
                        } else {
                            if ((unsafe { Random_Pick_107(0, 1) }) == (0)) {
                                anim = {
                                    let mut __p: *mut AnimClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    AnimClass::construct_1(
                                        __p,
                                        AnimType_ANIM_FIRE_SMALL,
                                        (unsafe {
                                            Coord_Scatter_138((unsafe { Cell_Coord_91(cell) }), 96)
                                        }),
                                        (unsafe { Random_Pick_107(0, 7) }),
                                        (unsafe { Random_Pick_107(1, 3) }),
                                    );
                                    __p
                                };
                            }
                        }
                        if !(anim).is_null() {
                            (unsafe {
                                AnimClass::Attach_To_5(
                                    &raw mut (*anim),
                                    ((self as *mut BuildingClass) as *mut ObjectClass),
                                )
                            });
                        }
                    }
                    {}
                }
                __v if __v == (ResultType_RESULT_NONE as i32) => {
                    {}
                }
                _ => {}
            });
            if (!(source).is_null()) && ((res as i32) != (ResultType_RESULT_NONE as i32)) {
                (unsafe {
                    let _techno: *mut TechnoClass = ((self as *mut BuildingClass) as *mut TechnoClass);
                    HouseClass::Attacked(&raw mut (*self.House), _techno)
                });
                self.WhoLastHurtMe = (unsafe { (*(source).cast_const()).Owner() });
                if (((((unsafe {
                    BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                }) as i32)
                    != (StructType_STRUCT_SAM as i32))
                    && (!(unsafe {
                        HouseClass::Is_Ally_11(&raw const (*(self.House).cast_const()), (source as *const ObjectClass))
                    })))
                    && (((*self.Class).Primary as i32) != (WeaponType_WEAPON_NONE as i32)))
                    && ((!(unsafe { Target_Legal_114(self.TarCom) }))
                        || (!(unsafe {
                            let _target: u16 = self.TarCom;
                            TechnoClass::In_Range_13(((self as *mut BuildingClass) as *mut TechnoClass), _target)
                        })))
                {
                    if (((unsafe { AbstractClass::What_Am_I(&raw const (*(source as *const AbstractClass))) }) as i32)
                        != (RTTIType_RTTI_AIRCRAFT as i32))
                        && ((!((*self.House).get_IsHuman() != 0))
                            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_65)).get_IsSmartDefense()
                                != 0))
                    {
                        (unsafe {
                            self.Assign_Target(
                                (unsafe { ObjectClass::As_Target(&raw const (*(source as *const ObjectClass))) }),
                            )
                        });
                    } else {
                        if !((unsafe { FacingClass::Is_Rotating(&raw const self.PrimaryFacing) })
                            != 0)
                        {
                            (unsafe {
                                FacingClass::Set_Desired(
                                    &raw mut self.PrimaryFacing,
                                    (unsafe { Random_Pick_106(DirType_DIR_N, DirType_DIR_MAX) }),
                                )
                            });
                        }
                    }
                }
            }
        }
        return (res);
    }
unsafe fn Look(&mut self, _a0: bool) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if ((*self.Class).SightRange != 0) {
            (unsafe {
                let _house: *mut HouseClass = self.House;
                let _cell: i16 = (unsafe { Coord_Cell_92((unsafe { self.Center_Coord() })) });
                let _sightrange: i32 = (*self.Class).SightRange;
                MapClass::Sight_From(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                    _house,
                    _cell,
                    _sightrange,
                    false,
                )
            });
        }
    }
pub unsafe fn operator_new(mut _a0: usize) -> *mut c_void {
        let mut ptr: *mut c_void = ((unsafe {
            DynamicVectorClass_BuildingClass_ptr_::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_36)),
            )
        }) as *mut c_void);
        if !(ptr).is_null() {
            (unsafe { AbstractClass::Set_Active(&raw mut (*((ptr as *mut BuildingClass) as *mut AbstractClass))) });
        }
        return (ptr);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut BuildingClass)).set_IsActive( (false as u32));
        }
        (unsafe {
            DynamicVectorClass_BuildingClass_ptr_::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_36)),
                (ptr as *mut BuildingClass),
            )
        });
    }
unsafe fn Drop_Debris(this: *mut Self, mut source: u16) {
        (unsafe { BuildingClass::Validate((this).cast_const()) });
        let mut offset: *const i16 = std::ptr::null();
        let mut cell: i16 = 0_i16;
        if (((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_40)) as i32)
            == (GameEnum_GAME_NORMAL as i32))
            && (((unsafe { BuildingClass::to_StructType(&raw const (*this)) }) as i32)
                == (StructType_STRUCT_MISSION as i32)))
            && (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_28))).ActLike as i32)
                == (HousesType_HOUSE_BAD as i32)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_96)) == (10_u32))
        {
            let mut i: *mut InfantryClass = {
                let mut __p: *mut InfantryClass = Box::leak(Box::new(std::mem::zeroed()));
                InfantryClass::construct_1(
                    __p,
                    InfantryType_INFANTRY_CHAN,
                    (*(*(*this).House).Class).House,
                );
                __p
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30)).postfix_inc();
            if (unsafe {
                ObjectClass::Unlimbo_5(
                    &raw mut (*(i as *mut ObjectClass)),
                    (unsafe { (*(this).cast_const()).Center_Coord() }),
                    DirType_DIR_N,
                )
            }) {
                (*i).Trigger = (unsafe { TriggerClass::As_Pointer(c"win".as_ptr()) });
                (*i).Strength =
                    ((unsafe { Random_Pick_107(5, ((*(*i).Class).MaxStrength as i32)) }) as i16);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30)).postfix_dec();
                (unsafe { FootClass::Scatter_3(&raw mut (*(i as *mut FootClass)), 0_u32, true) });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30)).postfix_inc();
                (unsafe {
                    MissionClass::Assign_Mission(&raw mut (*(i as *mut MissionClass)), MissionType_MISSION_GUARD_AREA)
                });
            } else {
                {
                    let mut __p = i;
                    if !__p.is_null() {

                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                (unsafe {
                    HouseClass::Flag_To_Win(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_28))),
                    )
                });
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30)).postfix_dec();
        }
        cell = (unsafe { Coord_Cell_92((*this).Coord) });
        offset = (unsafe { TechnoClass::Occupy_List_77((this as *const TechnoClass)) });
        let mut odds: i32 = 2;
        if (unsafe { Target_Legal_114((*this).WhomToRepay) }) {
            odds -= 1;
        }
        if ((*this).get_IsCaptured() != 0) {
            odds += 6;
        }
        'loop_: while (((*offset) as i32) != (32767)) {
            let mut newcell: i16 = 0_i16;
            newcell = (((cell as i32) + ((*offset.postfix_inc()) as i32)) as i16);
            if (!((*(*this).House).get_IsToDie() != 0)) && (!((*this).get_IsSurvivorless() != 0)) {
                let mut i: *mut InfantryClass = std::ptr::null_mut();
                if ((unsafe { Random_Pick_107(0, odds) }) == (1)) {
                    i = {
                        let mut __p: *mut InfantryClass =
                            Box::leak(Box::new(std::mem::zeroed()));
                        InfantryClass::construct_1(
                            __p,
                            (unsafe { (*(this).cast_const()).Crew_Type() }),
                            (*(*(*this).House).Class).House,
                        );
                        __p
                    };
                    if !(i).is_null() {
                        if (!((unsafe {
                            BuildingTypeClass::Get_Buildup_Data(&raw const (*(*this).Class))
                        })
                        .is_null()))
                            && ((*(*i).Class).get_IsNominal() != 0)
                        {
                            (*i).set_IsTechnician( (true as u32));
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30))
                            .postfix_inc();
                        if (unsafe {
                            ObjectClass::Unlimbo_5(
                                &raw mut (*(i as *mut ObjectClass)),
                                (unsafe { Cell_Coord_91(newcell) }),
                                DirType_DIR_N,
                            )
                        }) {
                            (*i).Strength = ((unsafe {
                                Random_Pick_107(5, ((*(*i).Class).MaxStrength as i32))
                            }) as i16);
                            (unsafe { FootClass::Scatter_3(&raw mut (*(i as *mut FootClass)), 0_u32, true) });
                            if ((source as i32) != ((0_u16) as i32))
                                && (!(unsafe {
                                    HouseClass::Is_Ally_11(
                                        &raw const (*((*this).House).cast_const()),
                                        (unsafe { As_Object_178(source) }).cast_const(),
                                    )
                                }))
                            {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*(i as *mut MissionClass)),
                                        MissionType_MISSION_ATTACK,
                                    )
                                });
                                (unsafe { TechnoClass::Assign_Target(&raw mut (*(i as *mut TechnoClass)), source) });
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
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30))
                            .postfix_dec();
                    }
                }
            }
            'switch: {
                match { (unsafe { Random_Pick_107(0, 5) }) } {
                    __v if __v == 0 || __v == 1 || __v == 2 => {
                        {
                            let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                            AnimClass::construct_1(
                                __p,
                                AnimType_ANIM_SMOKE_M,
                                (unsafe {
                                    Coord_Scatter_179(
                                        (unsafe { Cell_Coord_91(newcell) }),
                                        80,
                                        false,
                                    )
                                }),
                                (unsafe { Random_Pick_107(0, 5) }),
                                (unsafe { Random_Pick_107(1, 2) }),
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
            if ((unsafe { Random_Pick_107(0, 3) }) == (0)) {
                {
                    let mut __p: *mut SmudgeClass = Box::leak(Box::new(std::mem::zeroed()));
                    SmudgeClass::construct_3(
                        __p,
                        (unsafe {
                            Random_Pick_105(SmudgeType_SMUDGE_SCORCH1, SmudgeType_SMUDGE_SCORCH6)
                        }),
                        (unsafe { Cell_Coord_91(newcell) }),
                    );
                    __p
                };
            } else {
                {
                    let mut __p: *mut SmudgeClass = Box::leak(Box::new(std::mem::zeroed()));
                    SmudgeClass::construct_3(
                        __p,
                        (unsafe {
                            Random_Pick_105(SmudgeType_SMUDGE_CRATER1, SmudgeType_SMUDGE_CRATER6)
                        }),
                        (unsafe {
                            Coord_Scatter_179((unsafe { Cell_Coord_91(newcell) }), 128, false)
                        }),
                    );
                    __p
                };
            }
        }
    }
unsafe fn Active_Click_With_45(&mut self, mut action: ActionType, object: *mut ObjectClass) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if ((action as i32) == (ActionType_ACTION_ATTACK as i32)) {
            (unsafe {
                Player_Assign_Mission_132(
                    MissionType_MISSION_ATTACK,
                    (unsafe { ObjectClass::As_Target(&raw const (*(object).cast_const())) }),
                )
            });
        }
        if ((action as i32) == (ActionType_ACTION_TOGGLE_PRIMARY as i32))
            && ((*self.Class).get_IsFactory() != 0)
        {
            (unsafe {
                let mut _object: EventClass = std::mem::zeroed();
                EventClass::construct_1(
                    &raw mut _object,
                    (*PRIMARY_22_get_mut()),
                    (unsafe { self.As_Target() }),
                );
                DynamicVectorClass_EventClass_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_25)),
                    &mut _object,
                )
            });
        }
    }
unsafe fn Active_Click_With_46(&mut self, mut action: ActionType, mut cell: i16) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if ((action as i32) == (ActionType_ACTION_ATTACK as i32)) {
            (unsafe {
                Player_Assign_Mission_132(
                    MissionType_MISSION_ATTACK,
                    (unsafe { As_Target_125(cell) }),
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
                    (*ARCHIVE_23_get_mut()),
                    (unsafe { self.As_Target() }),
                    (unsafe { As_Target_125(cell) }),
                );
                DynamicVectorClass_EventClass_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_25)),
                    &mut _object,
                )
            });
            (unsafe {
                let mut _object: EventClass = std::mem::zeroed();
                EventClass::construct_1(
                    &raw mut _object,
                    (*SELL_24_get_mut()),
                    (unsafe { self.As_Target() }),
                );
                DynamicVectorClass_EventClass_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_25)),
                    &mut _object,
                )
            });
            let mut coord: u32 = (unsafe {
                MapClass::Pixel_To_Coord(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                    (unsafe { Get_Mouse_X_133() }),
                    (unsafe { Get_Mouse_Y_134() }),
                )
            });
            (unsafe {
                let mut _object: EventClass = std::mem::zeroed();
                EventClass::construct_3(
                    &raw mut _object,
                    9999,
                    (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_28))).Class)
                        .House,
                    coord,
                    ((1) << ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_28)))
                        .Class)
                        .House as i32)),
                );
                DynamicVectorClass_EventClass_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_25)),
                    &mut _object,
                )
            });
        }
    }
unsafe fn Assign_Target(&mut self, mut target: u16) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            != (StructType_STRUCT_SAM as i32))
            && (!(unsafe { TechnoClass::In_Range_14(((self as *mut BuildingClass) as *mut TechnoClass), target, 0) }))
        {
            target = (0_u16);
        }
        (unsafe { TechnoClass::Assign_Target(((self as *mut BuildingClass) as *mut TechnoClass), target) });
    }
pub unsafe fn Init() {
        let mut ptr: *mut BuildingClass = std::ptr::null_mut();
        (unsafe {
            DynamicVectorClass_BuildingClass_ptr_::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_36)),
            )
        });
        ptr = {
            let mut __p: *mut BuildingClass = Box::leak(Box::new(std::mem::zeroed()));

            __p
        };
        (*VTable_109_get_mut()) =
            (*(((ptr as *mut c_char)
                .offset((::std::mem::size_of::<AbstractClass>()) as isize)
                .offset(-((4) as isize))) as *mut *mut c_void)
                .offset((0) as isize));
        {
            let mut __p = ptr;
            if !__p.is_null() {

                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
unsafe fn Exit_Object(&mut self, base: *mut TechnoClass) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if !(!(base).is_null()) {
            return (0);
        }
        let ttype: *const TechnoTypeClass =
            ((unsafe { TechnoClass::Class_Of(&raw const (*(base).cast_const())) })
                as *const TechnoTypeClass);
        (*base).set_IsLocked( (true as u32));
        'switch: {
            match { ((unsafe { AbstractClass::What_Am_I(&raw const (*(base as *const AbstractClass))) }) as i32) } {
                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                    if !(unsafe { RadioClass::In_Radio_Contact(((self as *mut BuildingClass) as *mut RadioClass)) }) {
                        let mut air: *mut AircraftClass = (base as *mut AircraftClass);
                        (*air).Altitude = 0;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30))
                            .postfix_inc();
                        if (unsafe {
                            let _dir: DirType = (unsafe {
                                AircraftClass::Pose_Dir(&raw const (*(air).cast_const()))
                            });
                            ObjectClass::Unlimbo_5(
                                &raw mut (*(air as *mut ObjectClass)),
                                (unsafe { self.Docking_Coord() }),
                                _dir,
                            )
                        }) {
                            (unsafe {
                                TechnoClass::Transmit_Message_19(
                                    ((self as *mut BuildingClass) as *mut TechnoClass),
                                    RadioMessageType_RADIO_HELLO,
                                    (air as *mut TechnoClass),
                                )
                            });
                            (unsafe {
                                TechnoClass::Transmit_Message_21(
                                    ((self as *mut BuildingClass) as *mut TechnoClass),
                                    RadioMessageType_RADIO_TETHER,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30))
                                .postfix_dec();
                            return (2);
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30))
                            .postfix_dec();
                    } else {
                        let mut air: *mut AircraftClass = (base as *mut AircraftClass);
                        let mut cell: i16 = 0;
                        if (((unsafe {
                            Cell_X_87((unsafe { Coord_Cell_92((unsafe { self.Center_Coord() })) }))
                        }) - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26))
                            .MapCellX))
                            < (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26))
                                .MapCellWidth)
                                / (2)))
                        {
                            cell = (unsafe {
                                let _x: i32 =
                                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26))
                                        .MapCellX)
                                        - (1));
                                let _y: i32 = ((unsafe {
                                    Random_Pick_107(
                                        0,
                                        (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_26,
                                        ))
                                        .MapCellHeight)
                                            - (1)),
                                    )
                                }) + ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Map_26,
                                ))
                                .MapCellY));
                                XY_Cell_89(_x, _y)
                            });
                        } else {
                            cell = (unsafe {
                                let _x: i32 =
                                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26))
                                        .MapCellX)
                                        + ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_26,
                                        ))
                                        .MapCellWidth));
                                let _y: i32 = ((unsafe {
                                    Random_Pick_107(
                                        0,
                                        (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_26,
                                        ))
                                        .MapCellHeight)
                                            - (1)),
                                    )
                                }) + ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Map_26,
                                ))
                                .MapCellY));
                                XY_Cell_89(_x, _y)
                            });
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30))
                            .postfix_inc();
                        if (unsafe {
                            ObjectClass::Unlimbo_5(
                                &raw mut (*(air as *mut ObjectClass)),
                                (unsafe { Cell_Coord_91(cell) }),
                                DirType_DIR_N,
                            )
                        }) {
                            (unsafe {
                                let _destination: u16 = (unsafe {
                                    As_Target_125((unsafe { Nearby_Location_123((air as *mut TechnoClass)) }))
                                });
                                TechnoClass::Assign_Destination(&raw mut (*(air as *mut TechnoClass)), _destination)
                            });
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    &raw mut (*(air as *mut MissionClass)),
                                    MissionType_MISSION_MOVE,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30))
                                .postfix_dec();
                            return (2);
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30))
                            .postfix_dec();
                    }
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_INFANTRY as i32)
                    || __v == (RTTIType_RTTI_UNIT as i32) =>
                {
                    'switch_5: {
                        match { ((*self.Class).Type as i32) } {
                            __v if __v == (StructType_STRUCT_REFINERY as i32) => {
                                if (((unsafe { AbstractClass::What_Am_I(&raw const (*(base as *const AbstractClass))) })
                                    as i32)
                                    == (RTTIType_RTTI_UNIT as i32))
                                {
                                    let mut cell: i16 = (unsafe {
                                        Coord_Cell_92((unsafe { self.Center_Coord() }))
                                    });
                                    let mut unit: *mut UnitClass = (base as *mut UnitClass);
                                    cell =
                                        (unsafe { Adjacent_Cell_121(cell, FacingType_FACING_SW) });
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_30,
                                    ))
                                    .postfix_inc();
                                    if (unsafe {
                                        let _coord: u32 =
                                            (unsafe { Coord_Add_113((*unit).Coord, 5570656_i32) });
                                        ObjectClass::Unlimbo_5(
                                            &raw mut (*(unit as *mut ObjectClass)),
                                            _coord,
                                            DirType_DIR_SW_X2,
                                        )
                                    }) {
                                        (*unit).PrimaryFacing = {
                                            let mut __v: FacingClass = std::mem::zeroed();
                                            FacingClass::construct_1(
                                                &raw mut __v,
                                                DirType_DIR_SW_X2,
                                            );
                                            __v
                                        };
                                        (unsafe {
                                            TechnoClass::Transmit_Message_19(
                                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                                RadioMessageType_RADIO_HELLO,
                                                (unit as *mut TechnoClass),
                                            )
                                        });
                                        (unsafe {
                                            TechnoClass::Transmit_Message_21(
                                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                                RadioMessageType_RADIO_TETHER,
                                            )
                                        });
                                        (unsafe {
                                            MissionClass::Assign_Mission(
                                                &raw mut (*(unit as *mut MissionClass)),
                                                MissionType_MISSION_HARVEST,
                                            )
                                        });
                                        (unsafe {
                                            DriveClass::Force_Track(
                                                &raw mut (*(unit as *mut DriveClass)),
                                                (DriveClass_DriveTrackEnum_OUT_OF_REFINERY as i32),
                                                (unsafe { Cell_Coord_91(cell) }),
                                            )
                                        });
                                        (unsafe { UnitClass::Set_Speed(&raw mut (*unit), 128) });
                                    }
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_30,
                                    ))
                                    .postfix_dec();
                                } else {
                                    (unsafe { TechnoClass::Scatter_45(&raw mut (*(base as *mut TechnoClass)), true) });
                                }
                                break 'switch_5;
                            }
                            __v if __v == (StructType_STRUCT_AIRSTRIP as i32) => {
                                if (unsafe {
                                    let _house: *mut HouseClass = self.House;
                                    let _target: u16 = (unsafe { self.As_Target() });
                                    Create_Special_Reinforcement_126(
                                        _house,
                                        (unsafe {
                                            ((AircraftTypeClass::As_Reference(
                                                AircraftType_AIRCRAFT_CARGO,
                                            )) as *const TechnoTypeClass)
                                        }),
                                        ttype,
                                        MissionType_MISSION_UNLOAD,
                                        _target,
                                    )
                                }) {
                                    {
                                        let mut __p = base;
                                        if !__p.is_null() {
                                            ::std::mem::drop(Box::from_raw(__p))
                                        }
                                    };
                                    return (2);
                                }
                                return (0);
                            }
                            __v if __v == (StructType_STRUCT_WEAP as i32) => {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30))
                                    .postfix_inc();
                                if (unsafe {
                                    ObjectClass::Unlimbo_5(
                                        &raw mut (*(base as *mut ObjectClass)),
                                        (unsafe {
                                            let _coord: u32 = self.Coord;
                                            let _add: i32 = ((*self.Class).ExitPoint as i32);
                                            Coord_Add_113(_coord, _add)
                                        }),
                                        DirType_DIR_SW,
                                    )
                                }) {
                                    (unsafe {
                                        TechnoClass::Mark(&raw mut (*(base as *mut TechnoClass)), MarkType_MARK_UP)
                                    });
                                    (*base).Coord = (unsafe {
                                        let _coord: u32 = self.Coord;
                                        let _add: i32 = ((*self.Class).ExitPoint as i32);
                                        Coord_Add_113(_coord, _add)
                                    });
                                    (unsafe {
                                        TechnoClass::Mark(&raw mut (*(base as *mut TechnoClass)), MarkType_MARK_DOWN)
                                    });
                                    (unsafe {
                                        TechnoClass::Transmit_Message_19(
                                            ((self as *mut BuildingClass) as *mut TechnoClass),
                                            RadioMessageType_RADIO_HELLO,
                                            base,
                                        )
                                    });
                                    (unsafe {
                                        TechnoClass::Transmit_Message_21(
                                            ((self as *mut BuildingClass) as *mut TechnoClass),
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
                                        &mut *&raw mut ScenarioInit_30,
                                    ))
                                    .postfix_dec();
                                    return (2);
                                }
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30))
                                    .postfix_dec();
                                break 'switch_5;
                            }
                            __v if __v == (StructType_STRUCT_BARRACKS as i32)
                                || __v == (StructType_STRUCT_HAND as i32) =>
                            {
                                let mut cell: i16 = 0_i16;
                                let mut found: bool = false;
                                cell = (unsafe { self.Find_Exit_Cell((base).cast_const()) });
                                if (cell != 0) {
                                    found = true;
                                }
                                if found {
                                    let dir: DirType = (unsafe { Direction_112(cell) });
                                    let start: u32 = (unsafe {
                                        let _coord: u32 = self.Coord;
                                        let _add: i32 = ((*self.Class).ExitPoint as i32);
                                        Coord_Add_113(_coord, _add)
                                    });
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_30,
                                    ))
                                    .postfix_inc();
                                    if (unsafe {
                                        ObjectClass::Unlimbo_5(&raw mut (*(base as *mut ObjectClass)), start, dir)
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
                                                (unsafe { As_Target_125(cell) }),
                                            )
                                        });
                                        if ((unsafe {
                                            TechnoClass::Transmit_Message_19(
                                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                                RadioMessageType_RADIO_HELLO,
                                                base,
                                            )
                                        }) == (RadioMessageType_RADIO_ROGER as i32))
                                        {
                                            (unsafe {
                                                TechnoClass::Transmit_Message_21(
                                                    ((self as *mut BuildingClass) as *mut TechnoClass),
                                                    RadioMessageType_RADIO_UNLOAD,
                                                )
                                            });
                                        }
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ScenarioInit_30,
                                        ))
                                        .postfix_dec();
                                        return (2);
                                    }
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_30,
                                    ))
                                    .postfix_dec();
                                }
                                break 'switch_5;
                            }
                            _ => {}
                        }
                    };
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                    if !((*self.House).get_IsHuman() != 0) {
                        let node: *mut BaseNodeClass = (unsafe {
                            BaseClass::Next_Buildable_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_74)),
                                (*(*(base as *mut BuildingClass)).Class).Type,
                            )
                        });
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_40))
                            as i32)
                            == (GameEnum_GAME_NORMAL as i32))
                        {
                            if !(node).is_null() {
                                if (unsafe {
                                    BuildingClass::Flush_For_Placement(
                                        (self as *mut BuildingClass),
                                        base,
                                        (unsafe { Coord_Cell_92((*node).Coord) }),
                                    )
                                }) {
                                    return (1);
                                }
                                if (unsafe {
                                    ObjectClass::Unlimbo_4(&raw mut (*(base as *mut ObjectClass)), (*node).Coord)
                                }) {
                                    return (2);
                                }
                            }
                        } else {
                            let mut coord: u32 = 0_u32;
                            if !(node).is_null() {
                                coord = (*node).Coord;
                            } else {
                                coord = (unsafe {
                                    HouseClass::Find_Build_Location(
                                        &raw const (*(self.House).cast_const()),
                                        (base as *mut BuildingClass),
                                    )
                                });
                            }
                            if (coord != 0) {
                                if (unsafe {
                                    BuildingClass::Flush_For_Placement(
                                        (self as *mut BuildingClass),
                                        base,
                                        (unsafe { Coord_Cell_92(coord) }),
                                    )
                                }) {
                                    return (1);
                                }
                                if (unsafe { ObjectClass::Unlimbo_4(&raw mut (*(base as *mut ObjectClass)), coord) }) {
                                    if (!(node).is_null())
                                        && (((*(*(base as *mut BuildingClass)).Class).Type as i32)
                                            == ((*self.House).BuildStructure as i32))
                                    {
                                        (*self.House).BuildStructure = StructType_STRUCT_NONE;
                                    }
                                    return (2);
                                }
                            }
                        }
                    }
                    break 'switch;
                }
                _ => {}
            }
        };
        return (0);
    }
unsafe fn Update_Buildables(&mut self) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if ((self.House) != (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_28))) {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_40)) as i32)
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
        if (!(self.get_IsInLimbo() != 0))
            && (unsafe { TechnoClass::Is_Discovered_By_Player_43(((self as *mut BuildingClass) as *mut TechnoClass)) })
        {
            'switch: {
                match { ((*self.Class).ToBuild as i32) } {
                    __v if __v == (RTTIType_RTTI_BUILDINGTYPE as i32) => {
                        let mut i = StructType_STRUCT_FIRST;
                        'loop_: while ((i as i32) < (StructType_STRUCT_COUNT as i32)) {
                            'for_body: {
                                if (unsafe {
                                    HouseClass::Can_Build_19(
                                        &raw const (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_28,
                                        ))
                                        .cast_const()),
                                        i,
                                        self.ActLike,
                                    )
                                }) {
                                    if (((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GameToPlay_40,
                                    )) as i32)
                                        == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                                    {
                                        (unsafe {
                                            Sidebar_Glyphx_Add_124(
                                                RTTIType_RTTI_BUILDINGTYPE,
                                                (i as i32),
                                                self.House,
                                                buildable_via_capture,
                                            )
                                        });
                                    } else {
                                        (unsafe {
                                            MapClass::Add_15(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_26,
                                                )),
                                                RTTIType_RTTI_BUILDINGTYPE,
                                                (i as i32),
                                                buildable_via_capture,
                                            )
                                        });
                                    }
                                }
                            }
                            (unsafe {
                                let _value: *mut StructType = &mut i;
                                operator_post_inc_3(_value, 0)
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                        let mut u = UnitType_UNIT_FIRST;
                        'loop_: while ((u as i32) < (UnitType_UNIT_COUNT as i32)) {
                            'for_body: {
                                if (unsafe {
                                    HouseClass::Can_Build_20(
                                        &raw const (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_28,
                                        ))
                                        .cast_const()),
                                        u,
                                        self.ActLike,
                                    )
                                }) {
                                    if (((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GameToPlay_40,
                                    )) as i32)
                                        == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                                    {
                                        (unsafe {
                                            Sidebar_Glyphx_Add_124(
                                                RTTIType_RTTI_UNITTYPE,
                                                (u as i32),
                                                self.House,
                                                buildable_via_capture,
                                            )
                                        });
                                    } else {
                                        (unsafe {
                                            MapClass::Add_15(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_26,
                                                )),
                                                RTTIType_RTTI_UNITTYPE,
                                                (u as i32),
                                                buildable_via_capture,
                                            )
                                        });
                                    }
                                }
                            }
                            (unsafe {
                                let _value: *mut UnitType = &mut u;
                                operator_post_inc_4(_value, 0)
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32) => {
                        let mut f = InfantryType_INFANTRY_FIRST;
                        'loop_: while ((f as i32) < (InfantryType_INFANTRY_COUNT as i32)) {
                            'for_body: {
                                if (unsafe {
                                    HouseClass::Can_Build_21(
                                        &raw const (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_28,
                                        ))
                                        .cast_const()),
                                        f,
                                        self.ActLike,
                                    )
                                }) {
                                    if (((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GameToPlay_40,
                                    )) as i32)
                                        == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                                    {
                                        (unsafe {
                                            Sidebar_Glyphx_Add_124(
                                                RTTIType_RTTI_INFANTRYTYPE,
                                                (f as i32),
                                                self.House,
                                                buildable_via_capture,
                                            )
                                        });
                                    } else {
                                        (unsafe {
                                            MapClass::Add_15(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_26,
                                                )),
                                                RTTIType_RTTI_INFANTRYTYPE,
                                                (f as i32),
                                                buildable_via_capture,
                                            )
                                        });
                                    }
                                }
                            }
                            (unsafe {
                                let _value: *mut InfantryType = &mut f;
                                operator_post_inc_5(_value, 0)
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32) => {
                        let mut a = AircraftType_AIRCRAFT_FIRST;
                        'loop_: while ((a as i32) < (AircraftType_AIRCRAFT_COUNT as i32)) {
                            'for_body: {
                                if (unsafe {
                                    HouseClass::Can_Build_22(
                                        &raw const (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_28,
                                        ))
                                        .cast_const()),
                                        a,
                                        self.ActLike,
                                    )
                                }) {
                                    if (((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GameToPlay_40,
                                    )) as i32)
                                        == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                                    {
                                        (unsafe {
                                            Sidebar_Glyphx_Add_124(
                                                RTTIType_RTTI_AIRCRAFTTYPE,
                                                (a as i32),
                                                self.House,
                                                buildable_via_capture,
                                            )
                                        });
                                    } else {
                                        (unsafe {
                                            MapClass::Add_15(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_26,
                                                )),
                                                RTTIType_RTTI_AIRCRAFTTYPE,
                                                (a as i32),
                                                buildable_via_capture,
                                            )
                                        });
                                    }
                                }
                            }
                            (unsafe {
                                let _value: *mut AircraftType = &mut a;
                                operator_post_inc_6(_value, 0)
                            });
                        }
                        break 'switch;
                    }
                    _ => {}
                }
            };
        }
    }
unsafe fn Fire_Out(&mut self) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
    }
unsafe fn Limbo(&mut self) -> bool {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if !(self.get_IsInLimbo() != 0) {
            'switch: {
                match { ((*self.Class).ToBuild as i32) } {
                    __v if __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32) => {
                        (*self.House).AircraftFactories.postfix_dec();
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32) => {
                        (*self.House).InfantryFactories.postfix_dec();
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                        (*self.House).UnitFactories.postfix_dec();
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_BUILDINGTYPE as i32) => {
                        (*self.House).BuildingFactories.postfix_dec();
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            (*self.House).set_IsRecalcNeeded( (true as u32));
            (unsafe { HouseClass::Recalc_Center(&raw mut (*self.House)) });
            (unsafe {
                let _adjust: i32 = -(unsafe {
                    BuildingClass::Power_Output((self as *mut BuildingClass).cast_const())
                });
                HouseClass::Adjust_Power(&raw mut (*self.House), _adjust)
            });
            (unsafe {
                let _adjust: i32 = -(*self.Class).Drain;
                HouseClass::Adjust_Drain(&raw mut (*self.House), _adjust)
            });
            (unsafe {
                let _adjust: i32 = -((*self.Class).Capacity as i32);
                HouseClass::Adjust_Capacity(&raw mut (*self.House), _adjust, true)
            });
            if ((self.House) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_28))) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)).set_IsToRedraw( 1);
                (unsafe {
                    MapClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                        false,
                    )
                });
            }
            if (self.get_IsOwnedByPlayer() != 0)
                && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30)) != 0))
            {self.set_IsInLimbo( (true as u32));
                (unsafe {
                    MapClass::Recalc(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                    )
                });self.set_IsInLimbo( (false as u32));
            }
        }
        return (unsafe { TechnoClass::Limbo(((self as *mut BuildingClass) as *mut TechnoClass)) });
    }
unsafe fn Fire_Data(&self, _a0: i32) -> FireDataType {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        let mut coord: u32 = (unsafe { self.Center_Coord() });
        let mut dist: i32 = 0;
        'switch: {
            match { ((*self.Class).Type as i32) } {
                __v if __v == (StructType_STRUCT_OBELISK as i32) => {
                    coord = (unsafe { Coord_Move_93(coord, (DirType_DIR_N as i32), 168) });
                    coord = (unsafe { Coord_Move_93(coord, (DirType_DIR_W as i32), 24) });
                    break 'switch;
                }
                __v if __v == (StructType_STRUCT_SAM as i32)
                    || __v == (StructType_STRUCT_TURRET as i32) =>
                {
                    coord = (unsafe { Coord_Move_93(coord, (DirType_DIR_N as i32), 48) });
                    dist = 128;
                    break 'switch;
                }
                _ => {
                    coord = (unsafe { Coord_Move_93(coord, (DirType_DIR_N as i32), 48) });
                    dist = 64;
                    break 'switch;
                }
            }
        };
        return FireDataType {
            Center: coord,
            Distance: dist,
        };
    }
pub unsafe fn Fire_Coord(&self, _a0: i32) -> u32 {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        let mut coord: u32 = (unsafe { self.Center_Coord() });
        'switch: {
            match { ((*self.Class).Type as i32) } {
                __v if __v == (StructType_STRUCT_OBELISK as i32) => {
                    coord = (unsafe { Coord_Move_93(coord, (DirType_DIR_N as i32), 168) });
                    coord = (unsafe { Coord_Move_93(coord, (DirType_DIR_W as i32), 24) });
                    break 'switch;
                }
                __v if __v == (StructType_STRUCT_SAM as i32)
                    || __v == (StructType_STRUCT_TURRET as i32) =>
                {
                    coord = (unsafe { Coord_Move_93(coord, (DirType_DIR_N as i32), 48) });
                    coord = (unsafe {
                        Coord_Move_93(
                            coord,
                            ((unsafe { FacingClass::Current(&raw const self.PrimaryFacing) })
                                as i32),
                            128,
                        )
                    });
                    break 'switch;
                }
                _ => {
                    coord = (unsafe { Coord_Move_93(coord, (DirType_DIR_N as i32), 48) });
                    if (unsafe { Target_Legal_114(self.TarCom) }) {
                        coord = (unsafe {
                            let _coord: u32 = coord;
                            let _x: i32 = ((unsafe {
                                Direction_115(coord, (unsafe { As_Coord_116(self.TarCom) }))
                            }) as i32);
                            Coord_Move_93(_coord, _x, 64)
                        });
                    }
                    break 'switch;
                }
            }
        };
        return (coord);
    }
pub unsafe fn Greatest_Threat(&self, mut threat: ThreatType) -> u16 {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass))) })
            as i32)
            != (StructType_STRUCT_SAM as i32))
        {
            threat = (unsafe {
                let _a: ThreatType = threat;
                operator_bitor_14(
                    _a,
                    (unsafe {
                        let _a: ThreatType = (unsafe {
                            let _a: ThreatType = (unsafe {
                                operator_bitor_14(
                                    ThreatType_THREAT_INFANTRY,
                                    ThreatType_THREAT_BOATS,
                                )
                            });
                            operator_bitor_14(_a, ThreatType_THREAT_VEHICLES)
                        });
                        operator_bitor_14(_a, ThreatType_THREAT_RANGE)
                    }),
                )
            });
            if !((*self.House).get_IsHuman() != 0) {
                threat = (unsafe {
                    let _a: ThreatType = threat;
                    operator_bitor_14(_a, ThreatType_THREAT_BUILDINGS)
                });
            }
        } else {
            threat = (unsafe {
                let _a: ThreatType = threat;
                operator_bitor_14(_a, ThreatType_THREAT_AREA)
            });
        }
        if (((*self.Class).Primary as i32) != (WeaponType_WEAPON_NONE as i32))
            && ((*(unsafe {
                BulletTypeClass::As_Reference(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_104))
                        [((*self.Class).Primary) as usize]
                        .Fires,
                )
            })).get_IsAntiAircraft()
                != 0)
        {
            threat = (unsafe {
                let _a: ThreatType = threat;
                operator_bitor_14(_a, ThreatType_THREAT_AIR)
            });
        }
        return (unsafe {
            TechnoClass::Greatest_Threat(((self as *const BuildingClass) as *const TechnoClass).cast_const(), threat)
        });
    }
unsafe fn Grand_Opening(&mut self, captured: bool) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        (unsafe {
            let _adjust: i32 = (*self.Class).Drain;
            HouseClass::Adjust_Drain(&raw mut (*self.House), _adjust)
        });
        (unsafe {
            let _adjust: i32 = ((*self.Class).Capacity as i32);
            HouseClass::Adjust_Capacity(&raw mut (*self.House), _adjust, false)
        });
        (*self.House).set_IsRecalcNeeded( (true as u32));
        if ((((((unsafe {
            BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
        }) as i32)
            == (StructType_STRUCT_REFINERY as i32))
            && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30)) != 0)))
            && (!(captured)))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_100))))
            && (((!((*self.House).get_IsHuman() != 0)) || ((self.PurchasePrice) == (0)))
                || ((self.PurchasePrice)
                    > (unsafe { BuildingTypeClass::Raw_Cost(&raw const (*self.Class)) })))
        {
            let mut cell: i16 = (unsafe {
                Coord_Cell_92(
                    ((unsafe {
                        Adjacent_Cell_122((unsafe { self.Center_Coord() }), DirType_DIR_SW)
                    }) as u32),
                )
            });
            let mut unit: *mut UnitClass = {
                let mut __p: *mut UnitClass = Box::leak(Box::new(std::mem::zeroed()));
                UnitClass::construct_1(__p, UnitType_UNIT_HARVESTER, (*(*self.House).Class).House);
                __p
            };
            if !(unit).is_null() {
                if !(unsafe {
                    ObjectClass::Unlimbo_5(
                        &raw mut (*(unit as *mut ObjectClass)),
                        (unsafe { Cell_Coord_91(cell) }),
                        DirType_DIR_SW,
                    )
                }) {
                    cell = (unsafe { Nearby_Location_123((unit as *mut TechnoClass)) });
                    if !(unsafe {
                        ObjectClass::Unlimbo_5(
                            &raw mut (*(unit as *mut ObjectClass)),
                            (unsafe { Cell_Coord_91(cell) }),
                            DirType_DIR_SW,
                        )
                    }) {
                        (unsafe {
                            HouseClass::Refund_Money(
                                &raw mut (*self.House),
                                ((unsafe { TechnoTypeClass::Cost_Of(&raw const (*(((*unit).Class) as *const TechnoTypeClass))) })
                                    as u32),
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
                            TechnoTypeClass::Cost_Of(&raw const (*(unsafe { UnitTypeClass::As_Reference(UnitType_UNIT_HARVESTER) } as *const TechnoTypeClass)),
                            )
                        }) as u32),
                    )
                });
            }
        }
        if ((((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_HELIPAD as i32))
            && (!(captured)))
            && (((!((*self.House).get_IsHuman() != 0)) || ((self.PurchasePrice) == (0)))
                || ((self.PurchasePrice)
                    > (unsafe { BuildingTypeClass::Raw_Cost(&raw const (*self.Class)) })))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30)).postfix_inc();
            let mut air: *mut AircraftClass = std::ptr::null_mut();
            if (((*self.House).ActLike as i32) == (HousesType_HOUSE_GOOD as i32)) {
                air = {
                    let mut __p: *mut AircraftClass = Box::leak(Box::new(std::mem::zeroed()));
                    AircraftClass::construct_1(
                        __p,
                        AircraftType_AIRCRAFT_ORCA,
                        (*(*self.House).Class).House,
                    );
                    __p
                };
            } else {
                air = {
                    let mut __p: *mut AircraftClass = Box::leak(Box::new(std::mem::zeroed()));
                    AircraftClass::construct_1(
                        __p,
                        AircraftType_AIRCRAFT_HELICOPTER,
                        (*(*self.House).Class).House,
                    );
                    __p
                };
            }
            if !(air).is_null() {
                (*air).Altitude = 0;
                if (unsafe {
                    let _dir: DirType =
                        (unsafe { AircraftClass::Pose_Dir(&raw const (*(air).cast_const())) });
                    ObjectClass::Unlimbo_5(&raw mut (*(air as *mut ObjectClass)), (unsafe { self.Docking_Coord() }), _dir)
                }) {
                    (unsafe {
                        MissionClass::Assign_Mission(&raw mut (*(air as *mut MissionClass)), MissionType_MISSION_GUARD)
                    });
                    (unsafe {
                        TechnoClass::Transmit_Message_19(
                            &raw mut (*(air as *mut TechnoClass)),
                            RadioMessageType_RADIO_HELLO,
                            ((self as *mut BuildingClass) as *mut TechnoClass),
                        )
                    });
                    (unsafe {
                        TechnoClass::Transmit_Message_21(
                            ((self as *mut BuildingClass) as *mut TechnoClass),
                            RadioMessageType_RADIO_TETHER,
                        )
                    });
                }
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30)).postfix_dec();
        }
    }
unsafe fn Repair(&mut self, control: i32) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        'switch: {
            match { control } {
                __v if __v == -1_i32 => {
                    self.set_IsRepairing( (((self.get_IsRepairing() as i32) == (false as i32)) as u32));
                    break 'switch;
                }
                __v if __v == 1 => {
                    if (self.get_IsRepairing() != 0) {
                        return;
                    }
                    self.set_IsRepairing( (true as u32));
                    break 'switch;
                }
                __v if __v == 0 => {
                    if !(self.get_IsRepairing() != 0) {
                        return;
                    }
                    self.set_IsRepairing( (false as u32));
                    break 'switch;
                }
                _ => {}
            }
        };
        let mut sound: VocType = VocType_VOC_NONE;
        if (self.get_IsRepairing() != 0) {
            if ((self.Strength as i32) == ((*self.Class).MaxStrength as i32)) {
                sound = VocType_VOC_SCOLD;
            } else {
                sound = VocType_VOC_BUTTON;
                (unsafe {
                    TechnoClass::Clicked_As_Target(
                        ((self as *mut BuildingClass) as *mut TechnoClass),
                        (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_28))).Class)
                            .House,
                    )
                });
                self.set_IsWrenchVisible( (true as u32));
            }
        } else {
            sound = VocType_VOC_BUTTON;
        }
        if (unsafe { TechnoClass::Is_Owned_By_Player(((self as *mut BuildingClass) as *mut TechnoClass)) }) {
            (unsafe { Sound_Effect_137((sound as i32), self.Coord) });
        }
    }
unsafe fn Sell_Back(&mut self, control: i32) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if !(unsafe { BuildingTypeClass::Get_Buildup_Data(&raw const (*self.Class)) }).is_null() {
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
                    _ => {}
                }
            };
            if decon {
                (unsafe {
                    MissionClass::Assign_Mission(
                        ((self as *mut BuildingClass) as *mut MissionClass),
                        MissionType_MISSION_DECONSTRUCTION,
                    )
                });
                if (unsafe { TechnoClass::Is_Owned_By_Player(((self as *mut BuildingClass) as *mut TechnoClass)) }) {
                    (unsafe {
                        TechnoClass::Clicked_As_Target(
                            ((self as *mut BuildingClass) as *mut TechnoClass),
                            (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_28)))
                                .Class)
                                .House,
                        )
                    });
                }
            }
            if (unsafe { TechnoClass::Is_Owned_By_Player(((self as *mut BuildingClass) as *mut TechnoClass)) }) {
                (unsafe { Sound_Effect_142((VocType_VOC_BUTTON as i32)) });
            }
        }
    }
unsafe fn What_Action_15(&self, object: *mut ObjectClass) -> ActionType {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        let mut action: ActionType = (unsafe {
            TechnoClass::What_Action_37(((self as *const BuildingClass) as *const TechnoClass).cast_const(), object)
        });
        if ((action as i32) == (ActionType_ACTION_SELF as i32)) {
            if ((*self.Class).get_IsFactory() != 0)
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_28)) == (self.House))
            {
                'switch: {
                    match { ((*self.Class).ToBuild as i32) } {
                        __v if __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32) => {
                            if (((*self.House).AircraftFactories) < (2)) {
                                action = ActionType_ACTION_NONE;
                            } else {
                                action = ActionType_ACTION_TOGGLE_PRIMARY;
                            }
                            break 'switch;
                        }
                        __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32) => {
                            if (((*self.House).InfantryFactories) < (2)) {
                                action = ActionType_ACTION_NONE;
                            } else {
                                action = ActionType_ACTION_TOGGLE_PRIMARY;
                            }
                            break 'switch;
                        }
                        __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                            if (((*self.House).UnitFactories) < (2)) {
                                action = ActionType_ACTION_NONE;
                            } else {
                                action = ActionType_ACTION_TOGGLE_PRIMARY;
                            }
                            break 'switch;
                        }
                        _ => {
                            action = ActionType_ACTION_NONE;
                            break 'switch;
                        }
                    }
                };
            } else {
                action = ActionType_ACTION_NONE;
            }
        }
        if ((action as i32) == (ActionType_ACTION_ATTACK as i32))
            && (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_SAM as i32))
        {
            action = ActionType_ACTION_NONE;
        }
        if ((action as i32) == (ActionType_ACTION_MOVE as i32)) {
            action = ActionType_ACTION_NONE;
        }
        return (action);
    }
unsafe fn What_Action_16(&self, mut cell: i16) -> ActionType {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        let mut action: ActionType = (unsafe {
            TechnoClass::What_Action_38(((self as *const BuildingClass) as *const TechnoClass).cast_const(), cell)
        });
        if ((action as i32) == (ActionType_ACTION_MOVE as i32))
            && ((((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
            }) as i32)
                != (StructType_STRUCT_CONST as i32))
                || (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_65)).get_IsMCVDeploy()
                    != 0)))
        {
            action = ActionType_ACTION_NONE;
        }
        if ((action as i32) == (ActionType_ACTION_ATTACK as i32))
            && (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_SAM as i32))
        {
            action = ActionType_ACTION_NONE;
        }
        return (action);
    }
pub unsafe fn Begin_Mode(this: *mut Self, mut bstate: BStateType) {
        (unsafe { BuildingClass::Validate((this).cast_const()) });
        (*this).QueueBState = bstate;
        if ((((*this).BState as i32) == (BStateType_BSTATE_NONE as i32))
            || ((bstate as i32) == (BStateType_BSTATE_CONSTRUCTION as i32)))
            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30)) != 0)
        {
            (*this).BState = bstate;
            (*this).QueueBState = BStateType_BSTATE_NONE;
            let mut ctrl: *const BuildingTypeClass_AnimControlType =
                (unsafe { BuildingClass::Fetch_Anim_Control(this) });
            let mut rate: i32 = (*ctrl).Rate;
            if ((*(*this).Class).get_IsRegulated() != 0)
                && ((bstate as i32) != (BStateType_BSTATE_CONSTRUCTION as i32))
            {
                rate = (unsafe {
                    GameOptionsClass::Normalize_Delay(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_64)),
                        rate,
                    )
                });
            }
            (unsafe { TechnoClass::Set_Rate((this as *mut TechnoClass), rate) });
            (unsafe { TechnoClass::Set_Stage((this as *mut TechnoClass), (*ctrl).Start) });
        }
    }
pub unsafe fn Read_INI(mut buffer: *mut c_char) {
        let mut b: *mut BuildingClass = std::ptr::null_mut();
        let mut tbuffer: *mut c_char = std::ptr::null_mut();
        let mut bhouse: HousesType = (0 as c_char);
        let mut classid: StructType = (0 as c_char);
        let mut len: i32 = 0_i32;
        let mut cell: i16 = 0_i16;
        let mut buf: [c_char; 128] = [(0 as c_char); 128];
        let mut trigname: *mut c_char = std::ptr::null_mut();
        len = (((cnc_strlen((buffer).cast_const())).wrapping_add(2_usize)) as i32);
        tbuffer = buffer.offset((len) as isize);
        (unsafe {
            WWGetPrivateProfileString_180(
                (unsafe { BuildingClass::INI_Name() }).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ShapeBufferSize_101)) - (len)),
                buffer,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as c_char) as i32)) {
            (unsafe {
                let _retbuffer: *mut c_char = buf.as_mut_ptr();
                let _retlen: i32 = (((::std::mem::size_of::<[c_char; 128]>() as usize)
                    .wrapping_sub(1_usize)) as i32);
                WWGetPrivateProfileString_180(
                    (unsafe { BuildingClass::INI_Name() }).cast_const(),
                    (tbuffer).cast_const(),
                    std::ptr::null(),
                    _retbuffer,
                    _retlen,
                    buffer,
                )
            });
            bhouse = (unsafe {
                HouseTypeClass::From_Name(
                    (unsafe { strtok_181(buf.as_mut_ptr(), c",".as_ptr()) }).cast_const(),
                )
            });
            classid = (unsafe {
                BuildingTypeClass::From_Name(
                    (unsafe { strtok_181(std::ptr::null_mut(), c",".as_ptr()) }).cast_const(),
                )
            });
            if ((bhouse as i32) != (HousesType_HOUSE_NONE as i32))
                && ((classid as i32) != (StructType_STRUCT_NONE as i32))
            {
                let mut strength: i32 = 0_i32;
                let mut facing: DirType = 0_u8;
                strength = (unsafe {
                    cnc_atoi(
                        (unsafe { strtok_181(std::ptr::null_mut(), c",".as_ptr()) }).cast_const(),
                    )
                });
                cell = ((unsafe {
                    cnc_atoi(
                        (unsafe { strtok_181(std::ptr::null_mut(), c",".as_ptr()) }).cast_const(),
                    )
                }) as i16);
                facing = ((unsafe {
                    cnc_atoi(
                        (unsafe { strtok_181(std::ptr::null_mut(), c",".as_ptr()) }).cast_const(),
                    )
                }) as DirType);
                trigname = (unsafe { strtok_181(std::ptr::null_mut(), c",".as_ptr()) });
                if !((unsafe { HouseClass::As_Pointer(bhouse) }).is_null()) {
                    b = {
                        let mut __p: *mut BuildingClass =
                            Box::leak(Box::new(std::mem::zeroed()));
                        BuildingClass::construct_2(__p, classid, bhouse);
                        __p
                    };
                    if !(b).is_null() {
                        if (unsafe { (*b).Unlimbo((unsafe { Cell_Coord_91(cell) }), facing) }) {
                            strength = (if ((strength) < (256)) {
                                (strength)
                            } else {
                                (256)
                            });
                            strength = (unsafe {
                                Fixed_To_Cardinal_110(((*(*b).Class).MaxStrength as i32), strength)
                            });
                            (*b).Strength = (strength as i16);
                            (*b).set_IsALemon( (false as u32));
                            (*b).Trigger =
                                (unsafe { TriggerClass::As_Pointer((trigname).cast_const()) });
                            if !((*b).Trigger).is_null() {
                                (*(*b).Trigger).AttachCount.postfix_inc();
                            }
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
            tbuffer =
                (tbuffer).wrapping_add(
                    (cnc_strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
    }
pub unsafe fn Write_INI(mut buffer: *mut c_char) {
        let mut index: i32 = 0_i32;
        let mut uname: [c_char; 10] = [(0 as c_char); 10];
        let mut buf: [c_char; 127] = [(0 as c_char); 127];
        let mut tbuffer: *mut c_char = std::ptr::null_mut();
        tbuffer = buffer
            .offset((cnc_strlen((buffer).cast_const())) as isize)
            .offset((2) as isize);
        (unsafe {
            let _retlen: i32 =
                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut ShapeBufferSize_101)) as usize)
                    .wrapping_sub(cnc_strlen((buffer).cast_const()))) as i32);
            let _profile: *mut c_char = buffer;
            WWGetPrivateProfileString_180(
                (unsafe { BuildingClass::INI_Name() }).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                _retlen,
                _profile,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as c_char) as i32)) {
            (unsafe {
                WWWritePrivateProfileString_183(
                    (unsafe { BuildingClass::INI_Name() }).cast_const(),
                    (tbuffer).cast_const(),
                    std::ptr::null(),
                    buffer,
                )
            });
            tbuffer =
                (tbuffer).wrapping_add(
                    (cnc_strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                DynamicVectorClass_BuildingClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_36)),
                )
            }))
        {
            'for_body: {
                let mut building: *mut BuildingClass = std::ptr::null_mut();
                building = (*(unsafe {
                    DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_36)),
                        index,
                    )
                }));
                if !((*building).get_IsInLimbo() != 0) {
                    (unsafe {
                        cnc_sprintf(
                            uname.as_mut_ptr(),
                            c"%03d".as_ptr(),
                            Box::new([(index).into()]),
                        )
                    });
                    (unsafe {
                        cnc_sprintf(
                            buf.as_mut_ptr(),
                            c"%s,%s,%d,%u,%d,%s".as_ptr(),
                            Box::new([
                                CrtArg::Str(((*(*(*building).House).Class).IniName).cast_const()),
                                CrtArg::Str(((*(*building).Class).IniName.as_ptr()).cast_const()),
                                (unsafe { TechnoClass::Health_Ratio(&raw const (*(building as *const TechnoClass))) })
                                    .into(),
                                ((unsafe { Coord_Cell_92((*building).Coord) }) as i32).into(),
                                ((unsafe {
                                    FacingClass::Current(&raw const (*building).PrimaryFacing)
                                }) as i32)
                                    .into(),
                                CrtArg::Str(if !((*building).Trigger).is_null() {
                                    (unsafe {
                                        TriggerClass::Get_Name(
                                            &raw const (*((*building).Trigger).cast_const()),
                                        )
                                    })
                                } else {
                                    c"None".as_ptr()
                                })
                            ]),
                        )
                    });
                    (unsafe {
                        WWWritePrivateProfileString_183(
                            (unsafe { BuildingClass::INI_Name() }).cast_const(),
                            (uname.as_mut_ptr()).cast_const(),
                            (buf.as_mut_ptr()).cast_const(),
                            buffer,
                        )
                    });
                }
            }
            index.postfix_inc();
        }
    }
pub unsafe fn As_Target(&self) -> u16 {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        return (unsafe {
            Build_Target_1(
                KindType_KIND_BUILDING,
                (unsafe {
                    DynamicVectorClass_BuildingClass_ptr_::ID(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_36)),
                        ((self as *const BuildingClass) as *const c_void),
                    )
                }),
            )
        });
    }
pub unsafe fn Center_Coord(&self) -> u32 {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        return (unsafe {
            let _coord: u32 = self.Coord;
            let _add: i32 = ((*CenterOffset_108_get_mut())
                [((*self.Class).Size) as usize] as i32);
            Coord_Add_113(_coord, _add)
        });
    }
pub unsafe fn Target_Coord(&self) -> u32 {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        let mut offset: u32 = (*CenterOffset_108_get_mut())
            [((*self.Class).Size) as usize];
        let mut list: *const i16 =
            (unsafe { TechnoClass::Occupy_List_77(((self as *const BuildingClass) as *const TechnoClass)) });
        let mut cell: i16 = (unsafe { Coord_Cell_92(offset) });
        if !(unsafe { Occupy_List_Contains_120(list, cell) }) {
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (*_num_facings_117_get_mut()))
                {
                    'for_body: {
                        let adjcell: i16 = (unsafe {
                            Adjacent_Cell_121(
                                cell,
                                (*_facings_118_get_mut())
                                    [(i) as usize],
                            )
                        });
                        if (unsafe { Occupy_List_Contains_120(list, adjcell) }) {
                            offset = ((unsafe {
                                Coord_Add_113(
                                    offset,
                                    ((*_offsets_119_get_mut())
                                        [(i) as usize] as i32),
                                )
                            }) & (4286644096_u32));
                            break 'loop_;
                        }
                    }
                    i.prefix_inc();
                }
            }
        }
        return (unsafe { Coord_Add_113(self.Coord, (offset as i32)) });
    }
pub unsafe fn Docking_Coord(&self) -> u32 {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass))) })
            as i32)
            == (StructType_STRUCT_HELIPAD as i32))
        {
            return (unsafe {
                Coord_Add_113(self.Coord, ((unsafe { XYP_COORD_102(24, 18) }) as i32))
            });
        }
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass))) })
            as i32)
            == (StructType_STRUCT_AIRSTRIP as i32))
        {
            return (unsafe {
                Coord_Add_113(self.Coord, ((unsafe { XYP_COORD_102(18, 30) }) as i32))
            });
        }
        return (unsafe {
            TechnoClass::Docking_Coord(((self as *const BuildingClass) as *const TechnoClass).cast_const())
        });
    }
pub unsafe fn Can_Fire(&self, mut target: u16, which: i32) -> FireErrorType {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        let canfire: FireErrorType = (unsafe {
            TechnoClass::Can_Fire(((self as *const BuildingClass) as *const TechnoClass).cast_const(), target, which)
        });
        if ((canfire as i32) == (FireErrorType_FIRE_OK as i32)) {
            if ((*self.Class).get_IsTurretEquipped() != 0) {
                if ((unsafe { FacingClass::Is_Rotating(&raw const self.PrimaryFacing) }) != 0) {
                    return (FireErrorType_FIRE_ROTATING);
                }
                let diff: i32 = (unsafe {
                    let _facing: DirType = (unsafe { Direction_112((self.TarCom as i16)) });
                    FacingClass::Difference_12(&raw const self.PrimaryFacing, _facing)
                });
                if ((if ((diff) < (0)) { -(diff) } else { (diff) }) > (8)) {
                    return (FireErrorType_FIRE_FACING);
                }
            }
            if (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_ATOWER as i32))
                && ((unsafe {
                    HouseClass::Power_Fraction(&raw const (*(self.House).cast_const()))
                }) < (256))
            {
                return (FireErrorType_FIRE_BUSY);
            }
            if (((*self.Class).Primary as i32) == (WeaponType_WEAPON_OBELISK_LASER as i32))
                && (!(self.get_IsCharged() != 0))
            {
                return (FireErrorType_FIRE_BUSY);
            }
        }
        return (canfire);
    }
unsafe fn Toggle_Primary(&mut self) -> bool {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (self.get_IsLeader() != 0) {self.set_IsLeader( (false as u32));
        } else {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_36,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut building: *mut BuildingClass = (*(unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_36,
                                )),
                                index,
                            )
                        }));
                        if ((!((*building).get_IsInLimbo() != 0))
                            && (((unsafe { (*building).Owner() }) as i32)
                                == ((unsafe { self.Owner() }) as i32)))
                            && (((*(*building).Class).ToBuild as i32)
                                == ((*self.Class).ToBuild as i32))
                        {
                            (*building).set_IsLeader( (false as u32));
                        }
                    }
                    index.postfix_inc();
                }
            }
            self.set_IsLeader( (true as u32));
            if !((*self.House).get_IsHuman() as *mut HouseClass).is_null() {
                (unsafe { Speak_143(VoxType_VOX_PRIMARY_SELECTED, self.House) });
            }
        }
        (unsafe { self.Mark(MarkType_MARK_CHANGE) });
        return ((self.get_IsLeader()) != 0);
    }
unsafe fn Captured(&mut self, newowner: *mut HouseClass) -> bool {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (unsafe { self.Can_Capture() }) && ((newowner) != (self.House)) {
            'switch: {
                match { ((unsafe { self.Owner() }) as i32) } {
                    __v if __v == (HousesType_HOUSE_GOOD as i32) => {
                        (unsafe { Speak_135(VoxType_VOX_GDI_CAPTURED) });
                        break 'switch;
                    }
                    __v if __v == (HousesType_HOUSE_BAD as i32) => {
                        (unsafe { Speak_135(VoxType_VOX_NOD_CAPTURED) });
                        break 'switch;
                    }
                    _ => {}
                }
            };
            if ((self.House) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_28))) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)).set_IsToRedraw( 1);
                (unsafe {
                    MapClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                        false,
                    )
                });
            }
            if ((*newowner).get_IsHuman() != 0) {
                let object_type: *const TechnoTypeClass =
                    (unsafe { TechnoClass::Techno_Type_Class(((self as *mut BuildingClass) as *mut TechnoClass)) });
                if !(object_type).is_null() {
                    if (((*newowner).ActLike as i32) != ((*self.House).ActLike as i32)) {
                        (unsafe {
                            On_Achievement_Event_140(
                                newowner,
                                c"OPPOSING_BUILDING_CAPTURED".as_ptr(),
                                (*object_type).IniName.as_ptr(),
                            )
                        });
                    } else {
                        (unsafe {
                            On_Achievement_Event_140(
                                newowner,
                                c"BUILDING_CAPTURED".as_ptr(),
                                (*object_type).IniName.as_ptr(),
                            )
                        });
                    }
                }
            }
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_40)) as i32)
                == (GameEnum_GAME_INTERNET as i32))
            {
                (unsafe {
                    UnitTrackerClass::Increment_Unit_Total_4(
                        &raw mut (*(*newowner).CapturedBuildings),
                        ((*self.Class).Type as i32),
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
                let _adjust: i32 = -(*self.Class).Drain;
                HouseClass::Adjust_Drain(&raw mut (*self.House), _adjust)
            });
            let booty: i32 = (unsafe {
                let _adjust: i32 = -((*self.Class).Capacity as i32);
                HouseClass::Adjust_Capacity(&raw mut (*self.House), _adjust, true)
            });
            let mut tech: *mut TechnoClass =
                (unsafe { TechnoClass::Attached_Object(((self as *mut BuildingClass) as *mut TechnoClass)) } as *mut TechnoClass);
            if !(tech).is_null() {
                (unsafe { TechnoClass::Captured(&raw mut (*(tech as *mut TechnoClass)), newowner) });
            }
            tech = (unsafe { RadioClass::Contact_With_Whom(((self as *mut BuildingClass) as *mut RadioClass)) });
            if !(tech).is_null() {
                if ((unsafe {
                    TechnoClass::Transmit_Message_21(
                        ((self as *mut BuildingClass) as *mut TechnoClass),
                        RadioMessageType_RADIO_NEED_TO_MOVE,
                    )
                }) == (RadioMessageType_RADIO_ROGER as i32))
                    && ((unsafe {
                        Distance_141(
                            (unsafe { ObjectClass::Center_Coord(&raw const (*(tech as *const ObjectClass))) }),
                            (unsafe { self.Docking_Coord() }),
                        )
                    }) < (64))
                {
                    (unsafe { TechnoClass::Captured(&raw mut (*(tech as *mut TechnoClass)), newowner) });
                } else {
                    (unsafe {
                        TechnoClass::Transmit_Message_21(
                            ((self as *mut BuildingClass) as *mut TechnoClass),
                            RadioMessageType_RADIO_RUN_AWAY,
                        )
                    });
                    (unsafe {
                        TechnoClass::Transmit_Message_21(
                            ((self as *mut BuildingClass) as *mut TechnoClass),
                            RadioMessageType_RADIO_OVER_OUT,
                        )
                    });
                }
            }
            'switch: {
                match { ((*self.Class).ToBuild as i32) } {
                    __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                        (*self.House).UnitFactories.postfix_dec();
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32) => {
                        (*self.House).InfantryFactories.postfix_dec();
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_BUILDINGTYPE as i32) => {
                        (*self.House).BuildingFactories.postfix_dec();
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32) => {
                        (*self.House).AircraftFactories.postfix_dec();
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            (*self.House).set_IsRecalcNeeded( (true as u32));
            (*newowner).set_IsRecalcNeeded( (true as u32));
            let oldowner: *mut HouseClass = self.House;
            self.set_IsCaptured( (true as u32));
            (unsafe { TechnoClass::Captured(((self as *mut BuildingClass) as *mut TechnoClass), newowner) });
            (unsafe { HouseClass::Recalc_Center(&raw mut (*oldowner)) });
            (unsafe { HouseClass::Recalc_Center(&raw mut (*self.House)) });
            let mut bib: SmudgeType = (0 as c_char);
            let mut cell: i16 = (unsafe { Coord_Cell_92(self.Coord) });
            if (unsafe {
                BuildingTypeClass::Bib_And_Offset(&raw const (*self.Class), &mut bib, &mut cell)
            }) {
                let smudge: *mut SmudgeClass = {
                    let mut __p: *mut SmudgeClass = Box::leak(Box::new(std::mem::zeroed()));
                    SmudgeClass::construct_1(__p, bib);
                    __p
                };
                if !(smudge).is_null() {
                    (unsafe { SmudgeClass::Disown(&raw mut (*smudge), cell) });
                    {
                        let mut __p = smudge;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
                {
                    let mut __p: *mut SmudgeClass = Box::leak(Box::new(std::mem::zeroed()));
                    SmudgeClass::construct_2(
                        __p,
                        bib,
                        (unsafe { Cell_Coord_91(cell) }),
                        (*(*self.House).Class).House,
                    );
                    __p
                };
            }
            'switch: {
                match { ((*self.Class).ToBuild as i32) } {
                    __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                        (*self.House).UnitFactories.postfix_inc();
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32) => {
                        (*self.House).InfantryFactories.postfix_inc();
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_BUILDINGTYPE as i32) => {
                        (*self.House).BuildingFactories.postfix_inc();
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32) => {
                        (*self.House).AircraftFactories.postfix_inc();
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            self.set_IsRepairing( (false as u32));
            (unsafe { self.Grand_Opening(true) });
            (unsafe { HouseClass::Harvested(&raw mut (*self.House), booty) });
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_40)) as i32)
                == (GameEnum_GAME_GLYPHX_MULTIPLAYER as i32))
                && ((*self.House).get_IsHuman() != 0)
            {
                (unsafe { self.Look(false) });
            } else {
                if ((self.House) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_28)))
                {
                    (unsafe { self.Look(false) });
                }
            }
            if !(oldowner).is_null() {
                (unsafe { HouseClass::Check_Pertinent_Structures(&raw mut (*oldowner)) });
            }
            return (true);
        }
        return (false);
    }
pub unsafe fn Sort_Y(&self) -> u32 {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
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
        return (unsafe {
            let _coord: u32 = (unsafe { self.Center_Coord() });
            let _add: i32 = ((unsafe {
                XY_Coord_90(
                    0,
                    (((unsafe { BuildingTypeClass::Height(&raw const (*self.Class)) }) * (256))
                        / (3)),
                )
            }) as i32);
            Coord_Add_113(_coord, _add)
        });
    }
unsafe fn Can_Enter_Cell(&self, mut cell: i16, _a1: FacingType) -> MoveType {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass))) })
            as i32)
            == (StructType_STRUCT_CONST as i32))
            && (self.get_IsDown() != 0)
        {
            return (if (unsafe {
                CellClass::Is_Generally_Clear(
                    &raw const (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                            cell,
                        )
                    })),
                )
            }) {
                MoveType_MOVE_OK
            } else {
                MoveType_MOVE_NO
            });
        }
        return (if (unsafe { TechnoTypeClass::Legal_Placement(&raw const (*(self.Class as *const TechnoTypeClass)), cell) }) {
            MoveType_MOVE_OK
        } else {
            MoveType_MOVE_NO
        });
    }
pub unsafe fn Can_Demolish(&self) -> bool {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        if ((*self.Class).get_IsUnsellable() != 0) {
            return (false);
        }
        if (((!(unsafe { BuildingTypeClass::Get_Buildup_Data(&raw const (*self.Class)) })
            .is_null())
            && ((self.BState as i32) != (BStateType_BSTATE_CONSTRUCTION as i32)))
            && ((self.Mission as i32) != (MissionType_MISSION_DECONSTRUCTION as i32)))
            && ((self.Mission as i32) != (MissionType_MISSION_CONSTRUCTION as i32))
        {
            if (((unsafe {
                BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
            }) as i32)
                == (StructType_STRUCT_REFINERY as i32))
                && (unsafe { RadioClass::Is_Something_Attached(((self as *const BuildingClass) as *const RadioClass)) })
            {
                return (false);
            }
            return (true);
        }
        return (false);
    }
pub unsafe fn Can_Demolish_Unit(&self) -> bool {
        return (((((unsafe {
            BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
        }) as i32)
            == (StructType_STRUCT_REPAIR as i32))
            && (unsafe { RadioClass::In_Radio_Contact(((self as *const BuildingClass) as *const RadioClass)) }))
            && ((unsafe {
                let _other: *const TechnoClass =
                    (unsafe { RadioClass::Contact_With_Whom(((self as *const BuildingClass) as *const RadioClass)) })
                        .cast_const();
                TechnoClass::Distance_64(((self as *const BuildingClass) as *const TechnoClass), _other)
            }) < (128)));
    }
pub unsafe fn Can_Capture(&self) -> bool {
        let mut can_capture: bool = ((*self.Class).get_IsCaptureable() != 0)
            && ((self.Mission as i32) != (MissionType_MISSION_DECONSTRUCTION as i32));
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_40)) as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            if ((!((*self.House).get_IsHuman() != 0)) && (!((self.Trigger).is_null())))
                && (((*self.Trigger).Action as i32)
                    == (TriggerClass_TriggerActionEnum_ACTION_WINLOSE as i32))
            {
                can_capture = true;
            }
        }
        return (can_capture);
    }
pub unsafe fn Mission_Guard(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (((*self.Class).Primary as i32) != (WeaponType_WEAPON_NONE as i32)) {
            self.set_IsReadyToCommence( (true as u32));
            if !(unsafe { Target_Legal_114(self.TarCom) }) {
                let mut threat: ThreatType = ThreatType_THREAT_NORMAL;
                (unsafe {
                    let _target: u16 = (unsafe { self.Greatest_Threat(threat) });
                    self.Assign_Target(_target)
                });
            }
            if (unsafe { Target_Legal_114(self.TarCom) }) {
                (unsafe {
                    MissionClass::Assign_Mission(
                        ((self as *mut BuildingClass) as *mut MissionClass),
                        MissionType_MISSION_ATTACK,
                    )
                });
                return (1);
            }
        } else {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*INITIAL_ENTRY_1_163_get_mut()) =>
                    {
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_IDLE,
                            )
                        });
                        self.Status = ((*IDLE_1_164_get_mut())
                            as c_char);
                        break 'switch;
                    }
                    __v if __v == (*IDLE_1_164_get_mut()) => {
                        if (((((((unsafe {
                            BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                        }) as i32)
                            == (StructType_STRUCT_REPAIR as i32))
                            && (unsafe {
                                RadioClass::In_Radio_Contact(((self as *mut BuildingClass) as *mut RadioClass))
                            }))
                            && (unsafe {
                                TechnoClass::Is_Techno(
                                    &raw const (*(unsafe {
                                        RadioClass::Contact_With_Whom(((self as *mut BuildingClass) as *mut RadioClass))
                                    })
                                    .cast_const()),
                                )
                            }))
                            && (((*((unsafe {
                                RadioClass::Contact_With_Whom(((self as *mut BuildingClass) as *mut RadioClass))
                            }) as *mut TechnoClass))
                                .Mission as i32)
                                == (MissionType_MISSION_ENTER as i32)))
                            && ((unsafe {
                                let _other: *const TechnoClass = (unsafe {
                                    RadioClass::Contact_With_Whom(((self as *mut BuildingClass) as *mut RadioClass))
                                })
                                .cast_const();
                                TechnoClass::Distance_64(((self as *mut BuildingClass) as *mut TechnoClass), _other)
                            }) < (64)))
                            && ((unsafe {
                                TechnoClass::Transmit_Message_21(
                                    ((self as *mut BuildingClass) as *mut TechnoClass),
                                    RadioMessageType_RADIO_NEED_TO_MOVE,
                                )
                            }) == (RadioMessageType_RADIO_ROGER as i32))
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
                    _ => {}
                }
            };
            return ((15) * (5));
        }
        return ((15) / (2));
    }
pub unsafe fn Mission_Construction(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*INITIAL_2_165_get_mut()) => {
                    (unsafe {
                        BuildingClass::Begin_Mode(
                            (self as *mut BuildingClass),
                            BStateType_BSTATE_CONSTRUCTION,
                        )
                    });
                    (unsafe {
                        TechnoClass::Transmit_Message_21(
                            ((self as *mut BuildingClass) as *mut TechnoClass),
                            RadioMessageType_RADIO_BUILDING,
                        )
                    });
                    if (unsafe { TechnoClass::Is_Owned_By_Player(((self as *mut BuildingClass) as *mut TechnoClass)) }) {
                        (unsafe {
                            Sound_Effect_137((VocType_VOC_CONSTRUCTION as i32), self.Coord)
                        });
                    }
                    self.Status = ((*DURING_2_166_get_mut())
                        as c_char);
                    break 'switch;
                }
                __v if __v == (*DURING_2_166_get_mut()) => {
                    if (self.get_IsReadyToCommence() != 0) {
                        (unsafe {
                            TechnoClass::Transmit_Message_21(
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                RadioMessageType_RADIO_COMPLETE,
                            )
                        });
                        (unsafe {
                            TechnoClass::Transmit_Message_21(
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                RadioMessageType_RADIO_OVER_OUT,
                            )
                        });
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_IDLE,
                            )
                        });
                        if (((unsafe {
                            BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass)))
                        }) as i32)
                            != (StructType_STRUCT_CONST as i32))
                            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_40))
                                as i32)
                                != (GameEnum_GAME_NORMAL as i32))
                        {
                            (unsafe { self.Grand_Opening(false) });
                        }
                        (unsafe {
                            MissionClass::Assign_Mission(
                                ((self as *mut BuildingClass) as *mut MissionClass),
                                MissionType_MISSION_GUARD,
                            )
                        });
                        self.PrimaryFacing = {
                            let mut __v: FacingClass = std::mem::zeroed();
                            FacingClass::construct_1(&raw mut __v, (*self.Class).StartFace);
                            __v
                        };
                    }
                    break 'switch;
                }
                _ => {}
            }
        };
        return (1);
    }
pub unsafe fn Mission_Deconstruction(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        (unsafe { self.Repair(0) });
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*INITIAL_3_167_get_mut()) => {
                    if (unsafe { self.Can_Demolish_Unit() })
                        && ((unsafe {
                            TechnoClass::Transmit_Message_21(
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                RadioMessageType_RADIO_NEED_TO_MOVE,
                            )
                        }) == (RadioMessageType_RADIO_ROGER as i32))
                    {
                        let mut tech: *mut TechnoClass = (unsafe {
                            RadioClass::Contact_With_Whom(((self as *mut BuildingClass) as *mut RadioClass))
                        });
                        (unsafe {
                            TechnoClass::Transmit_Message_21(
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                RadioMessageType_RADIO_OVER_OUT,
                            )
                        });
                        (unsafe { TechnoClass::Sell_Back(&raw mut (*(tech as *mut TechnoClass)), 1) });
                        self.set_IsReadyToCommence( (true as u32));
                        (unsafe {
                            MissionClass::Assign_Mission(
                                ((self as *mut BuildingClass) as *mut MissionClass),
                                MissionType_MISSION_GUARD,
                            )
                        });
                        return (1);
                    }
                    self.set_IsReadyToCommence( (false as u32));
                    (unsafe {
                        TechnoClass::Transmit_Message_21(
                            ((self as *mut BuildingClass) as *mut TechnoClass),
                            RadioMessageType_RADIO_RUN_AWAY,
                        )
                    });
                    self.Status = ((*HOLDING_3_168_get_mut())
                        as c_char);
                    break 'switch;
                }
                __v if __v == (*HOLDING_3_168_get_mut()) => {
                    if !(self.get_IsTethered() != 0) {
                        if ((!(unsafe { Target_Legal_114(self.ArchiveTarget) }))
                            || (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_65)).get_IsMCVDeploy()
                                != 0)))
                            || (((unsafe {
                                BuildingClass::to_StructType(
                                    &raw const (*(self as *mut BuildingClass)),
                                )
                            }) as i32)
                                != (StructType_STRUCT_CONST as i32))
                        {
                            let mut divisor: i32 = 200;
                            if (self.get_IsCaptured() != 0) {
                                divisor *= 2;
                            }
                            let mut count: i32 = (((unsafe {
                                BuildingTypeClass::Raw_Cost(&raw const (*self.Class))
                            }) + ((divisor) - (1)))
                                / (divisor));
                            let mut engine: bool = false;
                            count = (unsafe { Bound_129(count, 1, 5) });
                            'loop_: while (count != 0) {
                                let mut typ: InfantryType = (unsafe { self.Crew_Type() });
                                'loop__2: while ((typ as i32) == (InfantryType_INFANTRY_E7 as i32))
                                    && (engine)
                                {
                                    typ = (unsafe { self.Crew_Type() });
                                }
                                if ((typ as i32) == (InfantryType_INFANTRY_E7 as i32)) {
                                    engine = true;
                                }
                                let infantry: *mut InfantryClass = {
                                    let mut __p: *mut InfantryClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    InfantryClass::construct_1(
                                        __p,
                                        typ,
                                        (*(*self.House).Class).House,
                                    );
                                    __p
                                };
                                if !(infantry).is_null() {
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_30,
                                    ))
                                    .postfix_inc();
                                    let mut coord: u32 = (unsafe {
                                        Coord_Add_113(
                                            (unsafe { self.Center_Coord() }),
                                            ((unsafe { XYP_COORD_102(0, -12_i32) }) as i32),
                                        )
                                    });
                                    coord = (unsafe {
                                        let _coord: u32 = coord;
                                        CellClass::Closest_Free_Spot(
                                            &raw const (*(unsafe {
                                                MapClass::operator_index_2(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Map_26,
                                                    )),
                                                    (unsafe { Coord_Cell_92(coord) }),
                                                )
                                            })),
                                            _coord,
                                            false,
                                        )
                                    });
                                    if (unsafe {
                                        ObjectClass::Unlimbo_5(
                                            &raw mut (*(infantry as *mut ObjectClass)),
                                            coord,
                                            DirType_DIR_N,
                                        )
                                    }) {
                                        if ((*(*infantry).Class).get_IsNominal() != 0) {
                                            (*infantry).set_IsTechnician( (true as u32));
                                        }
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ScenarioInit_30,
                                        ))
                                        .postfix_dec();
                                        (unsafe {
                                            FootClass::Scatter_3(&raw mut (*(infantry as *mut FootClass)), 0_u32, true)
                                        });
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ScenarioInit_30,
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
                                        &mut *&raw mut ScenarioInit_30,
                                    ))
                                    .postfix_dec();
                                }
                                count.postfix_dec();
                            }
                        }
                        (unsafe { Sound_Effect_137((VocType_VOC_CASHTURN as i32), self.Coord) });
                        'loop_: while !(unsafe {
                            TechnoClass::Attached_Object(((self as *mut BuildingClass) as *mut TechnoClass))
                        })
                        .is_null()
                        {
                            let obj: *mut FootClass = (unsafe {
                                TechnoClass::Detach_Object(((self as *mut BuildingClass) as *mut TechnoClass))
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
                            TechnoClass::Transmit_Message_21(
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                RadioMessageType_RADIO_OVER_OUT,
                            )
                        });
                        self.Status =
                            ((*DURING_3_169_get_mut())
                                as c_char);
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_CONSTRUCTION,
                            )
                        });
                        self.set_IsReadyToCommence( (false as u32));
                        self.set_IsSurvivorless( (true as u32));
                        break 'switch;
                    }
                    (unsafe {
                        TechnoClass::Transmit_Message_21(
                            ((self as *mut BuildingClass) as *mut TechnoClass),
                            RadioMessageType_RADIO_RUN_AWAY,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (*DURING_3_169_get_mut()) => {
                    if (self.get_IsReadyToCommence() != 0) {
                        if (((unsafe { Target_Legal_114(self.ArchiveTarget) })
                            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_65)).get_IsMCVDeploy()
                                != 0))
                            && (((unsafe {
                                BuildingClass::to_StructType(
                                    &raw const (*(self as *mut BuildingClass)),
                                )
                            }) as i32)
                                == (StructType_STRUCT_CONST as i32)))
                            && ((*self.House).get_IsHuman() != 0)
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30))
                                .postfix_inc();
                            let mut unit: *mut UnitClass = {
                                let mut __p: *mut UnitClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                UnitClass::construct_1(
                                    __p,
                                    UnitType_UNIT_MCV,
                                    (*(*self.House).Class).House,
                                );
                                __p
                            };
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30))
                                .postfix_dec();
                            if !(unit).is_null() {
                                let mut ratio: i32 = ((unsafe {
                                    TechnoClass::Health_Ratio(((self as *mut BuildingClass) as *mut TechnoClass))
                                }) as i32);
                                let money: i32 = (unsafe { self.Refund_Amount() });
                                let arch: u16 = self.ArchiveTarget;
                                let place: u32 = (unsafe {
                                    Coord_Snap_170(
                                        ((unsafe { Adjacent_Cell_122(self.Coord, DirType_DIR_SE) })
                                            as u32),
                                    )
                                });
                                (unsafe {
                                    AbstractClass::Delete_This(((self as *mut BuildingClass) as *mut AbstractClass))
                                });
                                if (unsafe {
                                    ObjectClass::Unlimbo_5(&raw mut (*(unit as *mut ObjectClass)), place, DirType_DIR_SW)
                                }) {
                                    (*unit).Strength = ((unsafe {
                                        Fixed_To_Cardinal_110(
                                            ((*(unsafe {
                                                TechnoClass::Class_Of(&raw const (*(unit as *const TechnoClass)))
                                            }))
                                            .MaxStrength
                                                as i32),
                                            ratio,
                                        )
                                    })
                                        as i16);
                                    if (unsafe { Target_Legal_114(arch) }) {
                                        (unsafe {
                                            TechnoClass::Assign_Destination(&raw mut (*(unit as *mut TechnoClass)), arch)
                                        });
                                        (unsafe {
                                            MissionClass::Assign_Mission(
                                                &raw mut (*(unit as *mut MissionClass)),
                                                MissionType_MISSION_MOVE,
                                            )
                                        });
                                    }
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
                                    let _money: u32 = ((unsafe { self.Refund_Amount() }) as u32);
                                    HouseClass::Refund_Money(&raw mut (*self.House), _money)
                                });
                                (unsafe {
                                    AbstractClass::Delete_This(((self as *mut BuildingClass) as *mut AbstractClass))
                                });
                            }
                        } else {
                            self.WhoLastHurtMe = HousesType_HOUSE_NONE;
                            (unsafe {
                                TechnoClass::Record_The_Kill(
                                    ((self as *mut BuildingClass) as *mut TechnoClass),
                                    std::ptr::null_mut(),
                                )
                            });
                            (unsafe {
                                let _money: u32 = ((unsafe { self.Refund_Amount() }) as u32);
                                HouseClass::Refund_Money(&raw mut (*self.House), _money)
                            });
                            (unsafe { self.Limbo() });
                            if !(self.House).is_null() {
                                (unsafe {
                                    HouseClass::Check_Pertinent_Structures(&raw mut (*self.House))
                                });
                            }
                            (unsafe { AbstractClass::Delete_This(((self as *mut BuildingClass) as *mut AbstractClass)) });
                        }
                        (*self.House).set_IsRecalcNeeded( (true as u32));
                    }
                    break 'switch;
                }
                _ => {}
            }
        };
        return (1);
    }
pub unsafe fn Mission_Attack(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_SAM as i32))
        {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v == (SAMState_SAM_UNDERGROUND as i32) => {
                        self.set_IsReadyToCommence( (true as u32));
                        if (unsafe { Target_Legal_114(self.TarCom) }) {
                            (unsafe { TechnoClass::Set_Rate(((self as *mut BuildingClass) as *mut TechnoClass), 2) });
                            (unsafe { TechnoClass::Set_Stage(((self as *mut BuildingClass) as *mut TechnoClass), 0) });
                            self.Status = (SAMState_SAM_RISING as c_char);
                            return (1);
                        } else {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    ((self as *mut BuildingClass) as *mut MissionClass),
                                    MissionType_MISSION_GUARD,
                                )
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == (SAMState_SAM_RISING as i32) => {
                        if ((unsafe { TechnoClass::Fetch_Stage(((self as *mut BuildingClass) as *mut TechnoClass)) })
                            == (15))
                        {
                            (unsafe { TechnoClass::Set_Rate(((self as *mut BuildingClass) as *mut TechnoClass), 0) });
                            self.PrimaryFacing = {
                                let mut __v: FacingClass = std::mem::zeroed();
                                FacingClass::construct_1(&raw mut __v, DirType_DIR_N);
                                __v
                            };
                            if !(unsafe { Target_Legal_114(self.TarCom) }) {
                                self.Status = (SAMState_SAM_LOWERING as c_char);
                            } else {
                                self.Status = (SAMState_SAM_READY as c_char);
                            }
                        }
                        return (1);
                    }
                    __v if __v == (SAMState_SAM_READY as i32) => {
                        if ((!(unsafe { Target_Legal_114(self.TarCom) }))
                            || (!(unsafe { Is_Target_Aircraft_156(self.TarCom) })))
                            || (((*(unsafe { As_Aircraft_157(self.TarCom) })).Altitude) == (0))
                        {
                            (unsafe { self.Assign_Target((0_u16)) });
                            self.Status = (SAMState_SAM_LOCKING as c_char);
                            return (15);
                        } else {
                            if !((unsafe {
                                FacingClass::Is_Rotating(&raw const self.PrimaryFacing)
                            }) != 0)
                            {
                                let mut facing: DirType =
                                    (unsafe { Direction_112((self.TarCom as i16)) });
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
                        if ((!(unsafe { Target_Legal_114(self.TarCom) }))
                            || (!(unsafe { Is_Target_Aircraft_156(self.TarCom) })))
                            || (((*(unsafe { As_Aircraft_157(self.TarCom) })).Altitude) == (0))
                        {
                            (unsafe { self.Assign_Target((0_u16)) });
                            self.Status = (SAMState_SAM_LOCKING as c_char);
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
                                self.Status = (SAMState_SAM_LOCKING as c_char);
                            } else {
                                if ((error as i32) == (FireErrorType_FIRE_FACING as i32)) {
                                    self.Status = (SAMState_SAM_READY as c_char);
                                } else {
                                    if ((error as i32) == (FireErrorType_FIRE_OK as i32)) {
                                        (unsafe {
                                            let _target: u16 = self.TarCom;
                                            self.Fire_At(_target, 0)
                                        });
                                        self.Status = (SAMState_SAM_READY2 as c_char);
                                        return (1);
                                    }
                                }
                            }
                        }
                        return (1);
                    }
                    __v if __v == (SAMState_SAM_READY2 as i32) => {
                        if ((!(unsafe { Target_Legal_114(self.TarCom) }))
                            || (!(unsafe { Is_Target_Aircraft_156(self.TarCom) })))
                            || (((*(unsafe { As_Aircraft_157(self.TarCom) })).Altitude) == (0))
                        {
                            (unsafe { self.Assign_Target((0_u16)) });
                            self.Status = (SAMState_SAM_LOCKING as c_char);
                            return (15);
                        } else {
                            if !((unsafe {
                                FacingClass::Is_Rotating(&raw const self.PrimaryFacing)
                            }) != 0)
                            {
                                let mut facing: DirType =
                                    (unsafe { Direction_112((self.TarCom as i16)) });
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
                                    self.Status = (SAMState_SAM_FIRING2 as c_char);
                                }
                            }
                        }
                        return (1);
                    }
                    __v if __v == (SAMState_SAM_FIRING2 as i32) => {
                        if ((!(unsafe { Target_Legal_114(self.TarCom) }))
                            || (!(unsafe { Is_Target_Aircraft_156(self.TarCom) })))
                            || (((*(unsafe { As_Aircraft_157(self.TarCom) })).Altitude) == (0))
                        {
                            (unsafe { self.Assign_Target((0_u16)) });
                            self.Status = (SAMState_SAM_LOCKING as c_char);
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
                                self.Status = (SAMState_SAM_LOCKING as c_char);
                            } else {
                                if ((error as i32) == (FireErrorType_FIRE_FACING as i32)) {
                                    self.Status = (SAMState_SAM_READY2 as c_char);
                                } else {
                                    if ((error as i32) == (FireErrorType_FIRE_OK as i32)) {
                                        (unsafe {
                                            let _target: u16 = self.TarCom;
                                            self.Fire_At(_target, 0)
                                        });
                                        self.Status = (SAMState_SAM_LOCKING as c_char);
                                        return ((15) * (3));
                                    }
                                }
                            }
                        }
                        return (1);
                    }
                    __v if __v == (SAMState_SAM_LOCKING as i32) => {
                        if !((unsafe { FacingClass::Is_Rotating(&raw const self.PrimaryFacing) })
                            != 0)
                        {
                            if (((unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) })
                                as i32)
                                == (DirType_DIR_N as i32))
                            {
                                (unsafe { TechnoClass::Set_Rate(((self as *mut BuildingClass) as *mut TechnoClass), 2) });
                                (unsafe {
                                    TechnoClass::Set_Stage(((self as *mut BuildingClass) as *mut TechnoClass), 48)
                                });
                                self.Status = (SAMState_SAM_LOWERING as c_char);
                            } else {
                                (unsafe {
                                    FacingClass::Set_Desired(
                                        &raw mut self.PrimaryFacing,
                                        DirType_DIR_N,
                                    )
                                });
                            }
                        }
                        return (1);
                    }
                    __v if __v == (SAMState_SAM_LOWERING as i32) => {
                        if ((unsafe { TechnoClass::Fetch_Stage(((self as *mut BuildingClass) as *mut TechnoClass)) })
                            >= (63))
                        {
                            (unsafe { TechnoClass::Set_Rate(((self as *mut BuildingClass) as *mut TechnoClass), 0) });
                            (unsafe { TechnoClass::Set_Stage(((self as *mut BuildingClass) as *mut TechnoClass), 0) });
                            self.Status = (SAMState_SAM_UNDERGROUND as c_char);
                            return (15);
                        } else {
                            if ((unsafe { TechnoClass::Fetch_Rate(((self as *mut BuildingClass) as *mut TechnoClass)) })
                                == (0))
                            {
                                (unsafe { TechnoClass::Set_Rate(((self as *mut BuildingClass) as *mut TechnoClass), 2) });
                            }
                        }
                        return (1);
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
        } else {
            self.set_IsReadyToCommence( (true as u32));
            'switch: {
                match {
                    ((unsafe {
                        let _target: u16 = self.TarCom;
                        self.Can_Fire(_target, 0)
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
                        (unsafe { MissionClass::Commence(((self as *mut BuildingClass) as *mut MissionClass)) });
                        break 'switch;
                    }
                    __v if __v == (FireErrorType_FIRE_FACING as i32) => {
                        (unsafe {
                            let _facing: DirType = (unsafe { Direction_112((self.TarCom as i16)) });
                            FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
                        });
                        return (2);
                    }
                    __v if __v == (FireErrorType_FIRE_REARM as i32)
                        || __v == (FireErrorType_FIRE_BUSY as i32) =>
                    {
                        return (1);
                    }
                    __v if __v == (FireErrorType_FIRE_CLOAKED as i32) => {
                        (unsafe { TechnoClass::Do_Uncloak(((self as *mut BuildingClass) as *mut TechnoClass)) });
                        break 'switch;
                    }
                    __v if __v == (FireErrorType_FIRE_OK as i32) => {
                        (unsafe {
                            let _target: u16 = self.TarCom;
                            self.Fire_At(_target, 0)
                        });
                        return (1);
                    }
                    _ => {}
                }
            };
        }
        return (15);
    }
pub unsafe fn Mission_Harvest(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (*INITIAL_4_158_get_mut()) => {
                    (unsafe {
                        BuildingClass::Begin_Mode(
                            (self as *mut BuildingClass),
                            BStateType_BSTATE_ACTIVE,
                        )
                    });
                    self.Status =
                        ((*WAIT_FOR_DOCK_4_159_get_mut())
                            as c_char);
                    break 'switch;
                }
                __v if __v
                    == (*WAIT_FOR_DOCK_4_159_get_mut()) =>
                {
                    if (self.get_IsReadyToCommence() != 0) {
                        self.set_IsReadyToCommence( (false as u32));
                        self.Status =
                            ((*MIDDLE_4_160_get_mut())
                                as c_char);
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_AUX1,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (*MIDDLE_4_160_get_mut()) => {
                    if (self.get_IsReadyToCommence() != 0) {
                        self.set_IsReadyToCommence( (false as u32));
                        let old: bool =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_65)).IsScatter;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_65)).IsScatter =
                            true;
                        (unsafe {
                            CellClass::Incoming_11(
                                &raw mut (*(unsafe {
                                    MapClass::operator_index_2(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_26,
                                        )),
                                        (unsafe {
                                            Adjacent_Cell_122(
                                                ((unsafe {
                                                    Coord_Cell_92((unsafe { self.Center_Coord() }))
                                                })
                                                    as u32),
                                                DirType_DIR_SW,
                                            )
                                        }),
                                    )
                                })),
                                0,
                                true,
                            )
                        });
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_65)).IsScatter =
                            old;
                        let techno: *mut FootClass =
                            (unsafe { TechnoClass::Attached_Object(((self as *mut BuildingClass) as *mut TechnoClass)) });
                        if !(techno).is_null() {
                            let bail: i32 =
                                (unsafe { FootClass::Offload_Tiberium_Bail(&raw mut (*(techno as *mut FootClass))) });
                            if (bail != 0) {
                                (unsafe { HouseClass::Harvested(&raw mut (*self.House), bail) });
                                if (unsafe { FootClass::Tiberium_Load(&raw mut (*(techno as *mut FootClass))) }) {
                                    return (1);
                                }
                            }
                        }
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_AUX2,
                            )
                        });
                        self.Status = ((*WAIT_FOR_UNDOCK_4_161_get_mut()) as c_char);
                    }
                    break 'switch;
                }
                __v if __v
                    == (*WAIT_FOR_UNDOCK_4_161_get_mut()) =>
                {
                    if (self.get_IsReadyToCommence() != 0) {
                        (unsafe {
                            let _base: *mut TechnoClass = (unsafe {
                                TechnoClass::Detach_Object(((self as *mut BuildingClass) as *mut TechnoClass))
                            } as *mut TechnoClass);
                            self.Exit_Object(_base)
                        });
                        (unsafe {
                            MissionClass::Assign_Mission(
                                ((self as *mut BuildingClass) as *mut MissionClass),
                                MissionType_MISSION_GUARD,
                            )
                        });
                    }
                    break 'switch;
                }
                _ => {}
            }
        };
        return (1);
    }
pub unsafe fn Mission_Repair(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_CONST as i32))
        {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*INITIAL_5_149_get_mut()) =>
                    {
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_ACTIVE,
                            )
                        });
                        self.Status =
                            ((*DURING_5_150_get_mut())
                                as c_char);
                        break 'switch;
                    }
                    __v if __v
                        == (*DURING_5_150_get_mut()) =>
                    {
                        if !(unsafe { RadioClass::In_Radio_Contact(((self as *mut BuildingClass) as *mut RadioClass)) })
                        {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    ((self as *mut BuildingClass) as *mut MissionClass),
                                    MissionType_MISSION_GUARD,
                                )
                            });
                        }
                        break 'switch;
                    }
                    _ => {}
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
                    __v if __v
                        == (*INITIAL_6_151_get_mut()) =>
                    {
                        if !(unsafe { RadioClass::In_Radio_Contact(((self as *mut BuildingClass) as *mut RadioClass)) })
                        {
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
                        self.set_IsReadyToCommence( (false as u32));
                        if ((unsafe {
                            TechnoClass::Transmit_Message_21(
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                RadioMessageType_RADIO_NEED_TO_MOVE,
                            )
                        }) == (RadioMessageType_RADIO_ROGER as i32))
                            && ((unsafe {
                                let _other: *const TechnoClass = (unsafe {
                                    RadioClass::Contact_With_Whom(((self as *mut BuildingClass) as *mut RadioClass))
                                })
                                .cast_const();
                                TechnoClass::Distance_64(((self as *mut BuildingClass) as *mut TechnoClass), _other)
                            }) < (16))
                        {
                            self.Status =
                                ((*IDLE_6_152_get_mut())
                                    as c_char);
                            return ((15) / (4));
                        }
                        break 'switch;
                    }
                    __v if __v == (*IDLE_6_152_get_mut()) => {
                        if !(unsafe { RadioClass::In_Radio_Contact(((self as *mut BuildingClass) as *mut RadioClass)) })
                        {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    ((self as *mut BuildingClass) as *mut MissionClass),
                                    MissionType_MISSION_GUARD,
                                )
                            });
                            return (1);
                        }
                        if ((unsafe {
                            TechnoClass::Transmit_Message_21(
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                RadioMessageType_RADIO_NEED_TO_MOVE,
                            )
                        }) == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            if ((unsafe {
                                TechnoClass::Health_Ratio(
                                    &raw const (*(unsafe {
                                        RadioClass::Contact_With_Whom(((self as *mut BuildingClass) as *mut RadioClass))
                                    })
                                    .cast_const()),
                                )
                            }) < (256_u32))
                                && ((unsafe {
                                    TechnoClass::Transmit_Message_21(
                                        ((self as *mut BuildingClass) as *mut TechnoClass),
                                        RadioMessageType_RADIO_REPAIR,
                                    )
                                }) == (RadioMessageType_RADIO_ROGER as i32))
                            {
                                if (self.get_IsOwnedByPlayer() != 0) && (!(self.House).is_null()) {
                                    (unsafe { Speak_143(VoxType_VOX_REPAIRING, self.House) });
                                }
                                self.Status =
                                    ((*DURING_6_153_get_mut())
                                        as c_char);
                                (unsafe {
                                    BuildingClass::Begin_Mode(
                                        (self as *mut BuildingClass),
                                        BStateType_BSTATE_ACTIVE,
                                    )
                                });
                                self.set_IsReadyToCommence( (false as u32));
                            } else {
                                if !((*self.House).get_IsHuman() != 0) {
                                    (unsafe {
                                        TechnoClass::Transmit_Message_21(
                                            ((self as *mut BuildingClass) as *mut TechnoClass),
                                            RadioMessageType_RADIO_RUN_AWAY,
                                        )
                                    });
                                }
                            }
                        }
                        break 'switch;
                    }
                    __v if __v
                        == (*DURING_6_153_get_mut()) =>
                    {
                        if !(unsafe { RadioClass::In_Radio_Contact(((self as *mut BuildingClass) as *mut RadioClass)) })
                        {
                            (unsafe {
                                BuildingClass::Begin_Mode(
                                    (self as *mut BuildingClass),
                                    BStateType_BSTATE_IDLE,
                                )
                            });
                            self.Status =
                                ((*IDLE_6_152_get_mut())
                                    as c_char);
                            return (1);
                        }
                        if (self.get_IsReadyToCommence() != 0)
                            && ((unsafe {
                                TechnoClass::Transmit_Message_21(
                                    ((self as *mut BuildingClass) as *mut TechnoClass),
                                    RadioMessageType_RADIO_NEED_TO_MOVE,
                                )
                            }) == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            self.set_IsReadyToCommence( (false as u32));
                            let param: i32 = ((unsafe {
                                TechnoClass::Health_Ratio(((self as *mut BuildingClass) as *mut TechnoClass))
                            }) as i32);
                            if ((unsafe {
                                TechnoClass::Transmit_Message_22(
                                    ((self as *mut BuildingClass) as *mut TechnoClass),
                                    RadioMessageType_RADIO_REPAIR,
                                    param,
                                )
                            }) != (RadioMessageType_RADIO_ROGER as i32))
                            {
                                (unsafe {
                                    BuildingClass::Begin_Mode(
                                        (self as *mut BuildingClass),
                                        BStateType_BSTATE_IDLE,
                                    )
                                });
                                self.Status =
                                    ((*IDLE_6_152_get_mut())
                                        as c_char);
                            }
                        }
                        break 'switch;
                    }
                    _ => {}
                }
            };
            return ((15) / (2));
        }
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_HELIPAD as i32))
        {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*INITIAL_7_154_get_mut()) =>
                    {
                        if ((unsafe {
                            TechnoClass::Transmit_Message_21(
                                ((self as *mut BuildingClass) as *mut TechnoClass),
                                RadioMessageType_RADIO_NEED_TO_MOVE,
                            )
                        }) == (RadioMessageType_RADIO_ROGER as i32))
                            && ((unsafe {
                                TechnoClass::Transmit_Message_21(
                                    ((self as *mut BuildingClass) as *mut TechnoClass),
                                    RadioMessageType_RADIO_PREPARED,
                                )
                            }) == (RadioMessageType_RADIO_NEGATIVE as i32))
                        {
                            (unsafe {
                                BuildingClass::Begin_Mode(
                                    (self as *mut BuildingClass),
                                    BStateType_BSTATE_ACTIVE,
                                )
                            });
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    &raw mut (*(unsafe {
                                        RadioClass::Contact_With_Whom(((self as *mut BuildingClass) as *mut RadioClass))
                                    } as *mut MissionClass)),
                                    MissionType_MISSION_SLEEP,
                                )
                            });
                            self.Status =
                                ((*DURING_7_155_get_mut())
                                    as c_char);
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
                    __v if __v
                        == (*DURING_7_155_get_mut()) =>
                    {
                        if (self.get_IsReadyToCommence() != 0) {
                            if (!(unsafe {
                                RadioClass::In_Radio_Contact(((self as *mut BuildingClass) as *mut RadioClass))
                            })) || ((unsafe {
                                TechnoClass::Transmit_Message_21(
                                    ((self as *mut BuildingClass) as *mut TechnoClass),
                                    RadioMessageType_RADIO_NEED_TO_MOVE,
                                )
                            }) == (RadioMessageType_RADIO_NEGATIVE as i32))
                            {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        ((self as *mut BuildingClass) as *mut MissionClass),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                                return (1);
                            }
                            if ((unsafe {
                                TechnoClass::Transmit_Message_21(
                                    ((self as *mut BuildingClass) as *mut TechnoClass),
                                    RadioMessageType_RADIO_PREPARED,
                                )
                            }) == (RadioMessageType_RADIO_ROGER as i32))
                            {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*(unsafe {
                                            RadioClass::Contact_With_Whom(
                                                ((self as *mut BuildingClass) as *mut RadioClass),
                                            )
                                        } as *mut MissionClass)),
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
                            if ((unsafe {
                                TechnoClass::Transmit_Message_21(
                                    ((self as *mut BuildingClass) as *mut TechnoClass),
                                    RadioMessageType_RADIO_RELOAD,
                                )
                            }) != (RadioMessageType_RADIO_ROGER as i32))
                            {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        ((self as *mut BuildingClass) as *mut MissionClass),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*(unsafe {
                                            RadioClass::Contact_With_Whom(
                                                ((self as *mut BuildingClass) as *mut RadioClass),
                                            )
                                        } as *mut MissionClass)),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                                return (1);
                            } else {
                                let mut time: i32 = (unsafe {
                                    Bound_129(
                                        (unsafe {
                                            Fixed_To_Cardinal_110(
                                                15,
                                                (unsafe {
                                                    HouseClass::Power_Fraction(
                                                        &raw const (*(self.House).cast_const()),
                                                    )
                                                }),
                                            )
                                        }),
                                        0,
                                        15,
                                    )
                                });
                                time = (((15) * (3)) - (time));
                                self.set_IsReadyToCommence( (false as u32));
                                return (time);
                            }
                        }
                        break 'switch;
                    }
                    _ => {}
                }
            };
            return (3);
        }
        return (15);
    }
pub unsafe fn Mission_Missile(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_TEMPLE as i32))
        {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*INITIAL_8_171_get_mut()) =>
                    {
                        self.set_IsReadyToCommence( (false as u32));
                        (unsafe {
                            BuildingClass::Begin_Mode(
                                (self as *mut BuildingClass),
                                BStateType_BSTATE_ACTIVE,
                            )
                        });
                        self.Status =
                            ((*DOOR_OPENING_8_172_get_mut())
                                as c_char);
                        return (1);
                    }
                    __v if __v
                        == (*DOOR_OPENING_8_172_get_mut()) =>
                    {
                        if (self.get_IsReadyToCommence() != 0) {
                            (unsafe {
                                BuildingClass::Begin_Mode(
                                    (self as *mut BuildingClass),
                                    BStateType_BSTATE_IDLE,
                                )
                            });
                            {
                                let mut __p: *mut AnimClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                AnimClass::construct_1(
                                    __p,
                                    AnimType_ANIM_ATOM_DOOR,
                                    (unsafe { self.Center_Coord() }),
                                    0,
                                    0,
                                );
                                __p
                            };
                            self.Status =
                                ((*LAUNCH_UP_8_173_get_mut())
                                    as c_char);
                            return (14);
                        }
                        return (1);
                    }
                    __v if __v
                        == (*LAUNCH_UP_8_173_get_mut()) =>
                    {
                        {
                            let mut bullet: *mut BulletClass = {
                                let mut __p: *mut BulletClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                BulletClass::construct_1(__p, BulletType_BULLET_NUKE_UP);
                                __p
                            };
                            if !(bullet).is_null() {
                                let launch: u32 = (unsafe {
                                    Coord_Move_93(
                                        (unsafe { self.Center_Coord() }),
                                        (((1) as DirType) as i32),
                                        416,
                                    )
                                });
                                (unsafe {
                                    BulletClass::Assign_Target(&raw mut (*bullet), (0_u16))
                                });
                                (*bullet).Payback = std::ptr::null_mut();
                                (*bullet).Strength = 1_i16;
                                if !(unsafe {
                                    ObjectClass::Unlimbo_5(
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
                                } else {
                                    (unsafe {
                                        FacingClass::Set_Current(
                                            &raw mut (*bullet).PrimaryFacing,
                                            DirType_DIR_N,
                                        )
                                    });
                                    (unsafe {
                                        Sound_Effect_137((VocType_VOC_NUKE_FIRE as i32), launch)
                                    });
                                    {
                                        (unsafe { Speak_135(VoxType_VOX_NUKE_LAUNCHED) });
                                    }
                                }
                            }
                            if !(bullet).is_null() {
                                self.Status = ((*LAUNCH_DOWN_8_174_get_mut()) as c_char);
                                return ((8) * (15));
                            }
                        }
                        return (1);
                    }
                    __v if __v
                        == (*LAUNCH_DOWN_8_174_get_mut()) =>
                    {
                        {
                            let mut bullet: *mut BulletClass = {
                                let mut __p: *mut BulletClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                BulletClass::construct_1(__p, BulletType_BULLET_NUKE_DOWN);
                                __p
                            };
                            if !(bullet).is_null() {
                                let start: u32 = (unsafe {
                                    Cell_Coord_91(
                                        (unsafe {
                                            XY_Cell_89(
                                                (unsafe { Cell_X_87((*self.House).NukeDest) }),
                                                1,
                                            )
                                        }),
                                    )
                                });
                                (unsafe {
                                    BulletClass::Assign_Target(
                                        &raw mut (*bullet),
                                        (unsafe { As_Target_125((*self.House).NukeDest) }),
                                    )
                                });
                                (*bullet).Payback = ((self as *mut BuildingClass) as *mut TechnoClass);
                                (*bullet).Strength = 1_i16;
                                if !(unsafe {
                                    ObjectClass::Unlimbo_5(&raw mut (*(bullet as *mut ObjectClass)), start, DirType_DIR_S)
                                }) {
                                    {
                                        let mut __p = bullet;
                                        if !__p.is_null() {
                                            ::std::mem::drop(Box::from_raw(__p))
                                        }
                                    };
                                } else {
                                    (unsafe {
                                        FacingClass::Set_Current(
                                            &raw mut (*bullet).PrimaryFacing,
                                            DirType_DIR_S,
                                        )
                                    });
                                }
                                (unsafe { Speak_135(VoxType_VOX_INCOMING_NUKE) });
                                (unsafe {
                                    Sound_Effect_137((VocType_VOC_NUKE_FIRE as i32), start)
                                });
                            }
                            if !(bullet).is_null() {
                                self.Status = ((*DONE_LAUNCH_8_175_get_mut()) as c_char);
                                return ((7) * (15));
                            }
                        }
                        return (1);
                    }
                    __v if __v
                        == (*DONE_LAUNCH_8_175_get_mut()) =>
                    {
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
        return (60);
    }
unsafe fn Revealed(&mut self, house: *mut HouseClass) -> bool {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (unsafe { TechnoClass::Revealed(((self as *mut BuildingClass) as *mut TechnoClass), house) }) {
            if !((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30)) != 0) {
                (*self.House).JustBuilt = (*self.Class).Type;
            }
            (*self.House).set_IsRecalcNeeded( (true as u32));
            if ((!(unsafe { RadioClass::In_Radio_Contact(((self as *mut BuildingClass) as *mut RadioClass)) }))
                && (((house) == (self.House))
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_40)) as i32)
                        == (GameEnum_GAME_NORMAL as i32))))
                && ((self.Mission as i32) != (MissionType_MISSION_CONSTRUCTION as i32))
            {
                (unsafe { self.Grand_Opening(false) });
            }
            return (true);
        }
        return (false);
    }
unsafe fn Enter_Idle_Mode(&mut self, initial: bool) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        let mut mission: MissionType = MissionType_MISSION_GUARD;
        if ((!(initial))
            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30)) != 0))
            || (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_100))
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
        (unsafe { MissionClass::Assign_Mission(((self as *mut BuildingClass) as *mut MissionClass), mission) });
    }
pub unsafe fn Update_Specials(this: *mut Self) {
        (unsafe { BuildingClass::Validate((this).cast_const()) });
    }
pub unsafe fn Pip_Count(&self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        return (unsafe {
            let _cardinal: i32 = (unsafe { BuildingTypeClass::Max_Pips(&raw const (*self.Class)) });
            let _fixed: i32 =
                (unsafe { HouseClass::Tiberium_Fraction(&raw const (*(self.House).cast_const())) });
            Fixed_To_Cardinal_110(_cardinal, _fixed)
        });
    }
unsafe fn Death_Announcement(&self, _a0: *const TechnoClass) {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        if (unsafe { TechnoClass::Is_Discovered_By_Player_43(((self as *const BuildingClass) as *const TechnoClass)) })
            || (unsafe { TechnoClass::Is_Owned_By_Player(((self as *const BuildingClass) as *const TechnoClass)) })
        {
            if ((self.House) != (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_28)))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_40)) as i32)
                    != (GameEnum_GAME_NORMAL as i32))
            {
                if (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_64)).IsDeathAnnounce {
                    (unsafe { Speak_135(VoxType_VOX_ENEMY_STRUCTURE) });
                }
            } else {
                if ((self.House) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_28)))
                    || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_64))
                        .IsDeathAnnounce)
                {
                    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_64))
                        .IsDeathAnnounce)
                    {
                        (unsafe { Speak_135(VoxType_VOX_STRUCTURE_LOST) });
                    } else {
                        'switch: {
                            match { ((*self.House).ActLike as i32) } {
                                __v if __v == (HousesType_HOUSE_GOOD as i32) => {
                                    (unsafe { Speak_135(VoxType_VOX_GDI_STRUCTURE) });
                                    break 'switch;
                                }
                                __v if __v == (HousesType_HOUSE_BAD as i32) => {
                                    (unsafe { Speak_135(VoxType_VOX_NOD_STRUCTURE) });
                                    break 'switch;
                                }
                                _ => {
                                    break 'switch;
                                }
                            }
                        };
                    }
                }
            }
        }
    }
pub unsafe fn Fire_Direction(&self) -> DirType {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        if ((*self.Class).get_IsTurretEquipped() != 0) {
            return (unsafe { FacingClass::Current(&raw const self.PrimaryFacing) });
        }
        return (unsafe { Direction_112((self.TarCom as i16)) });
    }
unsafe fn Remap_Table(&mut self) -> *const c_void {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        return (unsafe {
            let _blushing: bool = (self.get_IsBlushing() != 0);
            HouseClass::Remap_Table(&raw mut (*self.House), _blushing, false)
        });
    }
pub unsafe fn Mission_Unload(&mut self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if (((unsafe { BuildingClass::to_StructType(&raw const (*(self as *mut BuildingClass))) })
            as i32)
            == (StructType_STRUCT_WEAP as i32))
        {
            let mut coord: u32 = ((unsafe {
                Adjacent_Cell_121(
                    ((unsafe { self.Center_Coord() }) as i16),
                    FacingType_FACING_SW,
                )
            }) as u32);
            let mut cell: i16 = (unsafe { Coord_Cell_92(coord) });
            let cellptr: *mut CellClass = (&mut (*(unsafe {
                MapClass::operator_index_2(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                    cell,
                )
            })) as *mut CellClass);
            let mut unit: *mut UnitClass = std::ptr::null_mut();
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v
                        == (*INITIAL_9_144_get_mut()) =>
                    {
                        unit = ((unsafe {
                            RadioClass::Contact_With_Whom(((self as *mut BuildingClass) as *mut RadioClass))
                        }) as *mut UnitClass);
                        if !(unit).is_null() {
                            (unsafe {
                                MissionClass::Assign_Mission(
                                    &raw mut (*(unit as *mut MissionClass)),
                                    MissionType_MISSION_GUARD,
                                )
                            });
                            (unsafe { MissionClass::Commence(&raw mut (*(unit as *mut MissionClass))) });
                        }
                        (unsafe { TechnoClass::Open_Door(((self as *mut BuildingClass) as *mut TechnoClass), 2, 11) });
                        self.Status =
                            ((*CLEAR_BIB_9_145_get_mut())
                                as c_char);
                        break 'switch;
                    }
                    __v if __v
                        == (*CLEAR_BIB_9_145_get_mut()) =>
                    {
                        unit = ((unsafe {
                            RadioClass::Contact_With_Whom(((self as *mut BuildingClass) as *mut RadioClass))
                        }) as *mut UnitClass);
                        if (!(unsafe {
                            CellClass::Cell_Unit(&raw const (*(cellptr).cast_const()))
                        })
                        .is_null())
                            || (!(unsafe {
                                CellClass::Cell_Infantry(&raw const (*(cellptr).cast_const()))
                            })
                            .is_null())
                        {
                            (unsafe {
                                CellClass::Incoming_12(&raw mut (*cellptr), 0_u32, true, true)
                            });
                            {
                                let mut f: FacingType = FacingType_FACING_FIRST;
                                'loop_: while ((f as i32) < (FacingType_FACING_COUNT as i32)) {
                                    'for_body: {
                                        let cptr: *mut CellClass = (unsafe {
                                            CellClass::Adjacent_Cell(&raw mut (*cellptr), f)
                                        });
                                        if !(!(cptr).is_null()) {
                                            break 'for_body;
                                        }
                                        let cellunit: *mut UnitClass = (unsafe {
                                            CellClass::Cell_Unit(&raw const (*(cptr).cast_const()))
                                        });
                                        if ((!(cellunit).is_null()) && ((cellunit) != (unit)))
                                            || (!(unsafe {
                                                CellClass::Cell_Infantry(
                                                    &raw const (*(cptr).cast_const()),
                                                )
                                            })
                                            .is_null())
                                        {
                                            (unsafe {
                                                CellClass::Incoming_12(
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
                                        operator_post_inc_9(_value, 0)
                                    });
                                }
                            }
                        } else {
                            self.Status =
                                ((*OPEN_9_146_get_mut())
                                    as c_char);
                        }
                        break 'switch;
                    }
                    __v if __v == (*OPEN_9_146_get_mut()) => {
                        if (unsafe { TechnoClass::Is_Door_Open(((self as *mut BuildingClass) as *mut TechnoClass)) }) {
                            unit = ((unsafe {
                                RadioClass::Contact_With_Whom(((self as *mut BuildingClass) as *mut RadioClass))
                            }) as *mut UnitClass);
                            if !(unit).is_null() {
                                (unsafe {
                                    MissionClass::Assign_Mission(
                                        &raw mut (*(unit as *mut MissionClass)),
                                        MissionType_MISSION_MOVE,
                                    )
                                });
                                (unsafe {
                                    DriveClass::Force_Track(
                                        &raw mut (*(unit as *mut DriveClass)),
                                        (DriveClass_DriveTrackEnum_OUT_OF_WEAPON_FACTORY as i32),
                                        ((unsafe {
                                            Adjacent_Cell_121(
                                                ((unsafe { self.Center_Coord() }) as i16),
                                                FacingType_FACING_SW,
                                            )
                                        }) as u32),
                                    )
                                });
                                (unsafe { UnitClass::Set_Speed(&raw mut (*unit), 128) });
                                self.Status =
                                    ((*LEAVE_9_147_get_mut())
                                        as c_char);
                            } else {
                                (unsafe {
                                    TechnoClass::Close_Door(((self as *mut BuildingClass) as *mut TechnoClass), 2, 11)
                                });
                                self.Status =
                                    ((*CLOSE_9_148_get_mut())
                                        as c_char);
                            }
                        }
                        break 'switch;
                    }
                    __v if __v == (*LEAVE_9_147_get_mut()) => {
                        if !(self.get_IsTethered() != 0) {
                            (unsafe {
                                TechnoClass::Close_Door(((self as *mut BuildingClass) as *mut TechnoClass), 2, 11)
                            });
                            self.Status =
                                ((*CLOSE_9_148_get_mut())
                                    as c_char);
                        }
                        break 'switch;
                    }
                    __v if __v == (*CLOSE_9_148_get_mut()) => {
                        if (unsafe { TechnoClass::Is_Door_Closed(((self as *mut BuildingClass) as *mut TechnoClass)) }) {
                            (unsafe { self.Enter_Idle_Mode(false) });
                        }
                        break 'switch;
                    }
                    _ => {}
                }
            };
            return ((15) / (2));
        }
        (unsafe {
            MissionClass::Assign_Mission(((self as *mut BuildingClass) as *mut MissionClass), MissionType_MISSION_GUARD)
        });
        return (15);
    }
pub unsafe fn Power_Output(this: *const Self) -> i32 {
        (unsafe { BuildingClass::Validate(this) });
        if ((*(*this).Class).Power != 0) {
            return (unsafe {
                let _cardinal: i32 = (*(*this).Class).Power;
                let _fixed: i32 = ((unsafe {
                    let _base: u32 = ((*(*this).Class).MaxStrength as u32);
                    let _cardinal: u32 = ((*this).LastStrength as u32);
                    Cardinal_To_Fixed_111(_base, _cardinal)
                }) as i32);
                Fixed_To_Cardinal_110(_cardinal, _fixed)
            });
        }
        return (0);
    }
unsafe fn Detach(&mut self, mut target: u16, all: bool) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        (unsafe { TechnoClass::Detach(((self as *mut BuildingClass) as *mut TechnoClass), target, all) });
        if ((target as i32) == (self.WhomToRepay as i32)) {
            self.WhomToRepay = (0_u16);
        }
    }
pub unsafe fn Refund_Amount(&self) -> i32 {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        let mut cost: i32 =
            (unsafe { TechnoClass::Refund_Amount(((self as *const BuildingClass) as *const TechnoClass).cast_const()) });
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut IsV107_43))
            && (((*self.Class).Capacity) > (0_u32))
        {
            cost += (unsafe {
                let _cardinal: i32 = ((*self.Class).Capacity as i32);
                let _fixed: i32 = ((unsafe {
                    let _base: u32 = ((*self.House).Capacity as u32);
                    let _cardinal: u32 = ((*self.House).Tiberium as u32);
                    Cardinal_To_Fixed_111(_base, _cardinal)
                }) as i32);
                Fixed_To_Cardinal_110(_cardinal, _fixed)
            });
        }
        return (cost);
    }
pub unsafe fn Crew_Type(&self) -> InfantryType {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        switch!(match ((*self.Class).Type as i32) {
            __v if __v == (StructType_STRUCT_STORAGE as i32) => {
                if ((unsafe { Random_Pick_107(0, 1) }) == (0)) {
                    return (InfantryType_INFANTRY_C1);
                } else {
                    return (InfantryType_INFANTRY_C7);
                }
            }
            __v if __v == (StructType_STRUCT_CONST as i32) => {
                if ((!(self.get_IsCaptured() != 0)) && ((*self.House).get_IsHuman() != 0))
                    && ((unsafe { Random_Pick_107(0, 3) }) == (0))
                {
                    return (InfantryType_INFANTRY_E7);
                }
                {}
            }
            _ => {
                {}
            }
        });
        return (unsafe { TechnoClass::Crew_Type(((self as *const BuildingClass) as *const TechnoClass).cast_const()) });
    }
unsafe fn Detach_All(&mut self, all: bool) {
        (unsafe { BuildingClass::Validate((self as *mut BuildingClass).cast_const()) });
        if !(self.Factory).is_null() {
            (unsafe { FactoryClass::Abandon(&raw mut (*self.Factory)) });
            {
                let mut __p = self.Factory;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            self.Factory = std::ptr::null_mut();
        }
        if !(self.House).is_null() {
            let mut fnum: i32 = -1_i32;
            'switch: {
                match { ((*self.Class).ToBuild as i32) } {
                    __v if __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32) => {
                        fnum = (*self.House).AircraftFactory;
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32) => {
                        fnum = (*self.House).InfantryFactory;
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                        fnum = (*self.House).UnitFactory;
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_BUILDINGTYPE as i32) => {
                        fnum = (*self.House).BuildingFactory;
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_SPECIAL as i32) => {
                        fnum = (*self.House).SpecialFactory;
                        break 'switch;
                    }
                    _ => {}
                }
            };
            let mut factory: *mut FactoryClass = std::ptr::null_mut();
            if ((fnum) != (-1_i32)) {
                factory = (unsafe {
                    DynamicVectorClass_FactoryClass_::Raw_Ptr_8(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_60)),
                        fnum,
                    )
                });
            }
            if !(factory).is_null() {
                let object: *mut TechnoClass =
                    (unsafe { FactoryClass::Get_Object(&raw const (*(factory).cast_const())) });self.set_IsInLimbo( (true as u32));
                if (!(object).is_null())
                    && (!(unsafe {
                        TechnoTypeClass::Who_Can_Build_Me_2(
                            &raw const (*(unsafe {
                                TechnoClass::Techno_Type_Class(&raw const (*(object).cast_const()))
                            })),
                            true,
                            false,
                            (*(*self.House).Class).House,
                        )
                    }))
                {
                    (unsafe {
                        let _type_: RTTIType = (*self.Class).ToBuild;
                        HouseClass::Abandon_Production(&raw mut (*self.House), _type_)
                    });
                }
                self.set_IsInLimbo( (false as u32));
            }
        }
        (unsafe { TechnoClass::Detach_All(((self as *mut BuildingClass) as *mut TechnoClass), all) });
    }
pub unsafe fn Flush_For_Placement(
        this: *mut Self,
        mut techno: *mut TechnoClass,
        mut cell: i16,
    ) -> bool {
        (unsafe { BuildingClass::Validate((this).cast_const()) });
        let mut again: bool = false;
        if (!(techno).is_null()) && ((cell as i32) > (0)) {
            let mut list: *const i16 = (unsafe {
                TechnoTypeClass::Occupy_List(
                    &raw const (*(unsafe {
                        TechnoClass::Class_Of(&raw const (*(techno).cast_const()))
                    })),
                    true,
                )
            });
            'loop_: while (((*list) as i32) != (32767)) {
                let mut newcell: i16 = (((cell as i32) + ((*list.postfix_inc()) as i32)) as i16);
                if (unsafe {
                    MapClass::In_Radar_9(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                        newcell,
                    )
                }) {
                    let mut occupier: *mut TechnoClass = (unsafe {
                        CellClass::Cell_Techno(
                            &raw const (*(unsafe {
                                MapClass::operator_index_2(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_26,
                                    )),
                                    newcell,
                                )
                            })),
                        )
                    });
                    if !(occupier).is_null() {
                        again = true;
                        if (unsafe {
                            HouseClass::Is_Ally_11(
                                &raw const (*((*occupier).House).cast_const()),
                                (this as *const ObjectClass),
                            )
                        }) {
                            (unsafe {
                                CellClass::Incoming_11(
                                    &raw mut (*(unsafe {
                                        MapClass::operator_index_2(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_26,
                                            )),
                                            newcell,
                                        )
                                    })),
                                    0,
                                    true,
                                )
                            });
                        } else {
                            (unsafe { Base_Is_Attacked_136(occupier) });
                        }
                    }
                }
            }
        }
        return (again);
    }
unsafe fn Hidden(&mut self) {
        (unsafe { TechnoClass::Hidden(((self as *mut BuildingClass) as *mut TechnoClass)) });
    }
unsafe fn Find_Exit_Cell(&self, techno: *const TechnoClass) -> i16 {
        let mut ptr: *const i16 = std::ptr::null();
        let origin: i16 = (unsafe { Coord_Cell_92(self.Coord) });
        let mut found: bool = false;
        ptr = (*self.Class).ExitList;
        if !(ptr).is_null() {
            'loop_: while (((*ptr) as i32) != (32767)) {
                let mut cell: i16 = (((origin as i32) + ((*ptr.postfix_inc()) as i32)) as i16);
                if (unsafe {
                    MapClass::In_Radar_9(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                        cell,
                    )
                }) && (((unsafe {
                    TechnoClass::Can_Enter_Cell(&raw const (*(techno as *const TechnoClass)), cell, FacingType_FACING_NONE)
                }) as i32)
                    == (MoveType_MOVE_OK as i32))
                {
                    return (cell);
                }
            }
        }
        return ((0) as i16);
    }
unsafe fn Can_Player_Move(&self) -> bool {
        (unsafe { BuildingClass::Validate((self as *const BuildingClass)) });
        return (((((unsafe {
            BuildingClass::to_StructType(&raw const (*(self as *const BuildingClass)))
        }) as i32)
            == (StructType_STRUCT_CONST as i32))
            && ((self.Mission as i32) == (MissionType_MISSION_GUARD as i32)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_65)).get_IsMCVDeploy() != 0));
    }
pub unsafe fn Passes_Proximity_Check(this: *mut Self, mut homecell: i16) -> bool {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_100))
            || (!((*(*this).House).get_IsHuman() != 0))
        {
            return (true);
        }
        let mut ptr: *const i16 = (unsafe { TechnoClass::Occupy_List_78((this as *const TechnoClass), true) });
        'loop_: while (((*ptr) as i32) != (32767)) {
            let mut cell: i16 = (((homecell as i32) + ((*ptr.postfix_inc()) as i32)) as i16);
            if !(unsafe {
                MapClass::In_Radar_9(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                    cell,
                )
            }) {
                return (false);
            }
            {
                let mut facing: FacingType = FacingType_FACING_N;
                'loop__3: while ((facing as i32) < (FacingType_FACING_COUNT as i32)) {
                    'for_body: {
                        let mut newcell: i16 = (unsafe { Adjacent_Cell_121(cell, facing) });
                        let mut base: *mut BuildingClass = (unsafe {
                            CellClass::Cell_Building(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_2(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_26,
                                        )),
                                        newcell,
                                    )
                                })),
                            )
                        });
                        if (((*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                                newcell,
                            )
                        }))
                        .Owner as i32)
                            == ((*(*(*this).House).Class).House as i32))
                        {
                            return (true);
                        }
                        if (!(base).is_null())
                            && (((*(*(*base).House).Class).House as i32)
                                == ((*(*(*this).House).Class).House as i32))
                        {
                            return (true);
                        }
                    }
                    (unsafe {
                        let _value: *mut FacingType = &mut facing;
                        operator_post_inc_9(_value, 0)
                    });
                }
            }
        }
        return (false);
    }
unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_BUILDING;
    }
unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return &(*(self.Class as *const ObjectTypeClass));
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _num_facings_117_SyncCell<T>(T);
impl<T> std::ops::Deref for _num_facings_117_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _num_facings_117_SyncCell<T> {}
unsafe impl<T> Send for _num_facings_117_SyncCell<T> {}

unsafe fn __static_init__num_facings_117() -> _num_facings_117_SyncCell<i32> {
    _num_facings_117_SyncCell(unsafe {  3
    })
}

/// The static, initialised exactly once.
pub static _num_facings_117: std::sync::OnceLock<_num_facings_117_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _num_facings_117_get() -> &'static i32 {
    &_num_facings_117.get_or_init(|| unsafe { __static_init__num_facings_117() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _num_facings_117_get_mut() -> &'static mut i32 {
    let cell = _num_facings_117.get_or_init(|| unsafe { __static_init__num_facings_117() });
    &mut (*(cell as *const _num_facings_117_SyncCell<i32> as *mut _num_facings_117_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _facings_118_SyncCell<T>(T);
impl<T> std::ops::Deref for _facings_118_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _facings_118_SyncCell<T> {}
unsafe impl<T> Send for _facings_118_SyncCell<T> {}

unsafe fn __static_init__facings_118() -> _facings_118_SyncCell<[FacingType; 3]> {
    _facings_118_SyncCell(unsafe {
        [
            FacingType_FACING_S,
            FacingType_FACING_E,
            FacingType_FACING_SE,
        ]

    })
}

/// The static, initialised exactly once.
pub static _facings_118: std::sync::OnceLock<_facings_118_SyncCell<[FacingType; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _facings_118_get() -> &'static [FacingType; 3] {
    &_facings_118.get_or_init(|| unsafe { __static_init__facings_118() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _facings_118_get_mut() -> &'static mut [FacingType; 3] {
    let cell = _facings_118.get_or_init(|| unsafe { __static_init__facings_118() });
    &mut (*(cell as *const _facings_118_SyncCell<[FacingType; 3]> as *mut _facings_118_SyncCell<[FacingType; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _offsets_119_SyncCell<T>(T);
impl<T> std::ops::Deref for _offsets_119_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _offsets_119_SyncCell<T> {}
unsafe impl<T> Send for _offsets_119_SyncCell<T> {}

unsafe fn __static_init__offsets_119() -> _offsets_119_SyncCell<[u32; 3]> {
    _offsets_119_SyncCell(unsafe {  [8388608_u32, 128_u32, 8388736_u32]
    })
}

/// The static, initialised exactly once.
pub static _offsets_119: std::sync::OnceLock<_offsets_119_SyncCell<[u32; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _offsets_119_get() -> &'static [u32; 3] {
    &_offsets_119.get_or_init(|| unsafe { __static_init__offsets_119() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _offsets_119_get_mut() -> &'static mut [u32; 3] {
    let cell = _offsets_119.get_or_init(|| unsafe { __static_init__offsets_119() });
    &mut (*(cell as *const _offsets_119_SyncCell<[u32; 3]> as *mut _offsets_119_SyncCell<[u32; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INITIAL_9_144_SyncCell<T>(T);
impl<T> std::ops::Deref for INITIAL_9_144_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INITIAL_9_144_SyncCell<T> {}
unsafe impl<T> Send for INITIAL_9_144_SyncCell<T> {}

unsafe fn __static_init_INITIAL_9_144() -> INITIAL_9_144_SyncCell<i32> {
    INITIAL_9_144_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static INITIAL_9_144: std::sync::OnceLock<INITIAL_9_144_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_9_144_get() -> &'static i32 {
    &INITIAL_9_144.get_or_init(|| unsafe { __static_init_INITIAL_9_144() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_9_144_get_mut() -> &'static mut i32 {
    let cell = INITIAL_9_144.get_or_init(|| unsafe { __static_init_INITIAL_9_144() });
    &mut (*(cell as *const INITIAL_9_144_SyncCell<i32> as *mut INITIAL_9_144_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CLEAR_BIB_9_145_SyncCell<T>(T);
impl<T> std::ops::Deref for CLEAR_BIB_9_145_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CLEAR_BIB_9_145_SyncCell<T> {}
unsafe impl<T> Send for CLEAR_BIB_9_145_SyncCell<T> {}

unsafe fn __static_init_CLEAR_BIB_9_145() -> CLEAR_BIB_9_145_SyncCell<i32> {
    CLEAR_BIB_9_145_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static CLEAR_BIB_9_145: std::sync::OnceLock<CLEAR_BIB_9_145_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CLEAR_BIB_9_145_get() -> &'static i32 {
    &CLEAR_BIB_9_145.get_or_init(|| unsafe { __static_init_CLEAR_BIB_9_145() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CLEAR_BIB_9_145_get_mut() -> &'static mut i32 {
    let cell = CLEAR_BIB_9_145.get_or_init(|| unsafe { __static_init_CLEAR_BIB_9_145() });
    &mut (*(cell as *const CLEAR_BIB_9_145_SyncCell<i32> as *mut CLEAR_BIB_9_145_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OPEN_9_146_SyncCell<T>(T);
impl<T> std::ops::Deref for OPEN_9_146_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OPEN_9_146_SyncCell<T> {}
unsafe impl<T> Send for OPEN_9_146_SyncCell<T> {}

unsafe fn __static_init_OPEN_9_146() -> OPEN_9_146_SyncCell<i32> {
    OPEN_9_146_SyncCell(unsafe {  2
    })
}

/// The static, initialised exactly once.
pub static OPEN_9_146: std::sync::OnceLock<OPEN_9_146_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OPEN_9_146_get() -> &'static i32 {
    &OPEN_9_146.get_or_init(|| unsafe { __static_init_OPEN_9_146() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OPEN_9_146_get_mut() -> &'static mut i32 {
    let cell = OPEN_9_146.get_or_init(|| unsafe { __static_init_OPEN_9_146() });
    &mut (*(cell as *const OPEN_9_146_SyncCell<i32> as *mut OPEN_9_146_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LEAVE_9_147_SyncCell<T>(T);
impl<T> std::ops::Deref for LEAVE_9_147_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LEAVE_9_147_SyncCell<T> {}
unsafe impl<T> Send for LEAVE_9_147_SyncCell<T> {}

unsafe fn __static_init_LEAVE_9_147() -> LEAVE_9_147_SyncCell<i32> {
    LEAVE_9_147_SyncCell(unsafe {  3
    })
}

/// The static, initialised exactly once.
pub static LEAVE_9_147: std::sync::OnceLock<LEAVE_9_147_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LEAVE_9_147_get() -> &'static i32 {
    &LEAVE_9_147.get_or_init(|| unsafe { __static_init_LEAVE_9_147() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LEAVE_9_147_get_mut() -> &'static mut i32 {
    let cell = LEAVE_9_147.get_or_init(|| unsafe { __static_init_LEAVE_9_147() });
    &mut (*(cell as *const LEAVE_9_147_SyncCell<i32> as *mut LEAVE_9_147_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CLOSE_9_148_SyncCell<T>(T);
impl<T> std::ops::Deref for CLOSE_9_148_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CLOSE_9_148_SyncCell<T> {}
unsafe impl<T> Send for CLOSE_9_148_SyncCell<T> {}

unsafe fn __static_init_CLOSE_9_148() -> CLOSE_9_148_SyncCell<i32> {
    CLOSE_9_148_SyncCell(unsafe {  4
    })
}

/// The static, initialised exactly once.
pub static CLOSE_9_148: std::sync::OnceLock<CLOSE_9_148_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CLOSE_9_148_get() -> &'static i32 {
    &CLOSE_9_148.get_or_init(|| unsafe { __static_init_CLOSE_9_148() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CLOSE_9_148_get_mut() -> &'static mut i32 {
    let cell = CLOSE_9_148.get_or_init(|| unsafe { __static_init_CLOSE_9_148() });
    &mut (*(cell as *const CLOSE_9_148_SyncCell<i32> as *mut CLOSE_9_148_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INITIAL_5_149_SyncCell<T>(T);
impl<T> std::ops::Deref for INITIAL_5_149_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INITIAL_5_149_SyncCell<T> {}
unsafe impl<T> Send for INITIAL_5_149_SyncCell<T> {}

unsafe fn __static_init_INITIAL_5_149() -> INITIAL_5_149_SyncCell<i32> {
    INITIAL_5_149_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static INITIAL_5_149: std::sync::OnceLock<INITIAL_5_149_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_5_149_get() -> &'static i32 {
    &INITIAL_5_149.get_or_init(|| unsafe { __static_init_INITIAL_5_149() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_5_149_get_mut() -> &'static mut i32 {
    let cell = INITIAL_5_149.get_or_init(|| unsafe { __static_init_INITIAL_5_149() });
    &mut (*(cell as *const INITIAL_5_149_SyncCell<i32> as *mut INITIAL_5_149_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DURING_5_150_SyncCell<T>(T);
impl<T> std::ops::Deref for DURING_5_150_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DURING_5_150_SyncCell<T> {}
unsafe impl<T> Send for DURING_5_150_SyncCell<T> {}

unsafe fn __static_init_DURING_5_150() -> DURING_5_150_SyncCell<i32> {
    DURING_5_150_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static DURING_5_150: std::sync::OnceLock<DURING_5_150_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DURING_5_150_get() -> &'static i32 {
    &DURING_5_150.get_or_init(|| unsafe { __static_init_DURING_5_150() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DURING_5_150_get_mut() -> &'static mut i32 {
    let cell = DURING_5_150.get_or_init(|| unsafe { __static_init_DURING_5_150() });
    &mut (*(cell as *const DURING_5_150_SyncCell<i32> as *mut DURING_5_150_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INITIAL_6_151_SyncCell<T>(T);
impl<T> std::ops::Deref for INITIAL_6_151_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INITIAL_6_151_SyncCell<T> {}
unsafe impl<T> Send for INITIAL_6_151_SyncCell<T> {}

unsafe fn __static_init_INITIAL_6_151() -> INITIAL_6_151_SyncCell<i32> {
    INITIAL_6_151_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static INITIAL_6_151: std::sync::OnceLock<INITIAL_6_151_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_6_151_get() -> &'static i32 {
    &INITIAL_6_151.get_or_init(|| unsafe { __static_init_INITIAL_6_151() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_6_151_get_mut() -> &'static mut i32 {
    let cell = INITIAL_6_151.get_or_init(|| unsafe { __static_init_INITIAL_6_151() });
    &mut (*(cell as *const INITIAL_6_151_SyncCell<i32> as *mut INITIAL_6_151_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IDLE_6_152_SyncCell<T>(T);
impl<T> std::ops::Deref for IDLE_6_152_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IDLE_6_152_SyncCell<T> {}
unsafe impl<T> Send for IDLE_6_152_SyncCell<T> {}

unsafe fn __static_init_IDLE_6_152() -> IDLE_6_152_SyncCell<i32> {
    IDLE_6_152_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static IDLE_6_152: std::sync::OnceLock<IDLE_6_152_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IDLE_6_152_get() -> &'static i32 {
    &IDLE_6_152.get_or_init(|| unsafe { __static_init_IDLE_6_152() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IDLE_6_152_get_mut() -> &'static mut i32 {
    let cell = IDLE_6_152.get_or_init(|| unsafe { __static_init_IDLE_6_152() });
    &mut (*(cell as *const IDLE_6_152_SyncCell<i32> as *mut IDLE_6_152_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DURING_6_153_SyncCell<T>(T);
impl<T> std::ops::Deref for DURING_6_153_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DURING_6_153_SyncCell<T> {}
unsafe impl<T> Send for DURING_6_153_SyncCell<T> {}

unsafe fn __static_init_DURING_6_153() -> DURING_6_153_SyncCell<i32> {
    DURING_6_153_SyncCell(unsafe {  2
    })
}

/// The static, initialised exactly once.
pub static DURING_6_153: std::sync::OnceLock<DURING_6_153_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DURING_6_153_get() -> &'static i32 {
    &DURING_6_153.get_or_init(|| unsafe { __static_init_DURING_6_153() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DURING_6_153_get_mut() -> &'static mut i32 {
    let cell = DURING_6_153.get_or_init(|| unsafe { __static_init_DURING_6_153() });
    &mut (*(cell as *const DURING_6_153_SyncCell<i32> as *mut DURING_6_153_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INITIAL_7_154_SyncCell<T>(T);
impl<T> std::ops::Deref for INITIAL_7_154_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INITIAL_7_154_SyncCell<T> {}
unsafe impl<T> Send for INITIAL_7_154_SyncCell<T> {}

unsafe fn __static_init_INITIAL_7_154() -> INITIAL_7_154_SyncCell<i32> {
    INITIAL_7_154_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static INITIAL_7_154: std::sync::OnceLock<INITIAL_7_154_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_7_154_get() -> &'static i32 {
    &INITIAL_7_154.get_or_init(|| unsafe { __static_init_INITIAL_7_154() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_7_154_get_mut() -> &'static mut i32 {
    let cell = INITIAL_7_154.get_or_init(|| unsafe { __static_init_INITIAL_7_154() });
    &mut (*(cell as *const INITIAL_7_154_SyncCell<i32> as *mut INITIAL_7_154_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DURING_7_155_SyncCell<T>(T);
impl<T> std::ops::Deref for DURING_7_155_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DURING_7_155_SyncCell<T> {}
unsafe impl<T> Send for DURING_7_155_SyncCell<T> {}

unsafe fn __static_init_DURING_7_155() -> DURING_7_155_SyncCell<i32> {
    DURING_7_155_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static DURING_7_155: std::sync::OnceLock<DURING_7_155_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DURING_7_155_get() -> &'static i32 {
    &DURING_7_155.get_or_init(|| unsafe { __static_init_DURING_7_155() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DURING_7_155_get_mut() -> &'static mut i32 {
    let cell = DURING_7_155.get_or_init(|| unsafe { __static_init_DURING_7_155() });
    &mut (*(cell as *const DURING_7_155_SyncCell<i32> as *mut DURING_7_155_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INITIAL_4_158_SyncCell<T>(T);
impl<T> std::ops::Deref for INITIAL_4_158_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INITIAL_4_158_SyncCell<T> {}
unsafe impl<T> Send for INITIAL_4_158_SyncCell<T> {}

unsafe fn __static_init_INITIAL_4_158() -> INITIAL_4_158_SyncCell<i32> {
    INITIAL_4_158_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static INITIAL_4_158: std::sync::OnceLock<INITIAL_4_158_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_4_158_get() -> &'static i32 {
    &INITIAL_4_158.get_or_init(|| unsafe { __static_init_INITIAL_4_158() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_4_158_get_mut() -> &'static mut i32 {
    let cell = INITIAL_4_158.get_or_init(|| unsafe { __static_init_INITIAL_4_158() });
    &mut (*(cell as *const INITIAL_4_158_SyncCell<i32> as *mut INITIAL_4_158_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WAIT_FOR_DOCK_4_159_SyncCell<T>(T);
impl<T> std::ops::Deref for WAIT_FOR_DOCK_4_159_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WAIT_FOR_DOCK_4_159_SyncCell<T> {}
unsafe impl<T> Send for WAIT_FOR_DOCK_4_159_SyncCell<T> {}

unsafe fn __static_init_WAIT_FOR_DOCK_4_159() -> WAIT_FOR_DOCK_4_159_SyncCell<i32> {
    WAIT_FOR_DOCK_4_159_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static WAIT_FOR_DOCK_4_159: std::sync::OnceLock<WAIT_FOR_DOCK_4_159_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WAIT_FOR_DOCK_4_159_get() -> &'static i32 {
    &WAIT_FOR_DOCK_4_159.get_or_init(|| unsafe { __static_init_WAIT_FOR_DOCK_4_159() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WAIT_FOR_DOCK_4_159_get_mut() -> &'static mut i32 {
    let cell = WAIT_FOR_DOCK_4_159.get_or_init(|| unsafe { __static_init_WAIT_FOR_DOCK_4_159() });
    &mut (*(cell as *const WAIT_FOR_DOCK_4_159_SyncCell<i32> as *mut WAIT_FOR_DOCK_4_159_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MIDDLE_4_160_SyncCell<T>(T);
impl<T> std::ops::Deref for MIDDLE_4_160_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MIDDLE_4_160_SyncCell<T> {}
unsafe impl<T> Send for MIDDLE_4_160_SyncCell<T> {}

unsafe fn __static_init_MIDDLE_4_160() -> MIDDLE_4_160_SyncCell<i32> {
    MIDDLE_4_160_SyncCell(unsafe {  2
    })
}

/// The static, initialised exactly once.
pub static MIDDLE_4_160: std::sync::OnceLock<MIDDLE_4_160_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MIDDLE_4_160_get() -> &'static i32 {
    &MIDDLE_4_160.get_or_init(|| unsafe { __static_init_MIDDLE_4_160() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MIDDLE_4_160_get_mut() -> &'static mut i32 {
    let cell = MIDDLE_4_160.get_or_init(|| unsafe { __static_init_MIDDLE_4_160() });
    &mut (*(cell as *const MIDDLE_4_160_SyncCell<i32> as *mut MIDDLE_4_160_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WAIT_FOR_UNDOCK_4_161_SyncCell<T>(T);
impl<T> std::ops::Deref for WAIT_FOR_UNDOCK_4_161_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WAIT_FOR_UNDOCK_4_161_SyncCell<T> {}
unsafe impl<T> Send for WAIT_FOR_UNDOCK_4_161_SyncCell<T> {}

unsafe fn __static_init_WAIT_FOR_UNDOCK_4_161() -> WAIT_FOR_UNDOCK_4_161_SyncCell<i32> {
    WAIT_FOR_UNDOCK_4_161_SyncCell(unsafe {  3
    })
}

/// The static, initialised exactly once.
pub static WAIT_FOR_UNDOCK_4_161: std::sync::OnceLock<WAIT_FOR_UNDOCK_4_161_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WAIT_FOR_UNDOCK_4_161_get() -> &'static i32 {
    &WAIT_FOR_UNDOCK_4_161.get_or_init(|| unsafe { __static_init_WAIT_FOR_UNDOCK_4_161() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WAIT_FOR_UNDOCK_4_161_get_mut() -> &'static mut i32 {
    let cell = WAIT_FOR_UNDOCK_4_161.get_or_init(|| unsafe { __static_init_WAIT_FOR_UNDOCK_4_161() });
    &mut (*(cell as *const WAIT_FOR_UNDOCK_4_161_SyncCell<i32> as *mut WAIT_FOR_UNDOCK_4_161_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EXITING_4_162_SyncCell<T>(T);
impl<T> std::ops::Deref for EXITING_4_162_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EXITING_4_162_SyncCell<T> {}
unsafe impl<T> Send for EXITING_4_162_SyncCell<T> {}

unsafe fn __static_init_EXITING_4_162() -> EXITING_4_162_SyncCell<i32> {
    EXITING_4_162_SyncCell(unsafe {  4
    })
}

/// The static, initialised exactly once.
pub static EXITING_4_162: std::sync::OnceLock<EXITING_4_162_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EXITING_4_162_get() -> &'static i32 {
    &EXITING_4_162.get_or_init(|| unsafe { __static_init_EXITING_4_162() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EXITING_4_162_get_mut() -> &'static mut i32 {
    let cell = EXITING_4_162.get_or_init(|| unsafe { __static_init_EXITING_4_162() });
    &mut (*(cell as *const EXITING_4_162_SyncCell<i32> as *mut EXITING_4_162_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INITIAL_ENTRY_1_163_SyncCell<T>(T);
impl<T> std::ops::Deref for INITIAL_ENTRY_1_163_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INITIAL_ENTRY_1_163_SyncCell<T> {}
unsafe impl<T> Send for INITIAL_ENTRY_1_163_SyncCell<T> {}

unsafe fn __static_init_INITIAL_ENTRY_1_163() -> INITIAL_ENTRY_1_163_SyncCell<i32> {
    INITIAL_ENTRY_1_163_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static INITIAL_ENTRY_1_163: std::sync::OnceLock<INITIAL_ENTRY_1_163_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_ENTRY_1_163_get() -> &'static i32 {
    &INITIAL_ENTRY_1_163.get_or_init(|| unsafe { __static_init_INITIAL_ENTRY_1_163() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_ENTRY_1_163_get_mut() -> &'static mut i32 {
    let cell = INITIAL_ENTRY_1_163.get_or_init(|| unsafe { __static_init_INITIAL_ENTRY_1_163() });
    &mut (*(cell as *const INITIAL_ENTRY_1_163_SyncCell<i32> as *mut INITIAL_ENTRY_1_163_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IDLE_1_164_SyncCell<T>(T);
impl<T> std::ops::Deref for IDLE_1_164_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IDLE_1_164_SyncCell<T> {}
unsafe impl<T> Send for IDLE_1_164_SyncCell<T> {}

unsafe fn __static_init_IDLE_1_164() -> IDLE_1_164_SyncCell<i32> {
    IDLE_1_164_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static IDLE_1_164: std::sync::OnceLock<IDLE_1_164_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IDLE_1_164_get() -> &'static i32 {
    &IDLE_1_164.get_or_init(|| unsafe { __static_init_IDLE_1_164() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IDLE_1_164_get_mut() -> &'static mut i32 {
    let cell = IDLE_1_164.get_or_init(|| unsafe { __static_init_IDLE_1_164() });
    &mut (*(cell as *const IDLE_1_164_SyncCell<i32> as *mut IDLE_1_164_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INITIAL_2_165_SyncCell<T>(T);
impl<T> std::ops::Deref for INITIAL_2_165_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INITIAL_2_165_SyncCell<T> {}
unsafe impl<T> Send for INITIAL_2_165_SyncCell<T> {}

unsafe fn __static_init_INITIAL_2_165() -> INITIAL_2_165_SyncCell<i32> {
    INITIAL_2_165_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static INITIAL_2_165: std::sync::OnceLock<INITIAL_2_165_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_2_165_get() -> &'static i32 {
    &INITIAL_2_165.get_or_init(|| unsafe { __static_init_INITIAL_2_165() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_2_165_get_mut() -> &'static mut i32 {
    let cell = INITIAL_2_165.get_or_init(|| unsafe { __static_init_INITIAL_2_165() });
    &mut (*(cell as *const INITIAL_2_165_SyncCell<i32> as *mut INITIAL_2_165_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DURING_2_166_SyncCell<T>(T);
impl<T> std::ops::Deref for DURING_2_166_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DURING_2_166_SyncCell<T> {}
unsafe impl<T> Send for DURING_2_166_SyncCell<T> {}

unsafe fn __static_init_DURING_2_166() -> DURING_2_166_SyncCell<i32> {
    DURING_2_166_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static DURING_2_166: std::sync::OnceLock<DURING_2_166_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DURING_2_166_get() -> &'static i32 {
    &DURING_2_166.get_or_init(|| unsafe { __static_init_DURING_2_166() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DURING_2_166_get_mut() -> &'static mut i32 {
    let cell = DURING_2_166.get_or_init(|| unsafe { __static_init_DURING_2_166() });
    &mut (*(cell as *const DURING_2_166_SyncCell<i32> as *mut DURING_2_166_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INITIAL_3_167_SyncCell<T>(T);
impl<T> std::ops::Deref for INITIAL_3_167_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INITIAL_3_167_SyncCell<T> {}
unsafe impl<T> Send for INITIAL_3_167_SyncCell<T> {}

unsafe fn __static_init_INITIAL_3_167() -> INITIAL_3_167_SyncCell<i32> {
    INITIAL_3_167_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static INITIAL_3_167: std::sync::OnceLock<INITIAL_3_167_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_3_167_get() -> &'static i32 {
    &INITIAL_3_167.get_or_init(|| unsafe { __static_init_INITIAL_3_167() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_3_167_get_mut() -> &'static mut i32 {
    let cell = INITIAL_3_167.get_or_init(|| unsafe { __static_init_INITIAL_3_167() });
    &mut (*(cell as *const INITIAL_3_167_SyncCell<i32> as *mut INITIAL_3_167_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HOLDING_3_168_SyncCell<T>(T);
impl<T> std::ops::Deref for HOLDING_3_168_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HOLDING_3_168_SyncCell<T> {}
unsafe impl<T> Send for HOLDING_3_168_SyncCell<T> {}

unsafe fn __static_init_HOLDING_3_168() -> HOLDING_3_168_SyncCell<i32> {
    HOLDING_3_168_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static HOLDING_3_168: std::sync::OnceLock<HOLDING_3_168_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HOLDING_3_168_get() -> &'static i32 {
    &HOLDING_3_168.get_or_init(|| unsafe { __static_init_HOLDING_3_168() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HOLDING_3_168_get_mut() -> &'static mut i32 {
    let cell = HOLDING_3_168.get_or_init(|| unsafe { __static_init_HOLDING_3_168() });
    &mut (*(cell as *const HOLDING_3_168_SyncCell<i32> as *mut HOLDING_3_168_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DURING_3_169_SyncCell<T>(T);
impl<T> std::ops::Deref for DURING_3_169_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DURING_3_169_SyncCell<T> {}
unsafe impl<T> Send for DURING_3_169_SyncCell<T> {}

unsafe fn __static_init_DURING_3_169() -> DURING_3_169_SyncCell<i32> {
    DURING_3_169_SyncCell(unsafe {  2
    })
}

/// The static, initialised exactly once.
pub static DURING_3_169: std::sync::OnceLock<DURING_3_169_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DURING_3_169_get() -> &'static i32 {
    &DURING_3_169.get_or_init(|| unsafe { __static_init_DURING_3_169() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DURING_3_169_get_mut() -> &'static mut i32 {
    let cell = DURING_3_169.get_or_init(|| unsafe { __static_init_DURING_3_169() });
    &mut (*(cell as *const DURING_3_169_SyncCell<i32> as *mut DURING_3_169_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INITIAL_8_171_SyncCell<T>(T);
impl<T> std::ops::Deref for INITIAL_8_171_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INITIAL_8_171_SyncCell<T> {}
unsafe impl<T> Send for INITIAL_8_171_SyncCell<T> {}

unsafe fn __static_init_INITIAL_8_171() -> INITIAL_8_171_SyncCell<i32> {
    INITIAL_8_171_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static INITIAL_8_171: std::sync::OnceLock<INITIAL_8_171_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_8_171_get() -> &'static i32 {
    &INITIAL_8_171.get_or_init(|| unsafe { __static_init_INITIAL_8_171() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INITIAL_8_171_get_mut() -> &'static mut i32 {
    let cell = INITIAL_8_171.get_or_init(|| unsafe { __static_init_INITIAL_8_171() });
    &mut (*(cell as *const INITIAL_8_171_SyncCell<i32> as *mut INITIAL_8_171_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DOOR_OPENING_8_172_SyncCell<T>(T);
impl<T> std::ops::Deref for DOOR_OPENING_8_172_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DOOR_OPENING_8_172_SyncCell<T> {}
unsafe impl<T> Send for DOOR_OPENING_8_172_SyncCell<T> {}

unsafe fn __static_init_DOOR_OPENING_8_172() -> DOOR_OPENING_8_172_SyncCell<i32> {
    DOOR_OPENING_8_172_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static DOOR_OPENING_8_172: std::sync::OnceLock<DOOR_OPENING_8_172_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DOOR_OPENING_8_172_get() -> &'static i32 {
    &DOOR_OPENING_8_172.get_or_init(|| unsafe { __static_init_DOOR_OPENING_8_172() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DOOR_OPENING_8_172_get_mut() -> &'static mut i32 {
    let cell = DOOR_OPENING_8_172.get_or_init(|| unsafe { __static_init_DOOR_OPENING_8_172() });
    &mut (*(cell as *const DOOR_OPENING_8_172_SyncCell<i32> as *mut DOOR_OPENING_8_172_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LAUNCH_UP_8_173_SyncCell<T>(T);
impl<T> std::ops::Deref for LAUNCH_UP_8_173_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LAUNCH_UP_8_173_SyncCell<T> {}
unsafe impl<T> Send for LAUNCH_UP_8_173_SyncCell<T> {}

unsafe fn __static_init_LAUNCH_UP_8_173() -> LAUNCH_UP_8_173_SyncCell<i32> {
    LAUNCH_UP_8_173_SyncCell(unsafe {  2
    })
}

/// The static, initialised exactly once.
pub static LAUNCH_UP_8_173: std::sync::OnceLock<LAUNCH_UP_8_173_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LAUNCH_UP_8_173_get() -> &'static i32 {
    &LAUNCH_UP_8_173.get_or_init(|| unsafe { __static_init_LAUNCH_UP_8_173() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LAUNCH_UP_8_173_get_mut() -> &'static mut i32 {
    let cell = LAUNCH_UP_8_173.get_or_init(|| unsafe { __static_init_LAUNCH_UP_8_173() });
    &mut (*(cell as *const LAUNCH_UP_8_173_SyncCell<i32> as *mut LAUNCH_UP_8_173_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LAUNCH_DOWN_8_174_SyncCell<T>(T);
impl<T> std::ops::Deref for LAUNCH_DOWN_8_174_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LAUNCH_DOWN_8_174_SyncCell<T> {}
unsafe impl<T> Send for LAUNCH_DOWN_8_174_SyncCell<T> {}

unsafe fn __static_init_LAUNCH_DOWN_8_174() -> LAUNCH_DOWN_8_174_SyncCell<i32> {
    LAUNCH_DOWN_8_174_SyncCell(unsafe {  3
    })
}

/// The static, initialised exactly once.
pub static LAUNCH_DOWN_8_174: std::sync::OnceLock<LAUNCH_DOWN_8_174_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LAUNCH_DOWN_8_174_get() -> &'static i32 {
    &LAUNCH_DOWN_8_174.get_or_init(|| unsafe { __static_init_LAUNCH_DOWN_8_174() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LAUNCH_DOWN_8_174_get_mut() -> &'static mut i32 {
    let cell = LAUNCH_DOWN_8_174.get_or_init(|| unsafe { __static_init_LAUNCH_DOWN_8_174() });
    &mut (*(cell as *const LAUNCH_DOWN_8_174_SyncCell<i32> as *mut LAUNCH_DOWN_8_174_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DONE_LAUNCH_8_175_SyncCell<T>(T);
impl<T> std::ops::Deref for DONE_LAUNCH_8_175_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DONE_LAUNCH_8_175_SyncCell<T> {}
unsafe impl<T> Send for DONE_LAUNCH_8_175_SyncCell<T> {}

unsafe fn __static_init_DONE_LAUNCH_8_175() -> DONE_LAUNCH_8_175_SyncCell<i32> {
    DONE_LAUNCH_8_175_SyncCell(unsafe {  4
    })
}

/// The static, initialised exactly once.
pub static DONE_LAUNCH_8_175: std::sync::OnceLock<DONE_LAUNCH_8_175_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DONE_LAUNCH_8_175_get() -> &'static i32 {
    &DONE_LAUNCH_8_175.get_or_init(|| unsafe { __static_init_DONE_LAUNCH_8_175() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DONE_LAUNCH_8_175_get_mut() -> &'static mut i32 {
    let cell = DONE_LAUNCH_8_175.get_or_init(|| unsafe { __static_init_DONE_LAUNCH_8_175() });
    &mut (*(cell as *const DONE_LAUNCH_8_175_SyncCell<i32> as *mut DONE_LAUNCH_8_175_SyncCell<i32>)).0
}
pub type SAMState = i32;
pub const SAMState_SAM_NONE: SAMState = -1;
pub const SAMState_SAM_UNDERGROUND: SAMState = 0;
pub const SAMState_SAM_RISING: SAMState = 1;
pub const SAMState_SAM_READY: SAMState = 2;
pub const SAMState_SAM_FIRING: SAMState = 3;
pub const SAMState_SAM_READY2: SAMState = 4;
pub const SAMState_SAM_FIRING2: SAMState = 5;
pub const SAMState_SAM_LOCKING: SAMState = 6;
pub const SAMState_SAM_LOWERING: SAMState = 7;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CenterOffset_108_SyncCell<T>(T);
impl<T> std::ops::Deref for CenterOffset_108_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CenterOffset_108_SyncCell<T> {}
unsafe impl<T> Send for CenterOffset_108_SyncCell<T> {}

unsafe fn __static_init_CenterOffset_108() -> CenterOffset_108_SyncCell<[u32; 9]> {
    CenterOffset_108_SyncCell(unsafe {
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
pub static CenterOffset_108: std::sync::OnceLock<CenterOffset_108_SyncCell<[u32; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CenterOffset_108_get() -> &'static [u32; 9] {
    &CenterOffset_108.get_or_init(|| unsafe { __static_init_CenterOffset_108() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CenterOffset_108_get_mut() -> &'static mut [u32; 9] {
    let cell = CenterOffset_108.get_or_init(|| unsafe { __static_init_CenterOffset_108() });
    &mut (*(cell as *const CenterOffset_108_SyncCell<[u32; 9]> as *mut CenterOffset_108_SyncCell<[u32; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VTable_109_SyncCell<T>(T);
impl<T> std::ops::Deref for VTable_109_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VTable_109_SyncCell<T> {}
unsafe impl<T> Send for VTable_109_SyncCell<T> {}

unsafe fn __static_init_VTable_109() -> VTable_109_SyncCell<*mut c_void> {
    VTable_109_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static VTable_109: std::sync::OnceLock<VTable_109_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VTable_109_get() -> &'static *mut c_void {
    &VTable_109.get_or_init(|| unsafe { __static_init_VTable_109() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VTable_109_get_mut() -> &'static mut *mut c_void {
    let cell = VTable_109.get_or_init(|| unsafe { __static_init_VTable_109() });
    &mut (*(cell as *const VTable_109_SyncCell<*mut c_void> as *mut VTable_109_SyncCell<*mut c_void>)).0
}

pub unsafe fn Occupy_List_Contains_120(mut list: *const i16, mut cell: i16) -> bool {
    'loop_: while (((*list) as i32) != (32767)) {
        if (((*list) as i32) == (cell as i32)) {
            return true;
        }
        list.postfix_inc();
    }
    return false;
}

pub unsafe fn __cpp2rust_init_globals() {
    *PRIMARY_22_get();
    *ARCHIVE_23_get();
    *SELL_24_get();
    *CenterOffset_108_get();
    *VTable_109_get();
}
