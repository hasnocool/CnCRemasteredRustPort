use std::ffi::{c_char, c_void};

// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
//
// `TECHNO.CPP` names the map, the object collections, the type tables, the
// weapons/warheads and the window list; `function.h`/`EXTERNS.H` supply them
// in the shipped tree. They are defined here so the shipped bodies keep
// their spelling; `lib.rs` drives them through the accessors below, and the
// C++ harness drives its own definitions from
// `cpp/extracted/techno_td/technostub.cpp`.
// ---------------------------------------------------------------------------

pub static mut WindowList_4: std::cell::LazyCell<[[i32; 8]; 8]> =
    std::cell::LazyCell::new(|| [[0; 8]; 8]);
pub static mut Frame_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut GameToPlay_21: std::cell::LazyCell<GameEnum> =
    std::cell::LazyCell::new(|| 0);
pub static mut PlayerPtr_22: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut PipShapes_24: std::cell::LazyCell<*const c_void> =
    std::cell::LazyCell::new(|| std::ptr::null());
pub static mut Weapons_25: std::cell::LazyCell<[WeaponTypeClass; 25]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Warheads_26: std::cell::LazyCell<[WarheadTypeClass; 12]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut LogicPage_29: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut Map_33: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildLevel_35: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Rule_37: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Buildings_42: std::cell::LazyCell<DynamicVectorClass_BuildingClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Units_43: std::cell::LazyCell<DynamicVectorClass_UnitClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Infantry_44: std::cell::LazyCell<DynamicVectorClass_InfantryClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Aircraft_45: std::cell::LazyCell<DynamicVectorClass_AircraftClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Special_70: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTypes_83: std::cell::LazyCell<[HouseTypeClass; 10]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_84: std::cell::LazyCell<[BuildingTypeClass; 65]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_85: std::cell::LazyCell<[UnitTypeClass; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_86: std::cell::LazyCell<[InfantryTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_87: std::cell::LazyCell<[AircraftTypeClass; 5]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_89: std::cell::LazyCell<[OverlayTypeClass; 30]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Debug_Map_102: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut AllowVoice_103: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Debug_Unshroud_104: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut CurrentObject_105: std::cell::LazyCell<DynamicVectorClass_ObjectClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut SpecialDialog_106: std::cell::LazyCell<SpecialDialogType> =
    std::cell::LazyCell::new(|| 0);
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
pub type KeyNumType = u16;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_LALT: KeyNumType = 1;
pub const KeyNumType_KN_LCTRL: KeyNumType = 2;
pub const KeyNumType_KN_LSHIFT: KeyNumType = 3;
pub const KeyNumType_KN_RCTRL: KeyNumType = 4;
pub const KeyNumType_KN_RALT: KeyNumType = 5;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_ERROR: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 2;
pub const WindowNumberType_WINDOW_MENU: WindowNumberType = 3;
pub const WindowNumberType_WINDOW_SIDEBAR: WindowNumberType = 4;
pub const WindowNumberType_WINDOW_EDITOR: WindowNumberType = 5;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 6;
pub const WindowNumberType_WINDOW_VIRTUAL: WindowNumberType = 7;
pub type ShapeFlags_Type = u32;
pub const ShapeFlags_Type_SHAPE_NORMAL: ShapeFlags_Type = 0;
pub const ShapeFlags_Type_SHAPE_HORZ_REV: ShapeFlags_Type = 1;
pub const ShapeFlags_Type_SHAPE_VERT_REV: ShapeFlags_Type = 2;
pub const ShapeFlags_Type_SHAPE_SCALING: ShapeFlags_Type = 4;
pub const ShapeFlags_Type_SHAPE_VIEWPORT_REL: ShapeFlags_Type = 16;
pub const ShapeFlags_Type_SHAPE_WIN_REL: ShapeFlags_Type = 16;
pub const ShapeFlags_Type_SHAPE_CENTER: ShapeFlags_Type = 32;
pub const ShapeFlags_Type_SHAPE_BOTTOM: ShapeFlags_Type = 64;
pub const ShapeFlags_Type_SHAPE_FADING: ShapeFlags_Type = 256;
pub const ShapeFlags_Type_SHAPE_PREDATOR: ShapeFlags_Type = 512;
pub const ShapeFlags_Type_SHAPE_COMPACT: ShapeFlags_Type = 1024;
pub const ShapeFlags_Type_SHAPE_PRIORITY: ShapeFlags_Type = 2048;
pub const ShapeFlags_Type_SHAPE_GHOST: ShapeFlags_Type = 4096;
pub const ShapeFlags_Type_SHAPE_SHADOW: ShapeFlags_Type = 8192;
pub const ShapeFlags_Type_SHAPE_PARTIAL: ShapeFlags_Type = 16384;
pub const ShapeFlags_Type_SHAPE_COLOR: ShapeFlags_Type = 32768;
pub unsafe fn operator_bitor_2(mut a: ShapeFlags_Type, mut b: ShapeFlags_Type) -> ShapeFlags_Type {
    return (((a as i32) | (b as i32)) as ShapeFlags_Type);
}
pub unsafe fn operator_bitand_3(mut a: ShapeFlags_Type, mut b: ShapeFlags_Type) -> ShapeFlags_Type {
    return (((a as i32) & (b as i32)) as ShapeFlags_Type);
}
pub type PipEnum = u8;
pub const PipEnum_PIP_EMPTY: PipEnum = 0;
pub const PipEnum_PIP_FULL: PipEnum = 1;
pub const PipEnum_PIP_PRIMARY: PipEnum = 2;
pub const PipEnum_PIP_READY: PipEnum = 3;
pub const PipEnum_PIP_HOLDING: PipEnum = 4;
pub const PipEnum_PIP_ENGINEER: PipEnum = 5;
pub const PipEnum_PIP_CIVILIAN: PipEnum = 6;
pub const PipEnum_PIP_COMMANDO: PipEnum = 7;
pub type WindowIndexType = u32;
pub const WindowIndexType_WINDOWX: WindowIndexType = 0;
pub const WindowIndexType_WINDOWY: WindowIndexType = 1;
pub const WindowIndexType_WINDOWWIDTH: WindowIndexType = 2;
pub const WindowIndexType_WINDOWHEIGHT: WindowIndexType = 3;
pub const WindowIndexType_WINDOWFCOL: WindowIndexType = 4;
pub const WindowIndexType_WINDOWBCOL: WindowIndexType = 5;
pub const WindowIndexType_WINDOWCURSORX: WindowIndexType = 6;
pub const WindowIndexType_WINDOWCURSORY: WindowIndexType = 7;
pub const WindowIndexType_WINDOWPADDING: WindowIndexType = 4096;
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
pub unsafe fn operator_post_inc_5(mut value: *mut HousesType, mut _a1: i32) -> *mut HousesType {
    (*value) = ((((*value) as i32) + (1)) as HousesType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_6(mut value: *mut StructType, mut _a1: i32) -> *mut StructType {
    (*value) = ((((*value) as i32) + (1)) as StructType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_7(mut value: *mut UnitType, mut _a1: i32) -> *mut UnitType {
    (*value) = ((((*value) as i32) + (1)) as UnitType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_8(mut value: *mut InfantryType, mut _a1: i32) -> *mut InfantryType {
    (*value) = ((((*value) as i32) + (1)) as InfantryType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_9(mut value: *mut AircraftType, mut _a1: i32) -> *mut AircraftType {
    (*value) = ((((*value) as i32) + (1)) as AircraftType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_10(mut value: *mut ZoneType, mut _a1: i32) -> *mut ZoneType {
    (*value) = ((((*value) as i32) + (1)) as ZoneType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_11(mut value: *mut UrgencyType, mut _a1: i32) -> *mut UrgencyType {
    (*value) = ((((*value) as i32) + (1)) as UrgencyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_12(mut value: *mut FacingType, mut _a1: i32) -> *mut FacingType {
    (*value) = ((((*value) as i32) + (1)) as FacingType);
    return &mut (*value);
}
pub unsafe fn operator_post_dec_13(mut value: *mut FacingType, mut _a1: i32) -> *mut FacingType {
    (*value) = ((((*value) as i32) - (1)) as FacingType);
    return &mut (*value);
}
pub unsafe fn operator_post_dec_14(mut value: *mut UrgencyType, mut _a1: i32) -> *mut UrgencyType {
    (*value) = ((((*value) as i32) - (1)) as UrgencyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_15(mut value: *mut StrategyType, mut _a1: i32) -> *mut StrategyType {
    (*value) = ((((*value) as i32) + (1)) as StrategyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_16(mut value: *mut DiffType, mut _a1: i32) -> *mut DiffType {
    (*value) = ((((*value) as i32) + (1)) as DiffType);
    return &mut (*value);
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
        return (((unsafe { TCountDownTimerClass::Time(this as *mut TCountDownTimerClass) }) == (0)) as i32);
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
pub type anon_18 = u32;
pub const anon_18_ANIMATION_STAGES: anon_18 = 102;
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
        (unsafe { FacingClass::Set_Current(this as *mut FacingClass, facing) });
        (unsafe { FacingClass::Set_Desired(this as *mut FacingClass, facing) });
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
impl StageClass {
    pub unsafe fn Fetch_Stage(this: *const Self) -> i32 {
        return ((*this).Stage as i32);
    }
    pub unsafe fn Fetch_Rate(this: *const Self) -> i32 {
        return ((*this).Rate as i32);
    }
    pub unsafe fn Set_Stage(this: *mut Self, mut stage: i32) {
        (*this).Stage = (stage as u16);
    }
    pub unsafe fn Set_Rate(this: *mut Self, mut rate: u8) {
        (*this).Rate = {
            (*this).StageTimer = rate;
            (*this).StageTimer
        };
    }
    pub unsafe fn AI(this: *mut Self) {}
    pub unsafe fn Graphic_Logic(this: *mut Self) -> bool {
        if ((*this).Rate != 0) {
            (*this).StageTimer.postfix_dec();
            if !((*this).StageTimer != 0) {
                (*this).Stage.postfix_inc();
                (*this).StageTimer = (*this).Rate;
                return true;
            }
        }
        return false;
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
#[derive(Copy, Clone, Default)]
pub struct FireDataType {
    pub Center: u32,
    pub Distance: i32,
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
    pub ClassOf: *const ObjectTypeClass,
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
    pub unsafe fn Class_Of(this: *const Self) -> *const ObjectTypeClass {
        return &(*(*this).ClassOf);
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
    pub ClassOf: *const ObjectTypeClass,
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
    pub ClassOf: *const ObjectTypeClass,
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
    pub unsafe fn In_Radio_Contact(this: *const Self) -> bool {
        return (!(((*this).Radio).is_null()));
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
pub struct FlasherClass {
    /// Packed bitfields: FlashCount bits 0..7, IsBlushing bits 7..8.
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 10],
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CargoClass {
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
}
impl CargoClass {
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
pub type anon_19 = u32;
pub const anon_19_IS_CLOSED: anon_19 = 0;
pub const anon_19_IS_OPENING: anon_19 = 1;
pub const anon_19_IS_OPEN: anon_19 = 2;
pub const anon_19_IS_CLOSING: anon_19 = 3;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DoorClass {
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_19,
    /// Packed bitfields: IsToRedraw bits 0..1.
    pub Bits_IsToRedraw: u32,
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
    pub unsafe fn Time_To_Redraw(this: *mut Self) -> bool {
        return (((*this).get_IsToRedraw()) != 0);
    }
    pub unsafe fn Clear_Redraw_Flag(this: *mut Self) {
        (*this).set_IsToRedraw( (false as u32));
    }
    pub unsafe fn Is_Door_Opening(this: *mut Self) -> bool {
        return (((*this).State as i32) == (anon_19_IS_OPENING as i32));
    }
    pub unsafe fn Is_Door_Closing(this: *mut Self) -> bool {
        return (((*this).State as i32) == (anon_19_IS_CLOSING as i32));
    }
    pub unsafe fn Is_Door_Open(this: *mut Self) -> bool {
        return (((*this).State as i32) == (anon_19_IS_OPEN as i32));
    }
    pub unsafe fn Is_Door_Closed(this: *mut Self) -> bool {
        return (((*this).State as i32) == (anon_19_IS_CLOSED as i32));
    }
    pub unsafe fn Code_Pointers(this: *mut Self) {
        return;
    }
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        return;
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CrewClass {
    pub Kills: u16,
}
impl CrewClass {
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
pub struct HouseClass {
    pub Class: *const HouseTypeClass,
    pub FirepowerBias: f32,
    pub ArmorBias: f32,
    pub ROFBias: f32,
    /// Packed bitfields: IsHuman bits 0..1, IsDiscovered bits 1..2, IsActive bits 2..3.
    pub Bits_IsHuman: u32,
    pub DestroyedAircraft: *mut UnitTrackerClass,
    pub DestroyedInfantry: *mut UnitTrackerClass,
    pub DestroyedUnits: *mut UnitTrackerClass,
    pub DestroyedBuildings: *mut UnitTrackerClass,
    pub Power: i32,
    pub Drain: i32,
    pub UnitsKilled: [u32; 10],
    pub UnitsLost: u32,
    pub BuildingsKilled: [u32; 10],
    pub BuildingsLost: u32,
    pub WhoLastHurtMe: HousesType,
    pub Enemy: HousesType,
    pub IQ: i32,
    pub Difficulty: DiffType,
    pub ActLike: HousesType,
    pub BScan: u32,
    pub CostBias: f32,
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
    pub fn get_IsDiscovered(&self) -> u32 {
        (((self.Bits_IsHuman >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscovered(&mut self, value: u32) {
        self.Bits_IsHuman = (self.Bits_IsHuman & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsHuman >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsHuman = (self.Bits_IsHuman & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

}

#[repr(C)]
#[derive(Clone)]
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
    pub ClassOf: *const ObjectTypeClass,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_19,
    pub Bits_IsToRedraw: u32,
    pub Kills: u16,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Bits: u32,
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
    pub fn get_IsTickedOff(&self) -> u32 {
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

}

impl TechnoClass {
pub unsafe fn construct_1(this: *mut Self, mut house: HousesType) {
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
        (&raw mut (*this).ArchiveTarget).write(0_u16);
        (&raw mut (*this).House).write((unsafe { HouseClass::As_Pointer(house) }));
        (&raw mut (*this).Cloak).write(0_u8);

        (&raw mut (*this).TarCom).write((0_u16));
        (&raw mut (*this).SuspendedTarCom).write(0_u16);

        (&raw mut (*this).Arm).write(0_u8);
        (&raw mut (*this).Ammo).write(0_i32);
        (&raw mut (*this).Lines).write([[0_i32; 5]; 3]);
        (&raw mut (*this).LineCount).write(0_i32);
        (&raw mut (*this).LineFrame).write(0_i32);
        (&raw mut (*this).LineMaxFrames).write(0_i32);
        (&raw mut (*this).PurchasePrice).write(0_i32);
        (&raw mut (*this).IsDiscoveredByPlayerMask).write(0_u32);
        (&raw mut (*this).SaveLoadPadding_TechnoClass).write([0_u8; 16]);
        (*this).ArchiveTarget = (0_u16);
        (*this).Arm = 0_u8;
        (*this).Ammo = -1_i32;
        (*this).LineCount = 0;
        (*this).LineFrame = 0;
        (*this).LineMaxFrames = 0;
        (*this).PurchasePrice = 0;
        (*this).set_IsTickedOff( (false as u32));
        (*this).Cloak = CloakType_UNCLOAKED;
        (unsafe { StageClass::Set_Stage(&raw mut (*this).CloakingDevice, 1) });
        (unsafe { StageClass::Set_Rate(&raw mut (*this).CloakingDevice, 0_u8) });
        (*this).set_IsCloakable( (false as u32));
        (*this).set_IsALemon( (false as u32));
        (*this).set_IsALoaner( (false as u32));
        (*this).set_IsDiscoveredByComputer( (false as u32));
        (*this).set_IsDiscoveredByPlayer( (false as u32));
        (*this).set_IsInRecoilState( (false as u32));
        (*this).set_IsLeader( (false as u32));
        (*this).set_IsLocked( (false as u32));
        (*this).set_IsSecondShot( (false as u32));
        (*this).set_IsTethered( (false as u32));
        (*this).SuspendedTarCom = (0_u16);
        (unsafe { FacingClass::Set(&raw mut (*this).PrimaryFacing, DirType_DIR_N) });
        (*this).IsDiscoveredByPlayerMask = 0_u32;
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_21)) as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            (*this).set_IsOwnedByPlayer( (((house as i32)
                == ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22))).Class).House
                    as i32)) as u32));
        } else {
            (*this).set_IsOwnedByPlayer( (*(*this).House).get_IsHuman());
        }
        if ((unsafe { Random_Pick_23(0, 255) }) < ((*(*(*this).House).Class).Lemon as i32)) {
            (*this).set_IsALemon( (true as u32));
        }
    }
pub unsafe fn Techno_Type_Class(this: *const Self) -> *const TechnoTypeClass {
        return ((unsafe { ObjectClass::Class_Of(this as *const ObjectClass) }) as *const TechnoTypeClass);
    }
pub unsafe fn Debug_Dump(this: *const Self, mut mono: *mut MonoClass) {
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 0, 0) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"(%04X)p=%d,d=%d".as_ptr(),
                Box::new([
                    (unsafe {
                        HouseClass::Power_Fraction(&raw const (*((*this).House).cast_const()))
                    })
                    .into(),
                    ((*(*this).House).Power).into(),
                    ((*(*this).House).Drain).into(),
                ]),
            )
        });
        (unsafe {
            MonoClass::Text_Print(
                &raw mut (*mono),
                c"X".as_ptr(),
                ((16) + (if ((*this).get_IsALoaner() != 0) { 2 } else { 0 })),
                11,
            )
        });
        (unsafe {
            MonoClass::Text_Print(
                &raw mut (*mono),
                c"X".as_ptr(),
                ((16) + (if ((*this).get_IsLocked() != 0) { 2 } else { 0 })),
                9,
            )
        });
        (unsafe {
            MonoClass::Text_Print(
                &raw mut (*mono),
                c"X".as_ptr(),
                ((16) + (if ((*this).get_IsInRecoilState() != 0) { 2 } else { 0 })),
                17,
            )
        });
        (unsafe {
            MonoClass::Text_Print(
                &raw mut (*mono),
                c"X".as_ptr(),
                ((16) + (if ((*this).get_IsTethered() != 0) { 2 } else { 0 })),
                8,
            )
        });
        (unsafe {
            MonoClass::Text_Print(
                &raw mut (*mono),
                c"X".as_ptr(),
                ((16) + (if ((*this).get_IsOwnedByPlayer() != 0) { 2 } else { 0 })),
                5,
            )
        });
        (unsafe {
            MonoClass::Text_Print(
                &raw mut (*mono),
                c"X".as_ptr(),
                ((16)
                    + (if ((*this).get_IsDiscoveredByPlayer() != 0) {
                        2
                    } else {
                        0
                    })),
                6,
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 28, 7) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%2d".as_ptr(),
                Box::new([((*this).Arm as i32).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 34, 1) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%04X".as_ptr(),
                Box::new([((*this).TarCom as i32).into()]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 29, 3) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%02X".as_ptr(),
                Box::new([
                    ((unsafe { FacingClass::Current(&raw const (*this).PrimaryFacing) }) as i32)
                        .into(),
                ]),
            )
        });
        (unsafe { FlasherClass::Debug_Dump((this).cast_const() as *const FlasherClass, mono) });
        (unsafe { StageClass::Debug_Dump((this).cast_const() as *const StageClass, mono) });
        (unsafe { RadioClass::Debug_Dump((this).cast_const() as *const RadioClass, mono) });
    }
pub unsafe fn Revealed(this: *mut Self, mut house: *mut HouseClass) -> bool {
        if (house).is_null() {
            return false;
        }
        if (unsafe { TechnoClass::Is_Discovered_By_Player((this).cast_const() as *const TechnoClass, house) }) {
            return false;
        }
        if (((*house).get_IsHuman() as i32) == (false as i32)) {
            if ((*this).get_IsDiscoveredByComputer() != 0) {
                return false;
            }
        }
        if (unsafe { ObjectClass::Revealed(this as *mut ObjectClass, house) }) {
            if (!((*house).get_IsHuman() != 0))
                && (((*this).Mission as i32) == (MissionType_MISSION_AMBUSH as i32))
            {
                (unsafe { MissionClass::Assign_Mission(this as *mut MissionClass, MissionType_MISSION_HUNT) });
            }
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_21)) as i32)
                == (GameEnum_GAME_NORMAL as i32))
            {
                if ((house) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22))) {
                    if !((*this).get_IsOwnedByPlayer() != 0) {
                        if !((*this).Trigger).is_null() {
                            (unsafe {
                                let _object: *mut ObjectClass = (this as *mut ObjectClass);
                                TriggerClass::Spring_4(
                                    &raw mut (*(*this).Trigger),
                                    EventType_EVENT_DISCOVERED,
                                    _object,
                                )
                            });
                        }
                        (*(*this).House).set_IsDiscovered( (true as u32));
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
                        (unsafe { ObjectClass::Look(this as *mut ObjectClass, false) });
                    }
                }
            } else {
                if ((*house).get_IsHuman() != 0) {
                    (unsafe { TechnoClass::Set_Discovered_By_Player(this as *mut TechnoClass, house) });
                } else {
                    (*this).set_IsDiscoveredByComputer( (true as u32));
                }
                (unsafe { ObjectClass::Look(this as *mut ObjectClass, false) });
            }
            return (true);
        }
        return (false);
    }
pub unsafe fn Hidden(this: *mut Self) {
        if !(unsafe {
            TechnoClass::Is_Discovered_By_Player((this).cast_const() as *const TechnoClass, std::ptr::null_mut())
        }) {
            return;
        }
        if !((*(*this).House).get_IsHuman() != 0) {
            (unsafe { TechnoClass::Clear_Discovered_By_Players(this as *mut TechnoClass) });
        }
    }
pub unsafe fn Mark(this: *mut Self, mut mark: MarkType) -> bool {
        if (unsafe { ObjectClass::Mark(this as *mut ObjectClass, mark) }) {
            if ((*this).get_IsTethered() != 0) {
                (unsafe { RadioClass::Transmit_Message_5(this as *mut RadioClass, RadioMessageType_RADIO_REDRAW) });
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
        'switch: {
            match { (message as i32) } {
                __v if __v == (RadioMessageType_RADIO_ATTACK_THIS as i32) => {
                    if (((*(unsafe { TechnoClass::Techno_Type_Class((this).cast_const() as *const TechnoClass) })).Primary
                        as i32)
                        != (WeaponType_WEAPON_NONE as i32))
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
                            RadioClass::Transmit_Message_4(this as *mut RadioClass,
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
                            RadioClass::Transmit_Message_4(this as *mut RadioClass,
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
                        RadioClass::Transmit_Message_4(this as *mut RadioClass, RadioMessageType_RADIO_UNTETHER, from)
                    });
                    return (unsafe {
                        RadioClass::Transmit_Message_4(this as *mut RadioClass, RadioMessageType_RADIO_OVER_OUT, from)
                    });
                }
                __v if __v == (RadioMessageType_RADIO_OVER_OUT as i32) => {
                    (unsafe {
                        RadioClass::Transmit_Message_4(this as *mut RadioClass, RadioMessageType_RADIO_UNTETHER, from)
                    });
                    (unsafe { RadioClass::Receive_Message(this as *mut RadioClass, from, message, param) });
                    return (RadioMessageType_RADIO_ROGER);
                }
                __v if __v == (RadioMessageType_RADIO_UNLOAD as i32)
                    || __v == (RadioMessageType_RADIO_BACKUP_NOW as i32)
                    || __v == (RadioMessageType_RADIO_HOLD_STILL as i32) =>
                {
                    (unsafe {
                        RadioClass::Transmit_Message_4(this as *mut RadioClass, RadioMessageType_RADIO_TETHER, from)
                    });
                    (unsafe { RadioClass::Receive_Message(this as *mut RadioClass, from, message, param) });
                    return (RadioMessageType_RADIO_ROGER);
                }
                __v if __v == (RadioMessageType_RADIO_RELOAD as i32) => {
                    if (((*this).Ammo)
                        == ((*(unsafe { TechnoClass::Techno_Type_Class((this).cast_const() as *const TechnoClass) }))
                            .MaxAmmo))
                    {
                        return (RadioMessageType_RADIO_NEGATIVE);
                    }
                    (*this).Ammo.postfix_inc();
                    return (RadioMessageType_RADIO_ROGER);
                }
                __v if __v == (RadioMessageType_RADIO_REPAIR as i32) => {
                    if ((unsafe { ObjectClass::Health_Ratio(this as *mut ObjectClass) }) < (256_u32)) {
                        let mut cost: i32 = (unsafe {
                            TechnoTypeClass::Repair_Cost(
                                &raw const (*(unsafe {
                                    TechnoClass::Techno_Type_Class((this).cast_const() as *const TechnoClass)
                                })),
                            )
                        });
                        cost = (if ((cost) > (1)) { (cost) } else { (1) });
                        let mut step: i32 = (unsafe {
                            TechnoTypeClass::Repair_Step(
                                &raw const (*(unsafe {
                                    TechnoClass::Techno_Type_Class((this).cast_const() as *const TechnoClass)
                                })),
                            )
                        });
                        step = (if ((step) > (1)) { (step) } else { (1) });
                        if ((unsafe {
                            HouseClass::Available_Money(&raw const (*((*this).House).cast_const()))
                        }) >= (cost))
                        {
                            (unsafe {
                                HouseClass::Spend_Money(&raw mut (*(*this).House), (cost as u32))
                            });
                            (*this).Strength = (((*this).Strength as i32) + step) as i16;
                            return (RadioMessageType_RADIO_ROGER);
                        }
                    }
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return (unsafe { RadioClass::Receive_Message(this as *mut RadioClass, from, message, param) });
    }
pub unsafe fn Per_Cell_Process(this: *mut Self, mut _a0: bool) {
        let mut cell: i16 =
            (unsafe { Coord_Cell_97((unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) })) });
        if (unsafe {
            MapClass::In_Radar_9(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                cell,
            )
        }) {
            if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) == (RTTIType_RTTI_UNIT as i32))
            {
                let mut u: *mut UnitClass = (this as *mut UnitClass);
                if (((unsafe { UnitClass::to_UnitType(&raw const (*u)) }) as i32)
                    != (UnitType_UNIT_HOVER as i32))
                    && (((unsafe { UnitClass::to_UnitType(&raw const (*u)) }) as i32)
                        != (UnitType_UNIT_GUNBOAT as i32))
                {
                    (*this).set_IsLocked( (true as u32));
                }
            } else {
                (*this).set_IsLocked( (true as u32));
            }
        }
        if (!(unsafe {
            TechnoClass::Is_Discovered_By_Player((this).cast_const() as *const TechnoClass, std::ptr::null_mut())
        })) && (unsafe {
            CellClass::Is_Visible_15(
                &raw const (*(unsafe {
                    MapClass::operator_index_2(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                        cell,
                    )
                })),
                (*this).House,
            )
        }) {
            (unsafe {
                let _house: *mut HouseClass = (*this).House;
                TechnoClass::Revealed(this as *mut TechnoClass, _house)
            });
        }
    }
pub unsafe fn Draw_It(this: *mut Self, mut x: i32, mut y: i32, mut window: WindowNumberType) {
        (unsafe { DoorClass::Clear_Redraw_Flag(this as *mut DoorClass) });
        let show_health_bar: bool = ((((*this).Strength as i32) > (0))
            && (!(unsafe {
                TechnoClass::Is_Cloaked_54(
                    (this).cast_const(),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22)).cast_const(),
                )
            })))
            && (((unsafe { TechnoClass::Is_Selected_By_Player((this).cast_const() as *const TechnoClass) })
                || ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_70))
                    .HealthBarDisplayMode as i32)
                    == (SpecialClass_eHealthBarDisplayMode_HB_DAMAGED as i32))
                    && (((*this).Strength as i32)
                        < ((*(unsafe { TechnoClass::Techno_Type_Class((this).cast_const() as *const TechnoClass) }))
                            .MaxStrength as i32))))
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_70))
                    .HealthBarDisplayMode as i32)
                    == (SpecialClass_eHealthBarDisplayMode_HB_ALWAYS as i32)));
        let mut width: i32 = 0_i32;
        let mut height: i32 = 0_i32;
        (unsafe {
            ObjectTypeClass::Dimensions(
                &raw const (*(unsafe { ObjectClass::Class_Of(this as *const ObjectClass) })),
                &mut width,
                &mut height,
            )
        });
        let mut lx: i32 = ((width) / (2));
        let mut ly: i32 = ((height) / (2));
        let mut dx: i32 = ((width) / (5));
        let mut dy: i32 = ((height) / (5));
        let mut fudge: i32 = if show_health_bar { 4 } else { 0 };
        if (((*this).LineFrame) < ((*this).LineMaxFrames)) {
            let mut start_line: i32 =
                if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32)) {
                    (if ((0) > (((*this).LineCount) - (1))) {
                        (0)
                    } else {
                        (((*this).LineCount) - (1))
                    })
                } else {
                    0
                };
            {
                let mut i: i32 = start_line;
                'loop_: while ((i) < ((*this).LineCount)) {
                    'for_body: {
                        (unsafe {
                            let _x: i32 = (*this).Lines[(i) as usize][(0) as usize];
                            let _y: i32 = (*this).Lines[(i) as usize][(1) as usize];
                            let _x1: i32 = (*this).Lines[(i) as usize][(2) as usize];
                            let _y1: i32 = (*this).Lines[(i) as usize][(3) as usize];
                            let _color: u8 = ((*this).Lines[(i) as usize][(4) as usize] as u8);
                            let _frame: i32 = (*this).LineFrame;
                            CC_Draw_Line_107(_x, _y, _x1, _y1, _color, _frame, window)
                        });
                    }
                    i.postfix_inc();
                }
            }
            if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32)) {
                (*this).LineFrame.postfix_inc();
            }
        }
        if (unsafe { TechnoClass::Is_Selected_By_Player((this).cast_const() as *const TechnoClass) }) || (show_health_bar)
        {
            let mut draw_window: GraphicViewPortClass = std::mem::zeroed();
    GraphicViewPortClass::construct_1(&raw mut draw_window,
                    (unsafe {
                        GraphicViewPortClass::Get_Graphic_Buffer(
                            &raw const (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_29,
                            ))
                            .cast_const()),
                        )
                    }),
                    ((((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_4))
                        [(window) as usize][(WindowIndexType_WINDOWX) as usize])
                        << (3))
                        + (unsafe {
                            GraphicViewPortClass::Get_XPos(
                                &raw const (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_29,
                                ))
                                .cast_const()),
                            )
                        })),
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_4))
                        [(window) as usize][(WindowIndexType_WINDOWY) as usize])
                        + (unsafe {
                            GraphicViewPortClass::Get_YPos(
                                &raw const (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_29,
                                ))
                                .cast_const()),
                            )
                        })),
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_4))
                        [(window) as usize][(WindowIndexType_WINDOWWIDTH) as usize])
                        << (3)),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_4))
                        [(window) as usize][(WindowIndexType_WINDOWHEIGHT) as usize]
                );
            if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                == (RTTIType_RTTI_INFANTRY as i32))
            {
                y -= 6;
            }
            if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32))
                && (((*(unsafe { ObjectClass::Class_Of(this as *const ObjectClass) } as *const BuildingTypeClass)).Type as i32)
                    == (StructType_STRUCT_BARRACKS as i32))
            {
                y -= 5;
            }
            if show_health_bar {
                let mut ratio: u32 = (unsafe { ObjectClass::Health_Ratio(this as *mut ObjectClass) });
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
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).FadingShade)
                            .cast_const(),
                    )
                });
                (unsafe {
                    let _x1: i32 = xx;
                    let _y1: i32 = yy;
                    let _x2: i32 = (((xx) + (width)) - (1));
                    let _y2: i32 = ((yy) + (3));
                    GraphicViewPortClass::Draw_Rect(&raw mut draw_window, _x1, _y1, _x2, _y2, 0)
                });
                pwidth =
                    ((unsafe { Fixed_To_Cardinal_108((((width) - (2)) as u32), ratio) }) as i32);
                pwidth = (unsafe { Bound_109(pwidth, 1, ((width) - (2))) });
                color = 10;
                if ((ratio) < (127_u32)) {
                    color = 14;
                }
                if ((ratio) < (63_u32)) {
                    color = 12;
                }
                (unsafe {
                    let _x1: i32 = ((xx) + (1));
                    let _y1: i32 = ((yy) + (1));
                    let _x2: i32 = ((xx) + (pwidth));
                    let _y2: i32 = ((yy) + ((3) - (1)));
                    GraphicViewPortClass::Fill_Rect(&raw mut draw_window, _x1, _y1, _x2, _y2, color)
                });
            }
            if (unsafe { TechnoClass::Is_Selected_By_Player((this).cast_const() as *const TechnoClass) }) {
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
        let mut selected: bool =
            (unsafe { TechnoClass::Is_Selected_By_Player((this).cast_const() as *const TechnoClass) })
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_70))
                    .ResourceBarDisplayMode as i32)
                    == (SpecialClass_eResourceBarDisplayMode_RB_ALWAYS as i32));
        if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32))
            || ((selected)
                && (unsafe {
                    HouseClass::Is_Ally_3(
                        &raw const (*((*this).House).cast_const()),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22)).cast_const(),
                    )
                }))
        {
            (unsafe {
                TechnoClass::Draw_Pips(this as *mut TechnoClass, (((x) - (lx)) + (5)), (((y) + (ly)) - (3)), window)
            });
        }
    }
pub unsafe fn Unlimbo(this: *mut Self, mut coord: u32, mut dir: DirType) -> bool {
        if (unsafe { ObjectClass::Unlimbo_5(this as *mut ObjectClass, coord, dir) }) {
            (*this).PrimaryFacing = {
                let mut __v: FacingClass = std::mem::zeroed();
                FacingClass::construct_1(&raw mut __v, dir);
                __v
            };
            (unsafe { TechnoClass::Enter_Idle_Mode(this as *mut TechnoClass, true) });
            (unsafe { ObjectClass::Commence(this as *mut ObjectClass) });
            (*this).set_IsLocked( ((unsafe {
                MapClass::In_Radar_9(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                    (unsafe { Coord_Cell_97(coord) }),
                )
            }) as u32));
            return (true);
        }
        return (false);
    }
pub unsafe fn In_Range_39(
        this: *const Self,
        mut target: u16,
        mut which: i32,
        mut reciprocal_check: bool,
    ) -> bool {
        if ((*this).get_IsLocked() != 0) && (unsafe { Target_Legal_110(target) }) {
            let mut range: i32 = (unsafe { TechnoClass::Weapon_Range(this as *mut TechnoClass, which) });
            let mut building: *const BuildingClass =
                (unsafe { As_Building_111(target) }).cast_const();
            if !(building).is_null() {
                range += (((unsafe { BuildingTypeClass::Width(&raw const (*(*building).Class)) })
                    + (unsafe { BuildingTypeClass::Height(&raw const (*(*building).Class)) }))
                    * ((256) / (4)));
            }
            let mut data: FireDataType = (unsafe { ObjectClass::Fire_Data(this as *mut ObjectClass, which) });
            if ((if ((0)
                > ((unsafe { Distance_112(data.Center, (unsafe { As_Coord_113(target) })) })
                    - (data.Distance)))
            {
                (0)
            } else {
                ((unsafe { Distance_112(data.Center, (unsafe { As_Coord_113(target) })) })
                    - (data.Distance))
            }) <= (range))
            {
                return (true);
            }
            if (reciprocal_check) && (!(!(building).is_null())) {
                let mut target_object: *mut ObjectClass = (unsafe { As_Object_114(target, true) });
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
                            let mut tech: *mut TechnoClass = (unsafe { As_Techno_115(target) });
                            if (unsafe {
                                TechnoClass::In_Range_39(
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
pub unsafe fn In_Range_40(
        this: *const Self,
        mut target: *const ObjectClass,
        mut which: i32,
        mut reciprocal_check: bool,
    ) -> bool {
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
            let mut data: FireDataType = (unsafe { ObjectClass::Fire_Data(this as *mut ObjectClass, which) });
            if ((if ((0)
                > ((unsafe {
                    Distance_112(
                        data.Center,
                        (unsafe { ObjectClass::Center_Coord(&raw const (*(target as *const ObjectClass))) }),
                    )
                }) - (data.Distance)))
            {
                (0)
            } else {
                ((unsafe {
                    Distance_112(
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
                                TechnoClass::In_Range_40(&raw const (*(target as *mut TechnoClass).cast_const()), (this as *const ObjectClass),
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
pub unsafe fn In_Range_38(this: *const Self, mut coord: u32, mut which: i32) -> bool {
        return (((*this).get_IsLocked() != 0)
            && ((unsafe {
                Distance_112((unsafe { ObjectClass::Fire_Coord(this as *mut ObjectClass, which) }), coord)
            }) <= (unsafe { TechnoClass::Weapon_Range(this as *mut TechnoClass, which) })));
    }
pub unsafe fn Evaluate_Object(
        this: *const Self,
        mut method: ThreatType,
        mut mask: i32,
        mut range: i32,
        mut object: *const TechnoClass,
        mut value: *mut i32,
    ) -> bool {
        if ((*object).get_IsInLimbo() != 0) {
            return (false);
        }
        if (unsafe { HouseClass::Is_Ally_4(&raw const (*((*this).House).cast_const()), (object as *const ObjectClass)) }) {
            return (false);
        }
        let mut dist: i32 = (unsafe { ObjectClass::Distance_31(this as *mut ObjectClass, (object as *const AbstractClass)) });
        if ((range) > (0)) && ((dist) > (range)) {
            return (false);
        }
        if (((range) == (0)) && (!(unsafe { TechnoClass::In_Range_40(this as *mut TechnoClass, (object as *const ObjectClass), 0, true) })))
            && (!(unsafe { TechnoClass::In_Range_40(this as *mut TechnoClass, (object as *const ObjectClass), 1, true) }))
        {
            return (false);
        }
        if (((!((*object).get_IsOwnedByPlayer() != 0)) && (!((*object).get_IsDiscoveredByPlayer() != 0)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_21)) as i32)
                == (GameEnum_GAME_NORMAL as i32)))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*(object as *const AbstractClass))) }) as i32)
                != (RTTIType_RTTI_AIRCRAFT as i32))
        {
            return (false);
        }
        let mut otype: RTTIType = (unsafe { AbstractClass::What_Am_I(&raw const (*(object as *const AbstractClass))) });
        if !((((1) << (otype as i32)) & (mask)) != 0) {
            return (false);
        }
        if (unsafe { TechnoClass::Is_Cloaked_55(&raw const (*(object as *const TechnoClass)), (this as *const ObjectClass)) }) {
            return (false);
        }
        let mut tclass: *const TechnoTypeClass =
            (unsafe { TechnoClass::Techno_Type_Class(&raw const (*(object as *const TechnoClass))) });
        if !((*tclass).get_IsLegalTarget() != 0) {
            return (false);
        }
        if ((otype as i32) == (RTTIType_RTTI_INFANTRY as i32))
            && (((*(tclass as *const InfantryTypeClass)).Type as i32)
                == (InfantryType_INFANTRY_DELPHI as i32))
        {
            return (false);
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
            if (((*(object as *mut AircraftClass)).Altitude) == (0)) {
                return (false);
            }
        }
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_31(_a, ThreatType_THREAT_CIVILIANS)
        }) != 0)
            && (((unsafe { ObjectClass::Owner(object as *const ObjectClass) }) as i32) != (HousesType_HOUSE_NEUTRAL as i32))
        {
            return (false);
        }
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_31(_a, ThreatType_THREAT_CAPTURE)
        }) != 0)
            && (((otype as i32) != (RTTIType_RTTI_BUILDING as i32))
                || (!(unsafe { ObjectClass::Can_Capture(&raw const (*(object as *const ObjectClass))) })))
        {
            return (false);
        }
        if ((!((unsafe {
            let _a: ThreatType = method;
            operator_bitand_31(_a, ThreatType_THREAT_BOATS)
        }) != 0))
            && ((otype as i32) == (RTTIType_RTTI_UNIT as i32)))
            && ((((*(tclass as *const UnitTypeClass)).Speed as i32)
                == (SpeedType_SPEED_HOVER as i32))
                || (((*(tclass as *const UnitTypeClass)).Speed as i32)
                    == (SpeedType_SPEED_FLOAT as i32)))
        {
            return (false);
        }
        if (((*(*this).House).get_IsHuman() != 0) && ((otype as i32) == (RTTIType_RTTI_BUILDING as i32)))
            && (((*tclass).Primary as i32) == (WeaponType_WEAPON_NONE as i32))
        {
            return (false);
        }
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_31(_a, ThreatType_THREAT_TIBERIUM)
        }) != 0)
        {
            'switch: {
                match { (otype as i32) } {
                    __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                        if !((*(tclass as *const UnitTypeClass)).get_IsToHarvest() != 0) {
                            return (false);
                        }
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                        if !((*(tclass as *const BuildingTypeClass)).Capacity != 0) {
                            return (false);
                        }
                        break 'switch;
                    }
                    _ => {
                        return (false);
                    }
                }
            };
        }
        let mut rawval: i32 = (unsafe { TechnoClass::Value(&raw const (*(object as *const TechnoClass))) });
        (*value) = ((rawval) + ((*object).Kills as i32));
        if (((*(*this).House).Enemy as i32) != (HousesType_HOUSE_NONE as i32))
            && (((*(*this).House).Enemy as i32) == ((*(*(*object).House).Class).House as i32))
        {
            (*value) += 500;
            (*value) *= 3;
        }
        if ((range) == (-1_i32)) && ((*value) != 0) {
            (*value) = (((*value) * (32000)) / (((dist) / (256)) + (1)));
        } else {
            let mut modifier: i32 = dist;
            let mut crange: i32 = ((range) / (256));
            if (crange != 0) {
                modifier /= crange;
            }
            if (modifier != 0) {
                (*value) /= modifier;
            }
        }
        if (rawval != 0) {
            (*value) = (if ((*value) > (2)) { (*value) } else { (2) });
        }
        return (true);
    }
pub unsafe fn Evaluate_Cell(
        this: *const Self,
        mut method: ThreatType,
        mut mask: i32,
        mut cell: i16,
        mut range: i32,
        mut object: *mut *const TechnoClass,
        mut value: *mut i32,
    ) -> bool {
        (*object) = std::ptr::null();
        (*value) = 0;
        if (((cell as i32) & (61440)) != 0) {
            return (false);
        }
        if !(unsafe {
            MapClass::In_Radar_9(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                cell,
            )
        }) {
            return (false);
        }
        let mut cellptr: *mut CellClass = (&mut (*(unsafe {
            MapClass::operator_index_2(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                cell,
            )
        })) as *mut CellClass);
        let mut tentative: *const TechnoClass =
            ((unsafe { CellClass::Cell_Occupier(&raw const (*(cellptr).cast_const())) })
                as *const TechnoClass);
        'loop_: while !(tentative).is_null() {
            if (unsafe { TechnoClass::Is_Techno(&raw const (*(tentative as *const TechnoClass))) })
                && (!(unsafe {
                    HouseClass::Is_Ally_4(&raw const (*((*this).House).cast_const()), (tentative as *const ObjectClass))
                }))
            {
                break;
            }
            tentative = ((*tentative).Next as *const TechnoClass);
        }
        if !(!(tentative).is_null()) {
            return (false);
        }
        (*object) = tentative;
        return (unsafe {
            TechnoClass::Evaluate_Object(this as *mut TechnoClass, method, mask, range, tentative, value)
        });
    }
pub unsafe fn Greatest_Threat(this: *const Self, mut method: ThreatType) -> u16 {
        let mut bestobject: *const ObjectClass = std::ptr::null();
        let mut bestval: i32 = -1_i32;
        let mut mask: i32 = 0;
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_31(_a, ThreatType_THREAT_CIVILIANS)
        }) != 0)
        {
            mask |= ((((1) << (RTTIType_RTTI_BUILDING as i32))
                | ((1) << (RTTIType_RTTI_INFANTRY as i32)))
                | ((1) << (RTTIType_RTTI_UNIT as i32)));
        }
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_31(_a, ThreatType_THREAT_AIR)
        }) != 0)
        {
            mask |= ((1) << (RTTIType_RTTI_AIRCRAFT as i32));
        }
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_31(_a, ThreatType_THREAT_CAPTURE)
        }) != 0)
        {
            mask |= ((1) << (RTTIType_RTTI_BUILDING as i32));
        }
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_31(_a, ThreatType_THREAT_BUILDINGS)
        }) != 0)
        {
            mask |= ((1) << (RTTIType_RTTI_BUILDING as i32));
        }
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_31(_a, ThreatType_THREAT_INFANTRY)
        }) != 0)
        {
            mask |= ((1) << (RTTIType_RTTI_INFANTRY as i32));
        }
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_31(_a, ThreatType_THREAT_VEHICLES)
        }) != 0)
        {
            mask |= ((1) << (RTTIType_RTTI_UNIT as i32));
        };
        let mut best_objects: [*const ObjectClass; 128] = [std::ptr::null(); 128];
        let mut best_object_count: i32 = 0;
        if ((unsafe {
            let _a: ThreatType = method;
            operator_bitand_31(
                _a,
                (unsafe { operator_bitor_30(ThreatType_THREAT_AREA, ThreatType_THREAT_RANGE) }),
            )
        }) != 0)
        {
            let mut range: i32 = (unsafe {
                TechnoClass::Threat_Range(
                    this,
                    if ((unsafe {
                        let _a: ThreatType = method;
                        operator_bitand_31(_a, ThreatType_THREAT_RANGE)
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
                (unsafe { Coord_Cell_97((unsafe { ObjectClass::Fire_Coord(this as *mut ObjectClass, 0) })) });
            if ((unsafe {
                let _a: ThreatType = method;
                operator_bitand_31(_a, ThreatType_THREAT_AIR)
            }) != 0)
            {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            DynamicVectorClass_AircraftClass_ptr_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Aircraft_45,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut object: *mut TechnoClass = ((*(unsafe {
                                DynamicVectorClass_AircraftClass_ptr_::Ptr_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Aircraft_45,
                                    )),
                                    index,
                                )
                            })) as *mut TechnoClass);
                            let mut value: i32 = 0;
                            if (unsafe {
                                TechnoClass::Evaluate_Object(
                                    this,
                                    method,
                                    mask,
                                    range,
                                    (object).cast_const(),
                                    &mut value,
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
                operator_bitand_31(_a, ThreatType_THREAT_VEHICLES)
            }) != 0)
            {
                mask |= ((1) << (RTTIType_RTTI_AIRCRAFT as i32));
            }
            let mut object: *const TechnoClass = std::ptr::null();
            let mut value: i32 = 0_i32;
            {
                let mut radius: i32 = 1;
                'loop_: while ((radius) < (crange)) {
                    'for_body: {
                        {
                            let mut x: i32 = -radius;
                            'loop__2: while ((x) <= (radius)) {
                                'for_body_2: {
                                    let mut newcell: i16 = 0_i16;
                                    if (((unsafe { Cell_X_92(cell) }) + (x))
                                        < ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_33,
                                        ))
                                        .MapCellX))
                                    {
                                        break 'for_body_2;
                                    }
                                    if (((unsafe { Cell_X_92(cell) }) + (x))
                                        >= (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_33,
                                        ))
                                        .MapCellX)
                                            + ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_33,
                                            ))
                                            .MapCellWidth)))
                                    {
                                        break 'for_body_2;
                                    }
                                    if (((unsafe { Cell_Y_93(cell) }) - (radius))
                                        >= ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_33,
                                        ))
                                        .MapCellY))
                                    {
                                        newcell = (unsafe {
                                            let _x: i32 = ((unsafe { Cell_X_92(cell) }) + (x));
                                            let _y: i32 = ((unsafe { Cell_Y_93(cell) }) - (radius));
                                            XY_Cell_94(_x, _y)
                                        });
                                        if (unsafe {
                                            TechnoClass::Evaluate_Cell(
                                                this,
                                                method,
                                                mask,
                                                newcell,
                                                range,
                                                (&mut object as *mut *const TechnoClass),
                                                &mut value,
                                            )
                                        }) {
                                            if ((bestval) < (value)) {
                                                bestobject = (object as *const ObjectClass);
                                            }
                                        }
                                    }
                                    if (((unsafe { Cell_Y_93(cell) }) + (radius))
                                        < (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_33,
                                        ))
                                        .MapCellY)
                                            + ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_33,
                                            ))
                                            .MapCellHeight)))
                                    {
                                        newcell = (unsafe {
                                            let _x: i32 = ((unsafe { Cell_X_92(cell) }) + (x));
                                            let _y: i32 = ((unsafe { Cell_Y_93(cell) }) + (radius));
                                            XY_Cell_94(_x, _y)
                                        });
                                        if (unsafe {
                                            TechnoClass::Evaluate_Cell(
                                                this,
                                                method,
                                                mask,
                                                newcell,
                                                range,
                                                (&mut object as *mut *const TechnoClass),
                                                &mut value,
                                            )
                                        }) {
                                            if ((bestval) < (value)) {
                                                bestobject = (object as *const ObjectClass);
                                            }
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
                                    if (((unsafe { Cell_Y_93(cell) }) + (y))
                                        < ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_33,
                                        ))
                                        .MapCellY))
                                    {
                                        break 'for_body_3;
                                    }
                                    if (((unsafe { Cell_Y_93(cell) }) + (y))
                                        >= (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_33,
                                        ))
                                        .MapCellY)
                                            + ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_33,
                                            ))
                                            .MapCellHeight)))
                                    {
                                        break 'for_body_3;
                                    }
                                    if (((unsafe { Cell_X_92(cell) }) - (radius))
                                        >= ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_33,
                                        ))
                                        .MapCellX))
                                    {
                                        newcell = (unsafe {
                                            let _x: i32 = ((unsafe { Cell_X_92(cell) }) - (radius));
                                            let _y: i32 = ((unsafe { Cell_Y_93(cell) }) + (y));
                                            XY_Cell_94(_x, _y)
                                        });
                                        if (unsafe {
                                            TechnoClass::Evaluate_Cell(
                                                this,
                                                method,
                                                mask,
                                                newcell,
                                                range,
                                                (&mut object as *mut *const TechnoClass),
                                                &mut value,
                                            )
                                        }) {
                                            if ((bestval) < (value)) {
                                                bestobject = (object as *const ObjectClass);
                                            }
                                        }
                                    }
                                    if (((unsafe { Cell_X_92(cell) }) + (radius))
                                        < (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_33,
                                        ))
                                        .MapCellX)
                                            + ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_33,
                                            ))
                                            .MapCellWidth)))
                                    {
                                        newcell = (unsafe {
                                            let _x: i32 = ((unsafe { Cell_X_92(cell) }) + (radius));
                                            let _y: i32 = ((unsafe { Cell_Y_93(cell) }) + (y));
                                            XY_Cell_94(_x, _y)
                                        });
                                        if (unsafe {
                                            TechnoClass::Evaluate_Cell(
                                                this,
                                                method,
                                                mask,
                                                newcell,
                                                range,
                                                (&mut object as *mut *const TechnoClass),
                                                &mut value,
                                            )
                                        }) {
                                            if ((bestval) < (value)) {
                                                bestobject = (object as *const ObjectClass);
                                            }
                                        }
                                    }
                                }
                                y.postfix_inc();
                            }
                        }
                        if !(bestobject).is_null() {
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
                    }
                    radius.postfix_inc();
                }
            }
        } else {
            let mut index: i32 = 0_i32;
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_AircraftClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_45)),
                    )
                }))
            {
                'for_body: {
                    let mut object: *mut TechnoClass = ((*(unsafe {
                        DynamicVectorClass_AircraftClass_ptr_::Ptr_6(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_45)),
                            index,
                        )
                    })) as *mut TechnoClass);
                    let mut value: i32 = 0;
                    if (unsafe {
                        TechnoClass::Evaluate_Object(
                            this,
                            method,
                            mask,
                            -1_i32,
                            (object).cast_const(),
                            &mut value,
                        )
                    }) {
                        if ((value) > (bestval)) {
                            bestobject = (object as *const ObjectClass);
                            bestval = value;
                            best_object_count = 0;
                            best_objects[(best_object_count.postfix_inc()) as usize] = (object as *const ObjectClass);
                        } else {
                            if ((value) == (bestval)) {
                                if ((best_object_count)
                                    < (*_max_best_objects_116_get_mut()))
                                {
                                    best_objects[(best_object_count.postfix_inc()) as usize] = (object as *const ObjectClass);
                                }
                            }
                        }
                    }
                }
                index.postfix_inc();
            }
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_ObjectClass_ptr_::Count(
                        &raw const (*(unsafe {
                            MapClass_LayerClass::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33))
                                    .Layer,
                                0,
                            )
                        })),
                    )
                }))
            {
                'for_body: {
                    let mut object: *const ObjectClass = (*(unsafe {
                        DynamicVectorClass_ObjectClass_ptr_::operator_index_13(
                            &raw mut (*(unsafe {
                                MapClass_LayerClass::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_33,
                                    ))
                                    .Layer,
                                    0,
                                )
                            })),
                            index,
                        )
                    }))
                    .cast_const();
                    let mut value: i32 = 0;
                    if (unsafe { ObjectClass::Is_Techno(&raw const (*(object as *const ObjectClass))) })
                        && (unsafe {
                            TechnoClass::Evaluate_Object(
                                this,
                                method,
                                mask,
                                -1_i32,
                                (object as *const TechnoClass),
                                &mut value,
                            )
                        })
                    {
                        if ((value) > (bestval)) {
                            bestobject = (object as *const ObjectClass);
                            bestval = value;
                            best_object_count = 0;
                            best_objects[(best_object_count.postfix_inc()) as usize] = (object as *const ObjectClass);
                        } else {
                            if ((value) == (bestval)) {
                                if ((best_object_count)
                                    < (*_max_best_objects_116_get_mut()))
                                {
                                    best_objects[(best_object_count.postfix_inc()) as usize] = (object as *const ObjectClass);
                                }
                            }
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        if !(bestobject).is_null() {
            if ((best_object_count) > (1)) {
                let mut index: i32 = (unsafe { Random_Pick_23(0, ((best_object_count) - (1))) });
                bestobject = (unsafe {
                    As_Object_114(
                        (unsafe {
                            ObjectClass::As_Target(&raw const (*best_objects[(index) as usize]))
                        }),
                        true,
                    )
                })
                .cast_const();
            }
            return (unsafe { ObjectClass::As_Target(&raw const (*(bestobject as *const ObjectClass))) });
        }
        return (0_u16);
    }
pub unsafe fn Clicked_As_Target(this: *mut Self, mut house: HousesType, mut count: i32) {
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
        (unsafe { CargoClass::AI(this as *mut CargoClass) });
        (unsafe { MissionClass::AI(this as *mut MissionClass) });
        (unsafe { DoorClass::AI(this as *mut DoorClass) });
        if ((*this).get_IsCloakable() != 0) {
            if (((*this).Cloak as i32) == (CloakType_UNCLOAKED as i32)) {
                if (unsafe {
                    TechnoClass::Is_Owned_By_Player((this).cast_const() as *const TechnoClass, std::ptr::null_mut())
                }) {
                    (unsafe { TechnoClass::Mark(this as *mut TechnoClass, MarkType_MARK_CHANGE) });
                }
                (unsafe { StageClass::Graphic_Logic(&raw mut (*this).CloakingDevice) });
                if (!((*this).Arm != 0))
                    && ((unsafe { StageClass::Fetch_Stage(&raw const (*this).CloakingDevice) })
                        != 0)
                {
                    if ((unsafe { ObjectClass::Health_Ratio(this as *mut ObjectClass) }) > (64_u32)) {
                        (unsafe { TechnoClass::Do_Cloak(this as *mut TechnoClass) });
                    } else {
                        if ((unsafe { Random_Pick_23(0, 25) }) == (1)) {
                            (unsafe { TechnoClass::Do_Cloak(this as *mut TechnoClass) });
                        }
                    }
                }
            } else {
                let mut pre: VisualType = (unsafe { TechnoClass::Visual_Character(this as *mut TechnoClass, true) });
                (unsafe { StageClass::Graphic_Logic(&raw mut (*this).CloakingDevice) });
                'switch: {
                    match { ((*this).Cloak as i32) } {
                        __v if __v == (CloakType_UNCLOAKING as i32) => {
                            (unsafe { TechnoClass::Mark(this as *mut TechnoClass, MarkType_MARK_CHANGE) });
                            if (((unsafe { TechnoClass::Visual_Character(this as *mut TechnoClass, true) }) as i32)
                                == (VisualType_VISUAL_NORMAL as i32))
                            {
                                (unsafe {
                                    StageClass::Set_Rate(
                                        &raw mut (*this).CloakingDevice,
                                        (((1) * (15)) as u8),
                                    )
                                });
                                (unsafe {
                                    StageClass::Set_Stage(&raw mut (*this).CloakingDevice, 0)
                                });
                                (*this).Cloak = CloakType_UNCLOAKED;
                            }
                            break 'switch;
                        }
                        __v if __v == (CloakType_CLOAKING as i32) => {
                            (unsafe { TechnoClass::Mark(this as *mut TechnoClass, MarkType_MARK_CHANGE) });
                            'switch_2: {
                                match {
                                    ((unsafe { TechnoClass::Visual_Character(this as *mut TechnoClass, true) }) as i32)
                                } {
                                    __v if __v == (VisualType_VISUAL_DARKEN as i32) => {
                                        if ((unsafe { ObjectClass::Health_Ratio(this as *mut ObjectClass) }) < (64_u32))
                                            && ((unsafe { Random_Pick_23(1, 3) }) == (1))
                                        {
                                            (*this).Cloak = CloakType_UNCLOAKING;
                                        }
                                        break 'switch_2;
                                    }
                                    __v if __v == (VisualType_VISUAL_HIDDEN as i32) => {
                                        (*this).Cloak = CloakType_CLOAKED;
                                        (unsafe {
                                            StageClass::Set_Rate(
                                                &raw mut (*this).CloakingDevice,
                                                0_u8,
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
                                            && (!((*(*this).House).get_IsHuman() != 0))
                                        {
                                            (unsafe {
                                                TechnoClass::Scatter(this as *mut TechnoClass, 0_u32, true, false)
                                            });
                                        }
                                        break 'switch_2;
                                    }
                                    _ => {}
                                }
                            };
                            break 'switch;
                        }
                        __v if __v == (CloakType_CLOAKED as i32) => {
                            if (unsafe {
                                TechnoClass::Is_Owned_By_Player(
                                    (this).cast_const(),
                                    std::ptr::null_mut(),
                                )
                            }) {
                                (unsafe { TechnoClass::Mark(this as *mut TechnoClass, MarkType_MARK_CHANGE) });
                            }
                            break 'switch;
                        }
                        _ => {}
                    }
                };
            }
        }
        if ((*this).Arm != 0) {
            (*this).Arm.postfix_dec();
        }
        if (((*this).LineMaxFrames) > (0)) {
            (unsafe {
                MapClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                    true,
                )
            });
            if (((*this).LineFrame) >= ((*this).LineMaxFrames)) {
                (*this).LineCount = 0;
                (*this).LineFrame = 0;
                (*this).LineMaxFrames = 0;
            }
        }
        if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) != (RTTIType_RTTI_BUILDING as i32))
        {
            if (unsafe { StageClass::Graphic_Logic(this as *mut StageClass) })
                || (unsafe { DoorClass::Time_To_Redraw(this as *mut DoorClass) })
            {
                (unsafe { TechnoClass::Mark(this as *mut TechnoClass, MarkType_MARK_CHANGE) });
            }
        }
        if (unsafe { FlasherClass::Process(this as *mut FlasherClass) }) {
            (unsafe { TechnoClass::Mark(this as *mut TechnoClass, MarkType_MARK_CHANGE) });
        }
    }
pub unsafe fn Select(this: *mut Self, mut allow_mixed: bool) -> bool {
        if ((!(unsafe {
            TechnoClass::Is_Discovered_By_Player((this).cast_const() as *const TechnoClass, std::ptr::null_mut())
        })) && (!(unsafe {
            TechnoClass::Is_Owned_By_Player((this).cast_const() as *const TechnoClass, std::ptr::null_mut())
        }))) && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_104)))
        {
            return (false);
        }
        if (unsafe { ObjectClass::Select(this as *mut ObjectClass, allow_mixed) }) {
            if (unsafe {
                TechnoClass::Is_Owned_By_Player((this).cast_const() as *const TechnoClass, std::ptr::null_mut())
            }) && (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_103))
            {
                (unsafe { TechnoClass::Response_Select(this as *mut TechnoClass) });
            }
            return (true);
        }
        return (false);
    }
pub unsafe fn Can_Fire(this: *const Self, mut target: u16, mut which: i32) -> FireErrorType {
        if !(unsafe { Target_Legal_110(target) }) {
            return (FireErrorType_FIRE_ILLEGAL);
        }
        let mut object: *mut ObjectClass = (unsafe { As_Object_114(target, true) });
        if ((!(object).is_null())
            && (unsafe { ObjectClass::Is_Techno(&raw const (*(object).cast_const())) }))
            && (unsafe {
                TechnoClass::Is_Cloaked_55(
                    &raw const (*(object as *mut TechnoClass).cast_const()),
                    (this as *const ObjectClass),
                )
            })
        {
            return (FireErrorType_FIRE_CANT);
        }
        let mut weap: WeaponType = if ((which) == (0)) {
            (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).Primary
        } else {
            (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).Secondary
        };
        if ((weap as i32) == (WeaponType_WEAPON_NONE as i32)) {
            return (FireErrorType_FIRE_CANT);
        }
        if (((!(object).is_null())
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*(object as *const AbstractClass))) }) as i32)
                == (RTTIType_RTTI_AIRCRAFT as i32)))
            && (!((*(unsafe {
                BulletTypeClass::As_Reference(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_25))[(weap) as usize]
                        .Fires,
                )
            })).get_IsAntiAircraft()
                != 0)))
            && (((*(object as *mut AircraftClass)).Altitude) > (0))
        {
            return (FireErrorType_FIRE_CANT);
        }
        if ((*this).Arm != 0) {
            return (FireErrorType_FIRE_REARM);
        }
        if !(unsafe { TechnoClass::In_Range_39(this as *mut TechnoClass, target, which, true) }) {
            return (FireErrorType_FIRE_RANGE);
        }
        if !((*this).Ammo != 0) {
            return (FireErrorType_FIRE_AMMO);
        }
        if (((*this).Cloak as i32) != (CloakType_UNCLOAKED as i32)) {
            return (FireErrorType_FIRE_CLOAKED);
        }
        return (FireErrorType_FIRE_OK);
    }
pub unsafe fn Stun(this: *mut Self) {
        (unsafe { TechnoClass::Assign_Target(this as *mut TechnoClass, (0_u16)) });
        (unsafe { TechnoClass::Assign_Destination(this as *mut TechnoClass, (0_u16)) });
        (unsafe { RadioClass::Transmit_Message_5(this as *mut RadioClass, RadioMessageType_RADIO_OVER_OUT) });
        (unsafe { ObjectClass::Detach_All(this as *mut ObjectClass, true) });
        (unsafe { ObjectClass::Unselect_All_Players(this as *mut ObjectClass) });
    }
pub unsafe fn Assign_Target(this: *mut Self, mut target: u16) {
        if ((target as i32) == ((*this).TarCom as i32)) {
            return;
        }
        if !(unsafe { Target_Legal_110(target) }) {
            target = (0_u16);
        } else {
            if ((target as i32) == ((unsafe { ObjectClass::As_Target(this as *mut ObjectClass) }) as i32)) {
                target = (unsafe { As_Target_117((unsafe { Coord_Cell_97((*this).Coord) })) });
            } else {
                let mut object: *mut ObjectClass = (unsafe { As_Object_114(target, true) });
                if (!(object).is_null())
                    && ((((*object).get_IsActive() as i32) == (false as i32))
                        || (((*object).Strength as i32) == (0)))
                {
                    target = (0_u16);
                }
            }
        }
        (*this).TarCom = target;
    }
pub unsafe fn Rearm_Delay(this: *const Self, mut second: bool) -> i32 {
        if second {
            return ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_25))
                [((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).Primary) as usize]
                .ROF as i32) as f32)
                * ((*(*this).House).ROFBias))
                + (3_f32)) as i32);
        }
        return (9);
    }
pub unsafe fn Fire_At(this: *mut Self, mut target: u16, mut which: i32) -> *mut BulletClass {
        let mut bullet: *mut BulletClass = std::ptr::null_mut();
        let mut dir: DirType = 0_u8;
        let mut target_coord: u32 = 0_u32;
        let mut fire_coord: u32 = 0_u32;
        let tclass: *const TechnoTypeClass =
            &(*(unsafe { TechnoClass::Techno_Type_Class((this).cast_const() as *const TechnoClass) }));
        let mut object: *mut ObjectClass = std::ptr::null_mut();
        if (((which) == (0)) && (((*tclass).Primary as i32) == (WeaponType_WEAPON_NONE as i32)))
            || (((which) != (0))
                && (((*tclass).Secondary as i32) == (WeaponType_WEAPON_NONE as i32)))
        {
            return std::ptr::null_mut();
        }
        let mut weapon: *const WeaponTypeClass = if ((which) == (0)) {
            (&(*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_25))
                [((*tclass).Primary) as usize] as *const WeaponTypeClass)
        } else {
            (&(*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_25))
                [((*tclass).Secondary) as usize] as *const WeaponTypeClass)
        };
        let btype: *const BulletTypeClass =
            (unsafe { BulletTypeClass::As_Reference((*weapon).Fires) });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_102))
            || (((*weapon).Fires as i32) == (BulletType_BULLET_NONE as i32)))
            || (!(unsafe { Target_Legal_110(target) }))
        {
            return std::ptr::null_mut();
        }
        object = (unsafe { As_Object_114(target, true) });
        if !(object).is_null() {
            target_coord =
                (unsafe { ObjectClass::Target_Coord(&raw const (*(object).cast_const())) });
        } else {
            target_coord = (unsafe { As_Coord_113(target) });
        }
        fire_coord = (unsafe { ObjectClass::Fire_Coord(this as *mut ObjectClass, which) });
        if ((*btype).get_IsHoming() != 0) || ((*btype).get_IsDropping() != 0) {
            dir = (unsafe { TechnoClass::Fire_Direction((this).cast_const() as *const TechnoClass) });
            if ((*btype).get_IsDropping() != 0) {
                fire_coord = (unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) });
            }
        } else {
            dir = (unsafe { Direction_118(fire_coord, target_coord) });
        }
        let mut firepower: i32 = (if (((*weapon).Attack as i32) > (0)) {
            ((((*weapon).Attack as i32) as f32) * ((*(*this).House).FirepowerBias))
        } else {
            0_f32
        } as i32);
        bullet = {
            let mut __p: *mut BulletClass = Box::leak(Box::new(std::mem::zeroed()));
            BulletClass::construct_1(__p, (*weapon).Fires);
            __p
        };
        if !(bullet).is_null() {
            (unsafe { BulletClass::Assign_Target(&raw mut (*bullet), target) });
            (*bullet).Payback = this;
            (*bullet).Strength = (firepower as i16);
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_70)).get_IsDefenderAdvantage()
                != 0)
                && (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                    != (RTTIType_RTTI_BUILDING as i32)))
                && ((*(this as *const FootClass)).get_IsDriving() != 0)
            {
                (*bullet).set_IsInaccurate( (true as u32));
            }
            if (unsafe { ObjectClass::Unlimbo_5(&raw mut (*(bullet as *mut ObjectClass)), fire_coord, dir) }) {
                (*bullet).Payback = this;
                (*bullet).Strength = (firepower as i16);
            } else {
                {
                    let mut __p = bullet;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
            if !((*(*bullet).Class).get_IsFueled() != 0) {
                (*this).set_IsInRecoilState( (true as u32));
            }
            (*this).Arm = ((unsafe {
                let _second: bool = ((*this).get_IsSecondShot() != 0);
                TechnoClass::Rearm_Delay((this).cast_const() as *const TechnoClass, _second)
            }) as u8);
            if ((*tclass).get_IsTwoShooter() != 0) {
                (*this).set_IsSecondShot( ((((*this).get_IsSecondShot() as i32) == (false as i32)) as u32));
            }
            let mut a: AnimType = (*weapon).Anim;
            'switch: {
                match { (a as i32) } {
                    __v if __v == (AnimType_ANIM_GUN_N as i32)
                        || __v == (AnimType_ANIM_CHEM_N as i32)
                        || __v == (AnimType_ANIM_FLAME_N as i32) =>
                    {
                        a = (((a as i32)
                            + ((unsafe {
                                Dir_Facing_119(
                                    (unsafe { TechnoClass::Fire_Direction((this).cast_const() as *const TechnoClass) }),
                                )
                            }) as i32)) as AnimType);
                        break 'switch;
                    }
                    _ => {}
                }
            };
            if ((a as i32) != (AnimType_ANIM_NONE as i32)) {
                let mut anim: *mut AnimClass = {
                    let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                    AnimClass::construct_1(
                        __p,
                        a,
                        (unsafe { ObjectClass::Fire_Coord(this as *mut ObjectClass, which) }),
                    );
                    __p
                };
                if !(anim).is_null() {
                    (unsafe { AnimClass::Attach_To(&raw mut (*anim), (this as *mut ObjectClass)) });
                }
            }
            if (((*this).Ammo) > (0)) {
                (*this).Ammo.postfix_dec();
            }
            (unsafe { TechnoClass::Mark(this as *mut TechnoClass, MarkType_MARK_CHANGE) });
            let mut obj: *mut ObjectClass = (unsafe { As_Object_114(target, true) });
            if !(obj).is_null() {
                let mut tgt_owner: HousesType = (unsafe { ObjectClass::Owner(obj as *const ObjectClass) });
                let mut player: *mut HouseClass = (unsafe { HouseClass::As_Pointer(tgt_owner) });
                if (!((player).is_null()))
                    && (((*player).get_IsHuman() != 0)
                        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_21))
                            as i32)
                            != (GameEnum_GAME_NORMAL as i32)))
                {
                    if ((!(unsafe {
                        TechnoClass::Is_Owned_By_Player((this).cast_const() as *const TechnoClass, player)
                    })) && (!(unsafe {
                        TechnoClass::Is_Discovered_By_Player((this).cast_const() as *const TechnoClass, player)
                    }))) || (!(unsafe {
                        let _player: *mut HouseClass = (*this).House;
                        CellClass::Is_Mapped_20(
                            &raw const (*(unsafe {
                                MapClass::operator_index_2(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_33,
                                    )),
                                    (unsafe {
                                        Coord_Cell_97((unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) }))
                                    }),
                                )
                            })),
                            _player,
                        )
                    })) {
                        (unsafe {
                            MapClass::Sight_From(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                                player,
                                (unsafe {
                                    Coord_Cell_97((unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) }))
                                }),
                                1,
                                false,
                            )
                        });
                    }
                }
            }
        }
        if (((*weapon).Fires as i32) == (BulletType_BULLET_LASER as i32)) {
            let mut x: i32 = 0_i32;
            let mut y: i32 = 0_i32;
            let mut x1: i32 = 0_i32;
            let mut y1: i32 = 0_i32;
            let mut source: u32 = 0_u32;
            let mut dest: u32 = 0_u32;
            source = (unsafe { ObjectClass::Fire_Coord(this as *mut ObjectClass, which) });
            dest = (unsafe { As_Coord_113(target) });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_106)) as i32)
                == (SpecialDialogType_SDLG_NONE as i32))
            {
                (unsafe {
                    MapClass::Coord_To_Pixel(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                        source,
                        &mut x,
                        &mut y,
                    )
                });
                (unsafe {
                    MapClass::Coord_To_Pixel(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                        dest,
                        &mut x1,
                        &mut y1,
                    )
                });
                x += (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).TacPixelX;
                x1 += (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).TacPixelX;
                y += (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).TacPixelY;
                y1 += (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).TacPixelY;
                (*this).Lines[(0) as usize][(0) as usize] = ((x) + (1));
                (*this).Lines[(0) as usize][(1) as usize] = y;
                (*this).Lines[(0) as usize][(2) as usize] = x1;
                (*this).Lines[(0) as usize][(3) as usize] = y1;
                (*this).Lines[(0) as usize][(4) as usize] = 125;
                (*this).Lines[(1) as usize][(0) as usize] = ((x) - (1));
                (*this).Lines[(1) as usize][(1) as usize] = y;
                (*this).Lines[(1) as usize][(2) as usize] = x1;
                (*this).Lines[(1) as usize][(3) as usize] = y1;
                (*this).Lines[(1) as usize][(4) as usize] = 125;
                (*this).Lines[(2) as usize][(0) as usize] = x;
                (*this).Lines[(2) as usize][(1) as usize] = y;
                (*this).Lines[(2) as usize][(2) as usize] = x1;
                (*this).Lines[(2) as usize][(3) as usize] = y1;
                (*this).Lines[(2) as usize][(4) as usize] = 127;
                (*this).LineCount = 3;
                (*this).LineFrame = 0;
                (*this).LineMaxFrames = 5;
                (unsafe {
                    MapClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                        true,
                    )
                });
            }
            {
                let mut __p: *mut SmudgeClass = Box::leak(Box::new(std::mem::zeroed()));
                SmudgeClass::construct_1(
                    __p,
                    (unsafe {
                        Random_Pick_100(SmudgeType_SMUDGE_SCORCH1, SmudgeType_SMUDGE_SCORCH6)
                    }),
                    (unsafe { As_Coord_113(target) }),
                    HousesType_HOUSE_NONE,
                );
                __p
            };
        }
        return (bullet);
    }
pub unsafe fn Player_Assign_Mission(
        this: *mut Self,
        mut mission: MissionType,
        mut target: u16,
        mut destination: u16,
    ) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_103)) {
            if ((mission as i32) == (MissionType_MISSION_ATTACK as i32)) {
                (unsafe { TechnoClass::Response_Attack(this as *mut TechnoClass) });
            } else {
                (unsafe { TechnoClass::Response_Move(this as *mut TechnoClass) });
            }
        }
        (unsafe {
            Queue_Mission_120(
                (unsafe { ObjectClass::As_Target(this as *mut ObjectClass) }),
                mission,
                target,
                destination,
            )
        });
    }
pub unsafe fn What_Action_21(this: *const Self, mut object: *mut ObjectClass) -> ActionType {
        if !(object).is_null() {
            if ((((object).cast_const()) == ((this as *const ObjectClass)))
                && ((unsafe {
                    DynamicVectorClass_ObjectClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_105,
                        )),
                    )
                }) == (1)))
                && (((*this).House)
                    == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22)))
            {
                return (ActionType_ACTION_SELF);
            }
            let mut altdown: bool =
                (unsafe { DLL_Export_Get_Input_Key_State_121(KeyNumType_KN_LALT) });
            let mut ctrldown: bool =
                (unsafe { DLL_Export_Get_Input_Key_State_121(KeyNumType_KN_LCTRL) });
            let mut shiftdown: bool =
                (unsafe { DLL_Export_Get_Input_Key_State_121(KeyNumType_KN_LSHIFT) });
            if ((((unsafe { TechnoClass::Is_Owned_By_Player(this as *mut TechnoClass, std::ptr::null_mut()) })
                && (ctrldown))
                && (altdown))
                && (unsafe { TechnoClass::Can_Player_Move(this as *mut TechnoClass) }))
                && (unsafe { TechnoClass::Can_Player_Fire(this as *mut TechnoClass) })
            {
                return (ActionType_ACTION_GUARD_AREA);
            }
            if altdown {
                if (unsafe { TechnoClass::Is_Owned_By_Player(this as *mut TechnoClass, std::ptr::null_mut()) })
                    && (unsafe { TechnoClass::Can_Player_Move(this as *mut TechnoClass) })
                {
                    return (ActionType_ACTION_MOVE);
                }
            }
            let mut is_a_loaner: bool =
                (unsafe { ObjectClass::Is_Techno(&raw const (*(object).cast_const())) })
                    && ((*(object as *mut TechnoClass)).get_IsALoaner() != 0);
            if shiftdown {
                if !(is_a_loaner) {
                    return (ActionType_ACTION_TOGGLE_SELECT);
                }
            }
            let mut control: bool = (unsafe { Keyboard::Down(KeyNumType_KN_LCTRL) })
                || (unsafe { Keyboard::Down(KeyNumType_KN_RCTRL) });
            if ((unsafe { TechnoClass::Is_Owned_By_Player(this as *mut TechnoClass, std::ptr::null_mut()) })
                && ((ctrldown)
                    || (!(unsafe {
                        HouseClass::Is_Ally_4(
                            &raw const (*((*this).House).cast_const()),
                            (object).cast_const(),
                        )
                    }))))
                && (((ctrldown)
                    || ((*(unsafe {
                        ObjectClass::Class_Of(&raw const (*(object).cast_const()))
                    })).get_IsLegalTarget()
                        != 0))
                    || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_70)).get_IsTreeTarget()
                        != 0)
                        && (((unsafe { AbstractClass::What_Am_I(&raw const (*(object as *const AbstractClass))) }) as i32)
                            == (RTTIType_RTTI_TERRAIN as i32))))
            {
                if (unsafe { TechnoClass::Can_Player_Move(this as *mut TechnoClass) })
                    || (unsafe { TechnoClass::In_Range_40(this as *mut TechnoClass, (object).cast_const(), 0, true) })
                {
                    if (((unsafe { AbstractClass::What_Am_I(&raw const (*(object as *const AbstractClass))) }) as i32)
                        != (RTTIType_RTTI_AIRCRAFT as i32))
                    {
                        return (ActionType_ACTION_ATTACK);
                    } else {
                        let mut aircraft: *mut AircraftClass = (object as *mut AircraftClass);
                        if (((unsafe { AircraftClass::to_AircraftType(&raw const (*aircraft)) })
                            as i32)
                            != (AircraftType_AIRCRAFT_CARGO as i32))
                        {
                            if (((((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).Primary
                                as i32)
                                != (WeaponType_WEAPON_NONE as i32))
                                && ((*(unsafe {
                                    BulletTypeClass::As_Reference(
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Weapons_25,
                                        ))[((*(unsafe {
                                            TechnoClass::Techno_Type_Class(this as *mut TechnoClass)
                                        }))
                                        .Primary)
                                            as usize]
                                            .Fires,
                                    )
                                })).get_IsAntiAircraft()
                                    != 0))
                                || ((((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).Secondary
                                    as i32)
                                    != (WeaponType_WEAPON_NONE as i32))
                                    && ((*(unsafe {
                                        BulletTypeClass::As_Reference(
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Weapons_25,
                                            ))
                                                [((*(unsafe {
                                                    TechnoClass::Techno_Type_Class(this as *mut TechnoClass)
                                                }))
                                                .Secondary)
                                                    as usize]
                                                .Fires,
                                        )
                                    })).get_IsAntiAircraft()
                                        != 0)))
                                || (((*aircraft).Altitude) == (0))
                            {
                                return (ActionType_ACTION_ATTACK);
                            }
                        }
                    }
                }
            }
            if ((!(unsafe { TechnoClass::Is_Weapon_Equipped(this as *mut TechnoClass) }))
                || (!(unsafe { TechnoClass::Is_Owned_By_Player(this as *mut TechnoClass, std::ptr::null_mut()) })))
                || (((unsafe { ObjectClass::Owner(object as *const ObjectClass) }) as i32)
                    == ((unsafe { ObjectClass::Owner(this as *const ObjectClass) }) as i32))
            {
                if (((!(is_a_loaner))
                    || (!(unsafe { TechnoClass::Is_Owned_By_Player(this as *mut TechnoClass, std::ptr::null_mut()) })))
                    && ((*(unsafe { ObjectClass::Class_Of(&raw const (*(object).cast_const())) })).get_IsSelectable()
                        != 0))
                    && ((!(unsafe {
                        ObjectClass::Is_Selected_By_Player(&raw const (*(object).cast_const()))
                    })) || ((unsafe {
                        DynamicVectorClass_ObjectClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_105,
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
pub unsafe fn What_Action_22(this: *const Self, mut cell: i16) -> ActionType {
        let mut cellptr: *const CellClass = (&mut (*(unsafe {
            MapClass::operator_index_2(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                cell,
            )
        })) as *mut CellClass)
            .cast_const();
        let mut optr: *const OverlayTypeClass = std::ptr::null();
        let mut altdown: bool = (unsafe { DLL_Export_Get_Input_Key_State_121(KeyNumType_KN_LALT) });
        let mut ctrldown: bool =
            (unsafe { DLL_Export_Get_Input_Key_State_121(KeyNumType_KN_LCTRL) });
        let mut shiftdown: bool =
            (unsafe { DLL_Export_Get_Input_Key_State_121(KeyNumType_KN_LSHIFT) });
        if (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) == (RTTIType_RTTI_BUILDING as i32))
        {
            ctrldown = false;
        }
        if (((*cellptr).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            optr = (unsafe { OverlayTypeClass::As_Reference((*cellptr).Overlay) });
        }
        if ((((unsafe { TechnoClass::Is_Owned_By_Player(this as *mut TechnoClass, std::ptr::null_mut()) })
            && (ctrldown))
            && (altdown))
            && (unsafe { TechnoClass::Can_Player_Move(this as *mut TechnoClass) }))
            && (unsafe { TechnoClass::Can_Player_Fire(this as *mut TechnoClass) })
        {
            return (ActionType_ACTION_GUARD_AREA);
        }
        if ((unsafe { TechnoClass::Is_Owned_By_Player(this as *mut TechnoClass, std::ptr::null_mut()) })
            && (((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).Primary as i32)
                != (WeaponType_WEAPON_NONE as i32)))
            && ((ctrldown) || ((!(optr).is_null()) && ((*optr).get_IsLegalTarget() != 0)))
        {
            let mut whead: *const WarheadTypeClass =
                (&(*std::cell::LazyCell::force_mut(&mut *&raw mut Warheads_26))[((*(unsafe {
                    BulletTypeClass::As_Reference(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_25))[((*(unsafe {
                            TechnoClass::Techno_Type_Class(this as *mut TechnoClass)
                        }))
                        .Primary)
                            as usize]
                            .Fires,
                    )
                }))
                .Warhead)
                    as usize] as *const WarheadTypeClass);
            if (!(!(optr).is_null()))
                || (((*optr).get_IsWall() != 0)
                    && (((*whead).IsWallDestroyer)
                        || (((*whead).IsWoodDestroyer) && ((*optr).get_IsWooden() != 0))))
            {
                if (unsafe { TechnoClass::Can_Player_Move(this as *mut TechnoClass) })
                    || (unsafe {
                        TechnoClass::In_Range_39(this as *mut TechnoClass, (unsafe { As_Target_117(cell) }), 0, true)
                    })
                {
                    return (ActionType_ACTION_ATTACK);
                }
            }
        }
        if (unsafe { TechnoClass::Is_Owned_By_Player(this as *mut TechnoClass, std::ptr::null_mut()) })
            && (unsafe { TechnoClass::Can_Player_Move(this as *mut TechnoClass) })
        {
            if shiftdown {
                return (ActionType_ACTION_MOVE);
            }
            if (((unsafe { ObjectClass::Can_Enter_Cell(this as *mut ObjectClass, cell, FacingType_FACING_NONE) })
                as i32)
                <= (MoveType_MOVE_CLOAK as i32))
            {
                return (ActionType_ACTION_MOVE);
            }
            return (ActionType_ACTION_NOMOVE);
        }
        return (ActionType_ACTION_NONE);
    }
pub unsafe fn Can_Player_Move(this: *const Self) -> bool {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22)) == ((*this).House));
    }
pub unsafe fn Can_Player_Fire(this: *const Self) -> bool {
        if (((*(*this).House).get_IsHuman() != 0) && (unsafe { TechnoClass::Is_Techno(this as *mut TechnoClass) }))
            && (((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).Primary as i32)
                != (WeaponType_WEAPON_NONE as i32))
        {
            return (true);
        }
        return (false);
    }
pub unsafe fn Is_Weapon_Equipped(this: *const Self) -> bool {
        return (((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).Primary as i32)
            != (WeaponType_WEAPON_NONE as i32));
    }
pub unsafe fn Can_Repair(this: *const Self) -> bool {
        if ((((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) == (RTTIType_RTTI_UNIT as i32))
            || (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                == (RTTIType_RTTI_INFANTRY as i32)))
            || (((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32)
                == (RTTIType_RTTI_AIRCRAFT as i32))
        {
            return (false);
        }
        return (((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).get_IsRepairable() != 0)
            && (((*this).Strength as i32)
                != ((*(unsafe { ObjectClass::Class_Of(this as *const ObjectClass) })).MaxStrength as i32)));
    }
pub unsafe fn Weapon_Range(this: *const Self, mut which: i32) -> i32 {
        let mut weapon: WeaponType = WeaponType_WEAPON_NONE;
        let ttype: *const TechnoTypeClass = &(*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) }));
        'switch: {
            match { which } {
                __v if __v == 0 => {
                    weapon = (*ttype).Primary;
                    break 'switch;
                }
                __v if __v == 1 => {
                    weapon = (*ttype).Secondary;
                    break 'switch;
                }
                _ => {}
            }
        };
        if ((weapon as i32) != (WeaponType_WEAPON_NONE as i32)) {
            if ((weapon as i32) == (WeaponType_WEAPON_NIKE as i32))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_21)) as i32)
                    == (GameEnum_GAME_NORMAL as i32))
            {
                return (((*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_25))
                    [(weapon) as usize]
                    .Range)
                    * (2));
            }
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_25))
                [(weapon) as usize]
                .Range);
        }
        return (0);
    }
pub unsafe fn Override_Mission(
        this: *mut Self,
        mut mission: MissionType,
        mut tarcom: u16,
        mut navcom: u16,
    ) {
        (*this).SuspendedTarCom = (*this).TarCom;
        (unsafe { MissionClass::Override_Mission(this as *mut MissionClass, mission, tarcom, navcom) });
        (unsafe { TechnoClass::Assign_Target(this as *mut TechnoClass, tarcom) });
    }
pub unsafe fn Restore_Mission(this: *mut Self) -> bool {
        if (unsafe { MissionClass::Restore_Mission(this as *mut MissionClass) }) {
            (unsafe {
                let _target: u16 = (*this).SuspendedTarCom;
                TechnoClass::Assign_Target(this as *mut TechnoClass, _target)
            });
            return (true);
        }
        return (false);
    }
pub unsafe fn Captured(this: *mut Self, mut newowner: *mut HouseClass) -> bool {
        if ((newowner) != ((*this).House)) {
            if !((*this).Trigger).is_null() {
                (unsafe {
                    let _object: *mut ObjectClass = (this as *mut ObjectClass);
                    TriggerClass::Spring_4(
                        &raw mut (*(*this).Trigger),
                        EventType_EVENT_PLAYER_ENTERED,
                        _object,
                    )
                });
            }
            (unsafe { TechnoClass::Record_The_Kill(this as *mut TechnoClass, std::ptr::null_mut()) });
            (unsafe {
                let _techno: *const TechnoClass = (this).cast_const();
                HouseClass::Tracking_Remove(&raw mut (*(*this).House), _techno)
            });
            (unsafe { HouseClass::Tracking_Add(&raw mut (*newowner), (this).cast_const()) });
            'switch: {
                match { ((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) } {
                    __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                        if !(newowner).is_null() {
                            (*newowner).BuildingsKilled
                                [(unsafe { (*(this).cast_const()).Owner() }) as usize]
                                .postfix_inc();
                        }
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_AIRCRAFT as i32)
                        || __v == (RTTIType_RTTI_INFANTRY as i32)
                        || __v == (RTTIType_RTTI_UNIT as i32) =>
                    {
                        if !(newowner).is_null() {
                            (*newowner).UnitsKilled
                                [(unsafe { (*(this).cast_const()).Owner() }) as usize]
                                .postfix_inc();
                        }
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            (*(*this).House).WhoLastHurtMe = (*(*newowner).Class).House;
            (unsafe { ObjectClass::Detach_All(this as *mut ObjectClass, false) });
            (*this).House = newowner;
            (*this).set_IsOwnedByPlayer( ((((*this).House)
                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22)))
                as u32));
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
    ) -> ResultType {
        if ((*damage) > (0)) {
            (*damage) = ((((*damage) as f32) * ((*(*this).House).ArmorBias)) as i32);
        }
        let mut result: ResultType =
            (unsafe { ObjectClass::Take_Damage(this as *mut ObjectClass, damage, distance, warhead, source) });
        'switch: {
            match { (result as i32) } {
                __v if __v == (ResultType_RESULT_DESTROYED as i32) => {
                    (unsafe {
                        RadioClass::Transmit_Message_5(this as *mut RadioClass, RadioMessageType_RADIO_OVER_OUT)
                    });
                    (unsafe { TechnoClass::Stun(this as *mut TechnoClass) });
                    if ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_21))
                        as i32)
                        == (GameEnum_GAME_NORMAL as i32))
                        && (!((*(*this).House).get_IsHuman() != 0)))
                        && (!(source).is_null()))
                        && (!((*source).House).is_null()))
                        && ((*(*source).House).get_IsHuman() != 0)
                    {
                        let mut object_type: *const TechnoTypeClass =
                            (unsafe { TechnoClass::Techno_Type_Class((this).cast_const() as *const TechnoClass) });
                        if !(object_type).is_null() {
                            let mut what: RTTIType = (unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) });
                            if (((what as i32) == (RTTIType_RTTI_AIRCRAFT as i32))
                                || ((what as i32) == (RTTIType_RTTI_INFANTRY as i32)))
                                || ((what as i32) == (RTTIType_RTTI_UNIT as i32))
                            {
                                (unsafe {
                                    On_Achievement_Event_122(
                                        (*source).House,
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
                    if (!(source).is_null())
                        && (!(unsafe {
                            HouseClass::Is_Ally_4(
                                &raw const (*((*this).House).cast_const()),
                                (source as *const ObjectClass),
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
        if (!((*this).Trigger).is_null()) && (!(source).is_null()) {
            (unsafe {
                let _object: *mut ObjectClass = (this as *mut ObjectClass);
                TriggerClass::Spring_4(
                    &raw mut (*(*this).Trigger),
                    EventType_EVENT_ATTACKED,
                    _object,
                )
            });
        }
        if (!((*this).Trigger).is_null()) && (!(source).is_null()) {
            (unsafe {
                let _object: *mut ObjectClass = (this as *mut ObjectClass);
                TriggerClass::Spring_4(
                    &raw mut (*(*this).Trigger),
                    EventType_EVENT_DISCOVERED,
                    _object,
                )
            });
        }
        if !((*this).Trigger).is_null() {
            (unsafe {
                let _object: *mut ObjectClass = (this as *mut ObjectClass);
                TriggerClass::Spring_4(
                    &raw mut (*(*this).Trigger),
                    EventType_EVENT_DESTROYED,
                    _object,
                )
            });
        }
        if !(source).is_null() {
            'switch: {
                match { ((unsafe { AbstractClass::What_Am_I(&raw const (*(source as *const AbstractClass))) }) as i32) } {
                    __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                        (unsafe {
                            CrewClass::Made_A_Kill(&raw mut (*((source as *mut InfantryClass) as *mut CrewClass)))
                        });
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                        (unsafe { CrewClass::Made_A_Kill(&raw mut (*((source as *mut UnitClass) as *mut CrewClass))) });
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                        (unsafe {
                            CrewClass::Made_A_Kill(&raw mut (*((source as *mut BuildingClass) as *mut CrewClass)))
                        });
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                        (unsafe {
                            CrewClass::Made_A_Kill(&raw mut (*((source as *mut AircraftClass) as *mut CrewClass)))
                        });
                        break 'switch;
                    }
                    _ => {}
                }
            };
            (*(*this).House).WhoLastHurtMe = (unsafe { (*(source).cast_const()).Owner() });
        }
        'switch: {
            match { ((unsafe { AbstractClass::What_Am_I(this as *mut AbstractClass) }) as i32) } {
                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                    if (((*(this as *mut BuildingClass)).WhoLastHurtMe as i32)
                        != (HousesType_HOUSE_NONE as i32))
                    {
                        (*(*this).House).BuildingsLost.postfix_inc();
                    }
                    if !(source).is_null() {
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_21))
                            as i32)
                            == (GameEnum_GAME_INTERNET as i32))
                        {
                            (unsafe {
                                UnitTrackerClass::Increment_Unit_Total_4(
                                    &raw mut (*(*(*source).House).DestroyedBuildings),
                                    ((*(*(this as *mut BuildingClass)).Class).Type as i32),
                                )
                            });
                        }
                        (*(*source).House).BuildingsKilled
                            [(unsafe { (*(this).cast_const()).Owner() }) as usize]
                            .postfix_inc();
                    }
                    if (unsafe {
                        MapClass::Is_Player_Names(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                        )
                    }) {
                        (unsafe {
                            MapClass::Player_Names(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                                true,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                    (*(*this).House).UnitsLost.postfix_inc();
                    if !(source).is_null() {
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_21))
                            as i32)
                            == (GameEnum_GAME_INTERNET as i32))
                        {
                            (unsafe {
                                UnitTrackerClass::Increment_Unit_Total_4(
                                    &raw mut (*(*(*source).House).DestroyedAircraft),
                                    ((*(*(this as *mut AircraftClass)).Class).Type as i32),
                                )
                            });
                        }
                        (*(*source).House).UnitsKilled
                            [(unsafe { (*(this).cast_const()).Owner() }) as usize]
                            .postfix_inc();
                    }
                    if (unsafe {
                        MapClass::Is_Player_Names(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                        )
                    }) {
                        (unsafe {
                            MapClass::Player_Names(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                                true,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                    (*(*this).House).UnitsLost.postfix_inc();
                    if !(source).is_null() {
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_21))
                            as i32)
                            == (GameEnum_GAME_INTERNET as i32))
                        {
                            (unsafe {
                                UnitTrackerClass::Increment_Unit_Total_4(
                                    &raw mut (*(*(*source).House).DestroyedInfantry),
                                    ((*(*(this as *mut InfantryClass)).Class).Type as i32),
                                )
                            });
                        }
                        (*(*source).House).UnitsKilled
                            [(unsafe { (*(this).cast_const()).Owner() }) as usize]
                            .postfix_inc();
                    }
                    if (unsafe {
                        MapClass::Is_Player_Names(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                        )
                    }) {
                        (unsafe {
                            MapClass::Player_Names(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                                true,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                    (*(*this).House).UnitsLost.postfix_inc();
                    if !(source).is_null() {
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_21))
                            as i32)
                            == (GameEnum_GAME_INTERNET as i32))
                        {
                            (unsafe {
                                UnitTrackerClass::Increment_Unit_Total_4(
                                    &raw mut (*(*(*source).House).DestroyedUnits),
                                    ((*(*(this as *mut UnitClass)).Class).Type as i32),
                                )
                            });
                        }
                        (*(*source).House).UnitsKilled
                            [(unsafe { (*(this).cast_const()).Owner() }) as usize]
                            .postfix_inc();
                    }
                    if (unsafe {
                        MapClass::Is_Player_Names(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                        )
                    }) {
                        (unsafe {
                            MapClass::Player_Names(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                                true,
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
    }
pub unsafe fn Nearby_Location(this: *const Self, mut _a0: *const TechnoClass) -> i16 {
        let mut best: i16 = 0_i16;
        let mut cell: i16 =
            (unsafe { Coord_Cell_97((unsafe { ObjectClass::Center_Coord(this as *mut ObjectClass) })) });
        {
            let mut radius: i32 = 0;
            'loop_: while ((radius) < (((1) << (6)) / (2))) {
                'for_body: {
                    {
                        let mut x: i32 = -radius;
                        'loop__4: while ((x) <= (radius)) {
                            'for_body_4: {
                                let mut newcell: i16 = (((cell as i32)
                                    + ((unsafe { XY_Cell_94(x, -radius) }) as i32))
                                    as i16);
                                if (unsafe {
                                    MapClass::In_Radar_9(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_33,
                                        )),
                                        newcell,
                                    )
                                }) && (unsafe {
                                    CellClass::Is_Generally_Clear(
                                        &raw const (*(unsafe {
                                            MapClass::operator_index_2(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_33,
                                                )),
                                                newcell,
                                            )
                                        })),
                                        false,
                                    )
                                }) {
                                    best = newcell;
                                }
                                newcell = (((cell as i32)
                                    + ((unsafe { XY_Cell_94(x, radius) }) as i32))
                                    as i16);
                                if (unsafe {
                                    MapClass::In_Radar_9(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_33,
                                        )),
                                        newcell,
                                    )
                                }) && (unsafe {
                                    CellClass::Is_Generally_Clear(
                                        &raw const (*(unsafe {
                                            MapClass::operator_index_2(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_33,
                                                )),
                                                newcell,
                                            )
                                        })),
                                        false,
                                    )
                                }) {
                                    best = newcell;
                                }
                            }
                            x.postfix_inc();
                        }
                    }
                    {
                        let mut y: i32 = -((radius) - (1));
                        'loop__5: while ((y) < (radius)) {
                            'for_body_5: {
                                let mut newcell: i16 = (((cell as i32)
                                    + ((unsafe { XY_Cell_94(-radius, y) }) as i32))
                                    as i16);
                                if (unsafe {
                                    MapClass::In_Radar_9(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_33,
                                        )),
                                        newcell,
                                    )
                                }) && (unsafe {
                                    CellClass::Is_Generally_Clear(
                                        &raw const (*(unsafe {
                                            MapClass::operator_index_2(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_33,
                                                )),
                                                newcell,
                                            )
                                        })),
                                        false,
                                    )
                                }) {
                                    best = newcell;
                                }
                                newcell = (((cell as i32)
                                    + ((unsafe { XY_Cell_94(radius, y) }) as i32))
                                    as i16);
                                if (unsafe {
                                    MapClass::In_Radar_9(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_33,
                                        )),
                                        newcell,
                                    )
                                }) && (unsafe {
                                    CellClass::Is_Generally_Clear(
                                        &raw const (*(unsafe {
                                            MapClass::operator_index_2(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_33,
                                                )),
                                                newcell,
                                            )
                                        })),
                                        false,
                                    )
                                }) {
                                    best = newcell;
                                }
                            }
                            y.postfix_inc();
                        }
                    }
                    if (best != 0) {
                        break 'loop_;
                    }
                }
                radius.postfix_inc();
            }
        }
        return (best);
    }
pub unsafe fn Do_Uncloak(this: *mut Self) {
        if ((*this).get_IsCloakable() != 0)
            && ((((*this).Cloak as i32) == (CloakType_CLOAKED as i32))
                || (((*this).Cloak as i32) == (CloakType_CLOAKING as i32)))
        {
            (unsafe { Sound_Effect_123((VocType_VOC_CLOAK as i32), (*this).Coord) });
            (*this).Cloak = CloakType_UNCLOAKING;
            (unsafe { StageClass::Set_Stage(&raw mut (*this).CloakingDevice, 0) });
            (unsafe { StageClass::Set_Rate(&raw mut (*this).CloakingDevice, 1_u8) });
        }
    }
pub unsafe fn Do_Cloak(this: *mut Self) {
        if ((*this).get_IsCloakable() != 0)
            && ((((*this).Cloak as i32) == (CloakType_UNCLOAKED as i32))
                || (((*this).Cloak as i32) == (CloakType_UNCLOAKING as i32)))
        {
            (unsafe { Sound_Effect_123((VocType_VOC_CLOAK as i32), (*this).Coord) });
            (unsafe { ObjectClass::Detach_All(this as *mut ObjectClass, false) });
            (*this).Cloak = CloakType_CLOAKING;
            (unsafe { StageClass::Set_Stage(&raw mut (*this).CloakingDevice, 0) });
            (unsafe { StageClass::Set_Rate(&raw mut (*this).CloakingDevice, 1_u8) });
        }
    }
pub unsafe fn Do_Shimmer(this: *mut Self) {
        if ((*this).get_IsCloakable() != 0) && (((*this).Cloak as i32) == (CloakType_CLOAKED as i32)) {
            (*this).Cloak = CloakType_CLOAKING;
            (unsafe { StageClass::Set_Stage(&raw mut (*this).CloakingDevice, ((38) / (2))) });
            (unsafe { StageClass::Set_Rate(&raw mut (*this).CloakingDevice, 1_u8) });
        }
    }
pub unsafe fn Visual_Character(this: *mut Self, mut raw_: bool) -> VisualType {
        if (((*this).Cloak as i32) == (CloakType_UNCLOAKED as i32))
            || (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_102))
        {
            return (VisualType_VISUAL_NORMAL);
        }
        if (((*this).Cloak as i32) == (CloakType_CLOAKED as i32)) {
            if (!(raw_))
                && (unsafe {
                    TechnoClass::Is_Owned_By_Player((this).cast_const() as *const TechnoClass, std::ptr::null_mut())
                })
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
        stage = ((unsafe { Cardinal_To_Fixed_124(38_u32, (stage as u32)) }) as i32);
        if ((stage) < (64)) {
            return (VisualType_VISUAL_INDISTINCT);
        }
        if ((stage) < (128)) {
            return (VisualType_VISUAL_DARKEN);
        }
        if ((stage) < (192)) {
            return (VisualType_VISUAL_SHADOWY);
        }
        if (!(raw_))
            && (unsafe {
                TechnoClass::Is_Owned_By_Player((this).cast_const() as *const TechnoClass, std::ptr::null_mut())
            })
        {
            return (VisualType_VISUAL_SHADOWY);
        }
        if ((stage) < (255)) {
            return (VisualType_VISUAL_RIPPLE);
        }
        return (VisualType_VISUAL_HIDDEN);
    }
pub unsafe fn Techno_Draw_Object(
        this: *mut Self,
        mut shapefile: *const c_void,
        mut shapenum: i32,
        mut x: i32,
        mut y: i32,
        mut window: WindowNumberType,
    ) {
        if !(shapefile).is_null() {
            let mut visual: VisualType = (unsafe { TechnoClass::Visual_Character(this as *mut TechnoClass, false) });
            let mut remap: *const c_void = (unsafe { TechnoClass::Remap_Table(this as *mut TechnoClass) });
            if ((visual as i32) == (VisualType_VISUAL_HIDDEN as i32))
                && ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32))
            {
                visual = VisualType_VISUAL_SHADOWY;
            }
            if ((visual as i32) != (VisualType_VISUAL_HIDDEN as i32))
                && ((visual as i32) != (VisualType_VISUAL_RIPPLE as i32))
            {
                if ((visual as i32) == (VisualType_VISUAL_SHADOWY as i32)) {
                    (unsafe {
                        CC_Draw_Shape_125((this as *mut ObjectClass),
                            shapefile,
                            shapenum,
                            x,
                            y,
                            window,
                            (unsafe {
                                let _a: ShapeFlags_Type = (unsafe {
                                    let _a: ShapeFlags_Type = (unsafe {
                                        operator_bitor_2(
                                            ShapeFlags_Type_SHAPE_CENTER,
                                            ShapeFlags_Type_SHAPE_WIN_REL,
                                        )
                                    });
                                    operator_bitor_2(_a, ShapeFlags_Type_SHAPE_FADING)
                                });
                                operator_bitor_2(_a, ShapeFlags_Type_SHAPE_PREDATOR)
                            }),
                            std::ptr::null(),
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).FadingShade
                                as *const c_void),
                            256,
                            0,
                            0,
                        )
                    });
                } else {
                    (unsafe {
                        CC_Draw_Shape_125((this as *mut ObjectClass),
                            shapefile,
                            shapenum,
                            x,
                            y,
                            window,
                            (unsafe {
                                let _a: ShapeFlags_Type = (unsafe {
                                    let _a: ShapeFlags_Type = (unsafe {
                                        operator_bitor_2(
                                            ShapeFlags_Type_SHAPE_CENTER,
                                            ShapeFlags_Type_SHAPE_WIN_REL,
                                        )
                                    });
                                    operator_bitor_2(_a, ShapeFlags_Type_SHAPE_FADING)
                                });
                                operator_bitor_2(_a, ShapeFlags_Type_SHAPE_GHOST)
                            }),
                            remap,
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).UnitShadow)
                                .cast_const(),
                            256,
                            0,
                            0,
                        )
                    });
                }
                if ((visual as i32) == (VisualType_VISUAL_DARKEN as i32)) {
                    (unsafe {
                        CC_Draw_Shape_125((this as *mut ObjectClass),
                            shapefile,
                            shapenum,
                            x,
                            y,
                            window,
                            (unsafe {
                                let _a: ShapeFlags_Type = (unsafe {
                                    let _a: ShapeFlags_Type = (unsafe {
                                        operator_bitor_2(
                                            ShapeFlags_Type_SHAPE_PREDATOR,
                                            ShapeFlags_Type_SHAPE_CENTER,
                                        )
                                    });
                                    operator_bitor_2(_a, ShapeFlags_Type_SHAPE_WIN_REL)
                                });
                                operator_bitor_2(_a, ShapeFlags_Type_SHAPE_FADING)
                            }),
                            remap,
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).FadingShade
                                as *const c_void),
                            256,
                            0,
                            0,
                        )
                    });
                }
            }
            if ((visual as i32) != (VisualType_VISUAL_NORMAL as i32))
                && ((visual as i32) != (VisualType_VISUAL_HIDDEN as i32))
            {
                (unsafe {
                    CC_Draw_Shape_125((this as *mut ObjectClass),
                        shapefile,
                        shapenum,
                        x,
                        y,
                        window,
                        (unsafe {
                            let _a: ShapeFlags_Type = (unsafe {
                                operator_bitor_2(
                                    ShapeFlags_Type_SHAPE_PREDATOR,
                                    ShapeFlags_Type_SHAPE_CENTER,
                                )
                            });
                            operator_bitor_2(_a, ShapeFlags_Type_SHAPE_WIN_REL)
                        }),
                        std::ptr::null(),
                        std::ptr::null(),
                        256,
                        0,
                        0,
                    )
                });
            }
        }
    }
pub unsafe fn Techno_Draw_Object_Virtual(
        this: *mut Self,
        mut shapefile: *const c_void,
        mut shapenum: i32,
        mut x: i32,
        mut y: i32,
        mut window: WindowNumberType,
        mut shape_name: *const c_char,
    ) {
        if ((shape_name).is_null()) || (((*shape_name) as i32) == (0)) {
            (unsafe { TechnoClass::Techno_Draw_Object(this as *mut TechnoClass, shapefile, shapenum, x, y, window) });
            return;
        }
        if !(shapefile).is_null() {
            let mut visual: VisualType = (unsafe { TechnoClass::Visual_Character(this as *mut TechnoClass, false) });
            let mut remap: *const c_void = (unsafe { TechnoClass::Remap_Table(this as *mut TechnoClass) });
            if ((visual as i32) == (VisualType_VISUAL_HIDDEN as i32))
                && ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32))
            {
                visual = VisualType_VISUAL_SHADOWY;
            }
            if ((visual as i32) != (VisualType_VISUAL_HIDDEN as i32))
                && ((visual as i32) != (VisualType_VISUAL_RIPPLE as i32))
            {
                if ((visual as i32) == (VisualType_VISUAL_SHADOWY as i32)) {
                    (unsafe {
                        CC_Draw_Shape_126((this as *mut ObjectClass),
                            shape_name,
                            shapefile,
                            shapenum,
                            x,
                            y,
                            window,
                            (unsafe {
                                let _a: ShapeFlags_Type = (unsafe {
                                    let _a: ShapeFlags_Type = (unsafe {
                                        operator_bitor_2(
                                            ShapeFlags_Type_SHAPE_CENTER,
                                            ShapeFlags_Type_SHAPE_WIN_REL,
                                        )
                                    });
                                    operator_bitor_2(_a, ShapeFlags_Type_SHAPE_FADING)
                                });
                                operator_bitor_2(_a, ShapeFlags_Type_SHAPE_PREDATOR)
                            }),
                            std::ptr::null(),
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).FadingShade
                                as *const c_void),
                            (HousesType_HOUSE_NONE as c_char),
                        )
                    });
                } else {
                    (unsafe {
                        CC_Draw_Shape_126((this as *mut ObjectClass),
                            shape_name,
                            shapefile,
                            shapenum,
                            x,
                            y,
                            window,
                            (unsafe {
                                let _a: ShapeFlags_Type = (unsafe {
                                    let _a: ShapeFlags_Type = (unsafe {
                                        operator_bitor_2(
                                            ShapeFlags_Type_SHAPE_CENTER,
                                            ShapeFlags_Type_SHAPE_WIN_REL,
                                        )
                                    });
                                    operator_bitor_2(_a, ShapeFlags_Type_SHAPE_FADING)
                                });
                                operator_bitor_2(_a, ShapeFlags_Type_SHAPE_GHOST)
                            }),
                            remap,
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).UnitShadow)
                                .cast_const(),
                            (HousesType_HOUSE_NONE as c_char),
                        )
                    });
                }
                if ((visual as i32) == (VisualType_VISUAL_DARKEN as i32)) {
                    (unsafe {
                        CC_Draw_Shape_126((this as *mut ObjectClass),
                            shape_name,
                            shapefile,
                            shapenum,
                            x,
                            y,
                            window,
                            (unsafe {
                                let _a: ShapeFlags_Type = (unsafe {
                                    let _a: ShapeFlags_Type = (unsafe {
                                        operator_bitor_2(
                                            ShapeFlags_Type_SHAPE_PREDATOR,
                                            ShapeFlags_Type_SHAPE_CENTER,
                                        )
                                    });
                                    operator_bitor_2(_a, ShapeFlags_Type_SHAPE_WIN_REL)
                                });
                                operator_bitor_2(_a, ShapeFlags_Type_SHAPE_FADING)
                            }),
                            remap,
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)).FadingShade
                                as *const c_void),
                            (HousesType_HOUSE_NONE as c_char),
                        )
                    });
                }
            }
            if ((visual as i32) != (VisualType_VISUAL_NORMAL as i32))
                && ((visual as i32) != (VisualType_VISUAL_HIDDEN as i32))
            {
                (unsafe {
                    CC_Draw_Shape_126((this as *mut ObjectClass),
                        shape_name,
                        shapefile,
                        shapenum,
                        x,
                        y,
                        window,
                        (unsafe {
                            let _a: ShapeFlags_Type = (unsafe {
                                operator_bitor_2(
                                    ShapeFlags_Type_SHAPE_PREDATOR,
                                    ShapeFlags_Type_SHAPE_CENTER,
                                )
                            });
                            operator_bitor_2(_a, ShapeFlags_Type_SHAPE_WIN_REL)
                        }),
                        std::ptr::null(),
                        std::ptr::null(),
                        (HousesType_HOUSE_NONE as c_char),
                    )
                });
            }
        }
    }
pub unsafe fn Remap_Table(this: *mut Self) -> *const c_void {
        return ((unsafe {
            let _blushing: bool = ((*this).get_IsBlushing() != 0);
            HouseClass::Remap_Table(&raw const (*((*this).House).cast_const()), _blushing, true)
        }) as *const c_void);
    }
pub unsafe fn Detach(this: *mut Self, mut target: u16, mut all: bool) {
        (unsafe { ObjectClass::Detach(this as *mut ObjectClass, target, all) });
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
                ObjectClass::As_Target(&raw const (*((unsafe { RadioClass::Contact_With_Whom(this as *mut RadioClass) }) as *mut ObjectClass)),
                )
            }) as i32)
                == (target as i32))
        {
            (unsafe { RadioClass::Transmit_Message_5(this as *mut RadioClass, RadioMessageType_RADIO_OVER_OUT) });
        }
    }
pub unsafe fn Kill_Cargo(this: *mut Self, mut source: *mut TechnoClass) {
        'loop_: while (unsafe { CargoClass::Is_Something_Attached(this as *mut CargoClass) }) {
            let mut foot: *mut FootClass = (unsafe { CargoClass::Detach_Object(this as *mut CargoClass) });
            if !(foot).is_null() {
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
        let mut infantry: InfantryType = InfantryType_INFANTRY_E1;
        if (((*(*this).House).ActLike as i32) == (HousesType_HOUSE_NEUTRAL as i32)) {
            infantry =
                (unsafe { Random_Pick_101(InfantryType_INFANTRY_C1, InfantryType_INFANTRY_C9) });
        } else {
            if (((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).Primary as i32)
                == (WeaponType_WEAPON_NONE as i32))
                && ((unsafe { Random_Pick_23(0, 6) }) == (1))
            {
                if ((unsafe { Random_Pick_23(0, 1) }) == (0)) {
                    infantry = InfantryType_INFANTRY_C1;
                } else {
                    infantry = InfantryType_INFANTRY_C7;
                }
            }
        }
        return (infantry);
    }
pub unsafe fn Value(this: *const Self) -> i32 {
        let mut value: i32 = 0;
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_35)) > (8_u32))
            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_21)) as i32)
                != (GameEnum_GAME_NORMAL as i32))
        {
            if (unsafe { CargoClass::Is_Something_Attached(this as *mut CargoClass) }) {
                let mut object: *mut FootClass = (unsafe { CargoClass::Attached_Object(this as *mut CargoClass) });
                'loop_: while !(object).is_null() {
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
        if ((control) == (-1_i32)) {
            return (-1_i32);
        }
        if ((control) == (0)) {
            return (0);
        }
        let mut range: i32 = (if ((unsafe { TechnoClass::Weapon_Range(this as *mut TechnoClass, 0) })
            > (unsafe { TechnoClass::Weapon_Range(this as *mut TechnoClass, 1) }))
        {
            (unsafe { TechnoClass::Weapon_Range(this as *mut TechnoClass, 0) })
        } else {
            (unsafe { TechnoClass::Weapon_Range(this as *mut TechnoClass, 1) })
        });
        range *= 2;
        range = (unsafe { Bound_109(range, 0, 2560) });
        return (range);
    }
pub unsafe fn Base_Is_Attacked(this: *mut Self, mut enemy: *const TechnoClass) {
        let mut defender: [*mut FootClass; 6] = [std::ptr::null_mut(); 6];
        let mut value: [i32; 6] = [0_i32; 6];
        let mut count: i32 = 0;
        let mut weakest: i32 = 0;
        let mut desired: i32 = ((unsafe { TechnoClass::Risk(&raw const (*(enemy as *const TechnoClass))) }) * (2));
        let mut risktotal: i32 = 0;
        if ((!(!(enemy).is_null()))
            || (unsafe {
                HouseClass::Is_Ally_4(&raw const (*((*this).House).cast_const()), (enemy as *const ObjectClass))
            }))
            || ((*(*this).House).get_IsHuman() != 0)
        {
            return;
        }
        if (((*(unsafe { TechnoClass::Techno_Type_Class((this).cast_const() as *const TechnoClass) })).Primary as i32)
            != (WeaponType_WEAPON_NONE as i32))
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
        if (((unsafe { AbstractClass::What_Am_I(&raw const (*(enemy as *const AbstractClass))) }) as i32)
            == (RTTIType_RTTI_UNIT as i32))
            && ((unsafe {
                UnitClass::operator_eq(
                    &raw const (*(enemy as *const UnitClass)),
                    UnitType_UNIT_GUNBOAT,
                )
            }) || (unsafe {
                UnitClass::operator_eq(
                    &raw const (*(enemy as *const UnitClass)),
                    UnitType_UNIT_HOVER,
                )
            }))
        {
            return;
        }
        if !((unsafe {
            TCountDownTimerClass::Expired(&raw const (*(enemy as *mut FootClass)).BaseAttackTimer)
        }) != 0)
        {
            return;
        }
        (unsafe { TeamClass::Suspend_Teams(20) });
        let mut index: i32 = 0_i32;
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                DynamicVectorClass_InfantryClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_44)),
                )
            }))
            && ((desired) > (0))
        {
            'for_body: {
                let mut infantry: *mut InfantryClass = (*(unsafe {
                    DynamicVectorClass_InfantryClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_44)),
                        index,
                    )
                }));
                if (!(infantry).is_null())
                    && (((unsafe { ObjectClass::Owner(infantry as *const ObjectClass) }) as i32)
                        == ((unsafe { (*(this).cast_const()).Owner() }) as i32))
                {
                    if (((*infantry).Mission as i32) == (MissionType_MISSION_STICKY as i32))
                        || (((*infantry).Mission as i32) == (MissionType_MISSION_SLEEP as i32))
                    {
                        break 'for_body;
                    }
                    let mut threat: i32 = (unsafe {
                        FootClass::Rescue_Mission(&raw mut (*(infantry as *mut FootClass)),
                            (unsafe { ObjectClass::As_Target(&raw const (*(enemy as *const ObjectClass))) }),
                        )
                    });
                    if !(threat != 0) {
                        break 'for_body;
                    }
                    if ((threat) < (0)) {
                        desired += threat;
                        break 'for_body;
                    }
                    if ((count) < (6)) {
                        defender[(count) as usize] = (infantry as *mut FootClass);
                        value[(count) as usize] = threat;
                        count.postfix_inc();
                        break 'for_body;
                    }
                    if ((threat) > (weakest)) {
                        let mut newweakest: i32 = threat;
                        {
                            let mut lp: i32 = 0;
                            'loop__6: while ((lp) < (count)) {
                                'for_body_6: {
                                    if ((value[(lp) as usize]) == (weakest)) {
                                        value[(lp) as usize] = threat;
                                        defender[(lp) as usize] = (infantry as *mut FootClass);
                                        break 'for_body_6;
                                    }
                                    if ((value[(count) as usize]) < (newweakest)) {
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
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                DynamicVectorClass_UnitClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_43)),
                )
            }))
            && ((desired) > (0))
        {
            'for_body: {
                let mut unit: *mut UnitClass = (*(unsafe {
                    DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_43)),
                        index,
                    )
                }));
                if (!(unit).is_null())
                    && (((unsafe { ObjectClass::Owner(unit as *const ObjectClass) }) as i32)
                        == ((unsafe { (*(this).cast_const()).Owner() }) as i32))
                {
                    if (((*unit).Mission as i32) == (MissionType_MISSION_STICKY as i32))
                        || (((*unit).Mission as i32) == (MissionType_MISSION_SLEEP as i32))
                    {
                        break 'for_body;
                    }
                    let mut threat: i32 = (unsafe {
                        FootClass::Rescue_Mission(&raw mut (*(unit as *mut FootClass)),
                            (unsafe { ObjectClass::As_Target(&raw const (*(enemy as *const ObjectClass))) }),
                        )
                    });
                    if !(threat != 0) {
                        break 'for_body;
                    }
                    if ((threat) < (0)) {
                        desired += threat;
                        break 'for_body;
                    }
                    if ((count) < (6)) {
                        defender[(count) as usize] = (unit as *mut FootClass);
                        value[(count) as usize] = threat;
                        count.postfix_inc();
                        break 'for_body;
                    }
                    if ((threat) > (weakest)) {
                        let mut newweakest: i32 = threat;
                        {
                            let mut lp: i32 = 0;
                            'loop__7: while ((lp) < (count)) {
                                'for_body_7: {
                                    if ((value[(lp) as usize]) == (weakest)) {
                                        value[(lp) as usize] = threat;
                                        defender[(lp) as usize] = (unit as *mut FootClass);
                                        break 'for_body_7;
                                    }
                                    if ((value[(count) as usize]) < (newweakest)) {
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
        if ((desired) > (0)) {
            let mut lp: i32 = 0_i32;
            lp = 0;
            'loop_: while ((lp) < ((count) - (1))) {
                'for_body: {
                    {
                        let mut lp2: i32 = ((lp) + (1));
                        'loop__8: while ((lp2) < (count)) {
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
            lp = 0;
            'loop_: while ((lp) < (count)) {
                'for_body: {
                    (unsafe {
                        MissionClass::Assign_Mission(&raw mut (*(defender[(lp) as usize] as *mut MissionClass)),
                            MissionType_MISSION_RESCUE,
                        )
                    });
                    (unsafe {
                        TechnoClass::Assign_Target(&raw mut (*(defender[(lp) as usize] as *mut TechnoClass)),
                            (unsafe { ObjectClass::As_Target(&raw const (*(enemy as *const ObjectClass))) }),
                        )
                    });
                    risktotal +=
                        (unsafe { TechnoClass::Risk(&raw const (*(defender[(lp) as usize] as *mut TechnoClass))) });
                    if ((risktotal) > (desired)) {
                        break 'loop_;
                    }
                }
                lp.postfix_inc();
            }
        }
        if ((risktotal) > (desired)) {
            (unsafe {
                TCountDownTimerClass::Set(
                    &raw mut (*(enemy as *mut FootClass)).BaseAttackTimer,
                    ((15) * (15)),
                )
            });
        }
    }
pub unsafe fn Get_Ownable(this: *const Self) -> u8 {
        return ((*(unsafe { ObjectClass::Class_Of(this as *const ObjectClass) } as *const TechnoTypeClass)).Ownable as u8);
    }
pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return (true);
    }
pub unsafe fn Risk(this: *const Self) -> i32 {
        return ((*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).Risk);
    }
pub unsafe fn Tiberium_Load(this: *const Self) -> i32 {
        return (0);
    }
pub unsafe fn Desired_Load_Dir(
        this: *const Self,
        mut _a0: *mut ObjectClass,
        moveto: *mut i16,
    ) -> DirType {
        (*moveto) = 0_i16;
        return (DirType_DIR_N);
    }
pub unsafe fn Pip_Count(this: *const Self) -> i32 {
        return (0);
    }
pub unsafe fn Fire_Direction(this: *const Self) -> DirType {
        return (unsafe { FacingClass::Current(&raw const (*this).PrimaryFacing) });
    }
pub unsafe fn Response_Select(this: *mut Self) {}
pub unsafe fn Response_Move(this: *mut Self) {}
pub unsafe fn Response_Attack(this: *mut Self) {}
pub unsafe fn Target_Something_Nearby(this: *mut Self, mut threat: ThreatType) -> bool {
        threat = (unsafe {
            let _a: ThreatType = threat;
            operator_bitand_31(
                _a,
                (unsafe { operator_bitor_30(ThreatType_THREAT_RANGE, ThreatType_THREAT_AREA) }),
            )
        });
        if (unsafe { Target_Legal_110((*this).TarCom) }) {
            if ((unsafe {
                let _a: ThreatType = threat;
                operator_bitand_31(_a, ThreatType_THREAT_RANGE)
            }) != 0)
                && (!(unsafe {
                    let _target: u16 = (*this).TarCom;
                    TechnoClass::In_Range_39((this).cast_const() as *const TechnoClass, _target, 0, true)
                }))
            {
                (unsafe { TechnoClass::Assign_Target(this as *mut TechnoClass, (0_u16)) });
            }
        }
        if !(unsafe { Target_Legal_110((*this).TarCom) }) {
            (unsafe {
                let _target: u16 =
                    (unsafe { TechnoClass::Greatest_Threat((this).cast_const() as *const TechnoClass, threat) });
                TechnoClass::Assign_Target(this as *mut TechnoClass, _target)
            });
        }
        return (unsafe { Target_Legal_110((*this).TarCom) });
    }
pub unsafe fn Exit_Object(this: *mut Self, mut _a0: *mut TechnoClass) -> i32 {
        return (0);
    }
pub unsafe fn Random_Animate(this: *mut Self) {}
pub unsafe fn Assign_Destination(this: *mut Self, mut _a0: u16) {}
pub unsafe fn Scatter(this: *mut Self, mut _a0: u32, mut _a1: bool, mut _a2: bool) {}
pub unsafe fn Enter_Idle_Mode(this: *mut Self, mut _a0: bool) {}
pub unsafe fn Draw_Pips(this: *mut Self, mut x: i32, mut y: i32, mut window: WindowNumberType) {
        if ((*(unsafe { TechnoClass::Techno_Type_Class((this).cast_const() as *const TechnoClass) })).get_IsTransporter() != 0)
        {
            let mut object: *const ObjectClass = (unsafe { CargoClass::Attached_Object(this as *mut CargoClass) } as *const ObjectClass);
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        ObjectTypeClass::Max_Pips(
                            &raw const (*(unsafe { ObjectClass::Class_Of(this as *const ObjectClass) })),
                        )
                    }))
                {
                    'for_body: {
                        let mut pip: PipEnum = PipEnum_PIP_EMPTY;
                        if !(object).is_null() {
                            pip = PipEnum_PIP_FULL;
                            if (((unsafe { AbstractClass::What_Am_I(&raw const (*(object as *const AbstractClass))) })
                                as i32)
                                == (RTTIType_RTTI_INFANTRY as i32))
                            {
                                if (unsafe {
                                    InfantryClass::operator_eq(
                                        &raw const (*(object as *mut InfantryClass)),
                                        InfantryType_INFANTRY_RAMBO,
                                    )
                                }) {
                                    pip = PipEnum_PIP_COMMANDO;
                                }
                                if (unsafe {
                                    InfantryClass::operator_eq(
                                        &raw const (*(object as *mut InfantryClass)),
                                        InfantryType_INFANTRY_E7,
                                    )
                                }) {
                                    pip = PipEnum_PIP_ENGINEER;
                                }
                                if ((*(*(object as *mut InfantryClass)).Class).get_IsCivilian() != 0) {
                                    pip = PipEnum_PIP_CIVILIAN;
                                }
                            }
                            object = ((*object).Next).cast_const();
                        }
                        (unsafe {
                            let _object: *mut ObjectClass = (this as *mut ObjectClass);
                            let _shapefile: *const c_void =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut PipShapes_24));
                            CC_Draw_Pip_127(
                                _object,
                                _shapefile,
                                (pip as i32),
                                ((x) + ((index) * (3))),
                                y,
                                window,
                                (unsafe {
                                    operator_bitor_2(
                                        ShapeFlags_Type_SHAPE_CENTER,
                                        ShapeFlags_Type_SHAPE_WIN_REL,
                                    )
                                }),
                                std::ptr::null(),
                                std::ptr::null(),
                            )
                        });
                    }
                    index.postfix_inc();
                }
            }
        } else {
            let mut pips: i32 = (unsafe { TechnoClass::Pip_Count((this).cast_const() as *const TechnoClass) });
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        ObjectTypeClass::Max_Pips(
                            &raw const (*(unsafe { ObjectClass::Class_Of(this as *const ObjectClass) })),
                        )
                    }))
                {
                    'for_body: {
                        (unsafe {
                            let _object: *mut ObjectClass = (this as *mut ObjectClass);
                            let _shapefile: *const c_void =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut PipShapes_24));
                            let _shapenum: i32 = (if ((index) < (pips)) {
                                PipEnum_PIP_FULL
                            } else {
                                PipEnum_PIP_EMPTY
                            } as i32);
                            let _x: i32 = ((x) + ((index) * (3)));
                            CC_Draw_Pip_127(
                                _object,
                                _shapefile,
                                _shapenum,
                                _x,
                                y,
                                window,
                                (unsafe {
                                    operator_bitor_2(
                                        ShapeFlags_Type_SHAPE_CENTER,
                                        ShapeFlags_Type_SHAPE_WIN_REL,
                                    )
                                }),
                                std::ptr::null(),
                                std::ptr::null(),
                            )
                        });
                    }
                    index.postfix_inc();
                }
            }
        }
        if ((*this).get_IsLeader() != 0) && ((window as i32) != (WindowNumberType_WINDOW_VIRTUAL as i32))
        {
            (unsafe {
                let _object: *mut ObjectClass = (this as *mut ObjectClass);
                let _shapefile: *const c_void =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut PipShapes_24));
                CC_Draw_Pip_127(
                    _object,
                    _shapefile,
                    (PipEnum_PIP_PRIMARY as i32),
                    ((x) - (2)),
                    ((y) - (3)),
                    window,
                    ShapeFlags_Type_SHAPE_WIN_REL,
                    std::ptr::null(),
                    std::ptr::null(),
                )
            });
        }
    }
pub unsafe fn Find_Docking_Bay(
        this: *const Self,
        mut b: StructType,
        mut friendly: bool,
    ) -> *mut BuildingClass {
        let mut best: *mut BuildingClass = std::ptr::null_mut();
        if ((((*(*this).House).BScan as i64) & ((1_i64) << (b as i32))) != 0) {
            let mut bestval: i32 = -1_i32;
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        DynamicVectorClass_BuildingClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_42,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut building: *mut BuildingClass = (*(unsafe {
                            DynamicVectorClass_BuildingClass_ptr_::Ptr_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_42,
                                )),
                                index,
                            )
                        }));
                        if ((((!(building).is_null())
                            && (if friendly {
                                (unsafe {
                                    HouseClass::Is_Ally_4(
                                        &raw const (*((*building).House).cast_const()),
                                        (this as *const ObjectClass),
                                    )
                                })
                            } else {
                                (((*building).House) == ((*this).House))
                            }))
                            && (!((*building).get_IsInLimbo() != 0)))
                            && (unsafe { BuildingClass::operator_eq(&raw const (*building), b) }))
                            && (((unsafe {
                                RadioClass::Transmit_Message_4(&raw mut (*(this as *mut RadioClass)), RadioMessageType_RADIO_CAN_LOAD,
                                    (building as *mut RadioClass),
                                )
                            }) as i32)
                                == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            if (((bestval) == (-1_i32))
                                || ((unsafe { ObjectClass::Distance_31(this as *mut ObjectClass, (building as *const AbstractClass)) })
                                    < (bestval)))
                                || ((*building).get_IsLeader() != 0)
                            {
                                best = building;
                                bestval = (unsafe { ObjectClass::Distance_31(this as *mut ObjectClass, (building as *const AbstractClass)) });
                                if ((*building).get_IsLeader() != 0) {
                                    break 'loop_;
                                }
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
        return (unsafe { Coord_Cell_97((unsafe { ObjectClass::Docking_Coord(this as *mut ObjectClass) })) });
    }
pub unsafe fn Refund_Amount(this: *const Self) -> i32 {
        let mut cost: i32 = ((((unsafe {
            TechnoTypeClass::Raw_Cost(
                &raw const (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })),
            )
        }) as f32)
            * ((*(*this).House).CostBias)) as i32);
        cost = ((cost as u32).wrapping_add(
            (unsafe {
                Fixed_To_Cardinal_108(
                    (UnitTypeClass_UnitTypeClassRepairEnums_FULL_LOAD_CREDITS as u32),
                    ((unsafe { TechnoClass::Tiberium_Load(this as *mut TechnoClass) }) as u32),
                )
            })
            .wrapping_div(2_u32),
        )) as i32;
        if ((*(*this).House).get_IsHuman() != 0) {
            cost /= 2;
        }
        return (cost);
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
                ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22))).Class).House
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
            shift = ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22))).Class)
                .House as i32);
        }
        (*this).IsDiscoveredByPlayerMask |= (((1) << (shift)) as u32);
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_21)) as i32)
            == (GameEnum_GAME_NORMAL as i32))
            && ((player) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22)))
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
            return if (((*this).House)
                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22)))
            {
                true
            } else {
                false
            };
        }
        return if (((*this).House) == (player)) {
            true
        } else {
            false
        };
    }
pub unsafe fn Is_Cloaked_53(this: *const Self, mut house: HousesType) -> bool {
        return (!(unsafe {
            HouseClass::Is_Ally_2(&raw const (*((*this).House).cast_const()), house)
        })) && (((*this).Cloak as i32) == (CloakType_CLOAKED as i32));
    }
pub unsafe fn Is_Cloaked_54(this: *const Self, mut house: *const HouseClass) -> bool {
        return (!(unsafe {
            HouseClass::Is_Ally_3(&raw const (*((*this).House).cast_const()), house)
        })) && (((*this).Cloak as i32) == (CloakType_CLOAKED as i32));
    }
pub unsafe fn Is_Cloaked_55(this: *const Self, mut object: *const ObjectClass) -> bool {
        return (!(unsafe {
            HouseClass::Is_Ally_4(&raw const (*((*this).House).cast_const()), (object as *const ObjectClass))
        })) && (((*this).Cloak as i32) == (CloakType_CLOAKED as i32));
    }
pub unsafe fn Anti_Air(this: *const Self) -> i32 {
        if (unsafe { TechnoClass::Is_Weapon_Equipped(this as *mut TechnoClass) }) {
            let mut weapon_type: WeaponType =
                (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).Primary;
            let mut weapon: *const WeaponTypeClass =
                (&(*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_25))
                    [(weapon_type) as usize] as *const WeaponTypeClass);
            let mut bullet: *const BulletTypeClass = (unsafe {
                BulletTypeClass::As_Reference(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_25))
                        [(weapon_type) as usize]
                        .Fires,
                )
            });
            let mut warhead: *const WarheadTypeClass =
                (&(*std::cell::LazyCell::force_mut(&mut *&raw mut Warheads_26))
                    [((*bullet).Warhead) as usize] as *const WarheadTypeClass);
            if ((weapon_type as i32) != (WeaponType_WEAPON_NONE as i32))
                && ((*(unsafe {
                    BulletTypeClass::As_Reference(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_25))
                            [(weapon_type) as usize]
                            .Fires,
                    )
                })).get_IsAntiAircraft()
                    != 0)
            {
                let mut value: i32 = ((((((*weapon).Attack as u32)
                    .wrapping_mul((*warhead).Modifier[(ArmorType_ARMOR_ALUMINUM) as usize]))
                .wrapping_mul(((*weapon).Range as u32)))
                .wrapping_div(((*weapon).ROF as u32)))
                    as i32);
                return ((value) / (50));
            }
        }
        return (0);
    }
pub unsafe fn Anti_Armor(this: *const Self) -> i32 {
        if (unsafe { TechnoClass::Is_Weapon_Equipped(this as *mut TechnoClass) }) {
            let mut weapon_type: WeaponType =
                (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).Primary;
            if ((weapon_type as i32) != (WeaponType_WEAPON_NONE as i32))
                && ((*(unsafe {
                    BulletTypeClass::As_Reference(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_25))
                            [(weapon_type) as usize]
                            .Fires,
                    )
                })).get_IsAntiAircraft()
                    != 0)
            {
                return 0;
            }
            let mut weapon: *const WeaponTypeClass =
                (&(*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_25))
                    [(weapon_type) as usize] as *const WeaponTypeClass);
            let mut bullet: *const BulletTypeClass = (unsafe {
                BulletTypeClass::As_Reference(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_25))
                        [(weapon_type) as usize]
                        .Fires,
                )
            });
            let mut warhead: *const WarheadTypeClass =
                (&(*std::cell::LazyCell::force_mut(&mut *&raw mut Warheads_26))
                    [((*bullet).Warhead) as usize] as *const WarheadTypeClass);
            let mut mrange: i32 = (if (((*weapon).Range) < (1024)) {
                ((*weapon).Range)
            } else {
                (1024)
            });
            let mut value: i32 = (((((((*weapon).Attack as u32)
                .wrapping_mul((*warhead).Modifier[(ArmorType_ARMOR_STEEL) as usize]))
            .wrapping_mul((mrange as u32)))
            .wrapping_mul(((*warhead).SpreadFactor as u32)))
            .wrapping_div(((*weapon).ROF as u32))) as i32);
            if ((*bullet).get_IsInaccurate() != 0) {
                value /= 2;
            }
            return ((value) / (50));
        }
        return (0);
    }
pub unsafe fn Anti_Infantry(this: *const Self) -> i32 {
        if (unsafe { TechnoClass::Is_Weapon_Equipped(this as *mut TechnoClass) }) {
            let mut weapon_type: WeaponType =
                (*(unsafe { TechnoClass::Techno_Type_Class(this as *mut TechnoClass) })).Primary;
            if ((weapon_type as i32) != (WeaponType_WEAPON_NONE as i32))
                && ((*(unsafe {
                    BulletTypeClass::As_Reference(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_25))
                            [(weapon_type) as usize]
                            .Fires,
                    )
                })).get_IsAntiAircraft()
                    != 0)
            {
                return 0;
            }
            let mut weapon: *const WeaponTypeClass =
                (&(*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_25))
                    [(weapon_type) as usize] as *const WeaponTypeClass);
            let mut bullet: *const BulletTypeClass = (unsafe {
                BulletTypeClass::As_Reference(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_25))
                        [(weapon_type) as usize]
                        .Fires,
                )
            });
            let mut warhead: *const WarheadTypeClass =
                (&(*std::cell::LazyCell::force_mut(&mut *&raw mut Warheads_26))
                    [((*bullet).Warhead) as usize] as *const WarheadTypeClass);
            let mut mrange: i32 = (if (((*weapon).Range) < (1024)) {
                ((*weapon).Range)
            } else {
                (1024)
            });
            let mut value: i32 = (((((((*weapon).Attack as u32)
                .wrapping_mul((*warhead).Modifier[(ArmorType_ARMOR_NONE) as usize]))
            .wrapping_mul((mrange as u32)))
            .wrapping_mul(((*warhead).SpreadFactor as u32)))
            .wrapping_div(((*weapon).ROF as u32))) as i32);
            if ((*bullet).get_IsInaccurate() != 0) {
                value /= 2;
            }
            return ((value) / (50));
        }
        return (0);
    }
pub unsafe fn Owner(&self) -> HousesType {
        return ((*(*self.House).Class).House);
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
    pub ClassOf: *const ObjectTypeClass,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_19,
    pub Bits_IsToRedraw: u32,
    pub Kills: u16,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Bits: u32,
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
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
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
    pub ClassOf: *const ObjectTypeClass,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_19,
    pub Bits_IsToRedraw: u32,
    pub Kills: u16,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Bits: u32,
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
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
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
    pub ClassOf: *const ObjectTypeClass,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_19,
    pub Bits_IsToRedraw: u32,
    pub Kills: u16,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Bits: u32,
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
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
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
    pub ClassOf: *const ObjectTypeClass,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_19,
    pub Bits_IsToRedraw: u32,
    pub Kills: u16,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Bits: u32,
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
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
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
    pub ClassOf: *const ObjectTypeClass,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_19,
    pub Bits_IsToRedraw: u32,
    pub Kills: u16,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Bits: u32,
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
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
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
    pub ClassOf: *const ObjectTypeClass,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_19,
    pub Bits_IsToRedraw: u32,
    pub Kills: u16,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Bits: u32,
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
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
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
    pub ClassOf: *const ObjectTypeClass,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_19,
    pub Bits_IsToRedraw: u32,
    pub Kills: u16,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Bits: u32,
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
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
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
    pub ClassOf: *const ObjectTypeClass,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: c_char,
    pub Timer: TCountDownTimerClass,
    pub LastMessage: RadioMessageType,
    pub Radio: *mut RadioClass,
    pub Bits_FlashCount: u32,
    pub FlashCountPerPlayer: [u32; 10],
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_19,
    pub Bits_IsToRedraw: u32,
    pub Kills: u16,
    pub LastMessage_TechnoClass: RadioMessageType,
    pub Radio_TechnoClass: *mut RadioClass,
    pub Bits: u32,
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
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTickedOff(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsCloakable(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCloakable(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsLocked(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLocked(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsInRecoilState(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInRecoilState(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsTethered(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTethered(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsOwnedByPlayer(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsOwnedByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsDiscoveredByPlayer(&self) -> u32 {
        (((self.Bits >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByPlayer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsDiscoveredByComputer(&self) -> u32 {
        (((self.Bits >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDiscoveredByComputer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsALemon(&self) -> u32 {
        (((self.Bits >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALemon(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsSecondShot(&self) -> u32 {
        (((self.Bits >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSecondShot(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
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
    pub ClassOf: *const ObjectTypeClass,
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
    pub ClassOf: *const ObjectTypeClass,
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

impl ObjectTypeClass {
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return (*this).ImageData;
    }
    pub unsafe fn Get_Radar_Data(this: *const Self) -> *const c_void {
        return (*this).RadarIcon;
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WeaponTypeClass {
    pub Fires: BulletType,
    pub Attack: u8,
    pub ROF: u8,
    pub Range: i32,
    pub Sound: VocType,
    pub Anim: AnimType,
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
pub struct WarheadTypeClass {
    pub SpreadFactor: i32,
    pub IsWallDestroyer: bool,
    pub IsWoodDestroyer: bool,
    pub IsTiberiumDestroyer: bool,
    pub Modifier: [u32; 5],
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
pub unsafe fn construct(
        this: *mut Self,
        mut name: i32,
        mut ininame: *const c_char,
        mut level: u8,
        mut pre: i32,
        mut is_leader: bool,
        mut is_scanner: bool,
        mut is_nominal: bool,
        mut is_transporter: bool,
        mut is_flammable: bool,
        mut is_crushable: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut is_theater: bool,
        mut is_twoshooter: bool,
        mut is_turret_equipped: bool,
        mut is_repairable: bool,
        mut is_buildable: bool,
        mut is_crew: bool,
        mut ammo: i32,
        mut strength: u16,
        mut maxspeed: MPHType,
        mut sightrange: i32,
        mut cost: i32,
        mut scenario: i32,
        mut risk: i32,
        mut reward: i32,
        mut ownable: i32,
        mut primary: WeaponType,
        mut secondary: WeaponType,
        mut armor: ArmorType,
    ) {
        (&raw mut (*this).Name).write(name);
        (*this).set_IsSentient(1_u32);
        (*this).set_IsFlammable(is_flammable as u32);
        (*this).set_IsCrushable(is_crushable as u32);
        (*this).set_IsStealthy(is_stealthy as u32);
        (*this).set_IsSelectable(is_selectable as u32);
        (*this).set_IsLegalTarget(is_legal_target as u32);
        (*this).set_IsInsignificant(is_insignificant as u32);
        (*this).set_IsImmune(is_immune as u32);
        (&raw mut (*this).Armor).write(armor);
        (&raw mut (*this).MaxStrength).write(strength);
        if !ininame.is_null() { let mut __i = 0usize; while __i < 8 && *ininame.add(__i) != 0 { (*this).IniName[__i] = *ininame.add(__i); __i += 1; } (*this).IniName[__i] = 0; }
        (*this).set_IsLeader(0_u32);
        (*this).set_IsScanner(0_u32);
        (*this).set_IsNominal(0_u32);
        (*this).set_IsTheater(0_u32);
        (*this).set_IsTurretEquipped(0_u32);
        (*this).set_IsTwoShooter(0_u32);
        (*this).set_IsRepairable(0_u32);
        (*this).set_IsBuildable(0_u32);
        (*this).set_IsCrew(0_u32);
        (*this).set_IsTransporter(0_u32);
        (&raw mut (*this).SightRange).write(0_i32);
        (&raw mut (*this).Cost).write(0_i32);
        (&raw mut (*this).Scenario).write(0_u8);
        (&raw mut (*this).Level).write(0_u8);
        (&raw mut (*this).Pre).write(0_i32);
        (&raw mut (*this).Risk).write(0_i32);
        (&raw mut (*this).Reward).write(0_i32);
        (&raw mut (*this).MaxSpeed).write(0_u8);
        (&raw mut (*this).MaxAmmo).write(0_i32);
        (&raw mut (*this).Ownable).write(0_u16);
        (&raw mut (*this).CameoData).write(std::ptr::null());
        (&raw mut (*this).Primary).write((0 as c_char));
        (&raw mut (*this).Secondary).write((0 as c_char));
        (*this).Level = level;
        (*this).Pre = pre;
        (*this).MaxAmmo = ammo;
        (*this).MaxSpeed = maxspeed;
        (*this).CameoData = std::ptr::null();
        {
            {
                (*this).Primary = primary;
                (*this).Secondary = secondary
            };
            (*this).Cost = cost
        };
        (*this).set_IsLeader( (is_leader as u32));
        (*this).set_IsScanner( (is_scanner as u32));
        (*this).set_IsTransporter( (is_transporter as u32));
        (*this).set_IsTwoShooter( (is_twoshooter as u32));
        (*this).set_IsBuildable( (is_buildable as u32));
        (*this).set_IsCrew( (is_crew as u32));
        (*this).set_IsTheater( (is_theater as u32));
        (*this).set_IsRepairable( (is_repairable as u32));
        (*this).set_IsTurretEquipped( (is_turret_equipped as u32));
        (*this).set_IsNominal( (is_nominal as u32));
        (*this).Ownable = (ownable as u16);
        (*this).Reward = reward;
        (*this).Scenario = (scenario as u8);
        (*this).SightRange = sightrange;
        risk = risk;
        (*this).Risk = 0;
        if ((primary as i32) != (WeaponType_WEAPON_NONE as i32)) {
            (*this).Risk = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_25))
                [(primary) as usize]
                .Attack as i32)
                * (((*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_25))
                    [(primary) as usize]
                    .Range)
                    >> (4)))
                / ((*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_25))[(primary) as usize]
                    .ROF as i32));
        }
    }
pub unsafe fn Raw_Cost(this: *const Self) -> i32 {
        return ((*this).Cost);
    }
pub unsafe fn Get_Ownable(this: *const Self) -> u16 {
        return ((*this).Ownable);
    }
pub unsafe fn Time_To_Build(this: *const Self, mut house: HousesType) -> i32 {
        let mut time: i32 = (unsafe { TechnoTypeClass::Raw_Cost(this as *mut TechnoTypeClass) });
        let mut hptr: *mut HouseClass = (unsafe { HouseClass::As_Pointer(house) });
        if (!(!(hptr).is_null())) || (!((*hptr).get_IsActive() != 0)) {
            return time;
        }
        if (((((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22))).Difficulty
            as i32)
            != (DiffType_DIFF_HARD as i32))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_21)) as i32)
                == (GameEnum_GAME_NORMAL as i32)))
            && (((unsafe { AbstractTypeClass::What_Am_I(this as *mut AbstractTypeClass) }) as i32)
                == (RTTIType_RTTI_BUILDINGTYPE as i32)))
            && (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22))).Class).House
                as i32)
                != ((*(*hptr).Class).House as i32))
        {
            time = (((time)
                + (if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22))).Difficulty
                    as i32)
                    == (DiffType_DIFF_EASY as i32))
                {
                    4000
                } else {
                    2000
                }))
                / (2));
        }
        if (((unsafe { AbstractTypeClass::What_Am_I(this as *mut AbstractTypeClass) }) as i32)
            == (RTTIType_RTTI_UNITTYPE as i32))
            && (!((((*this).Ownable as i32) & ((1) << (HousesType_HOUSE_GOOD as i32))) != 0))
        {
            time -= ((time) / (4));
        }
        if (!((*hptr).get_IsHuman() != 0))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_37)).Diff
                [((*hptr).Difficulty) as usize].get_IsBuildSlowdown()
                != 0)
        {
            time = ((((((time) * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_37)).MaxIQ))
                as f32)
                * (2_f32))
                / ((((*hptr).IQ)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_37)).MaxIQ))
                    as f32)) as i32);
        }
        let mut power: i32 =
            (unsafe { HouseClass::Power_Fraction(&raw const (*(hptr).cast_const())) });
        let mut inv_scale: i32 = 256;
        if ((power) == (0)) {
            inv_scale = 64;
        } else if ((power) < (128)) {
            inv_scale = 103;
        } else if ((power) < (256)) {
            inv_scale = 171;
        }
        time = (((time) * (256)) / (inv_scale));
        return (time);
    }
pub unsafe fn Cost_Of(this: *const Self) -> i32 {
        return ((*this).Cost);
    }
pub unsafe fn Get_Cameo_Data(this: *const Self) -> *const c_void {
        return ((*this).CameoData);
    }
pub unsafe fn Repair_Cost(this: *const Self) -> i32 {
        return (0);
    }
pub unsafe fn Repair_Step(this: *const Self) -> i32 {
        return (0);
    }
pub unsafe fn Max_Passengers(this: *const Self) -> i32 {
        if ((*this).get_IsTransporter() != 0) {
            return (5);
        }
        return (0);
    }
pub unsafe fn Legal_Placement(this: *const Self, mut pos: i16) -> i32 {
        if ((pos as i32) == (-1_i32)) {
            return (0);
        }
        let mut offset: *const i16 = (unsafe { TechnoTypeClass::Occupy_List(this as *mut TechnoTypeClass, true) });
        let mut build: bool = (((unsafe { AbstractTypeClass::What_Am_I(this as *mut AbstractTypeClass) }) as i32)
            == (RTTIType_RTTI_BUILDINGTYPE as i32));
        if build {
            return (unsafe {
                BuildingTypeClass::Legal_Placement(
                    &raw const (*(this as *mut BuildingTypeClass).cast_const()),
                    pos,
                )
            });
        }
        'loop_: while (!((offset).is_null())) && (((*offset) as i32) != (32767)) {
            let mut cell: i16 = (((pos as i32) + ((*offset.postfix_inc()) as i32)) as i16);
            if !(unsafe {
                MapClass::In_Radar_9(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                    cell,
                )
            }) {
                return ((false) as i32);
            }
            if !(unsafe {
                CellClass::Is_Clear_To_Move(
                    &raw const (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                            cell,
                        )
                    })),
                    false,
                    false,
                )
            }) {
                return (0);
            }
        }
        return (1);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
    pub fn get_IsWooden(&self) -> u32 {
        (((self.Bits_IsBibbed >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsWooden(&mut self, value: u32) {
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

impl Default for BuildingTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
pub type UnitTypeClass_UnitTypeClassRepairEnums = u32;
pub const UnitTypeClass_UnitTypeClassRepairEnums_TIBERIUM_STEP:
    UnitTypeClass_UnitTypeClassRepairEnums = 25;
pub const UnitTypeClass_UnitTypeClassRepairEnums_STEP_COUNT:
    UnitTypeClass_UnitTypeClassRepairEnums = 28;
pub const UnitTypeClass_UnitTypeClassRepairEnums_FULL_LOAD_CREDITS:
    UnitTypeClass_UnitTypeClassRepairEnums = 700;
pub const UnitTypeClass_UnitTypeClassRepairEnums_REPAIR_PERCENT:
    UnitTypeClass_UnitTypeClassRepairEnums = 102;
pub const UnitTypeClass_UnitTypeClassRepairEnums_REPAIR_STEP:
    UnitTypeClass_UnitTypeClassRepairEnums = 4;
#[repr(C)]
#[derive(Copy, Clone)]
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

impl Default for UnitTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitTypeClass = std::mem::zeroed();

                __v
            }
        }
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
        unsafe {
            {
                let mut __v: InfantryTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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

impl Default for AircraftTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftTypeClass = std::mem::zeroed();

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
#[derive(Copy, Clone)]
pub struct BulletTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
    pub RTTI: RTTIType,
    pub Bits_IsCrushable: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
    pub Bits_IsHigh: u32,
    pub Type: BulletType,
    pub MaxSpeed: MPHType,
    pub Warhead: WarheadType,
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
    pub fn get_IsHigh(&self) -> u32 {
        (((self.Bits_IsHigh >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHigh(&mut self, value: u32) {
        self.Bits_IsHigh = (self.Bits_IsHigh & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsArcing(&self) -> u32 {
        (((self.Bits_IsHigh >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsArcing(&mut self, value: u32) {
        self.Bits_IsHigh = (self.Bits_IsHigh & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsHoming(&self) -> u32 {
        (((self.Bits_IsHigh >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHoming(&mut self, value: u32) {
        self.Bits_IsHigh = (self.Bits_IsHigh & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsDropping(&self) -> u32 {
        (((self.Bits_IsHigh >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDropping(&mut self, value: u32) {
        self.Bits_IsHigh = (self.Bits_IsHigh & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsInvisible(&self) -> u32 {
        (((self.Bits_IsHigh >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInvisible(&mut self, value: u32) {
        self.Bits_IsHigh = (self.Bits_IsHigh & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsProximityArmed(&self) -> u32 {
        (((self.Bits_IsHigh >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsProximityArmed(&mut self, value: u32) {
        self.Bits_IsHigh = (self.Bits_IsHigh & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsFlameEquipped(&self) -> u32 {
        (((self.Bits_IsHigh >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlameEquipped(&mut self, value: u32) {
        self.Bits_IsHigh = (self.Bits_IsHigh & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsFueled(&self) -> u32 {
        (((self.Bits_IsHigh >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFueled(&mut self, value: u32) {
        self.Bits_IsHigh = (self.Bits_IsHigh & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsFaceless(&self) -> u32 {
        (((self.Bits_IsHigh >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFaceless(&mut self, value: u32) {
        self.Bits_IsHigh = (self.Bits_IsHigh & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_IsInaccurate(&self) -> u32 {
        (((self.Bits_IsHigh >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInaccurate(&mut self, value: u32) {
        self.Bits_IsHigh = (self.Bits_IsHigh & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

    #[inline]
    pub fn get_IsTranslucent(&self) -> u32 {
        (((self.Bits_IsHigh >> 10) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTranslucent(&mut self, value: u32) {
        self.Bits_IsHigh = (self.Bits_IsHigh & !((0x1u32) << 10)) | ((((value & 0x1u32) as u32)) << 10);
    }

    #[inline]
    pub fn get_IsAntiAircraft(&self) -> u32 {
        (((self.Bits_IsHigh >> 11) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAntiAircraft(&mut self, value: u32) {
        self.Bits_IsHigh = (self.Bits_IsHigh & !((0x1u32) << 11)) | ((((value & 0x1u32) as u32)) << 11);
    }

}

impl Default for BulletTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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

    #[inline]
    pub fn get_IsWooden(&self) -> u32 {
        (((self.Bits_IsWall >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsWooden(&mut self, value: u32) {
        self.Bits_IsWall = (self.Bits_IsWall & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl Default for OverlayTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayTypeClass = std::mem::zeroed();

                __v
            }
        }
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
    pub unsafe fn operator_index_13(this: *mut Self, mut index: i32) -> *mut *mut ObjectClass {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl Default for DynamicVectorClass_ObjectClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_ObjectClass_ptr_ =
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
pub struct anon_28 {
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
pub union anon_27 {
    pub Occupy: anon_28,
    pub Composite: u8,
}
impl Default for anon_27 {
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
    pub Flag: anon_27,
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
#[derive(Copy, Clone, Default)]
pub struct SmudgeTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
    pub RTTI: RTTIType,
    pub Bits_IsCrushable: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
    pub Type: SmudgeType,
}
impl SmudgeTypeClass {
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
    pub ClassOf: *const ObjectTypeClass,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub Class: *const SmudgeTypeClass,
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
    pub unsafe fn to_SmudgeType(this: *const Self) -> SmudgeType {
        return (*(*this).Class).Type;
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
pub struct GraphicViewPortClass {
    pub Buffer: *mut c_void,
    pub XPos: i32,
    pub YPos: i32,
    pub Width: i32,
    pub Height: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut buffer: *mut c_void,
        mut x: i32,
        mut y: i32,
        mut width: i32,
        mut height: i32,
    ) {
        (&raw mut (*this).Buffer).write(buffer);
        (&raw mut (*this).XPos).write(x);
        (&raw mut (*this).YPos).write(y);
        (&raw mut (*this).Width).write(width);
        (&raw mut (*this).Height).write(height);
    }
    pub unsafe fn Get_Graphic_Buffer(this: *const Self) -> *mut c_void {
        return (*this).Buffer;
    }
    pub unsafe fn Get_XPos(this: *const Self) -> i32 {
        return (*this).XPos;
    }
    pub unsafe fn Get_YPos(this: *const Self) -> i32 {
        return (*this).YPos;
    }
}
impl Default for GraphicViewPortClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicViewPortClass = std::mem::zeroed();

                __v
            }
        }
    }
}
pub unsafe fn operator_bitor_30(mut a: ThreatType, mut b: ThreatType) -> ThreatType {
    return ((((a as u16) as i32) | ((b as u16) as i32)) as ThreatType);
}
pub unsafe fn operator_bitand_31(mut a: ThreatType, mut b: ThreatType) -> ThreatType {
    return ((((a as u16) as i32) & ((b as u16) as i32)) as ThreatType);
}
pub unsafe fn operator_bitnot_32(mut a: ThreatType) -> ThreatType {
    return ((!((a as u16) as i32)) as ThreatType);
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MapClass_LayerClass {
    pub Vectors: [DynamicVectorClass_ObjectClass_ptr_; 8],
}
impl MapClass_LayerClass {
    pub unsafe fn operator_index(
        this: *mut Self,
        mut index: i32,
    ) -> *mut DynamicVectorClass_ObjectClass_ptr_ {
        return &mut (*this).Vectors[(index) as usize];
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return 0;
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
    pub FadingShade: *mut u8,
    pub TacPixelX: i32,
    pub TacPixelY: i32,
    pub IsPlayerNames: bool,
    pub PlayerNames: *mut c_void,
    pub UnitShadow: *mut c_void,
    pub Layer: MapClass_LayerClass,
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
pub type SpecialClass_eHealthBarDisplayMode = u32;
pub const SpecialClass_eHealthBarDisplayMode_HB_DAMAGED: SpecialClass_eHealthBarDisplayMode = 0;
pub const SpecialClass_eHealthBarDisplayMode_HB_ALWAYS: SpecialClass_eHealthBarDisplayMode = 1;
pub const SpecialClass_eHealthBarDisplayMode_HB_SELECTED: SpecialClass_eHealthBarDisplayMode = 2;
pub type SpecialClass_eResourceBarDisplayMode = u32;
pub const SpecialClass_eResourceBarDisplayMode_RB_SELECTED: SpecialClass_eResourceBarDisplayMode =
    0;
pub const SpecialClass_eResourceBarDisplayMode_RB_ALWAYS: SpecialClass_eResourceBarDisplayMode = 1;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialClass {
    /// Packed bitfields: IsJurassic bits 0..1, IsCaptureTheFlag bits 1..2, IsVisceroids bits 2..3, IsEarlyWin bits 3..4.
    pub Bits_IsJurassic: u32,
    pub HealthBarDisplayMode: SpecialClass_eHealthBarDisplayMode,
    pub ResourceBarDisplayMode: SpecialClass_eResourceBarDisplayMode,
    /// Packed bitfields: IsDefenderAdvantage bits 0..1, IsTreeTarget bits 1..2.
    pub Bits_IsDefenderAdvantage: u32,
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
    pub fn get_IsDefenderAdvantage(&self) -> u32 {
        (((self.Bits_IsDefenderAdvantage >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDefenderAdvantage(&mut self, value: u32) {
        self.Bits_IsDefenderAdvantage = (self.Bits_IsDefenderAdvantage & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsTreeTarget(&self) -> u32 {
        (((self.Bits_IsDefenderAdvantage >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsTreeTarget(&mut self, value: u32) {
        self.Bits_IsDefenderAdvantage = (self.Bits_IsDefenderAdvantage & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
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
pub unsafe fn Coord_X_90(mut coord: u32) -> i32 {
    return ((((coord) >> (16)) & (65535_u32)) as i32);
}
pub unsafe fn Coord_Y_91(mut coord: u32) -> i32 {
    return ((((coord) >> (0)) & (65535_u32)) as i32);
}
pub unsafe fn Cell_X_92(mut cell: i16) -> i32 {
    return (((cell as u16) as i32) & (63));
}
pub unsafe fn Cell_Y_93(mut cell: i16) -> i32 {
    return ((((cell as u16) as i32) >> (6)) & (63));
}
pub unsafe fn XY_Cell_94(mut x: i32, mut y: i32) -> i16 {
    return (((((y) & (63)) << (6)) | ((x) & (63))) as i16);
}
pub unsafe fn XY_Coord_95(mut x: i32, mut y: i32) -> u32 {
    return (((((x) & (65535)) as u32) << (16)) | (((y) & (65535)) as u32));
}
pub unsafe fn Cell_Coord_96(mut cell: i16) -> u32 {
    return (unsafe {
        let _x: i32 = (unsafe { Cell_X_92(cell) });
        let _y: i32 = (unsafe { Cell_Y_93(cell) });
        XY_Coord_95(_x, _y)
    });
}
pub unsafe fn Coord_Cell_97(mut coord: u32) -> i16 {
    let mut value: u32 = coord;
    return (((((value) >> (8)) & (255_u32)) | (((value) >> (26)) & (63_u32))) as i16);
}
pub unsafe fn Coord_Move_98(mut coord: u32, mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        let _x: i32 = ((unsafe { Coord_X_90(coord) }) + (x));
        let _y: i32 = ((unsafe { Coord_Y_91(coord) }) + (y));
        XY_Coord_95(_x, _y)
    });
}
pub unsafe fn Cell_To_Lepton_99(mut cell: i16) -> i32 {
    return (cell as i32);
}
pub unsafe fn Random_Pick_100(mut low: SmudgeType, mut high: SmudgeType) -> SmudgeType {
    return (low);
}
pub unsafe fn Random_Pick_101(mut low: InfantryType, mut high: InfantryType) -> InfantryType {
    return (low);
}
pub unsafe fn Random_Pick_23(mut low: i32, mut high: i32) -> i32 {
    return (low);
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut type_: StructType) -> *const BuildingTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_84))
            [(type_ as i32) as usize]);
    }
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut type_: UnitType) -> *const UnitTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypes_85))
            [(type_ as i32) as usize]);
    }
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut type_: InfantryType) -> *const InfantryTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_86))
            [(type_ as i32) as usize]);
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut type_: AircraftType) -> *const AircraftTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypes_87))
            [(type_ as i32) as usize]);
    }
}
impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: HousesType) -> *const HouseTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_83))
            [(house as i32) as usize]);
    }
}

impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_89))
            [(type_ as i32) as usize]);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct KeyboardClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Keyboard {}
pub type SpecialDialogType = u32;
pub const SpecialDialogType_SDLG_NONE: SpecialDialogType = 0;
pub const SpecialDialogType_SDLG_OPTIONS: SpecialDialogType = 1;
pub const SpecialDialogType_SDLG_SURRENDER: SpecialDialogType = 2;
pub const SpecialDialogType_SDLG_SPECIAL: SpecialDialogType = 3;
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BodyShape_20_SyncCell<T>(T);
impl<T> std::ops::Deref for BodyShape_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BodyShape_20_SyncCell<T> {}
unsafe impl<T> Send for BodyShape_20_SyncCell<T> {}

unsafe fn __static_init_BodyShape_20() -> BodyShape_20_SyncCell<[i32; 32]> {
    BodyShape_20_SyncCell(unsafe {
    [
        0, 31, 30, 29, 28, 27, 26, 25, 24, 23, 22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 12, 11, 10,
        9, 8, 7, 6, 5, 4, 3, 2, 1,
    ]

    })
}

/// The static, initialised exactly once.
pub static BodyShape_20: std::sync::OnceLock<BodyShape_20_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BodyShape_20_get() -> &'static [i32; 32] {
    &BodyShape_20.get_or_init(|| unsafe { __static_init_BodyShape_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BodyShape_20_get_mut() -> &'static mut [i32; 32] {
    let cell = BodyShape_20.get_or_init(|| unsafe { __static_init_BodyShape_20() });
    &mut (*(cell as *const BodyShape_20_SyncCell<[i32; 32]> as *mut BodyShape_20_SyncCell<[i32; 32]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _max_best_objects_116_SyncCell<T>(T);
impl<T> std::ops::Deref for _max_best_objects_116_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _max_best_objects_116_SyncCell<T> {}
unsafe impl<T> Send for _max_best_objects_116_SyncCell<T> {}

unsafe fn __static_init__max_best_objects_116() -> _max_best_objects_116_SyncCell<i32> {
    _max_best_objects_116_SyncCell(unsafe {  128
    })
}

/// The static, initialised exactly once.
pub static _max_best_objects_116: std::sync::OnceLock<_max_best_objects_116_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _max_best_objects_116_get() -> &'static i32 {
    &_max_best_objects_116.get_or_init(|| unsafe { __static_init__max_best_objects_116() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _max_best_objects_116_get_mut() -> &'static mut i32 {
    let cell = _max_best_objects_116.get_or_init(|| unsafe { __static_init__max_best_objects_116() });
    &mut (*(cell as *const _max_best_objects_116_SyncCell<i32> as *mut _max_best_objects_116_SyncCell<i32>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *BodyShape_20_get();
}
