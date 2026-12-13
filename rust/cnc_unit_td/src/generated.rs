use std::ffi::{c_char, c_void};

// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
// ---------------------------------------------------------------------------

pub static mut Frame_22: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut BodyShape_25: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| [0; 32]);
pub static mut WakeShapes_34: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| [0; 32]);
pub static mut Map_41: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PlayerPtr_43: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut BuildLevel_44: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| 0);
pub static mut ScenarioInit_45: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Rule_46: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Units_52: std::cell::LazyCell<DynamicVectorClass_UnitClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut GameToPlay_55: std::cell::LazyCell<GameEnum> =
    std::cell::LazyCell::new(|| 0);
pub static mut Options_79: std::cell::LazyCell<GameOptionsClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Special_80: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut SpecialFlag_81: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut AllowVoice_82: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut StoppingCoordAbs_83: std::cell::LazyCell<[u32; 5]> =
    std::cell::LazyCell::new(|| [0x00800080, 0x00400040, 0x004000C0, 0x00C00040, 0x00C000C0]);
pub static mut Ground_84: std::cell::LazyCell<GroundTypeRecorder> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Warheads_85: std::cell::LazyCell<[WarheadTypeClass; 64]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTypes_98: std::cell::LazyCell<[HouseTypeClass; 10]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_99: std::cell::LazyCell<[BuildingTypeClass; 65]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_100: std::cell::LazyCell<[UnitTypeClass; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_101: std::cell::LazyCell<[InfantryTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_102: std::cell::LazyCell<[AircraftTypeClass; 5]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_104: std::cell::LazyCell<[OverlayTypeClass; 30]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut ShapeBufferSize_121: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 4096);
pub static mut Weapons_124: std::cell::LazyCell<[WeaponTypeClass; 64]> =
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
pub unsafe fn operator_add_2(mut a: DirType, mut b: FacingType) -> DirType {
    return (((a as i32) + (b as i32)) as DirType);
}
pub unsafe fn operator_add_3(mut a: DirType, mut b: DirType) -> DirType {
    return (((a as i32) + (b as i32)) as DirType);
}
pub unsafe fn operator_add_4(mut a: FacingType, mut b: DirType) -> DirType {
    return (((a as i32) + (b as i32)) as DirType);
}
pub unsafe fn operator_add_5(mut a: FacingType, mut b: i32) -> FacingType {
    return (((a as i32) + (b)) as FacingType);
}
pub unsafe fn operator_add_6(mut a: FacingType, mut b: FacingType) -> FacingType {
    return (((a as i32) + (b as i32)) as FacingType);
}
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
pub unsafe fn operator_post_dec_15(mut value: *mut FacingType, mut _a1: i32) -> *mut FacingType {
    (*value) = ((((*value) as i32) - (1)) as FacingType);
    return &mut (*value);
}
pub unsafe fn operator_post_dec_16(mut value: *mut UrgencyType, mut _a1: i32) -> *mut UrgencyType {
    (*value) = ((((*value) as i32) - (1)) as UrgencyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_17(mut value: *mut StrategyType, mut _a1: i32) -> *mut StrategyType {
    (*value) = ((((*value) as i32) + (1)) as StrategyType);
    return &mut (*value);
}
pub unsafe fn operator_post_inc_18(mut value: *mut DiffType, mut _a1: i32) -> *mut DiffType {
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
pub unsafe fn operator_bitor_19(mut a: ThreatType, mut b: ThreatType) -> ThreatType {
    return (((a as i32) | (b as i32)) as ThreatType);
}
pub unsafe fn operator_bitand_20(mut a: ThreatType, mut b: ThreatType) -> ThreatType {
    return (((a as i32) & (b as i32)) as ThreatType);
}
pub unsafe fn operator_bitnot_21(mut a: ThreatType) -> ThreatType {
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
pub struct FireDataStruct {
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
        (*this).Started = (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_22));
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
            - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_22)) - ((*this).Started)));
        if ((remain) < (0)) {
            remain = 0;
        }
        return (remain);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ANIMATION_STAGES_23_SyncCell<T>(T);
impl<T> std::ops::Deref for ANIMATION_STAGES_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ANIMATION_STAGES_23_SyncCell<T> {}
unsafe impl<T> Send for ANIMATION_STAGES_23_SyncCell<T> {}

unsafe fn __static_init_ANIMATION_STAGES_23() -> ANIMATION_STAGES_23_SyncCell<i32> {
    ANIMATION_STAGES_23_SyncCell(unsafe {  102
    })
}

/// The static, initialised exactly once.
pub static ANIMATION_STAGES_23: std::sync::OnceLock<ANIMATION_STAGES_23_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ANIMATION_STAGES_23_get() -> &'static i32 {
    &ANIMATION_STAGES_23.get_or_init(|| unsafe { __static_init_ANIMATION_STAGES_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ANIMATION_STAGES_23_get_mut() -> &'static mut i32 {
    let cell = ANIMATION_STAGES_23.get_or_init(|| unsafe { __static_init_ANIMATION_STAGES_23() });
    &mut (*(cell as *const ANIMATION_STAGES_23_SyncCell<i32> as *mut ANIMATION_STAGES_23_SyncCell<i32>)).0
}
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
pub unsafe fn operator_add_24(mut a: DirType, mut b: FacingClass) -> DirType {
    return (((a as i32) + ((unsafe { FacingClass::Current(&raw const b) }) as i32)) as DirType);
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct StageClass {
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
}
impl StageClass {
    pub unsafe fn Graphic_Logic() {}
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
    pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return (false);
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

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BACKUP_INTO_REFINERY_26_SyncCell<T>(T);
impl<T> std::ops::Deref for BACKUP_INTO_REFINERY_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BACKUP_INTO_REFINERY_26_SyncCell<T> {}
unsafe impl<T> Send for BACKUP_INTO_REFINERY_26_SyncCell<T> {}

unsafe fn __static_init_BACKUP_INTO_REFINERY_26() -> BACKUP_INTO_REFINERY_26_SyncCell<i32> {
    BACKUP_INTO_REFINERY_26_SyncCell(unsafe {  64
    })
}

/// The static, initialised exactly once.
pub static BACKUP_INTO_REFINERY_26: std::sync::OnceLock<BACKUP_INTO_REFINERY_26_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BACKUP_INTO_REFINERY_26_get() -> &'static i32 {
    &BACKUP_INTO_REFINERY_26.get_or_init(|| unsafe { __static_init_BACKUP_INTO_REFINERY_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BACKUP_INTO_REFINERY_26_get_mut() -> &'static mut i32 {
    let cell = BACKUP_INTO_REFINERY_26.get_or_init(|| unsafe { __static_init_BACKUP_INTO_REFINERY_26() });
    &mut (*(cell as *const BACKUP_INTO_REFINERY_26_SyncCell<i32> as *mut BACKUP_INTO_REFINERY_26_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OUT_OF_REFINERY_27_SyncCell<T>(T);
impl<T> std::ops::Deref for OUT_OF_REFINERY_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OUT_OF_REFINERY_27_SyncCell<T> {}
unsafe impl<T> Send for OUT_OF_REFINERY_27_SyncCell<T> {}

unsafe fn __static_init_OUT_OF_REFINERY_27() -> OUT_OF_REFINERY_27_SyncCell<i32> {
    OUT_OF_REFINERY_27_SyncCell(unsafe {  65
    })
}

/// The static, initialised exactly once.
pub static OUT_OF_REFINERY_27: std::sync::OnceLock<OUT_OF_REFINERY_27_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OUT_OF_REFINERY_27_get() -> &'static i32 {
    &OUT_OF_REFINERY_27.get_or_init(|| unsafe { __static_init_OUT_OF_REFINERY_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OUT_OF_REFINERY_27_get_mut() -> &'static mut i32 {
    let cell = OUT_OF_REFINERY_27.get_or_init(|| unsafe { __static_init_OUT_OF_REFINERY_27() });
    &mut (*(cell as *const OUT_OF_REFINERY_27_SyncCell<i32> as *mut OUT_OF_REFINERY_27_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OUT_OF_WEAPON_FACTORY_28_SyncCell<T>(T);
impl<T> std::ops::Deref for OUT_OF_WEAPON_FACTORY_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OUT_OF_WEAPON_FACTORY_28_SyncCell<T> {}
unsafe impl<T> Send for OUT_OF_WEAPON_FACTORY_28_SyncCell<T> {}

unsafe fn __static_init_OUT_OF_WEAPON_FACTORY_28() -> OUT_OF_WEAPON_FACTORY_28_SyncCell<i32> {
    OUT_OF_WEAPON_FACTORY_28_SyncCell(unsafe {  66
    })
}

/// The static, initialised exactly once.
pub static OUT_OF_WEAPON_FACTORY_28: std::sync::OnceLock<OUT_OF_WEAPON_FACTORY_28_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OUT_OF_WEAPON_FACTORY_28_get() -> &'static i32 {
    &OUT_OF_WEAPON_FACTORY_28.get_or_init(|| unsafe { __static_init_OUT_OF_WEAPON_FACTORY_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OUT_OF_WEAPON_FACTORY_28_get_mut() -> &'static mut i32 {
    let cell = OUT_OF_WEAPON_FACTORY_28.get_or_init(|| unsafe { __static_init_OUT_OF_WEAPON_FACTORY_28() });
    &mut (*(cell as *const OUT_OF_WEAPON_FACTORY_28_SyncCell<i32> as *mut OUT_OF_WEAPON_FACTORY_28_SyncCell<i32>)).0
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

impl TurretClass {
    pub unsafe fn construct_1(this: *mut Self, mut classid: UnitType, mut house: HousesType) {
        TCountDownTimerClass::construct(&raw mut (*this).Reload, 0);

    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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

impl TarComClass {
    pub unsafe fn construct_1(this: *mut Self, mut classid: UnitType, mut house: HousesType) {}
}
impl Default for TarComClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TarComClass = std::mem::zeroed();

                __v
            }
        }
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
    pub Type: SmudgeType,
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
    pub Type: OverlayType,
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
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CargoClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MixFileClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TerrainTypeClass {
    /// Packed bitfields: IsFlammable bits 0..1.
    pub Bits_IsFlammable: u32,
}
impl TerrainTypeClass {
    #[inline]
    pub fn get_IsFlammable(&self) -> u32 {
        (((self.Bits_IsFlammable >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlammable(&mut self, value: u32) {
        self.Bits_IsFlammable = (self.Bits_IsFlammable & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl Default for TerrainTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TerrainTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TerrainClass {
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
    pub Class: *const TerrainTypeClass,
}
impl TerrainClass {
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

impl TerrainClass {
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

impl Default for TerrainClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TerrainClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WarheadTypeClass {
    /// Packed bitfields: IsWallDestroyer bits 0..1, IsWoodDestroyer bits 1..2.
    pub Bits_IsWallDestroyer: u32,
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

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ACTION_WINLOSE_29_SyncCell<T>(T);
impl<T> std::ops::Deref for ACTION_WINLOSE_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ACTION_WINLOSE_29_SyncCell<T> {}
unsafe impl<T> Send for ACTION_WINLOSE_29_SyncCell<T> {}

unsafe fn __static_init_ACTION_WINLOSE_29() -> ACTION_WINLOSE_29_SyncCell<i32> {
    ACTION_WINLOSE_29_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ACTION_WINLOSE_29: std::sync::OnceLock<ACTION_WINLOSE_29_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ACTION_WINLOSE_29_get() -> &'static i32 {
    &ACTION_WINLOSE_29.get_or_init(|| unsafe { __static_init_ACTION_WINLOSE_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ACTION_WINLOSE_29_get_mut() -> &'static mut i32 {
    let cell = ACTION_WINLOSE_29.get_or_init(|| unsafe { __static_init_ACTION_WINLOSE_29() });
    &mut (*(cell as *const ACTION_WINLOSE_29_SyncCell<i32> as *mut ACTION_WINLOSE_29_SyncCell<i32>)).0
}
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
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_99))
            [(type_ as i32) as usize]);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct STEP_COUNT_31_SyncCell<T>(T);
impl<T> std::ops::Deref for STEP_COUNT_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for STEP_COUNT_31_SyncCell<T> {}
unsafe impl<T> Send for STEP_COUNT_31_SyncCell<T> {}

unsafe fn __static_init_STEP_COUNT_31() -> STEP_COUNT_31_SyncCell<i32> {
    STEP_COUNT_31_SyncCell(unsafe {  28
    })
}

/// The static, initialised exactly once.
pub static STEP_COUNT_31: std::sync::OnceLock<STEP_COUNT_31_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn STEP_COUNT_31_get() -> &'static i32 {
    &STEP_COUNT_31.get_or_init(|| unsafe { __static_init_STEP_COUNT_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn STEP_COUNT_31_get_mut() -> &'static mut i32 {
    let cell = STEP_COUNT_31.get_or_init(|| unsafe { __static_init_STEP_COUNT_31() });
    &mut (*(cell as *const STEP_COUNT_31_SyncCell<i32> as *mut STEP_COUNT_31_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FULL_LOAD_CREDITS_32_SyncCell<T>(T);
impl<T> std::ops::Deref for FULL_LOAD_CREDITS_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FULL_LOAD_CREDITS_32_SyncCell<T> {}
unsafe impl<T> Send for FULL_LOAD_CREDITS_32_SyncCell<T> {}

unsafe fn __static_init_FULL_LOAD_CREDITS_32() -> FULL_LOAD_CREDITS_32_SyncCell<i32> {
    FULL_LOAD_CREDITS_32_SyncCell(unsafe {  700
    })
}

/// The static, initialised exactly once.
pub static FULL_LOAD_CREDITS_32: std::sync::OnceLock<FULL_LOAD_CREDITS_32_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FULL_LOAD_CREDITS_32_get() -> &'static i32 {
    &FULL_LOAD_CREDITS_32.get_or_init(|| unsafe { __static_init_FULL_LOAD_CREDITS_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FULL_LOAD_CREDITS_32_get_mut() -> &'static mut i32 {
    let cell = FULL_LOAD_CREDITS_32.get_or_init(|| unsafe { __static_init_FULL_LOAD_CREDITS_32() });
    &mut (*(cell as *const FULL_LOAD_CREDITS_32_SyncCell<i32> as *mut FULL_LOAD_CREDITS_32_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TIBERIUM_STEP_33_SyncCell<T>(T);
impl<T> std::ops::Deref for TIBERIUM_STEP_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TIBERIUM_STEP_33_SyncCell<T> {}
unsafe impl<T> Send for TIBERIUM_STEP_33_SyncCell<T> {}

unsafe fn __static_init_TIBERIUM_STEP_33() -> TIBERIUM_STEP_33_SyncCell<i32> {
    TIBERIUM_STEP_33_SyncCell(unsafe {  25
    })
}

/// The static, initialised exactly once.
pub static TIBERIUM_STEP_33: std::sync::OnceLock<TIBERIUM_STEP_33_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TIBERIUM_STEP_33_get() -> &'static i32 {
    &TIBERIUM_STEP_33.get_or_init(|| unsafe { __static_init_TIBERIUM_STEP_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TIBERIUM_STEP_33_get_mut() -> &'static mut i32 {
    let cell = TIBERIUM_STEP_33.get_or_init(|| unsafe { __static_init_TIBERIUM_STEP_33() });
    &mut (*(cell as *const TIBERIUM_STEP_33_SyncCell<i32> as *mut TIBERIUM_STEP_33_SyncCell<i32>)).0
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
    pub Warhead: WarheadType,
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
    pub Bits_IsCrate: u32,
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
    pub fn get_IsCrate(&self) -> u32 {
        (((self.Bits_IsCrate >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrate(&mut self, value: u32) {
        self.Bits_IsCrate = (self.Bits_IsCrate & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsWooden(&self) -> u32 {
        (((self.Bits_IsCrate >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsWooden(&mut self, value: u32) {
        self.Bits_IsCrate = (self.Bits_IsCrate & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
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
pub struct DynamicVectorClass_UnitClass_ptr_ {
    Items: [*mut UnitClass; 1024],
    ActiveCount: i32,
}
impl DynamicVectorClass_UnitClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Free_All(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
    pub unsafe fn Ptr_6(this: *mut Self, mut index: i32) -> *mut *mut UnitClass {
        return &mut ((*this).Items[(index) as usize]);
    }
    pub unsafe fn ID(this: *const Self, mut object: *const c_void) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if (((&(*this).Items[(i) as usize] as *const *mut UnitClass)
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
    pub unsafe fn Allocate(this: *mut Self) -> *mut *mut UnitClass {
        if (((*this).ActiveCount) >= (1024)) {
            return std::ptr::null_mut();
        }
        let mut mem: *mut c_void =
            cnc_malloc(::std::mem::size_of::<UnitClass>());
        (*this).Items[((*this).ActiveCount) as usize] = (mem as *mut UnitClass);
        (*this).ActiveCount.postfix_inc();
        return (mem as *mut *mut UnitClass);
    }
    pub unsafe fn Free(this: *mut Self, mut object: *mut UnitClass) {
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
pub struct anon_36 {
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
pub union anon_35 {
    pub Occupy: anon_36,
    pub Composite: u8,
}
impl Default for anon_35 {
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
    pub Flag: anon_35,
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
#[derive(Copy, Clone, Default)]
pub struct MapClass_LayerRecorder {}
impl MapClass_LayerRecorder {
    pub unsafe fn Sort(this: *mut Self) {}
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
    pub Layer: [MapClass_LayerRecorder; 3],
    pub UnitShadow: i32,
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
    pub IQGuardArea: i32,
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
    pub UnitTotals: *mut UnitTrackerClass,
    pub UScan: u32,
    pub ActiveUScan: u32,
    pub Difficulty: DiffType,
    pub IQ: i32,
    pub FlagHome: i16,
    /// Packed bitfields: IsBaseBuilding bits 0..1.
    pub Bits_IsBaseBuilding: u32,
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

    #[inline]
    pub fn get_IsBaseBuilding(&self) -> u32 {
        (((self.Bits_IsBaseBuilding >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBaseBuilding(&mut self, value: u32) {
        self.Bits_IsBaseBuilding = (self.Bits_IsBaseBuilding & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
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
struct PRIMARY_37_SyncCell<T>(T);
impl<T> std::ops::Deref for PRIMARY_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PRIMARY_37_SyncCell<T> {}
unsafe impl<T> Send for PRIMARY_37_SyncCell<T> {}

unsafe fn __static_init_PRIMARY_37() -> PRIMARY_37_SyncCell<i32> {
    PRIMARY_37_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PRIMARY_37: std::sync::OnceLock<PRIMARY_37_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PRIMARY_37_get() -> &'static i32 {
    &PRIMARY_37.get_or_init(|| unsafe { __static_init_PRIMARY_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PRIMARY_37_get_mut() -> &'static mut i32 {
    let cell = PRIMARY_37.get_or_init(|| unsafe { __static_init_PRIMARY_37() });
    &mut (*(cell as *const PRIMARY_37_SyncCell<i32> as *mut PRIMARY_37_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ARCHIVE_38_SyncCell<T>(T);
impl<T> std::ops::Deref for ARCHIVE_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ARCHIVE_38_SyncCell<T> {}
unsafe impl<T> Send for ARCHIVE_38_SyncCell<T> {}

unsafe fn __static_init_ARCHIVE_38() -> ARCHIVE_38_SyncCell<i32> {
    ARCHIVE_38_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static ARCHIVE_38: std::sync::OnceLock<ARCHIVE_38_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ARCHIVE_38_get() -> &'static i32 {
    &ARCHIVE_38.get_or_init(|| unsafe { __static_init_ARCHIVE_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ARCHIVE_38_get_mut() -> &'static mut i32 {
    let cell = ARCHIVE_38.get_or_init(|| unsafe { __static_init_ARCHIVE_38() });
    &mut (*(cell as *const ARCHIVE_38_SyncCell<i32> as *mut ARCHIVE_38_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SELL_39_SyncCell<T>(T);
impl<T> std::ops::Deref for SELL_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SELL_39_SyncCell<T> {}
unsafe impl<T> Send for SELL_39_SyncCell<T> {}

unsafe fn __static_init_SELL_39() -> SELL_39_SyncCell<i32> {
    SELL_39_SyncCell(unsafe {  2
    })
}

/// The static, initialised exactly once.
pub static SELL_39: std::sync::OnceLock<SELL_39_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SELL_39_get() -> &'static i32 {
    &SELL_39.get_or_init(|| unsafe { __static_init_SELL_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SELL_39_get_mut() -> &'static mut i32 {
    let cell = SELL_39.get_or_init(|| unsafe { __static_init_SELL_39() });
    &mut (*(cell as *const SELL_39_SyncCell<i32> as *mut SELL_39_SyncCell<i32>)).0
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
    /// Packed bitfields: IsDefenderAdvantage bits 0..1.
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

    #[inline]
    pub fn get_IsDefenderAdvantage(&self) -> u32 {
        (((self.Bits_IsDefenderAdvantage >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDefenderAdvantage(&mut self, value: u32) {
        self.Bits_IsDefenderAdvantage = (self.Bits_IsDefenderAdvantage & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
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
pub struct GroundTypeRecorder_GroundEntry {
    pub Cost: [i32; 16],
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
pub unsafe fn Coord_X_105(mut coord: u32) -> i32 {
    return ((((coord) >> (16)) & (65535_u32)) as i32);
}
pub unsafe fn Coord_Y_106(mut coord: u32) -> i32 {
    return ((((coord) >> (0)) & (65535_u32)) as i32);
}
pub unsafe fn Cell_X_107(mut cell: i16) -> i32 {
    return (((cell as u16) as i32) & (63));
}
pub unsafe fn Cell_Y_108(mut cell: i16) -> i32 {
    return ((((cell as u16) as i32) >> (6)) & (63));
}
pub unsafe fn XY_Cell_109(mut x: i32, mut y: i32) -> i16 {
    return (((((y) & (63)) << (6)) | ((x) & (63))) as i16);
}
pub unsafe fn XY_Coord_110(mut x: i32, mut y: i32) -> u32 {
    return (((((x) & (65535)) as u32) << (16)) | (((y) & (65535)) as u32));
}
pub unsafe fn Cell_Coord_111(mut cell: i16) -> u32 {
    return (unsafe {
        let _x: i32 = (unsafe { Cell_X_107(cell) });
        let _y: i32 = (unsafe { Cell_Y_108(cell) });
        XY_Coord_110(_x, _y)
    });
}
pub unsafe fn Coord_Cell_112(mut coord: u32) -> i16 {
    let mut value: u32 = coord;
    return (((((value) >> (8)) & (255_u32)) | (((value) >> (26)) & (63_u32))) as i16);
}
pub unsafe fn Coord_Move_113(mut coord: u32, mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        let _x: i32 = ((unsafe { Coord_X_105(coord) }) + (x));
        let _y: i32 = ((unsafe { Coord_Y_106(coord) }) + (y));
        XY_Coord_110(_x, _y)
    });
}
pub unsafe fn Cell_To_Lepton_114(mut cell: i16) -> i32 {
    return (cell as i32);
}
pub unsafe fn XYP_COORD_122(mut x: i32, mut y: i32) -> u32 {
    return ((((x) as u32) << (16)) | (((y) as u32) & (65535_u32)));
}
pub unsafe fn Random_Pick_125(mut low: i32, mut high: i32) -> i32 {
    return (low);
}

impl UnitTypeClass {
    pub unsafe fn As_Reference(mut type_: UnitType) -> *const UnitTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypes_100))
            [(type_ as i32) as usize]);
    }
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut type_: InfantryType) -> *const InfantryTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_101))
            [(type_ as i32) as usize]);
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut type_: AircraftType) -> *const AircraftTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypes_102))
            [(type_ as i32) as usize]);
    }
}
impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: HousesType) -> *const HouseTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_98))
            [(house as i32) as usize]);
    }
}

impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_104))
            [(type_ as i32) as usize]);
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
    HarvestTimer: TCountDownTimerClass,
    TiberiumUnloadRefinery: *mut BuildingClass,
    SaveLoadPadding_UnitClass: [u8; 28],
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
pub unsafe fn construct_1(this: *mut Self, mut classid: UnitType, mut house: HousesType) {
        (&raw mut (*this).Flagged).write((0 as c_char));
        TCountDownTimerClass::construct(&raw mut (*this).HarvestTimer, 0);
        (&raw mut (*this).TiberiumUnloadRefinery).write(std::ptr::null_mut());
        (&raw mut (*this).SaveLoadPadding_UnitClass).write([0_u8; 28]);
        (*this).Flagged = HousesType_HOUSE_NONE;
        (unsafe {
            let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
            TCountDownTimerClass::construct(&raw mut _arg0, 0);
            (*this).Reload = _arg0;
        });
        (*this).Ammo = (*(*this).Class).MaxAmmo;
        (*this).set_IsCloakable( (*(*this).Class).get_IsCloakable());
        (*this).TiberiumUnloadRefinery = std::ptr::null_mut();
        if ((*(*this).Class).get_IsAnimating() != 0) {
            (unsafe {
                TechnoClass::Set_Rate((this as *mut TechnoClass),
                    (unsafe {
                        GameOptionsClass::Normalize_Delay(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_79)),
                            3,
                        )
                    }),
                )
            });
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_55)) as i32)
            == (GameEnum_GAME_INTERNET as i32))
        {
            (unsafe {
                UnitTrackerClass::Increment_Unit_Total_4(
                    &raw mut (*(*(*this).House).UnitTotals),
                    (classid as i32),
                )
            });
        }
        (unsafe {
            let _techno: *mut TechnoClass = (this as *mut TechnoClass);
            HouseClass::Tracking_Add(&raw mut (*(*this).House), _techno)
        });
    }
pub unsafe fn to_UnitType(this: *const Self) -> UnitType {
        return (*(*this).Class).Type;
    }
pub unsafe fn INI_Name() -> *mut c_char {
        return (c"UNITS".as_ptr()).cast_mut();
    }
pub unsafe fn Validate(this: *const Self) -> i32 {
        let mut num: i32 = 0_i32;
        num = (unsafe {
            DynamicVectorClass_UnitClass_ptr_::ID(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_52)),
                (this as *const c_void),
            )
        });
        if ((num) < (0)) || ((num) >= (500)) {
            (unsafe { Validate_Error_161(c"UNIT".as_ptr()) });
            return (0);
        } else {
            return (1);
        }
        panic!("ub: non-void function does not return a value")
    }
pub unsafe fn As_Target(&self) -> u16 {
        (unsafe { UnitClass::Validate((self as *const UnitClass)) });
        return (unsafe {
            Build_Target_1(
                KindType_KIND_UNIT,
                (unsafe {
                    DynamicVectorClass_UnitClass_ptr_::ID(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_52)),
                        ((self as *const UnitClass) as *const c_void),
                    )
                }),
            )
        });
    }
unsafe fn Debug_Dump(&self, mono: *mut MonoClass) {
        (unsafe { UnitClass::Validate((self as *const UnitClass)) });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 0, 0) });
        (unsafe {
            MonoClass :: Print ( &raw mut ( * mono ) , c"\xdaName:\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc2Mission:\xc4\xc4\xc4\xc2TarCom:\xc2NavCom:\xc2Radio:\xc2Coord:\xc4\xc4\xc2HeadTo:\xc4\xc2St:\xc4\xbf\n\xb3                   \xb3           \xb3       \xb3       \xb3      \xb3        \xb3        \xb3    \xb3\n\xc3\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc2N\xc2Y\xc2Health:\xc4\xc2Body:\xc2Turret:\xc2Speed:\xc2Path:\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc2Cargo:\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xb4\n\xb3Active........\xb3 \xb3 \xb3        \xb3     \xb3       \xb3      \xb3            \xb3               \xb3\n\xb3Limbo.........\xb3 \xb3 \xc3\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xb4\n\xb3Owned.........\xb3 \xb3 \xb3Last Message:                                             \xb3\n\xb3Discovered....\xb3 \xb3 \xc3Timer:\xc2Arm:\xc2Track:\xc2Tiberium:\xc2Flash:\xc2Stage:\xc2Team:\xc4\xc4\xc4\xc4\xc2Arch:\xb4\n\xb3Selected......\xb3 \xb3 \xb3      \xb3    \xb3      \xb3         \xb3      \xb3      \xb3         \xb3     \xb3\n\xb3Teathered.....\xb3 \xb3 \xc3\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc4\xc4\xc4\xc4\xd9\n\xb3Locked on Map.\xb3 \xb3 \xb3                                                           \n\xb3Turret Locked.\xb3 \xb3 \xb3                                                           \n\xb3Is A Loaner...\xb3 \xb3 \xb3                                                           \n\xb3Deploying.....\xb3 \xb3 \xb3                                                           \n\xb3Rotating......\xb3 \xb3 \xb3                                                           \n\xb3Firing........\xb3 \xb3 \xb3                                                           \n\xb3Driving.......\xb3 \xb3 \xb3                                                           \n\xb3To Look.......\xb3 \xb3 \xb3                                                           \n\xb3Recoiling.....\xb3 \xb3 \xb3                                                           \n\xb3To Display....\xb3 \xb3 \xb3                                                           \n\xc0\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc4\xc1\xc4\xc1\xc4\xd9                                                           \n" .as_ptr() , Box::new ( [ ] ) )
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
        (unsafe { CargoClass::Debug_Dump(mono) });
        (unsafe { MissionClass::Debug_Dump((self as *const UnitClass as *const MissionClass).cast_const(), mono) });
        (unsafe { TechnoClass::Debug_Dump((self as *const UnitClass as *const TechnoClass), mono) });
    }
pub unsafe fn Sort_Y(&self) -> u32 {
        (unsafe { UnitClass::Validate((self as *const UnitClass)) });
        if (self.get_IsTethered() != 0)
            && (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) })
                as i32)
                == (UnitType_UNIT_HOVER as i32))
        {
            return (unsafe { Coord_Add_128(self.Coord, -8388608_i32) });
        }
        return (unsafe { Coord_Add_128(self.Coord, 8388608_i32) });
    }
unsafe fn AI(&mut self) {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        if (!(self.get_IsDriving() != 0))
            && (unsafe { TechnoClass::Is_Door_Closed((self as *mut UnitClass as *mut TechnoClass)) })
        {
            (unsafe { MissionClass::Commence((self as *mut UnitClass as *mut MissionClass)) });
        }
        (unsafe { TechnoClass::AI((self as *mut UnitClass as *mut TechnoClass)) });
        if (((!(!(self.Team).is_null()))
            && ((self.Mission as i32) == (MissionType_MISSION_GUARD as i32)))
            && ((self.MissionQueue as i32) == (MissionType_MISSION_NONE as i32)))
            && (!(unsafe {
                MapClass::In_Radar_9(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)),
                    (unsafe { Coord_Cell_112(self.Coord) }),
                )
            }))
        {
            (unsafe { self.Stun() });
            (unsafe { AbstractClass::Delete_This((self as *mut UnitClass as *mut AbstractClass)) });
            return;
        }
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) }) as i32)
            == (UnitType_UNIT_MSAM as i32))
            && ((self.Ammo) < ((*self.Class).MaxAmmo))
        {
            if (self.get_IsDriving() != 0) {
                (unsafe {
                    let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
                    TCountDownTimerClass::construct(
                        &raw mut _arg0,
                        ((unsafe { TCountDownTimerClass::to_i32(&raw const self.Reload) }) + (1)),
                    );
                    self.Reload = _arg0;
                });
            } else {
                if ((unsafe { TCountDownTimerClass::Expired(&raw const self.Reload) }) != 0) {
                    self.Ammo.postfix_inc();
                    if ((self.Ammo) < ((*self.Class).MaxAmmo)) {
                        (unsafe {
                            let mut _arg0: TCountDownTimerClass =
                                std::mem::zeroed();
                            TCountDownTimerClass::construct(&raw mut _arg0, ((15) * (30)));
                            self.Reload = _arg0;
                        });
                    }
                    (unsafe { TechnoClass::Mark((self as *mut UnitClass as *mut TechnoClass), MarkType_MARK_CHANGE) });
                }
            }
        }
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) }) as i32)
            == (UnitType_UNIT_HOVER as i32))
        {
            (unsafe { TechnoClass::Mark((self as *mut UnitClass as *mut TechnoClass), MarkType_MARK_CHANGE) });
        }
        if ((((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) }) as i32)
            == (UnitType_UNIT_HTANK as i32))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_22)) % (16)) == (0)))
            && ((unsafe { TechnoClass::Health_Ratio((self as *mut UnitClass as *mut TechnoClass)) }) < (128_u32))
        {
            self.Strength.postfix_inc();
            (unsafe { TechnoClass::Mark((self as *mut UnitClass as *mut TechnoClass), MarkType_MARK_CHANGE) });
        }
        if (((((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
            as i32)
            == (UnitType_UNIT_VICE as i32))
            && (((unsafe {
                CellClass::Land_Type(
                    &raw const (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)),
                            (unsafe { Coord_Cell_112(self.Coord) }),
                        )
                    })),
                )
            }) as i32)
                == (LandType_LAND_TIBERIUM as i32)))
            && ((unsafe { TechnoClass::Health_Ratio((self as *mut UnitClass as *mut TechnoClass)) }) < (256_u32)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_22)) % (16)) == (0))
        {
            self.Strength.postfix_inc();
            (unsafe { TechnoClass::Mark((self as *mut UnitClass as *mut TechnoClass), MarkType_MARK_CHANGE) });
        }
        if ((*self.Class).get_IsTransporter() != 0) {
            if ((!(unsafe { TechnoClass::Is_Door_Closed((self as *mut UnitClass as *mut TechnoClass)) }))
                && ((self.Mission as i32) != (MissionType_MISSION_UNLOAD as i32)))
                && ((unsafe {
                    TechnoClass::Transmit_Message_20((self as *mut UnitClass as *mut TechnoClass),
                        RadioMessageType_RADIO_TRYING_TO_LOAD,
                    )
                }) != (RadioMessageType_RADIO_ROGER as i32))
            {
                (unsafe { UnitClass::APC_Close_Door((self as *mut UnitClass)) });
            }
        }
        if (!(self.get_IsDriving() != 0))
            && (unsafe { TechnoClass::Is_Door_Closed((self as *mut UnitClass as *mut TechnoClass)) })
        {
            (unsafe { MissionClass::Commence((self as *mut UnitClass as *mut MissionClass)) });
        }
        if (self.get_IsInRecoilState() != 0) {self.set_IsInRecoilState( (false as u32));
            (unsafe { TechnoClass::Mark((self as *mut UnitClass as *mut TechnoClass), MarkType_MARK_CHANGE) });
        }
        if ((*self.Class).get_IsAnimating() != 0) {
            if !((unsafe { TechnoClass::Fetch_Rate((self as *mut UnitClass as *mut TechnoClass)) }) != 0) {
                (unsafe { TechnoClass::Set_Rate((self as *mut UnitClass as *mut TechnoClass), 2) });
            }
            (unsafe { StageClass::Graphic_Logic() });
            if ((unsafe { TechnoClass::Fetch_Stage((self as *mut UnitClass as *mut TechnoClass)) })
                >= (((unsafe {
                    Get_Build_Frame_Count_158(
                        (unsafe { UnitTypeClass::Get_Image_Data(&raw const (*self.Class)) }),
                    )
                }) as i32)
                    - (1)))
            {
                (unsafe { TechnoClass::Set_Stage((self as *mut UnitClass as *mut TechnoClass), 0) });
            }
        }
        if ((*self.Class).get_IsPieceOfEight() != 0) {
            if (self.get_IsDriving() != 0) || (self.get_IsFiring() != 0) {
                if !((unsafe { TechnoClass::Fetch_Rate((self as *mut UnitClass as *mut TechnoClass)) }) != 0) {
                    (unsafe {
                        TechnoClass::Set_Rate((self as *mut UnitClass as *mut TechnoClass),
                            (unsafe {
                                GameOptionsClass::Normalize_Delay(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Options_79,
                                    )),
                                    2,
                                )
                            }),
                        )
                    });
                    (unsafe { TechnoClass::Set_Stage((self as *mut UnitClass as *mut TechnoClass), 0) });
                }
                (unsafe { StageClass::Graphic_Logic() });
                if ((unsafe { TechnoClass::Fetch_Stage((self as *mut UnitClass as *mut TechnoClass)) })
                    >= (if (((self.get_IsDriving() != 0)
                        || (((unsafe {
                            UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass)))
                        }) as i32)
                            == (UnitType_UNIT_TREX as i32)))
                        || (((unsafe {
                            UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass)))
                        }) as i32)
                            == (UnitType_UNIT_RAPT as i32)))
                    {
                        8
                    } else {
                        12
                    }))
                {
                    (unsafe { TechnoClass::Set_Stage((self as *mut UnitClass as *mut TechnoClass), 0) });
                    if (self.get_IsFiring() != 0) {
                        (unsafe { TechnoClass::Set_Rate((self as *mut UnitClass as *mut TechnoClass), 0) });self.set_IsFiring( (false as u32));
                    }
                }
            }
        }
        if ((((((!(self.get_IsTethered() != 0)) && (!(self.get_IsFiring() != 0)))
            && (!(self.get_IsDriving() != 0)))
            && (!(self.get_IsRotating() != 0)))
            && (((self.Mission as i32) == (MissionType_MISSION_GUARD as i32))
                || ((self.Mission as i32) == (MissionType_MISSION_GUARD_AREA as i32))))
            && ((self.MissionQueue as i32) == (MissionType_MISSION_NONE as i32)))
            && (!((unsafe {
                CellClass::Cell_Building(
                    &raw const (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)),
                            (unsafe { Coord_Cell_112(self.Coord) }),
                        )
                    })),
                )
            })
            .is_null()))
        {
            (unsafe { TechnoClass::Scatter((self as *mut UnitClass as *mut TechnoClass), 0_u32, true, true) });
        }
        if ((self.Cloak as i32) == (CloakType_CLOAKED as i32))
            && ((self.Flagged as i32) != (HousesType_HOUSE_NONE as i32))
        {
            (unsafe { FootClass::Do_Shimmer((self as *mut UnitClass as *mut FootClass)) });
        }
    }
unsafe fn Can_Fire(&self, target: u16, which: i32) -> FireErrorType {
        (unsafe { UnitClass::Validate((self as *const UnitClass)) });
        let mut cf: FireErrorType = 0_u8;
        cf = (unsafe { TechnoClass::Can_Fire((self as *const UnitClass as *const TechnoClass), target, which) });
        if ((cf as i32) == (FireErrorType_FIRE_OK as i32)) {
            if ((*self.Class).get_IsFireAnim() != 0) {
                if !(self.get_IsFiring() != 0) {
                    let mut nonconst: *mut UnitClass = std::ptr::null_mut();
                    nonconst = ((self as *const UnitClass) as *mut UnitClass);
                    (unsafe {
                        TechnoClass::Set_Rate(&raw mut (*( nonconst as *mut TechnoClass)),
                            (unsafe {
                                GameOptionsClass::Normalize_Delay(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Options_79,
                                    )),
                                    2,
                                )
                            }),
                        )
                    });
                    (unsafe { TechnoClass::Set_Stage(&raw mut (*( nonconst as *mut TechnoClass)), 0) });
                    (*((self as *const UnitClass) as *mut UnitClass)).set_IsFiring( (true as u32));
                    cf = FireErrorType_FIRE_BUSY;
                } else {
                    if ((unsafe { TechnoClass::Fetch_Stage((self as *const UnitClass as *const TechnoClass)) }) < (4)) {
                        cf = FireErrorType_FIRE_BUSY;
                    }
                }
            }
        }
        return (cf);
    }
unsafe fn Receive_Message(
        &mut self,
        from: *mut RadioClass,
        message: RadioMessageType,
        param: *mut i32,
    ) -> RadioMessageType {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        'switch: {
            match { (message as i32) } {
                __v if __v == (RadioMessageType_RADIO_NEED_REPAIR as i32) => {
                    if ((!(self.get_IsDriving() != 0)) && (!(unsafe { Target_Legal_155(self.NavCom) })))
                        && ((unsafe { TechnoClass::Health_Ratio((self as *mut UnitClass as *mut TechnoClass)) })
                            >= (256_u32))
                    {
                        return (RadioMessageType_RADIO_NEGATIVE);
                    }
                    break 'switch;
                }
                __v if __v == (RadioMessageType_RADIO_CAN_LOAD as i32) => {
                    if ((((*self.Class).get_IsTransporter() != 0)
                        && ((unsafe { FootClass::How_Many((self as *mut UnitClass as *mut FootClass)) })
                            < (unsafe {
                                UnitTypeClass::Max_Passengers(&raw const (*self.Class))
                            })))
                        && (!(from).is_null()))
                        && (((*(*self.House).Class).House as i32)
                            == ((unsafe { (*from).Owner() }) as i32))
                    {
                        return (RadioMessageType_RADIO_ROGER);
                    }
                    return (RadioMessageType_RADIO_NEGATIVE);
                }
                __v if __v == (RadioMessageType_RADIO_BACKUP_NOW as i32) => {
                    (unsafe {
                        RadioClass::Receive_Message((self as *mut UnitClass as *mut RadioClass), from, message, param)
                    });
                    if (!(self.get_IsRotating() != 0))
                        && (((unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) })
                            as i32)
                            != (DirType_DIR_SW as i32))
                    {
                        (unsafe { FootClass::Do_Turn((self as *mut UnitClass as *mut FootClass), DirType_DIR_SW) });
                    } else {
                        if !(self.get_IsDriving() != 0) {
                            (unsafe {
                                let _coord: u32 = ((unsafe {
                                    Adjacent_Cell_139(
                                        (unsafe {
                                            ObjectClass::Center_Coord((self as *mut UnitClass as *mut ObjectClass))
                                        }),
                                        FacingType_FACING_N,
                                    )
                                }) as u32);
                                DriveClass::Force_Track((self as *mut UnitClass as *mut DriveClass),
                                    (*BACKUP_INTO_REFINERY_26_get_mut()),
                                    _coord,
                                )
                            });
                            (unsafe { FootClass::Set_Speed((self as *mut UnitClass as *mut FootClass), 128) });
                        }
                    }
                    return (RadioMessageType_RADIO_ROGER);
                }
                __v if __v == (RadioMessageType_RADIO_IM_IN as i32) => {
                    if ((unsafe { FootClass::How_Many((self as *mut UnitClass as *mut FootClass)) })
                        == (unsafe { UnitTypeClass::Max_Passengers(&raw const (*self.Class)) }))
                    {
                        (unsafe { UnitClass::APC_Close_Door((self as *mut UnitClass)) });
                    }
                    return (RadioMessageType_RADIO_ATTACH);
                }
                __v if __v == (RadioMessageType_RADIO_DOCKING as i32) => {
                    if ((unsafe { RadioClass::Contact_With_Whom((self as *mut UnitClass as *mut RadioClass)) })
                        != (from as *mut TechnoClass))
                    {
                        if ((unsafe { FootClass::How_Many((self as *mut UnitClass as *mut FootClass)) })
                            >= (unsafe { UnitTypeClass::Max_Passengers(&raw const (*self.Class)) }))
                        {
                            return (RadioMessageType_RADIO_NEGATIVE);
                        }
                        if !(unsafe { RadioClass::In_Radio_Contact((self as *mut UnitClass as *mut RadioClass)) }) {
                            (unsafe {
                                TechnoClass::Transmit_Message_19((self as *mut UnitClass as *mut TechnoClass),
                                    RadioMessageType_RADIO_HELLO,
                                    from,
                                )
                            });
                        } else {
                            return (RadioMessageType_RADIO_ROGER);
                        }
                    }
                    if (((*self.Class).get_IsTransporter() != 0)
                        && (((unsafe {
                            UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass)))
                        }) as i32)
                            == (UnitType_UNIT_APC as i32)))
                        && ((unsafe { FootClass::How_Many((self as *mut UnitClass as *mut FootClass)) })
                            < (unsafe { UnitTypeClass::Max_Passengers(&raw const (*self.Class)) }))
                    {
                        (unsafe {
                            RadioClass::Receive_Message((self as *mut UnitClass as *mut RadioClass),
                                from,
                                message,
                                param,
                            )
                        });
                        let is_busy: bool =
                            ((self.Mission as i32) == (MissionType_MISSION_MOVE as i32));
                        if ((!(self.get_IsRotating() != 0)) || (unsafe { Target_Legal_155(self.TarCom) }))
                            && (!(self.get_IsTethered() != 0))
                        {
                            if ((unsafe {
                                TechnoClass::Transmit_Message_19((self as *mut UnitClass as *mut TechnoClass),
                                    RadioMessageType_RADIO_NEED_TO_MOVE,
                                    from,
                                )
                            }) == (RadioMessageType_RADIO_ROGER as i32))
                            {
                                let mut cell: i16 = 0_i16;
                                let mut dir: DirType = 0_u8;
                                if (unsafe { Target_Legal_155(self.TarCom) }) {
                                    dir = (unsafe {
                                        FacingClass::Current(&raw const self.PrimaryFacing)
                                    });
                                    cell = (unsafe {
                                        Adjacent_Cell_156(
                                            ((unsafe { Coord_Cell_112(self.Coord) }) as u32),
                                            (unsafe { Direction_151((from as *const ObjectClass)) }),
                                        )
                                    });
                                } else {
                                    dir = (unsafe { self.Desired_Load_Dir((from as *mut ObjectClass), &mut cell) });
                                }
                                if ((cell as i32) == (0)) {
                                    (unsafe {
                                        TechnoClass::Transmit_Message_19((self as *mut UnitClass as *mut TechnoClass),
                                            RadioMessageType_RADIO_OVER_OUT,
                                            from,
                                        )
                                    });
                                } else {
                                    (*param) = ((unsafe { As_Target_157(cell) }) as i32);
                                    if (!(is_busy)) && (!(self.get_IsDriving() != 0)) {
                                        (unsafe {
                                            FootClass::Do_Turn((self as *mut UnitClass as *mut FootClass), dir)
                                        });
                                        if (self.get_IsRotating() != 0) {
                                            if !(unsafe {
                                                TechnoClass::Is_Door_Closed((self as *mut UnitClass as *mut TechnoClass),
                                                )
                                            }) {
                                                (unsafe {
                                                    UnitClass::APC_Close_Door(
                                                        (self as *mut UnitClass),
                                                    )
                                                });
                                            }
                                        } else {
                                            if !(unsafe {
                                                TechnoClass::Is_Door_Open((self as *mut UnitClass as *mut TechnoClass))
                                            }) {
                                                (unsafe {
                                                    UnitClass::APC_Open_Door(
                                                        (self as *mut UnitClass),
                                                    )
                                                });
                                            }
                                        }
                                    }
                                    if ((unsafe {
                                        TechnoClass::Transmit_Message_51((self as *mut UnitClass as *mut TechnoClass),
                                            RadioMessageType_RADIO_MOVE_HERE,
                                            (*param),
                                            from,
                                        )
                                    }) == (RadioMessageType_RADIO_YEA_NOW_WHAT as i32))
                                    {
                                        if (unsafe {
                                            TechnoClass::Is_Door_Open((self as *mut UnitClass as *mut TechnoClass))
                                        }) || (unsafe { Target_Legal_155(self.TarCom) })
                                        {
                                            (*param) = ((unsafe { self.As_Target() }) as i32);
                                            (unsafe {
                                                TechnoClass::Transmit_Message_20((self as *mut UnitClass as *mut TechnoClass),
                                                    RadioMessageType_RADIO_TETHER,
                                                )
                                            });
                                            if ((unsafe {
                                                TechnoClass::Transmit_Message_51((self as *mut UnitClass as *mut TechnoClass),
                                                    RadioMessageType_RADIO_MOVE_HERE,
                                                    (*param),
                                                    from,
                                                )
                                            }) != (RadioMessageType_RADIO_ROGER as i32))
                                            {
                                                (unsafe {
                                                    TechnoClass::Transmit_Message_19((self as *mut UnitClass as *mut TechnoClass),
                                                        RadioMessageType_RADIO_OVER_OUT,
                                                        from,
                                                    )
                                                });
                                            } else {
                                                (unsafe {
                                                    TechnoClass::Unselect(
                                                        &raw mut (*(unsafe {
                                                            RadioClass::Contact_With_Whom((self as *mut UnitClass as *mut RadioClass),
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
                        return (RadioMessageType_RADIO_ROGER);
                    }
                    break 'switch;
                }
                __v if __v == (RadioMessageType_RADIO_RUN_AWAY as i32) => {
                    if (((*self.Class).get_IsToHarvest() != 0)
                        && (unsafe { RadioClass::In_Radio_Contact((self as *mut UnitClass as *mut RadioClass)) }))
                        && ((self.Mission as i32) == (MissionType_MISSION_ENTER as i32))
                    {
                        let mut contact: *mut TechnoClass =
                            (unsafe { RadioClass::Contact_With_Whom((self as *mut UnitClass as *mut RadioClass)) });
                        if (((unsafe { AbstractClass::What_Am_I(&raw const (*( contact as *const AbstractClass))) }) as i32)
                            == (RTTIType_RTTI_BUILDING as i32))
                            && (unsafe {
                                BuildingClass::operator_eq(
                                    &raw const (*(contact as *mut BuildingClass)),
                                    StructType_STRUCT_REFINERY,
                                )
                            })
                        {
                            (unsafe {
                                MissionClass::Assign_Mission((self as *mut UnitClass as *mut MissionClass),
                                    MissionType_MISSION_HARVEST,
                                )
                            });
                            self.TarCom = (unsafe { self.As_Target() });
                            return (RadioMessageType_RADIO_ROGER);
                        }
                    }
                    return (unsafe {
                        RadioClass::Receive_Message((self as *mut UnitClass as *mut RadioClass), from, message, param)
                    });
                }
                __v if __v == (RadioMessageType_RADIO_OVER_OUT as i32) => {
                    if ((self.Mission as i32) == (MissionType_MISSION_RETURN as i32)) {
                        (unsafe {
                            MissionClass::Assign_Mission((self as *mut UnitClass as *mut MissionClass),
                                MissionType_MISSION_GUARD,
                            )
                        });
                    }
                    (unsafe {
                        RadioClass::Receive_Message((self as *mut UnitClass as *mut RadioClass), from, message, param)
                    });
                    return (RadioMessageType_RADIO_ROGER);
                }
                _ => {}
            }
        };
        return (unsafe {
            RadioClass::Receive_Message((self as *mut UnitClass as *mut RadioClass), from, message, param)
        });
    }
unsafe fn Unlimbo(&mut self, coord: u32, mut dir: DirType) -> bool {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        dir = (unsafe { Facing_Dir_129(((unsafe { Dir_Facing_130(dir) }) as i32)) });
        if (unsafe { ObjectClass::Unlimbo_9((self as *mut UnitClass as *mut ObjectClass), coord, dir) }) {
            (*self.House).UScan =
                (((*self.House).UScan as i64) | ((1_i64) << ((*self.Class).Type as i32))) as u32;
            (*self.House).ActiveUScan = (((*self.House).ActiveUScan as i64)
                | ((1_i64) << ((*self.Class).Type as i32)))
                as u32;
            if (self.get_IsCloakable() != 0) && (!(self.get_IsLocked() != 0)) {
                self.Cloak = CloakType_CLOAKED;
            }
            (unsafe { TechnoClass::Set_Rate((self as *mut UnitClass as *mut TechnoClass), 0) });
            (unsafe { TechnoClass::Set_Stage((self as *mut UnitClass as *mut TechnoClass), 0) });
            if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_GUNBOAT as i32))
                || (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    == (UnitType_UNIT_HOVER as i32))
            {self.set_IsALoaner( (true as u32));
            }
            if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_GUNBOAT as i32))
            {
                (unsafe { TechnoClass::Set_Rate((self as *mut UnitClass as *mut TechnoClass), 2) });
                (unsafe { TechnoClass::Set_Stage((self as *mut UnitClass as *mut TechnoClass), 0) });
            }
            return (true);
        }
        return (false);
    }
unsafe fn Take_Damage(
        &mut self,
        damage: *mut i32,
        distance: i32,
        warhead: WarheadType,
        source: *mut TechnoClass,
    ) -> ResultType {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        let mut res: ResultType = ResultType_RESULT_NONE;
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) }) as i32)
            == (UnitType_UNIT_GUNBOAT as i32))
            && ((warhead as i32) == (WarheadType_WARHEAD_LASER as i32))
        {
            (*damage) = ((self.Strength as i32) * (3));
        }
        let select: bool =
            ((unsafe { TechnoClass::Is_Selected_By_Player((self as *mut UnitClass as *mut TechnoClass)) })
                && (unsafe { TechnoClass::Is_Owned_By_Player((self as *mut UnitClass as *mut TechnoClass)) }));
        res = (unsafe {
            TechnoClass::Take_Damage((self as *mut UnitClass as *mut TechnoClass),
                damage,
                distance,
                warhead,
                source,
                false,
            )
        });
        if ((res as i32) == (ResultType_RESULT_DESTROYED as i32)) {
            (unsafe { Death_Announcement_145(source) });
            if (((*self.Class).Explosion as i32) != (AnimType_ANIM_NONE as i32)) {
                let mut anim: AnimType = (*self.Class).Explosion;
                if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    == (UnitType_UNIT_MSAM as i32))
                    && (self.Ammo != 0)
                {
                    anim = AnimType_ANIM_NAPALM3;
                }
                if (((((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    == (UnitType_UNIT_TRIC as i32))
                    || (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                        as i32)
                        == (UnitType_UNIT_TREX as i32)))
                    || (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                        as i32)
                        == (UnitType_UNIT_RAPT as i32)))
                    || (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                        as i32)
                        == (UnitType_UNIT_STEG as i32))
                {
                    (unsafe { Sound_Effect_146((VocType_VOC_DINODIE1 as i32), self.Coord) });
                }
                {
                    let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                    AnimClass::construct_1(__p, anim, self.Coord, 0, 0);
                    __p
                };
                if (((*self.Class).Explosion as i32) == (AnimType_ANIM_NAPALM3 as i32)) {
                    (unsafe {
                        Explosion_Damage_147(self.Coord, 200, source, WarheadType_WARHEAD_FIRE)
                    });
                }
                if (((*self.Class).MaxStrength as i32) > (400)) {
                    (unsafe { Shake_The_Screen_148(3, (unsafe { self.Owner() })) });
                    if (!(source).is_null())
                        && (((unsafe { self.Owner() }) as i32)
                            != ((unsafe { (*(source).cast_const()).Owner() }) as i32))
                    {
                        (unsafe {
                            Shake_The_Screen_148(3, (unsafe { (*(source).cast_const()).Owner() }))
                        });
                    }
                }
            }
            (unsafe { TechnoClass::Mark((self as *mut UnitClass as *mut TechnoClass), MarkType_MARK_UP) });
            if ((*self.Class).get_IsCrew() != 0) && (!((*self.Class).get_IsTransporter() != 0)) {
                if ((unsafe { Random_Pick_125(0, 1) }) == (0)) {
                    let mut i: *mut InfantryClass = std::ptr::null_mut();
                    if (((*self.Class).Primary as i32) == (WeaponType_WEAPON_NONE as i32)) {
                        i = {
                            let mut __p: *mut InfantryClass =
                                Box::leak(Box::new(std::mem::zeroed()));
                            InfantryClass::construct_1(
                                __p,
                                InfantryType_INFANTRY_C1,
                                (*(*self.House).Class).House,
                            );
                            __p
                        };
                        (*i).set_IsTechnician( (true as u32));
                    } else {
                        i = {
                            let mut __p: *mut InfantryClass =
                                Box::leak(Box::new(std::mem::zeroed()));
                            InfantryClass::construct_1(
                                __p,
                                InfantryType_INFANTRY_E1,
                                (*(*self.House).Class).House,
                            );
                            __p
                        };
                    }
                    if !(i).is_null() {
                        if (unsafe {
                            ObjectClass::Unlimbo_9(&raw mut (*( i as *mut ObjectClass)), self.Coord, DirType_DIR_N)
                        }) {
                            (*i).Strength = ((unsafe {
                                Random_Pick_125(5, (((*(*i).Class).MaxStrength as i32) / (2)))
                            }) as i16);
                            (unsafe { FootClass::Scatter_4(&raw mut (*( i as *mut FootClass)), 0_u32, true) });
                            if !((*self.House).get_IsHuman() != 0) {
                                (unsafe {
                                    MissionClass::Assign_Mission(&raw mut (*( i as *mut MissionClass)),
                                        MissionType_MISSION_HUNT,
                                    )
                                });
                            } else {
                                (unsafe {
                                    MissionClass::Assign_Mission(&raw mut (*( i as *mut MissionClass)),
                                        MissionType_MISSION_GUARD,
                                    )
                                });
                            }
                            if select {
                                (unsafe { FootClass::Select(&raw mut (*( i as *mut FootClass))) });
                            }
                        } else {
                            {
                                let mut __p = i;
                                if !__p.is_null() {

                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                        }
                    }
                }
            } else {
                if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    != (UnitType_UNIT_HOVER as i32))
                {
                    'loop_: while (unsafe {
                        RadioClass::Is_Something_Attached((self as *mut UnitClass as *mut RadioClass))
                    }) {
                        let object: *mut FootClass =
                            (unsafe { TechnoClass::Detach_Object((self as *mut UnitClass as *mut TechnoClass)) });
                        if !(!(object).is_null()) {
                            break;
                        }
                        if (unsafe { FootClass::Is_Infantry(&raw const (*(object).cast_const())) })
                            && (unsafe {
                                ObjectClass::Unlimbo_9(&raw mut (*( object as *mut ObjectClass)),
                                    self.Coord,
                                    DirType_DIR_N,
                                )
                            })
                        {
                            (unsafe { FootClass::Look(&raw mut (*( object as *mut FootClass)), false) });
                            (unsafe { FootClass::Scatter_4(&raw mut (*( object as *mut FootClass)), 0_u32, true) });
                            if select {
                                (unsafe { FootClass::Select(&raw mut (*( object as *mut FootClass))) });
                            }
                        } else {
                            (unsafe { TechnoClass::Record_The_Kill(&raw mut (*( object as *mut TechnoClass)), source) });
                            {
                                let mut __p = object;
                                if !__p.is_null() {

                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                        }
                    }
                } else {
                    (unsafe { TechnoClass::Kill_Cargo((self as *mut UnitClass as *mut TechnoClass), source) });
                }
            }
            if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_MHQ as i32))
            {
                (unsafe { HouseClass::Flag_To_Die(&raw mut (*self.House)) });
            }
            if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_MCV as i32))
            {
                if !(self.House).is_null() {
                    (unsafe { HouseClass::Check_Pertinent_Structures(&raw mut (*self.House)) });
                }
            }
            (unsafe { AbstractClass::Delete_This((self as *mut UnitClass as *mut AbstractClass)) });
        } else {
            if (((((((unsafe { TechnoClass::Health_Ratio((self as *mut UnitClass as *mut TechnoClass)) })
                < (128_u32))
                && (!(self.get_IsAnimAttached() != 0)))
                && (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    != (UnitType_UNIT_VICE as i32)))
                && (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    != (UnitType_UNIT_STEG as i32)))
                && (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    != (UnitType_UNIT_TREX as i32)))
                && (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    != (UnitType_UNIT_TRIC as i32)))
                && (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    != (UnitType_UNIT_RAPT as i32))
            {
                let mut anim: *mut AnimClass = {
                    let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                    AnimClass::construct_1(
                        __p,
                        AnimType_ANIM_SMOKE_M,
                        (unsafe {
                            Coord_Add_128(
                                self.Coord,
                                ((unsafe { XYP_Coord_149(0, -8_i32) }) as i32),
                            )
                        }),
                        0,
                        0,
                    );
                    __p
                };
                if !(anim).is_null() {
                    (unsafe { AnimClass::Attach_To_5(&raw mut (*( anim as *mut AnimClass)), (self as *mut UnitClass as *mut TechnoClass)) });
                }
            }
            if ((res as i32) == (ResultType_RESULT_HALF as i32)) {
                if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    == (UnitType_UNIT_GUNBOAT as i32))
                {
                    let mut anim: *mut AnimClass = {
                        let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                        AnimClass::construct_1(
                            __p,
                            AnimType_ANIM_ON_FIRE_MED,
                            (unsafe {
                                Coord_Add_128(
                                    self.Coord,
                                    ((unsafe {
                                        XYP_Coord_149(
                                            ((unsafe { Random_Pick_125(0, 16) }) - (8)),
                                            -2_i32,
                                        )
                                    }) as i32),
                                )
                            }),
                            0,
                            0,
                        );
                        __p
                    };
                    if !(anim).is_null() {
                        (unsafe {
                            AnimClass::Attach_To_5(&raw mut (*( anim as *mut AnimClass)), (self as *mut UnitClass as *mut TechnoClass))
                        });
                    }
                }
            }
            if ((((!(!(self.Team).is_null())) && (!(source).is_null()))
                && (!(self.get_IsTethered() != 0)))
                && (!(unsafe {
                    HouseClass::Is_Ally_11(&raw const (*(self.House).cast_const()), (source as *const ObjectClass))
                })))
                && ((!((*self.House).get_IsHuman() != 0))
                    || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_80)).get_IsSmartDefense()
                        != 0))
            {
                if ((((((((*self.Class).Primary as i32) == (WeaponType_WEAPON_NONE as i32))
                    || (((unsafe {
                        TechnoClass::Distance_76((self as *mut UnitClass as *mut TechnoClass), (source).cast_const())
                    }) < (384))
                        && (((*(unsafe {
                            BulletTypeClass::As_Reference(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_124))
                                    [((*self.Class).Primary) as usize]
                                    .Fires,
                            )
                        }))
                        .Warhead as i32)
                            != (WarheadType_WARHEAD_FIRE as i32))))
                    && ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_55))
                        as i32)
                        != (GameEnum_GAME_NORMAL as i32))
                        || (((unsafe {
                            UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass)))
                        }) as i32)
                            != (UnitType_UNIT_HARVESTER as i32)))
                        || ((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_44))
                            > (8_u32)))
                        || (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_43)))
                            .Difficulty as i32)
                            == (DiffType_DIFF_HARD as i32))))
                    && (!((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_55))
                        as i32)
                        == (GameEnum_GAME_NORMAL as i32))
                        && (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_43)))
                            .Difficulty as i32)
                            == (DiffType_DIFF_EASY as i32)))))
                    && ((*self.Class).get_IsCrusher() != 0))
                    && (unsafe { TechnoClass::Is_Techno(&raw const (*(source).cast_const())) }))
                    && ((*(unsafe { TechnoClass::Class_Of(&raw const (*(source).cast_const())) })).get_IsCrushable()
                        != 0)
                {
                    (unsafe {
                        TechnoClass::Assign_Destination((self as *mut UnitClass as *mut TechnoClass),
                            (unsafe { ObjectClass::As_Target(&raw const (*( source as *const ObjectClass))) }),
                        )
                    });
                    (unsafe {
                        MissionClass::Assign_Mission((self as *mut UnitClass as *mut MissionClass),
                            MissionType_MISSION_MOVE,
                        )
                    });
                } else {
                    if ((((unsafe {
                        UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass)))
                    }) as i32)
                        == (UnitType_UNIT_HARVESTER as i32))
                        && ((unsafe { self.Pip_Count() }) != 0))
                        && ((unsafe { TechnoClass::Health_Ratio((self as *mut UnitClass as *mut TechnoClass)) })
                            < (128_u32))
                    {
                        let building: *mut BuildingClass = (unsafe {
                            TechnoClass::Find_Docking_Bay((self as *mut UnitClass as *mut TechnoClass),
                                StructType_STRUCT_REFINERY,
                                false,
                            )
                        });
                        if (!(building).is_null())
                            && ((unsafe {
                                TechnoClass::Transmit_Message_52((self as *mut UnitClass as *mut TechnoClass),
                                    RadioMessageType_RADIO_HELLO,
                                    (building as *mut TechnoClass),
                                )
                            }) == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            (unsafe {
                                MissionClass::Assign_Mission((self as *mut UnitClass as *mut MissionClass),
                                    MissionType_MISSION_ENTER,
                                )
                            });
                        }
                    }
                }
            }
            if ((((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_HARVESTER as i32))
                && (!((*self.House).get_IsHuman() != 0)))
                && (!(source).is_null())
            {
                (unsafe { Base_Is_Attacked_150(source) });
            }
        }
        return (res);
    }
pub unsafe fn operator_new(mut _a0: usize) -> *mut c_void {
        let mut ptr: *mut c_void = (((unsafe {
            DynamicVectorClass_UnitClass_ptr_::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_52)),
            )
        }) as *mut UnitClass) as *mut c_void);
        if !(ptr).is_null() {
            (unsafe { AbstractClass::Set_Active(&raw mut (*(ptr as *mut UnitClass as *mut AbstractClass))) });
        }
        return (ptr);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut UnitClass)).set_IsActive( (false as u32));
        }
        (unsafe {
            DynamicVectorClass_UnitClass_ptr_::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_52)),
                (ptr as *mut UnitClass),
            )
        });
    }
unsafe fn Active_Click_With_33(&mut self, mut action: ActionType, object: *mut ObjectClass) {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        if ((action as i32) != ((unsafe { self.What_Action_32(object) }) as i32)) {
            'switch: {
                match { (action as i32) } {
                    __v if __v == (ActionType_ACTION_SABOTAGE as i32)
                        || __v == (ActionType_ACTION_CAPTURE as i32) =>
                    {
                        action = ActionType_ACTION_ATTACK;
                        break 'switch;
                    }
                    __v if __v == (ActionType_ACTION_ENTER as i32) => {
                        action = ActionType_ACTION_MOVE;
                        break 'switch;
                    }
                    _ => {
                        action = ActionType_ACTION_NONE;
                        break 'switch;
                    }
                }
            };
        }
        (unsafe { TarComClass::Active_Click_With_3((self as *mut UnitClass as *mut TarComClass), action, object) });
    }
unsafe fn Active_Click_With_34(&mut self, mut action: ActionType, mut cell: i16) {
        (unsafe { TarComClass::Active_Click_With_4((self as *mut UnitClass as *mut TarComClass), action, cell) });
    }
unsafe fn Player_Assign_Mission(
        &mut self,
        mission: MissionType,
        target: u16,
        destination: u16,
    ) {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        if ((mission as i32) == (MissionType_MISSION_HARVEST as i32)) {
            self.ArchiveTarget = (0_u16);
        } else if ((mission as i32) == (MissionType_MISSION_ENTER as i32)) {
            let building: *mut BuildingClass =
                (unsafe { TechnoClass::As_Building_53(destination, true) });
            if ((!((building).is_null()))
                && (unsafe {
                    BuildingClass::operator_eq(&raw const (*building), StructType_STRUCT_REFINERY)
                }))
                && (unsafe { RadioClass::In_Radio_Contact(&raw const (*( building as *const RadioClass))) })
            {
                (unsafe {
                    TechnoClass::Transmit_Message_20(&raw mut (*( building as *mut TechnoClass)),
                        RadioMessageType_RADIO_OVER_OUT,
                    )
                });
            }
        }
        (unsafe {
            TarComClass::Player_Assign_Mission((self as *mut UnitClass as *mut TarComClass),
                mission,
                target,
                destination,
            )
        });
    }
unsafe fn Enter_Idle_Mode(&mut self, initial: bool) {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        let mut order: MissionType = (0 as c_char);
        if ((self.Mission as i32) == (MissionType_MISSION_MOVE as i32))
            && (!(unsafe { Target_Legal_155(self.NavCom) }))
        {
            (unsafe {
                TechnoClass::Transmit_Message_20((self as *mut UnitClass as *mut TechnoClass),
                    RadioMessageType_RADIO_OVER_OUT,
                )
            });
        }
        if (((*self.Class).Primary as i32) == (WeaponType_WEAPON_NONE as i32)) {
            if ((*self.Class).get_IsToHarvest() != 0) {
                if (!(unsafe { RadioClass::In_Radio_Contact((self as *mut UnitClass as *mut RadioClass)) }))
                    && ((self.Mission as i32) != (MissionType_MISSION_HARVEST as i32))
                {
                    if ((initial) || (!((*self.House).get_IsHuman() != 0)))
                        || (((unsafe {
                            CellClass::Land_Type(
                                &raw const (*(unsafe {
                                    MapClass::operator_index_2(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_41,
                                        )),
                                        (unsafe { Coord_Cell_112(self.Coord) }),
                                    )
                                })),
                            )
                        }) as i32)
                            == (LandType_LAND_TIBERIUM as i32))
                    {
                        order = MissionType_MISSION_HARVEST;
                    } else {
                        order = MissionType_MISSION_GUARD;
                    }
                    (unsafe { TechnoClass::Assign_Target((self as *mut UnitClass as *mut TechnoClass), (0_u16)) });
                    (unsafe { TechnoClass::Assign_Destination((self as *mut UnitClass as *mut TechnoClass), (0_u16)) });
                } else {
                    return;
                }
            } else {
                if (((self.get_IsALoaner() != 0) && ((*self.Class).get_IsTransporter() != 0))
                    && (unsafe { RadioClass::Is_Something_Attached((self as *mut UnitClass as *mut RadioClass)) }))
                    && (!(!(self.Team).is_null()))
                {
                    order = MissionType_MISSION_UNLOAD;
                } else {
                    order = MissionType_MISSION_GUARD;
                    (unsafe { TechnoClass::Assign_Target((self as *mut UnitClass as *mut TechnoClass), (0_u16)) });
                    (unsafe { TechnoClass::Assign_Destination((self as *mut UnitClass as *mut TechnoClass), (0_u16)) });
                }
            }
        } else {
            if (unsafe { Target_Legal_155(self.TarCom) }) {
                order = MissionType_MISSION_ATTACK;
            } else {
                if (unsafe { Target_Legal_155(self.NavCom) }) {
                    order = MissionType_MISSION_MOVE;
                } else {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_55)) as i32)
                        == (GameEnum_GAME_NORMAL as i32))
                        || ((*self.House).get_IsHuman() != 0)
                    {
                        order = MissionType_MISSION_GUARD;
                    } else {
                        order = MissionType_MISSION_GUARD;
                        if ((self.Mission as i32) == (MissionType_MISSION_GUARD as i32))
                            || ((self.Mission as i32) == (MissionType_MISSION_GUARD_AREA as i32))
                        {
                            return;
                        }
                        if !(!(self.Team).is_null()) {
                            if (((*self.House).IQ)
                                >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_46))
                                    .IQGuardArea))
                            {
                                if (unsafe {
                                    TechnoClass::Is_Weapon_Equipped((self as *mut UnitClass as *mut TechnoClass))
                                }) {
                                    order = MissionType_MISSION_GUARD_AREA;
                                }
                            }
                        }
                    }
                }
            }
        }
        (unsafe { MissionClass::Assign_Mission((self as *mut UnitClass as *mut MissionClass), order) });
    }
pub unsafe fn Find_LZ(this: *mut Self) {
        (unsafe { UnitClass::Validate((this).cast_const()) });
        let mut cell: i16 = 0_i16;
        if (((unsafe { UnitClass::to_UnitType(&raw const (*this)) }) as i32)
            == (UnitType_UNIT_HOVER as i32))
        {
            if ((!((*this).get_IsRotating() != 0))
                && (unsafe { RadioClass::Is_Something_Attached((this as *mut RadioClass)) }))
                && (!(unsafe { Target_Legal_155((*this).NavCom) }))
            {
                cell = (unsafe {
                    MapClass::Calculated_Cell(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)),
                        SourceType_SOURCE_BEACH,
                        (*(*(*this).House).Class).House,
                    )
                });
                (unsafe {
                    TechnoClass::Assign_Destination((this as *mut TechnoClass), (unsafe { As_Target_157(cell) }))
                });
            }
        }
    }
pub unsafe fn Unload_Hovercraft_Process(this: *mut Self) -> bool {
        (unsafe { UnitClass::Validate((this).cast_const()) });
        let mut unloaded: bool = false;
        let mut unit: *mut FootClass = std::ptr::null_mut();
        let mut cell: i16 = 0_i16;
        if ((*this).get_IsTethered() != 0) || ((*this).get_IsRotating() != 0) {
            return (false);
        }
        if (unsafe { RadioClass::Is_Something_Attached((this as *mut RadioClass)) }) {
            if !(unsafe { Target_Legal_155((*this).NavCom) }) {
                cell = (unsafe {
                    Coord_Cell_112(
                        ((unsafe {
                            let _coord: u32 = (*this).Coord;
                            let _facing: FacingType = (unsafe {
                                Dir_Facing_130(
                                    (unsafe {
                                        FacingClass::Current(&raw const (*this).PrimaryFacing)
                                    }),
                                )
                            });
                            Adjacent_Cell_139(_coord, _facing)
                        }) as u32),
                    )
                });
                unit = ((unsafe { TechnoClass::Attached_Object((this as *mut TechnoClass)) }) as *mut FootClass);
                (unsafe { TechnoClass::Mark((this as *mut TechnoClass), MarkType_MARK_UP) });
                if (unsafe {
                    MapClass::In_Radar_9(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)),
                        cell,
                    )
                }) && (!(!(unsafe {
                    CellClass::Cell_Unit(
                        &raw const (*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)),
                                cell,
                            )
                        })),
                    )
                })
                .is_null()))
                {
                    if (((unsafe {
                        TechnoClass::Can_Enter_Cell(&raw const (*( unit as *const TechnoClass)),
                            cell,
                            FacingType_FACING_NONE,
                        )
                    }) as i32)
                        == (MoveType_MOVE_OK as i32))
                    {
                        let mut count: i32 = 0;
                        let mut first: bool = true;
                        let mut secondary: *mut FootClass = std::ptr::null_mut();
                        'loop_: while !(unsafe { TechnoClass::Attached_Object((this as *mut TechnoClass)) }).is_null() {
                            let mut u: *mut FootClass =
                                ((unsafe { TechnoClass::Detach_Object((this as *mut TechnoClass)) }) as *mut FootClass);
                            if (!(first)) && (!(!(secondary).is_null())) {
                                secondary = u;
                            }
                            first = false;
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_45))
                                .postfix_inc();
                            if (unsafe {
                                ObjectClass::Unlimbo_9(&raw mut (*( u as *mut ObjectClass)),
                                    (unsafe {
                                        Coord_Add_128(
                                            ((((*this).Coord as i64) & (4278255360_i64)) as u32),
                                            ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut StoppingCoordAbs_83,
                                            ))[(count) as usize]
                                                as i32),
                                        )
                                    }),
                                    DirType_DIR_N,
                                )
                            }) {
                                (unsafe {
                                    MissionClass::Assign_Mission(&raw mut (*( u as *mut MissionClass)),
                                        MissionType_MISSION_MOVE,
                                    )
                                });
                                (*u).NavCom = (unsafe { As_Target_157(cell) });
                                (*u).Path[(0) as usize] = (unsafe {
                                    Dir_Facing_130(
                                        (unsafe {
                                            FacingClass::Current(&raw const (*u).PrimaryFacing)
                                        }),
                                    )
                                });
                                (*u).Path[(1) as usize] = FacingType_FACING_NONE;
                                (unsafe { FootClass::Set_Speed(&raw mut (*( u as *mut FootClass)), 128) });
                                (*u).set_IsUnloading( (true as u32));
                                (unsafe { FootClass::Look(&raw mut (*( u as *mut FootClass)), false) });
                            } else {
                                {
                                    let mut __p = u;
                                    if !__p.is_null() {

                                        ::std::mem::drop(Box::from_raw(__p))
                                    }
                                };
                            }
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_45))
                                .postfix_dec();
                            count.postfix_inc();
                        }
                        if !(secondary).is_null() {
                            unit = secondary;
                        }
                        if ((unsafe {
                            TechnoClass::Transmit_Message_52((this as *mut TechnoClass),
                                RadioMessageType_RADIO_HELLO,
                                (unit as *mut TechnoClass),
                            )
                        }) == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            (unsafe {
                                TechnoClass::Transmit_Message_20((this as *mut TechnoClass),
                                    RadioMessageType_RADIO_UNLOAD,
                                )
                            });
                        }
                        (unsafe { TechnoClass::Mark((this as *mut TechnoClass), MarkType_MARK_DOWN) });
                        (unsafe {
                            MapClass_LayerRecorder::Sort(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41))
                                    .Layer[(0) as usize],
                            )
                        });
                        (unsafe {
                            MapClass_LayerRecorder::Sort(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41))
                                    .Layer[(0) as usize],
                            )
                        });
                        (unsafe {
                            MapClass_LayerRecorder::Sort(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41))
                                    .Layer[(0) as usize],
                            )
                        });
                        return (false);
                    } else {
                        (unsafe { TechnoClass::Mark((this as *mut TechnoClass), MarkType_MARK_DOWN) });
                        return (false);
                    }
                }
                (unsafe { TechnoClass::Mark((this as *mut TechnoClass), MarkType_MARK_DOWN) });
            }
        } else {
            return (true);
        }
        return (unloaded);
    }
pub unsafe fn Goto_Clear_Spot(this: *mut Self) -> bool {
        (unsafe { UnitClass::Validate((this).cast_const()) });
        (unsafe { TechnoClass::Mark((this as *mut TechnoClass), MarkType_MARK_UP) });
        if (!(unsafe { Target_Legal_155((*this).NavCom) }))
            && (unsafe {
                TechnoTypeClass::Legal_Placement(
                    &raw const (*(unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_CONST) } as *const TechnoTypeClass)),
                    (unsafe {
                        Coord_Cell_112(
                            ((unsafe {
                                Adjacent_Cell_139(
                                    (unsafe { ObjectClass::Center_Coord((this as *mut ObjectClass)) }),
                                    FacingType_FACING_NW,
                                )
                            }) as u32),
                        )
                    }),
                )
            })
        {
            (unsafe { TechnoClass::Mark((this as *mut TechnoClass), MarkType_MARK_DOWN) });
            return (true);
        }
        if !(unsafe { Target_Legal_155((*this).NavCom) }) {
            let mut offset_index: i32 = (unsafe {
                Random_Pick_125(
                    0,
                    (*_offset_count_166_get_mut()),
                )
            });
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (*_offset_count_166_get_mut()))
                {
                    'for_body: {
                        let mut cell: i16 = ((((unsafe { Coord_Cell_112((*this).Coord) }) as i32)
                            + ((*_offsets_167_get_mut())
                                [(offset_index.postfix_inc()) as usize]))
                            as i16);
                        if ((offset_index)
                            >= (*_offset_count_166_get_mut()))
                            || (((*_offsets_167_get_mut())
                                [(offset_index) as usize])
                                == (0))
                        {
                            offset_index = 0;
                        }
                        if (unsafe {
                            TechnoTypeClass::Legal_Placement(
                                &raw const (*(unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_CONST) } as *const TechnoTypeClass)),
                                cell,
                            )
                        }) {
                            (unsafe {
                                TechnoClass::Assign_Destination((this as *mut TechnoClass),
                                    (unsafe { As_Target_157(cell) }),
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
            }
        }
        (unsafe { TechnoClass::Mark((this as *mut TechnoClass), MarkType_MARK_DOWN) });
        return (false);
    }
pub unsafe fn Try_To_Deploy(this: *mut Self) -> bool {
        (unsafe { UnitClass::Validate((this).cast_const()) });
        if (!(unsafe { Target_Legal_155((*this).NavCom) })) && (!((*this).get_IsRotating() != 0)) {
            if (((unsafe { UnitClass::to_UnitType(&raw const (*this)) }) as i32)
                == (UnitType_UNIT_MCV as i32))
            {
                (unsafe { TechnoClass::Mark((this as *mut TechnoClass), MarkType_MARK_UP) });
                if !(unsafe {
                    TechnoTypeClass::Legal_Placement(
                        &raw const (*(unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_CONST) } as *const TechnoTypeClass)),
                        (unsafe {
                            Coord_Cell_112(
                                ((unsafe {
                                    Adjacent_Cell_139(
                                        (unsafe { ObjectClass::Center_Coord((this as *mut ObjectClass)) }),
                                        FacingType_FACING_NW,
                                    )
                                }) as u32),
                            )
                        }),
                    )
                }) {
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_43))
                        == ((*this).House))
                    {
                        (unsafe { Speak_168(VoxType_VOX_DEPLOY) });
                    }
                    (unsafe { TechnoClass::Mark((this as *mut TechnoClass), MarkType_MARK_DOWN) });
                    (*this).set_IsDeploying( (false as u32));
                    return (false);
                }
                (unsafe { TechnoClass::Mark((this as *mut TechnoClass), MarkType_MARK_DOWN) });
                if (((unsafe { FacingClass::Current(&raw const (*this).PrimaryFacing) }) as i32)
                    != (DirType_DIR_SW as i32))
                {
                    (unsafe { FootClass::Do_Turn((this as *mut FootClass), DirType_DIR_SW) });
                    (*this).set_IsDeploying( (true as u32));
                    return (true);
                }
                (unsafe { TechnoClass::Mark((this as *mut TechnoClass), MarkType_MARK_UP) });
                let mut building: *mut BuildingClass = {
                    let mut __p: *mut BuildingClass = Box::leak(Box::new(std::mem::zeroed()));
                    BuildingClass::construct_1(
                        __p,
                        StructType_STRUCT_CONST,
                        (*(*(*this).House).Class).House,
                    );
                    __p
                };
                if !(building).is_null() {
                    if (unsafe {
                        BuildingClass::Unlimbo(
                            &raw mut (*building),
                            ((unsafe { Adjacent_Cell_139((*this).Coord, FacingType_FACING_NW) })
                                as u32),
                        )
                    }) {
                        (unsafe { TechnoClass::Revealed(&raw mut (*( building as *mut TechnoClass)), (*this).House) });
                        let mut ratio: i32 = ((unsafe { TechnoClass::Health_Ratio((this as *mut TechnoClass)) }) as i32);
                        (*building).Strength = ((unsafe {
                            Fixed_To_Cardinal_127(((*(*building).Class).MaxStrength as i32), ratio)
                        }) as i16);
                        (unsafe { (*this).Stun() });
                        (unsafe { AbstractClass::Delete_This((this as *mut AbstractClass)) });
                        return (true);
                    } else {
                        {
                            let mut __p = building;
                            if !__p.is_null() {

                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                }
                (unsafe { TechnoClass::Mark((this as *mut TechnoClass), MarkType_MARK_DOWN) });
                (*this).set_IsDeploying( (false as u32));
            }
        }
        return (false);
    }
unsafe fn Per_Cell_Process(&mut self, center: bool) {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        let mut cell: i16 = (unsafe { Coord_Cell_112(self.Coord) });
        let mut whom: *mut TechnoClass = std::ptr::null_mut();
        let mut house: HousesType = (0 as c_char);
        whom = (unsafe { RadioClass::Contact_With_Whom((self as *mut UnitClass as *mut RadioClass)) });
        if ((self.get_IsTethered() != 0) && (!(whom).is_null())) && (center) {
            if (((unsafe { AbstractClass::What_Am_I(&raw const (*( whom as *const AbstractClass))) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32))
                && ((self.Mission as i32) == (MissionType_MISSION_ENTER as i32))
            {
                if ((whom as *mut BuildingClass) == (unsafe {
                        CellClass::Cell_Building(
                            &raw const (*(unsafe {
                                MapClass::operator_index_2(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_41,
                                    )),
                                    cell,
                                )
                            })),
                        )
                    }))
                {
                    'switch: {
                        match {
                            (unsafe {
                                TechnoClass::Transmit_Message_52((self as *mut UnitClass as *mut TechnoClass),
                                    RadioMessageType_RADIO_IM_IN,
                                    whom,
                                )
                            })
                        } {
                            __v if __v == (RadioMessageType_RADIO_ROGER as i32) => {
                                break 'switch;
                            }
                            __v if __v == (RadioMessageType_RADIO_ATTACH as i32) => {
                                (unsafe {
                                    TechnoClass::Mark((self as *mut UnitClass as *mut TechnoClass), MarkType_MARK_UP)
                                });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialFlag_81)) =
                                    true;
                                (unsafe { self.Limbo() });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialFlag_81)) =
                                    false;
                                (unsafe {
                                    TechnoClass::Attach(&raw mut (*( whom as *mut TechnoClass)), (self as *mut UnitClass as *mut ObjectClass))
                                });
                                return;
                            }
                            _ => {
                                (unsafe { TechnoClass::Scatter((self as *mut UnitClass as *mut TechnoClass), 0_u32, true, false) });
                                break 'switch;
                            }
                        }
                    };
                }
            }
        }
        if (((self.get_IsTethered() != 0) && (center))
            && (((self.Mission as i32) != (MissionType_MISSION_ENTER as i32))
                || ((!((unsafe { TechnoClass::As_Techno_15(self.NavCom, true) }).is_null()))
                    && ((unsafe { RadioClass::Contact_With_Whom((self as *mut UnitClass as *mut RadioClass)) })
                        != (unsafe { TechnoClass::As_Techno_15(self.NavCom, true) })))))
            && ((self.Mission as i32) != (MissionType_MISSION_UNLOAD as i32))
        {
            if (!((unsafe {
                CellClass::Cell_Building(
                    &raw const (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)),
                            cell,
                        )
                    })),
                )
            })
            .is_null()))
                && (!(unsafe { Target_Legal_155(self.NavCom) }))
            {
                (unsafe { TechnoClass::Scatter((self as *mut UnitClass as *mut TechnoClass), 0_u32, true, true) });
            } else {
                let mut contact: *mut TechnoClass =
                    (unsafe { RadioClass::Contact_With_Whom((self as *mut UnitClass as *mut RadioClass)) });
                if ((unsafe {
                    TechnoClass::Transmit_Message_20((self as *mut UnitClass as *mut TechnoClass),
                        RadioMessageType_RADIO_UNLOADED,
                    )
                }) == (RadioMessageType_RADIO_RUN_AWAY as i32))
                {
                    if (((((unsafe {
                        UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass)))
                    }) as i32)
                        == (UnitType_UNIT_HARVESTER as i32))
                        && (!(contact).is_null()))
                        && (((unsafe { AbstractClass::What_Am_I(&raw const (*( contact as *const AbstractClass))) }) as i32)
                            == (RTTIType_RTTI_BUILDING as i32)))
                        && (unsafe {
                            BuildingClass::operator_ne(
                                &raw const (*(contact as *mut BuildingClass)),
                                StructType_STRUCT_REPAIR,
                            )
                        })
                    {
                        (unsafe {
                            MissionClass::Assign_Mission((self as *mut UnitClass as *mut MissionClass),
                                MissionType_MISSION_HARVEST,
                            )
                        });
                    } else if !(unsafe { Target_Legal_155(self.NavCom) }) {
                        (unsafe { TechnoClass::Scatter((self as *mut UnitClass as *mut TechnoClass), 0_u32, true, false) });
                    }
                } else {
                    if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                        as i32)
                        == (UnitType_UNIT_HARVESTER as i32))
                    {
                        if (unsafe { Target_Legal_155(self.ArchiveTarget) }) {
                            (unsafe {
                                MissionClass::Assign_Mission((self as *mut UnitClass as *mut MissionClass),
                                    MissionType_MISSION_HARVEST,
                                )
                            });
                            (unsafe {
                                let _destination: u16 = self.ArchiveTarget;
                                TechnoClass::Assign_Destination((self as *mut UnitClass as *mut TechnoClass),
                                    _destination,
                                )
                            });
                            self.ArchiveTarget = (0_u16);
                        } else {
                            if !(unsafe { Target_Legal_155(self.NavCom) }) {
                                (unsafe { TechnoClass::Scatter((self as *mut UnitClass as *mut TechnoClass), 0_u32, true, false) });
                            }
                        }
                    }
                }
            }
        }
        if (center) && (self.get_IsDeploying() != 0) {
            (unsafe { UnitClass::Try_To_Deploy((self as *mut UnitClass)) });
            if !(self.get_IsActive() != 0) {
                return;
            }
        }
        if ((center) && (self.get_IsALoaner() != 0))
            && (!(unsafe {
                MapClass::In_Radar_9(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)),
                    cell,
                )
            }))
        {
            if (self.get_IsReturning() != 0)
                || (!(unsafe { RadioClass::Is_Something_Attached((self as *mut UnitClass as *mut RadioClass)) }))
            {
                if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    == (UnitType_UNIT_GUNBOAT as i32))
                {
                    let mut cell: i16 = (unsafe { Coord_Cell_112(self.Coord) });
                    if ((unsafe { Cell_X_107(cell) })
                        <= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)).MapCellX))
                    {
                        (unsafe {
                            MissionClass::Assign_Mission((self as *mut UnitClass as *mut MissionClass),
                                MissionType_MISSION_HUNT,
                            )
                        });
                        (unsafe {
                            TechnoClass::Assign_Destination((self as *mut UnitClass as *mut TechnoClass),
                                (unsafe {
                                    As_Target_157(
                                        (unsafe {
                                            XY_Cell_109(
                                                (((*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_41,
                                                ))
                                                .MapCellX)
                                                    + ((*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Map_41,
                                                    ))
                                                    .MapCellWidth)),
                                                (unsafe { Cell_Y_108(cell) }),
                                            )
                                        }),
                                    )
                                }),
                            )
                        });
                        (unsafe { FootClass::Set_Speed((self as *mut UnitClass as *mut FootClass), 255) });
                        self.PrimaryFacing = {
                            let mut __v: FacingClass = std::mem::zeroed();
                            FacingClass::construct_1(&raw mut __v, DirType_DIR_E);
                            __v
                        };
                    } else {
                        (unsafe {
                            MissionClass::Assign_Mission((self as *mut UnitClass as *mut MissionClass),
                                MissionType_MISSION_HUNT,
                            )
                        });
                        (unsafe {
                            TechnoClass::Assign_Destination((self as *mut UnitClass as *mut TechnoClass),
                                (unsafe {
                                    As_Target_157(
                                        (unsafe {
                                            XY_Cell_109(
                                                (((*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_41,
                                                ))
                                                .MapCellX)
                                                    - (1)),
                                                (unsafe { Cell_Y_108(cell) }),
                                            )
                                        }),
                                    )
                                }),
                            )
                        });
                        (unsafe { FootClass::Set_Speed((self as *mut UnitClass as *mut FootClass), 255) });
                        self.PrimaryFacing = {
                            let mut __v: FacingClass = std::mem::zeroed();
                            FacingClass::construct_1(&raw mut __v, DirType_DIR_W);
                            __v
                        };
                    }
                    (unsafe { TechnoClass::Mark((self as *mut UnitClass as *mut TechnoClass), MarkType_MARK_DOWN) });
                } else {
                    (unsafe { TechnoClass::Mark((self as *mut UnitClass as *mut TechnoClass), MarkType_MARK_DOWN) });
                    (unsafe { self.Stun() });
                    (unsafe { AbstractClass::Delete_This((self as *mut UnitClass as *mut AbstractClass)) });
                    return;
                }
            }
        }
        (unsafe {
            let _cell: i16 = (unsafe { Coord_Cell_112(self.Coord) });
            FootClass::Overrun_Square((self as *mut UnitClass as *mut FootClass), _cell, false)
        });
        if (self.get_IsPlanningToLook() != 0) {self.set_IsPlanningToLook( (false as u32));
            (unsafe { self.Look(false) });
        } else {
            (unsafe { self.Look(true) });
        }
        if center {
            (unsafe { MissionClass::Commence((self as *mut UnitClass as *mut MissionClass)) });
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_80)).get_IsDefenderAdvantage() != 0)
            && (!(unsafe { Target_Legal_155(self.NavCom) })))
            && ((self.Path[(0) as usize] as i32) == (FacingType_FACING_NONE as i32))
        {
            if ((((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_MLRS as i32))
                || (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    == (UnitType_UNIT_ARTY as i32)))
                || (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    == (UnitType_UNIT_MSAM as i32))
            {
                self.Arm = (((unsafe { TechnoClass::Rearm_Delay((self as *mut UnitClass as *mut TechnoClass), false) })
                    * (2)) as u8);
            }
        }
        if (center) && ((self.Flagged as i32) == (HousesType_HOUSE_NONE as i32)) {
            if ((*(unsafe {
                MapClass::operator_index_2(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)),
                    cell,
                )
            })).get_IsFlagged()
                != 0)
                && (!(unsafe {
                    HouseClass::Is_Ally_10(
                        &raw const (*(self.House).cast_const()),
                        (*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)),
                                cell,
                            )
                        }))
                        .Owner,
                    )
                }))
            {
                (unsafe {
                    HouseClass::Flag_Attach_20(
                        &raw mut (*(unsafe {
                            HouseClass::As_Pointer(
                                (*(unsafe {
                                    MapClass::operator_index_2(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_41,
                                        )),
                                        cell,
                                    )
                                }))
                                .Owner,
                            )
                        })),
                        (self as *mut UnitClass),
                    )
                });
            }
        }
        if ((self.Flagged as i32) != (HousesType_HOUSE_NONE as i32)) {
            if (!(self.get_IsOwnedByPlayer() != 0))
                && ((self.Flagged as i32)
                    == ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_43))).Class)
                        .House as i32))
            {
                (unsafe {
                    let _house: *mut HouseClass = self.House;
                    let _cell: i16 = (unsafe { Coord_Cell_112(self.Coord) });
                    let _sightrange: i32 = (*self.Class).SightRange;
                    MapClass::Sight_From(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)),
                        _house,
                        _cell,
                        _sightrange,
                        true,
                    )
                });
            }
            if ((cell as i32)
                == ((*(unsafe { HouseClass::As_Pointer((unsafe { self.Owner() })) })).FlagHome
                    as i32))
                && (center)
            {
                house = self.Flagged;
                (unsafe {
                    HouseClass::Flag_Remove_23(
                        &raw mut (*(unsafe { HouseClass::As_Pointer(house) })),
                        (unsafe { self.As_Target() }),
                        true,
                    )
                });
                (unsafe {
                    HouseClass::Flag_To_Die(&raw mut (*(unsafe { HouseClass::As_Pointer(house) })))
                });
            }
        }
        (unsafe { TarComClass::Per_Cell_Process((self as *mut UnitClass as *mut TarComClass), center) });
    }
unsafe fn Draw_It(&mut self, mut x: i32, mut y: i32, window: WindowNumberType) {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        let mut shapenum: i32 = 0_i32;
        let mut shapefile: *const c_void = std::ptr::null();
        let mut facing: i32 = (unsafe {
            Facing_To_32_133((unsafe { FacingClass::Current(&raw const self.PrimaryFacing) }))
        });
        let tfacing: i32 = (unsafe {
            Facing_To_32_133((unsafe { FacingClass::Current(&raw const self.SecondaryFacing) }))
        });
        let mut shapestart: i32 = 0_i32;
        let mut xx: i32 = 0_i32;
        let mut yy: i32 = 0_i32;
        shapefile = (unsafe { UnitTypeClass::Get_Image_Data(&raw const (*self.Class)) });
        if !(!(shapefile).is_null()) {
            return;
        }
        let is_hidden: bool =
            (((unsafe { TechnoClass::Visual_Character((self as *mut UnitClass as *mut TechnoClass), false) }) as i32)
                == (VisualType_VISUAL_HIDDEN as i32))
                && ((window as i32) != (WindowNumberType_WINDOW_VIRTUAL as i32));
        if !(is_hidden) {
            if ((*self.Class).get_IsPieceOfEight() != 0) {
                facing = ((unsafe {
                    Dir_Facing_130((unsafe { FacingClass::Current(&raw const self.PrimaryFacing) }))
                }) as i32);
            }
            xx = x;
            yy = y;
            'switch: {
                match {
                    ((unsafe {
                        Dir_Facing_130(
                            (unsafe { FacingClass::Current(&raw const self.PrimaryFacing) }),
                        )
                    }) as i32)
                } {
                    __v if __v == (FacingType_FACING_NE as i32)
                        || __v == (FacingType_FACING_E as i32)
                        || __v == (FacingType_FACING_SE as i32) =>
                    {
                        shapenum =
                            (((*std::cell::LazyCell::force_mut(&mut *&raw mut BodyShape_25))
                                [(tfacing) as usize])
                                + (96));
                        shapestart = 0;
                        break 'switch;
                    }
                    _ => {
                        shapenum = (*std::cell::LazyCell::force_mut(&mut *&raw mut BodyShape_25))
                            [(tfacing) as usize];
                        shapestart = 6;
                        xx += 4;
                        break 'switch;
                    }
                }
            };
            if ((*self.Class).get_IsChunkyShape() != 0) {
                if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    == (UnitType_UNIT_GUNBOAT as i32))
                {
                    if ((window as i32) != (WindowNumberType_WINDOW_VIRTUAL as i32)) {
                        (unsafe {
                            let _object: *const ObjectClass = (self as *const UnitClass as *const ObjectClass);
                            let _shapenum: i32 = ((shapestart)
                                + ((unsafe {
                                    TechnoClass::Fetch_Stage((self as *mut UnitClass as *mut TechnoClass))
                                }) % (6)));
                            CC_Draw_Shape_134(
                                _object,
                                c"WAKE".as_ptr(),
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut WakeShapes_34))
                                    .as_ptr()
                                    as *const c_void),
                                _shapenum,
                                ((xx) - (1)),
                                ((yy) + (3)),
                                window,
                                ((1) | (2)),
                                std::ptr::null(),
                                0,
                                0,
                            )
                        });
                    }
                    if ((unsafe { TechnoClass::Health_Ratio((self as *mut UnitClass as *mut TechnoClass)) })
                        < (128_u32))
                    {
                        shapenum += 32;
                    }
                    if ((unsafe { TechnoClass::Health_Ratio((self as *mut UnitClass as *mut TechnoClass)) }) < (64_u32))
                    {
                        shapenum += 32;
                    }
                } else {
                    shapenum = 0;
                }
            } else {
                if (((self.get_IsHarvesting() != 0)
                    && (!((unsafe { FacingClass::Is_Rotating(&raw const self.PrimaryFacing) })
                        != 0)))
                    && (!(self.NavCom != 0)))
                    && (!(self.get_IsDriving() != 0))
                {
                    shapenum = (((32)
                        + (((((*std::cell::LazyCell::force_mut(&mut *&raw mut BodyShape_25))
                            [(facing) as usize])
                            + (2))
                            / (4))
                            * (4)))
                        + ((*_hstage_135_get_mut())
                            [(((unsafe { TechnoClass::Fetch_Stage((self as *mut UnitClass as *mut TechnoClass)) })
                                as usize)
                                .wrapping_rem(
                                    (::std::mem::size_of::<[c_char; 6]>() as usize),
                                ))] as i32));
                } else {
                    shapenum = (*std::cell::LazyCell::force_mut(&mut *&raw mut BodyShape_25))
                        [(facing) as usize];
                    if ((*self.Class).get_IsAnimating() != 0) {
                        shapenum = (unsafe { TechnoClass::Fetch_Stage((self as *mut UnitClass as *mut TechnoClass)) });
                    }
                    if ((*self.Class).get_IsPieceOfEight() != 0) {
                        shapenum = 0;
                        let numshapes: i32 = if (((self.get_IsDriving() != 0)
                            || (((unsafe {
                                UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass)))
                            }) as i32)
                                == (UnitType_UNIT_TREX as i32)))
                            || (((unsafe {
                                UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass)))
                            }) as i32)
                                == (UnitType_UNIT_RAPT as i32)))
                        {
                            8
                        } else {
                            12
                        };
                        if (facing != 0) {
                            shapenum =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut BodyShape_25))
                                    [((24) + (facing)) as usize];
                        }
                        if (self.get_IsDriving() != 0) {
                            shapenum = ((((unsafe {
                                TechnoClass::Fetch_Stage((self as *mut UnitClass as *mut TechnoClass))
                            }) % (numshapes))
                                + (16))
                                + ((shapenum) * (numshapes)));
                        } else if (self.get_IsFiring() != 0) {
                            shapenum = ((((unsafe {
                                TechnoClass::Fetch_Stage((self as *mut UnitClass as *mut TechnoClass))
                            }) % (numshapes))
                                + (80))
                                + ((shapenum) * (numshapes)));
                        }
                    } else {
                        if (!(unsafe { TechnoClass::Is_Door_Closed((self as *mut UnitClass as *mut TechnoClass)) }))
                            && ((((unsafe {
                                FacingClass::to_DirType(&raw const self.PrimaryFacing)
                            }) as i32)
                                == (DirType_DIR_NW as i32))
                                || (((unsafe {
                                    FacingClass::to_DirType(&raw const self.PrimaryFacing)
                                }) as i32)
                                    == (DirType_DIR_NE as i32)))
                        {
                            if (((unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) })
                                as i32)
                                == (DirType_DIR_NE as i32))
                            {
                                shapenum = 32;
                            } else {
                                if (((unsafe {
                                    FacingClass::to_DirType(&raw const self.PrimaryFacing)
                                }) as i32)
                                    == (DirType_DIR_NW as i32))
                                {
                                    shapenum = 35;
                                }
                            }
                            shapenum +=
                                (unsafe { TechnoClass::Door_Stage((self as *mut UnitClass as *mut TechnoClass)) });
                        }
                    }
                }
            }
            if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_ARTY as i32))
                && (self.get_IsInRecoilState() != 0)
            {
                (unsafe {
                    Recoil_Adjust_136(
                        (unsafe { FacingClass::Current(&raw const self.PrimaryFacing) }),
                        &mut x,
                        &mut y,
                    )
                });
            }
            (unsafe {
                TechnoClass::Techno_Draw_Object((self as *mut UnitClass as *mut TechnoClass),
                    shapefile,
                    shapenum,
                    x,
                    y,
                    window,
                )
            });
            if (((*self.Class).get_IsChunkyShape() != 0)
                && (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    == (UnitType_UNIT_GUNBOAT as i32)))
                && ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32))
            {
                (unsafe {
                    let _object: *const ObjectClass = (self as *const UnitClass as *const ObjectClass);
                    let _shapenum: i32 = ((shapestart)
                        + ((unsafe { TechnoClass::Fetch_Stage((self as *mut UnitClass as *mut TechnoClass)) }) % (6)));
                    CC_Draw_Shape_134(
                        _object,
                        c"WAKE".as_ptr(),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut WakeShapes_34)).as_ptr()
                            as *const c_void),
                        _shapenum,
                        ((xx) - (1)),
                        ((yy) + (3)),
                        window,
                        ((1) | (2)),
                        std::ptr::null(),
                        0,
                        0,
                    )
                });
            }
            if ((*self.Class).get_IsRadarEquipped() != 0) {
                shapenum =
                    ((32) + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_22)) % (32)));
                (unsafe {
                    TechnoClass::Techno_Draw_Object((self as *mut UnitClass as *mut TechnoClass),
                        shapefile,
                        shapenum,
                        x,
                        ((y) - (5)),
                        window,
                    )
                });
            }
            if (!((*self.Class).get_IsChunkyShape() != 0)) && ((*self.Class).get_IsTurretEquipped() != 0) {
                let mut x1: i32 = x;
                let mut y1: i32 = y;
                shapenum = (((*std::cell::LazyCell::force_mut(&mut *&raw mut BodyShape_25))
                    [(tfacing) as usize])
                    + (32));
                if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    == (UnitType_UNIT_MSAM as i32))
                {
                    if ((self.Ammo) == (0)) {
                        shapenum += 64;
                    }
                    if ((self.Ammo) == (1)) {
                        shapenum += 32;
                    }
                }
                if (self.get_IsInRecoilState() != 0) {
                    (unsafe {
                        Recoil_Adjust_136(
                            (unsafe { FacingClass::Current(&raw const self.SecondaryFacing) }),
                            &mut x1,
                            &mut y1,
                        )
                    });
                }
                if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    == (UnitType_UNIT_MSAM as i32))
                    || (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                        as i32)
                        == (UnitType_UNIT_MLRS as i32))
                {
                    (unsafe {
                        Turret_Adjust_137(
                            (unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) }),
                            &mut x1,
                            &mut y1,
                        )
                    });
                }
                if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                    as i32)
                    == (UnitType_UNIT_JEEP as i32))
                    || (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                        as i32)
                        == (UnitType_UNIT_BUGGY as i32))
                {
                    y1 -= 4;
                }
                (unsafe {
                    TechnoClass::Techno_Draw_Object((self as *mut UnitClass as *mut TechnoClass),
                        shapefile,
                        shapenum,
                        x1,
                        y1,
                        window,
                    )
                });
            }
            if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_HOVER as i32))
                && (unsafe { RadioClass::Is_Something_Attached((self as *mut UnitClass as *mut RadioClass)) })
            {
                let mut u: *mut TechnoClass =
                    (unsafe { TechnoClass::Attached_Object((self as *mut UnitClass as *mut TechnoClass)) });
                let mut counter: i32 = 0;
                'loop_: while true {
                    let mut x1: i32 = 0_i32;
                    let mut y1: i32 = 0_i32;
                    if (unsafe {
                        MapClass::Coord_To_Pixel(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)),
                            (unsafe {
                                Coord_Add_128(
                                    (unsafe { Coord_Add_128(self.Coord, -8323200_i32) }),
                                    ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut StoppingCoordAbs_83,
                                    ))[(counter.postfix_inc()) as usize]
                                        as i32),
                                )
                            }),
                            &mut x1,
                            &mut y1,
                        )
                    }) {
                        (unsafe { TechnoClass::Draw_It(&raw mut (*( u as *mut TechnoClass)), x1, y1, window) });
                    }
                    if !(!((*u).Next).is_null()) {
                        break;
                    }
                    u = ((*u).Next as *mut TechnoClass);
                }
            }
        }
        if ((self.Flagged as i32) != (HousesType_HOUSE_NONE as i32)) {
            shapefile = (unsafe { MixFileClass::Retrieve(c"FLAGFLY.SHP".as_ptr()) });
            let flag_x: i32 = (((x) + ((24) / (2))) - (2));
            let flag_y: i32 =
                (((y) + (((3) * (24)) / (4))) - (unsafe { Get_Build_Frame_Height_138(shapefile) }));
            (unsafe {
                let _object: *const ObjectClass = (self as *const UnitClass as *const ObjectClass);
                let _fadingdata: *const c_void = (unsafe {
                    HouseClass::Remap_Table(
                        &raw mut (*(unsafe { HouseClass::As_Pointer(self.Flagged) })),
                        false,
                        false,
                    )
                });
                let _remapcolor: i32 = (self.Flagged as i32);
                CC_Draw_Shape_134(
                    _object,
                    c"FLAGFLY".as_ptr(),
                    shapefile,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_22)) % (14)),
                    flag_x,
                    flag_y,
                    window,
                    (((1) | (2)) | (4)),
                    _fadingdata,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)).UnitShadow,
                    _remapcolor,
                )
            });
        }
        (unsafe { TechnoClass::Draw_It((self as *mut UnitClass as *mut TechnoClass), x, y, window) });
    }
pub unsafe fn Tiberium_Check(this: *mut Self, center: *mut i16, mut x: i32, mut y: i32) -> i32 {
        (unsafe { UnitClass::Validate((this).cast_const()) });
        if (((unsafe { Cell_X_107((*center)) }) + (x))
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)).MapCellX))
        {
            return (0);
        }
        if (((unsafe { Cell_X_107((*center)) }) + (x))
            >= (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)).MapCellX)
                + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)).MapCellWidth)))
        {
            return (0);
        }
        if (((unsafe { Cell_Y_108((*center)) }) + (y))
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)).MapCellY))
        {
            return (0);
        }
        if (((unsafe { Cell_Y_108((*center)) }) + (y))
            >= (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)).MapCellY)
                + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)).MapCellHeight)))
        {
            return (0);
        }
        (*center) = (unsafe {
            let _x: i32 = ((unsafe { Cell_X_107((*center)) }) + (x));
            let _y: i32 = ((unsafe { Cell_Y_108((*center)) }) + (y));
            XY_Cell_109(_x, _y)
        });
        if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_55)) as i32)
            != (GameEnum_GAME_NORMAL as i32))
            || ((!((*this).get_IsOwnedByPlayer() != 0))
                || (unsafe {
                    CellClass::Is_Visible(
                        &raw const (*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)),
                                (*center),
                            )
                        })),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_43)),
                    )
                })))
        {
            if (!(!(unsafe {
                CellClass::Cell_Techno(
                    &raw const (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)),
                            (*center),
                        )
                    })),
                )
            })
            .is_null()))
                && (((unsafe {
                    CellClass::Land_Type(
                        &raw const (*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)),
                                (*center),
                            )
                        })),
                    )
                }) as i32)
                    == (LandType_LAND_TIBERIUM as i32))
            {
                return (((*(unsafe {
                    MapClass::operator_index_2(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)),
                        (*center),
                    )
                }))
                .OverlayData as i32)
                    + (1));
            }
        }
        return (0);
    }
pub unsafe fn Goto_Tiberium(this: *mut Self) -> bool {
        (unsafe { UnitClass::Validate((this).cast_const()) });
        if !(unsafe { Target_Legal_155((*this).NavCom) }) {
            let mut center: i16 =
                (unsafe { Coord_Cell_112((unsafe { ObjectClass::Center_Coord((this as *mut ObjectClass)) })) });
            if (((unsafe {
                CellClass::Land_Type(
                    &raw const (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)),
                            center,
                        )
                    })),
                )
            }) as i32)
                == (LandType_LAND_TIBERIUM as i32))
            {
                return (true);
            } else {
                {
                    let mut radius: i32 = 1;
                    'loop_: while ((radius) < (64)) {
                        'for_body: {
                            let mut cell: i16 = center;
                            let mut bestcell: i16 = 0_i16;
                            let mut tiberium: i32 = 0;
                            let mut besttiberium: i32 = 0;
                            {
                                let mut x: i32 = -radius;
                                'loop__2: while ((x) <= (radius)) {
                                    'for_body_2: {
                                        let mut corner: [i32; 2] = [0_i32; 2];
                                        let mut corners: [[i32; 2]; 4] =
                                            [[x, -radius], [x, radius], [-radius, x], [radius, x]];
                                        {
                                            let mut i: i32 = 0;
                                            'loop__3: while ((i) < (3)) {
                                                'for_body_3: {
                                                    let mut j: i32 = ((i)
                                                        + ((unsafe { rand_169() })
                                                            / (((2147483647) / ((4) - (i)))
                                                                + (1))));
                                                    {
                                                        let mut __tmp_4 = {
                                                            ((&mut corner as *mut [i32; 2])
                                                                as *mut c_void)
                                                        };
                                                        let mut __tmp_5 = {
                                                            ((&mut corners[(j) as usize]
                                                                as *mut [i32; 2])
                                                                as *const c_void)
                                                        };
                                                        if ::std::mem::size_of::<[i32; 2]>() != 0 {
                                                            ::std::ptr::copy_nonoverlapping(
                                                                __tmp_5,
                                                                __tmp_4,
                                                                ::std::mem::size_of::<[i32; 2]>(),
                                                            )
                                                        }
                                                        __tmp_4
                                                    };
                                                    {
                                                        let mut __tmp_6 = {
                                                            ((&mut corners[(j) as usize]
                                                                as *mut [i32; 2])
                                                                as *mut c_void)
                                                        };
                                                        let mut __tmp_7 = {
                                                            ((&mut corners[(i) as usize]
                                                                as *mut [i32; 2])
                                                                as *const c_void)
                                                        };
                                                        if ::std::mem::size_of::<[i32; 2]>() != 0 {
                                                            ::std::ptr::copy_nonoverlapping(
                                                                __tmp_7,
                                                                __tmp_6,
                                                                ::std::mem::size_of::<[i32; 2]>(),
                                                            )
                                                        }
                                                        __tmp_6
                                                    };
                                                    {
                                                        let mut __tmp_8 = {
                                                            ((&mut corners[(i) as usize]
                                                                as *mut [i32; 2])
                                                                as *mut c_void)
                                                        };
                                                        let mut __tmp_9 = {
                                                            (corner.as_mut_ptr()
                                                                as *const c_void)
                                                        };
                                                        if ::std::mem::size_of::<[i32; 2]>() != 0 {
                                                            ::std::ptr::copy_nonoverlapping(
                                                                __tmp_9,
                                                                __tmp_8,
                                                                ::std::mem::size_of::<[i32; 2]>(),
                                                            )
                                                        }
                                                        __tmp_8
                                                    };
                                                }
                                                i.postfix_inc();
                                            }
                                        }
                                        cell = center;
                                        tiberium = (unsafe {
                                            let _x: i32 = corners[(0) as usize][(0) as usize];
                                            let _y: i32 = corners[(0) as usize][(1) as usize];
                                            UnitClass::Tiberium_Check(this, &mut cell, _x, _y)
                                        });
                                        if ((tiberium) > (besttiberium)) {
                                            bestcell = cell;
                                            besttiberium = tiberium;
                                        }
                                        cell = center;
                                        tiberium = (unsafe {
                                            let _x: i32 = corners[(1) as usize][(0) as usize];
                                            let _y: i32 = corners[(1) as usize][(1) as usize];
                                            UnitClass::Tiberium_Check(this, &mut cell, _x, _y)
                                        });
                                        if ((tiberium) > (besttiberium)) {
                                            bestcell = cell;
                                            besttiberium = tiberium;
                                        }
                                        cell = center;
                                        tiberium = (unsafe {
                                            let _x: i32 = corners[(2) as usize][(0) as usize];
                                            let _y: i32 = corners[(2) as usize][(1) as usize];
                                            UnitClass::Tiberium_Check(this, &mut cell, _x, _y)
                                        });
                                        if ((tiberium) > (besttiberium)) {
                                            bestcell = cell;
                                            besttiberium = tiberium;
                                        }
                                        cell = center;
                                        tiberium = (unsafe {
                                            let _x: i32 = corners[(3) as usize][(0) as usize];
                                            let _y: i32 = corners[(3) as usize][(1) as usize];
                                            UnitClass::Tiberium_Check(this, &mut cell, _x, _y)
                                        });
                                        if ((tiberium) > (besttiberium)) {
                                            bestcell = cell;
                                            besttiberium = tiberium;
                                        }
                                    }
                                    x.postfix_inc();
                                }
                            }
                            if (bestcell != 0) {
                                (unsafe {
                                    TechnoClass::Assign_Destination((this as *mut TechnoClass),
                                        (unsafe { As_Target_157(bestcell) }),
                                    )
                                });
                                return (false);
                            }
                        }
                        radius.postfix_inc();
                    }
                }
            }
        }
        return (false);
    }
unsafe fn Find_Best_Refinery(&self) -> *mut BuildingClass {
        if !((self.TiberiumUnloadRefinery).is_null()) {
            if (((((*self.TiberiumUnloadRefinery).House) == (self.House))
                && (!((*self.TiberiumUnloadRefinery).get_IsInLimbo() != 0)))
                && (((*self.TiberiumUnloadRefinery).Mission as i32)
                    != (MissionType_MISSION_DECONSTRUCTION as i32)))
                && (unsafe {
                    BuildingClass::operator_eq(
                        &raw const (*self.TiberiumUnloadRefinery),
                        StructType_STRUCT_REFINERY,
                    )
                })
            {
                return self.TiberiumUnloadRefinery;
            } else {
                (*(&raw const self.TiberiumUnloadRefinery).cast_mut()) = std::ptr::null_mut();
            }
        }
        return (unsafe {
            TechnoClass::Find_Docking_Bay((self as *const UnitClass as *const TechnoClass),
                StructType_STRUCT_REFINERY,
                false,
            )
        });
    }
pub unsafe fn Harvesting(this: *mut Self) -> bool {
        (unsafe { UnitClass::Validate((this).cast_const()) });
        let mut cell: i16 = (unsafe { Coord_Cell_112((*this).Coord) });
        let mut ptr: *mut CellClass = (&mut (*(unsafe {
            MapClass::operator_index_2(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)),
                cell,
            )
        })) as *mut CellClass);
        if (((unsafe { Target_Legal_155((*this).NavCom) })
            || (!((unsafe { TCountDownTimerClass::Expired(&raw const (*this).HarvestTimer) })
                != 0)))
            || ((*this).get_IsDriving() != 0))
            || ((*this).get_IsRotating() != 0)
        {
            return (true);
        }
        if (((unsafe { FootClass::Tiberium_Load_18((this as *mut FootClass)) }) as i32) < (256))
            && (((unsafe { CellClass::Land_Type(&raw const (*(ptr).cast_const())) }) as i32)
                == (LandType_LAND_TIBERIUM as i32))
        {
            let mut reducer: i32 = ((((*ptr).OverlayData as i32) % (6)) + (1));
            reducer = (unsafe {
                CellClass::Reduce_Tiberium(
                    &raw mut (*ptr),
                    (if ((reducer)
                        < ((*STEP_COUNT_31_get_mut())
                            - ((*this).Tiberium as i32)))
                    {
                        (reducer)
                    } else {
                        ((*STEP_COUNT_31_get_mut())
                            - ((*this).Tiberium as i32))
                    }),
                )
            });
            (*this).Tiberium = (((*this).Tiberium as i32) + reducer) as u8;
            (unsafe { TechnoClass::Set_Stage((this as *mut TechnoClass), 0) });
            (unsafe { TechnoClass::Set_Rate((this as *mut TechnoClass), 2) });
            (unsafe {
                let mut _arg0: TCountDownTimerClass = std::mem::zeroed();
                TCountDownTimerClass::construct(&raw mut _arg0, 15);
                (*this).HarvestTimer = _arg0;
            });
        } else {
            (unsafe { TechnoClass::Set_Stage((this as *mut TechnoClass), 0) });
            (unsafe { TechnoClass::Set_Rate((this as *mut TechnoClass), 0) });
            return (false);
        }
        return (true);
    }
unsafe fn Mission_Unload(&mut self) -> i32 {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        let mut dir: DirType = 0_u8;
        let mut cell: i16 = 0_i16;
        'switch: {
            match { ((*self.Class).Type as i32) } {
                __v if __v == (UnitType_UNIT_APC as i32) => {
                    'switch_2: {
                        match { (self.Status as i32) } {
                            __v if __v == (UnitMissionUnloadState_INITIAL_CHECK as i32) => {
                                dir = (unsafe {
                                    self.Desired_Load_Dir(std::ptr::null_mut(), &mut cell)
                                });
                                if ((unsafe { FootClass::How_Many((self as *mut UnitClass as *mut FootClass)) }) != 0)
                                    && ((cell as i32) != (0))
                                {
                                    (unsafe { FootClass::Do_Turn((self as *mut UnitClass as *mut FootClass), dir) });
                                    self.Status =
                                        (UnitMissionUnloadState_MANEUVERING as c_char);
                                    return (1);
                                } else {
                                    (unsafe {
                                        MissionClass::Assign_Mission((self as *mut UnitClass as *mut MissionClass),
                                            MissionType_MISSION_GUARD,
                                        )
                                    });
                                }
                                break 'switch_2;
                            }
                            __v if __v == (UnitMissionUnloadState_MANEUVERING as i32) => {
                                if !(self.get_IsRotating() != 0) {
                                    (unsafe { UnitClass::APC_Open_Door((self as *mut UnitClass)) });
                                    if (unsafe {
                                        TechnoClass::Is_Door_Opening((self as *mut UnitClass as *mut TechnoClass))
                                    }) {
                                        self.Status =
                                            (UnitMissionUnloadState_OPENING_DOOR as c_char);
                                        return (1);
                                    }
                                }
                                break 'switch_2;
                            }
                            __v if __v == (UnitMissionUnloadState_OPENING_DOOR as i32) => {
                                if (unsafe { TechnoClass::Is_Door_Open((self as *mut UnitClass as *mut TechnoClass)) })
                                {
                                    self.Status =
                                        (UnitMissionUnloadState_UNLOADING as c_char);
                                    return (1);
                                } else {
                                    if !(unsafe {
                                        TechnoClass::Is_Door_Opening((self as *mut UnitClass as *mut TechnoClass))
                                    }) {
                                        self.Status =
                                            (UnitMissionUnloadState_INITIAL_CHECK as c_char);
                                    }
                                }
                                break 'switch_2;
                            }
                            __v if __v == (UnitMissionUnloadState_UNLOADING as i32) => {
                                if ((unsafe { FootClass::How_Many((self as *mut UnitClass as *mut FootClass)) }) != 0)
                                {
                                    let passenger: *mut FootClass = (unsafe {
                                        TechnoClass::Detach_Object((self as *mut UnitClass as *mut TechnoClass))
                                    });
                                    if !(passenger).is_null() {
                                        let mut toface: DirType = (unsafe {
                                            operator_add_24(DirType_DIR_S, self.PrimaryFacing)
                                        });
                                        let mut placed: bool = false;
                                        {
                                            let mut face: FacingType = FacingType_FACING_N;
                                            'loop_: while ((face as i32)
                                                < (FacingType_FACING_COUNT as i32))
                                            {
                                                'for_body: {
                                                    let mut newface: DirType = (unsafe {
                                                        let _a: DirType = toface;
                                                        operator_add_2(_a, face)
                                                    });
                                                    let mut newcell: i16 = (unsafe {
                                                        Adjacent_Cell_156(
                                                            ((unsafe { Coord_Cell_112(self.Coord) })
                                                                as u32),
                                                            newface,
                                                        )
                                                    });
                                                    if (((unsafe {
                                                        TechnoClass::Can_Enter_Cell(&raw const (*( passenger as *const TechnoClass)),
                                                            newcell,
                                                            FacingType_FACING_NONE,
                                                        )
                                                    })
                                                        as i32)
                                                        == (MoveType_MOVE_OK as i32))
                                                    {
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut ScenarioInit_45,
                                                        ))
                                                        .postfix_inc();
                                                        (unsafe {
                                                            let _coord: u32 = (unsafe {
                                                                Coord_Move_113(
                                                                    self.Coord,
                                                                    (newface as i32),
                                                                    128,
                                                                )
                                                            });
                                                            let _dir: DirType = newface;
                                                            ObjectClass::Unlimbo_9(&raw mut (*( passenger as *mut ObjectClass)),
                                                                _coord,
                                                                _dir,
                                                            )
                                                        });
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut ScenarioInit_45,
                                                        ))
                                                        .postfix_dec();
                                                        (unsafe {
                                                            MissionClass::Assign_Mission(&raw mut (*( passenger as *mut MissionClass)),
                                                                MissionType_MISSION_MOVE,
                                                            )
                                                        });
                                                        (unsafe {
                                                            TechnoClass::Assign_Destination(&raw mut (*( passenger as *mut TechnoClass)),
                                                                (unsafe { As_Target_157(newcell) }),
                                                            )
                                                        });
                                                        placed = true;
                                                        break 'loop_;
                                                    }
                                                }
                                                (unsafe {
                                                    let _value: *mut FacingType = &mut face;
                                                    operator_post_inc_14(_value, 0)
                                                });
                                            }
                                        }
                                        if !(placed) {
                                            (unsafe {
                                                TechnoClass::Attach((self as *mut UnitClass as *mut TechnoClass),
                                                    (passenger as *mut ObjectClass),
                                                )
                                            });
                                            self.Status = (UnitMissionUnloadState_CLOSING_DOOR
                                                as c_char);
                                        } else {
                                            (unsafe {
                                                FootClass::Look(&raw mut (*( passenger as *mut FootClass)), false)
                                            });
                                        }
                                    }
                                } else {
                                    self.Status =
                                        (UnitMissionUnloadState_CLOSING_DOOR as c_char);
                                }
                                break 'switch_2;
                            }
                            __v if __v == (UnitMissionUnloadState_CLOSING_DOOR as i32) => {
                                if (unsafe { TechnoClass::Is_Door_Open((self as *mut UnitClass as *mut TechnoClass)) })
                                {
                                    (unsafe {
                                        UnitClass::APC_Close_Door((self as *mut UnitClass))
                                    });
                                }
                                if (unsafe {
                                    TechnoClass::Is_Door_Closed((self as *mut UnitClass as *mut TechnoClass))
                                }) {
                                    (unsafe {
                                        MissionClass::Assign_Mission((self as *mut UnitClass as *mut MissionClass),
                                            MissionType_MISSION_GUARD,
                                        )
                                    });
                                }
                                break 'switch_2;
                            }
                            _ => {}
                        }
                    };
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_MCV as i32) => {
                    'switch_3: {
                        match { (self.Status as i32) } {
                            __v if __v == 0 => {
                                self.Path[(0) as usize] = FacingType_FACING_NONE;
                                self.Status = (1 as c_char);
                                break 'switch_3;
                            }
                            __v if __v == 1 => {
                                if !(self.get_IsDriving() != 0) {
                                    (unsafe { UnitClass::Try_To_Deploy((self as *mut UnitClass)) });
                                    if (self.get_IsDeploying() != 0) {
                                        self.Status = (2 as c_char);
                                    } else {
                                        if (!((*self.House).get_IsHuman() != 0))
                                            && (((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut GameToPlay_55,
                                            ))
                                                as i32)
                                                != (GameEnum_GAME_NORMAL as i32))
                                        {
                                            (unsafe {
                                                MissionClass::Assign_Mission((self as *mut UnitClass as *mut MissionClass),
                                                    MissionType_MISSION_HUNT,
                                                )
                                            });
                                        } else {
                                            (unsafe {
                                                MissionClass::Assign_Mission((self as *mut UnitClass as *mut MissionClass),
                                                    MissionType_MISSION_GUARD,
                                                )
                                            });
                                        }
                                    }
                                }
                                break 'switch_3;
                            }
                            __v if __v == 2 => {
                                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_55))
                                    as i32)
                                    != (GameEnum_GAME_NORMAL as i32))
                                {
                                    if !(self.get_IsDeploying() != 0) {
                                        (unsafe {
                                            MissionClass::Assign_Mission((self as *mut UnitClass as *mut MissionClass),
                                                MissionType_MISSION_GUARD,
                                            )
                                        });
                                    }
                                }
                                break 'switch_3;
                            }
                            _ => {}
                        }
                    };
                    return (1);
                }
                __v if __v == (UnitType_UNIT_HOVER as i32) => {
                    'switch_4: {
                        match { (self.Status as i32) } {
                            __v if __v == 0 => {
                                if (unsafe {
                                    UnitClass::Unload_Hovercraft_Process((self as *mut UnitClass))
                                }) {
                                    self.Status = (1 as c_char);
                                }
                                break 'switch_4;
                            }
                            __v if __v == 1 => {
                                if !(self.Team).is_null() {
                                    (unsafe {
                                        let _unit: *mut UnitClass = (self as *mut UnitClass);
                                        TeamClass::Remove_2(&raw mut (*self.Team), _unit)
                                    });
                                }
                                (unsafe { FootClass::Exit_Map((self as *mut UnitClass as *mut FootClass)) });
                                break 'switch_4;
                            }
                            _ => {}
                        }
                    };
                    break 'switch;
                }
                _ => {}
            }
        };
        return (15);
    }
pub unsafe fn Mission_Harvest(&mut self) -> i32 {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        if !((*self.Class).get_IsToHarvest() != 0) {
            return ((15) * (30));
        }
        'switch: {
            match { (self.Status as i32) } {
                __v if __v == (UnitMissionHarvestState_LOOKING as i32) => {self.set_IsHarvesting( (false as u32));
                    if (unsafe { Target_Legal_155(self.TarCom) }) {
                        (unsafe { TechnoClass::Assign_Target((self as *mut UnitClass as *mut TechnoClass), (0_u16)) });
                        self.Status = (UnitMissionHarvestState_FINDHOME as c_char);
                        return (1);
                    } else if (unsafe { UnitClass::Goto_Tiberium((self as *mut UnitClass)) }) {self.set_IsHarvesting( (true as u32));
                        (unsafe { TechnoClass::Set_Rate((self as *mut UnitClass as *mut TechnoClass), 2) });
                        (unsafe { TechnoClass::Set_Stage((self as *mut UnitClass as *mut TechnoClass), 0) });
                        self.Status = (UnitMissionHarvestState_HARVESTING as c_char);
                        self.ArchiveTarget =
                            (unsafe { As_Target_157((unsafe { Coord_Cell_112(self.Coord) })) });
                        return (1);
                    } else {
                        if !(unsafe { Target_Legal_155(self.NavCom) }) {
                            if (unsafe { Target_Legal_155(self.ArchiveTarget) }) {
                                (unsafe {
                                    let _destination: u16 = self.ArchiveTarget;
                                    TechnoClass::Assign_Destination((self as *mut UnitClass as *mut TechnoClass),
                                        _destination,
                                    )
                                });
                            } else {
                                self.Status = (UnitMissionHarvestState_GOINGTOIDLE as c_char);
                                return ((15) * (15));
                            }
                        }
                    }
                    break 'switch;
                }
                __v if __v == (UnitMissionHarvestState_HARVESTING as i32) => {
                    if !(unsafe { UnitClass::Harvesting((self as *mut UnitClass)) }) {self.set_IsHarvesting( (false as u32));
                        if (((unsafe { FootClass::Tiberium_Load_18((self as *mut UnitClass as *mut FootClass)) })
                            as i32)
                            == (256))
                        {
                            self.Status = (UnitMissionHarvestState_FINDHOME as c_char);
                        } else {
                            if (!(unsafe { UnitClass::Goto_Tiberium((self as *mut UnitClass)) }))
                                && (!(unsafe { Target_Legal_155(self.NavCom) }))
                            {
                                self.ArchiveTarget = (0_u16);
                                self.Status = (UnitMissionHarvestState_FINDHOME as c_char);
                            } else {
                                self.Status = (UnitMissionHarvestState_HARVESTING as c_char);self.set_IsHarvesting( (true as u32));
                            }
                        }
                        return (1);
                    } else if (!(unsafe { Target_Legal_155(self.NavCom) }))
                        && ((self.ArchiveTarget as i32) == ((0_u16) as i32))
                    {
                        self.ArchiveTarget =
                            (unsafe { As_Target_157((unsafe { Coord_Cell_112(self.Coord) })) });
                    }
                    break 'switch;
                }
                __v if __v == (UnitMissionHarvestState_FINDHOME as i32) => {
                    if !(unsafe { Target_Legal_155(self.NavCom) }) {
                        let mut nearest: *mut BuildingClass = (unsafe { self.Find_Best_Refinery() });
                        if (!(nearest).is_null())
                            && ((unsafe {
                                TechnoClass::Transmit_Message_52((self as *mut UnitClass as *mut TechnoClass),
                                    RadioMessageType_RADIO_HELLO,
                                    (nearest as *mut TechnoClass),
                                )
                            }) == (RadioMessageType_RADIO_ROGER as i32))
                        {
                            self.Status = (UnitMissionHarvestState_HEADINGHOME as c_char);
                        } else {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_45))
                                .postfix_inc();
                            nearest = (unsafe { self.Find_Best_Refinery() });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_45))
                                .postfix_dec();
                            if !(nearest).is_null() {
                                (unsafe {
                                    let _destination: u16 = (unsafe {
                                        As_Target_159(
                                            (unsafe {
                                                BuildingClass::Nearby_Location(
                                                    &raw const (*(nearest).cast_const()),
                                                    (self as *mut UnitClass as *mut TechnoClass),
                                                )
                                            }),
                                        )
                                    });
                                    TechnoClass::Assign_Destination((self as *mut UnitClass as *mut TechnoClass),
                                        _destination,
                                    )
                                });
                            }
                        }
                    }
                    break 'switch;
                }
                __v if __v == (UnitMissionHarvestState_HEADINGHOME as i32) => {
                    (unsafe {
                        MissionClass::Assign_Mission((self as *mut UnitClass as *mut MissionClass),
                            MissionType_MISSION_ENTER,
                        )
                    });
                    return (1);
                }
                __v if __v == (UnitMissionHarvestState_GOINGTOIDLE as i32) => {
                    (unsafe {
                        MissionClass::Assign_Mission((self as *mut UnitClass as *mut MissionClass),
                            MissionType_MISSION_GUARD,
                        )
                    });
                    break 'switch;
                }
                _ => {}
            }
        };
        return (15);
    }
unsafe fn Mission_Hunt(&mut self) -> i32 {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) }) as i32)
            == (UnitType_UNIT_MCV as i32))
        {
            'switch: {
                match { (self.Status as i32) } {
                    __v if __v == 0 => {
                        if (unsafe { UnitClass::Goto_Clear_Spot((self as *mut UnitClass)) }) {
                            if (unsafe { UnitClass::Try_To_Deploy((self as *mut UnitClass)) }) {
                                self.Status = (1 as c_char);
                            }
                        }
                        break 'switch;
                    }
                    __v if __v == 1 => {
                        if !(self.get_IsDeploying() != 0) {
                            self.Status = (0 as c_char);
                        }
                        break 'switch;
                    }
                    _ => {}
                }
            };
        } else {
            if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_GUNBOAT as i32))
            {
                if !(unsafe { Target_Legal_155(self.NavCom) }) {
                    if (((unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) })
                        as i32)
                        == (DirType_DIR_W as i32))
                    {
                        (unsafe {
                            let _destination: u16 = (unsafe {
                                As_Target_157(
                                    (unsafe {
                                        XY_Cell_109(
                                            (((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_41,
                                            ))
                                            .MapCellX)
                                                - (1)),
                                            (unsafe {
                                                Cell_Y_108((unsafe { Coord_Cell_112(self.Coord) }))
                                            }),
                                        )
                                    }),
                                )
                            });
                            TechnoClass::Assign_Destination((self as *mut UnitClass as *mut TechnoClass), _destination)
                        });
                    } else {
                        (unsafe {
                            let _destination: u16 = (unsafe {
                                As_Target_157(
                                    (unsafe {
                                        XY_Cell_109(
                                            (((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Map_41,
                                            ))
                                            .MapCellX)
                                                + ((*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_41,
                                                ))
                                                .MapCellWidth)),
                                            (unsafe {
                                                Cell_Y_108((unsafe { Coord_Cell_112(self.Coord) }))
                                            }),
                                        )
                                    }),
                                )
                            });
                            TechnoClass::Assign_Destination((self as *mut UnitClass as *mut TechnoClass), _destination)
                        });
                    }
                    (unsafe { FootClass::Set_Speed((self as *mut UnitClass as *mut FootClass), 255) });
                }
                if !(self.Speed != 0) {
                    (unsafe { FootClass::Set_Speed((self as *mut UnitClass as *mut FootClass), 255) });
                }
                if (!(unsafe { Target_Legal_155(self.TarCom) }))
                    || (!(unsafe {
                        let _target: u16 = self.TarCom;
                        TechnoClass::In_Range_14((self as *mut UnitClass as *mut TechnoClass), _target, 0)
                    }))
                {
                    (unsafe {
                        TarComClass::Target_Something_Nearby((self as *mut UnitClass as *mut TarComClass),
                            ThreatType_THREAT_AREA,
                        )
                    });
                }
            } else {
                return (unsafe { MissionClass::Mission_Hunt((self as *mut UnitClass as *mut MissionClass)) });
            }
        }
        return (15);
    }
unsafe fn Mission_Enter(&mut self) -> i32 {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        if ((*self.Class).get_IsToHarvest() != 0) {
            let mut contact: *mut TechnoClass =
                (unsafe { RadioClass::Contact_With_Whom((self as *mut UnitClass as *mut RadioClass)) });
            if (contact).is_null() {
                contact = (unsafe { TechnoClass::As_Techno_15(self.ArchiveTarget, true) });
            }
            if (contact).is_null() {
                contact = (unsafe { TechnoClass::As_Techno_15(self.NavCom, true) });
            }
            if ((!((contact).is_null()))
                && (((unsafe { AbstractClass::What_Am_I(&raw const (*( contact as *const AbstractClass))) }) as i32)
                    == (RTTIType_RTTI_BUILDING as i32)))
                && (unsafe {
                    BuildingClass::operator_eq(
                        &raw const (*(contact as *mut BuildingClass)),
                        StructType_STRUCT_REFINERY,
                    )
                })
            {
                self.TiberiumUnloadRefinery = (contact as *mut BuildingClass);
            }
        }
        return (unsafe { MissionClass::Mission_Enter((self as *mut UnitClass as *mut MissionClass)) });
    }
unsafe fn Look(&mut self, incremental: bool) {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        if ((!(self.get_IsInLimbo() != 0)) && (!(self.House).is_null()))
            && (((*self.House).get_IsHuman() != 0)
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_55)) as i32)
                    != (GameEnum_GAME_NORMAL as i32)))
        {
            let sight: i32 = (*self.Class).SightRange;
            if (sight != 0) {
                (unsafe {
                    let _house: *mut HouseClass = self.House;
                    let _cell: i16 = (unsafe { Coord_Cell_112(self.Coord) });
                    let _fake: bool = if (((unsafe {
                        UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass)))
                    }) as i32)
                        == (UnitType_UNIT_GUNBOAT as i32))
                    {
                        false
                    } else {
                        incremental
                    };
                    MapClass::Sight_From(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)),
                        _house,
                        _cell,
                        sight,
                        _fake,
                    )
                });
            }
        }
    }
unsafe fn Overlap_List(&self) -> *const i16 {
        (unsafe { UnitClass::Validate((self as *const UnitClass)) });
        let mut size: i32 = 0_i32;
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) }) as i32)
            == (UnitType_UNIT_GUNBOAT as i32))
        {
            return (&(*_gunboat_131_get_mut())[(0) as usize]
                as *const i16);
        }
        size = 24;
        if (unsafe { TechnoClass::Is_Selected_By_Player((self as *const UnitClass as *const TechnoClass)) })
            || (self.get_IsFiring() != 0)
        {
            size += 24;
        }
        if (((unsafe { TechnoClass::Is_Selected_By_Player((self as *const UnitClass as *const TechnoClass)) })
            || ((*self.Class).get_IsGigundo() != 0))
            || (self.get_IsAnimAttached() != 0))
            || ((self.Flagged as i32) != (HousesType_HOUSE_NONE as i32))
        {
            size = ((24) * (2));
        }
        return ((unsafe { Coord_Spillage_List_132(self.Coord, size) }).offset((1) as isize));
    }
unsafe fn Can_Enter_Cell(&self, mut cell: i16, _a1: FacingType) -> MoveType {
        (unsafe { UnitClass::Validate((self as *const UnitClass)) });
        let cellptr: *const CellClass = (&mut (*(unsafe {
            MapClass::operator_index_2(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)),
                cell,
            )
        })) as *mut CellClass)
            .cast_const();
        if ((cell as u32) >= ((((1) << (6)) * ((1) << (6))) as u32)) {
            return (MoveType_MOVE_NO);
        }
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) }) as i32)
            == (UnitType_UNIT_GUNBOAT as i32))
        {
            return (MoveType_MOVE_OK);
        }
        if (((self.get_IsLocked() != 0) && (!(self.get_IsALoaner() != 0)))
            && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_45)) != 0)))
            && (!(unsafe {
                MapClass::In_Radar_9(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)),
                    cell,
                )
            }))
        {
            return (MoveType_MOVE_NO);
        }
        let mut retval: MoveType = MoveType_MOVE_OK;
        if (((*cellptr).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            let optr: *const OverlayTypeClass =
                (unsafe { OverlayTypeClass::As_Reference((*cellptr).Overlay) });
            if ((*optr).get_IsCrate() != 0) && (!((*self.House).get_IsHuman() != 0)) {
                return (MoveType_MOVE_NO);
            }
            if ((*optr).get_IsWall() != 0) {
                if (((*self.Class).Primary as i32) != (WeaponType_WEAPON_NONE as i32)) {
                    let whead: *const WarheadTypeClass =
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Warheads_85))
                            [((*(unsafe {
                                BulletTypeClass::As_Reference(
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_124))
                                        [((*self.Class).Primary) as usize]
                                        .Fires,
                                )
                            }))
                            .Warhead) as usize] as *mut WarheadTypeClass)
                            .cast_const();
                    if ((*whead).get_IsWallDestroyer() != 0)
                        || (((*whead).get_IsWoodDestroyer() != 0) && ((*optr).get_IsWooden() != 0))
                    {
                        if (!((*self.House).get_IsHuman() != 0))
                            && (!(unsafe {
                                HouseClass::Is_Ally_10(
                                    &raw const (*(self.House).cast_const()),
                                    (*cellptr).Owner,
                                )
                            }))
                        {
                            if ((retval as i32) < (MoveType_MOVE_DESTROYABLE as i32)) {
                                retval = MoveType_MOVE_DESTROYABLE;
                            }
                        } else {
                            return (MoveType_MOVE_NO);
                        }
                    } else {
                        return (MoveType_MOVE_NO);
                    }
                } else {
                    return (MoveType_MOVE_NO);
                }
            }
        }
        if !((*(unsafe {
            GroundTypeRecorder::operator_index_1(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ground_84)),
                ((unsafe { CellClass::Land_Type(&raw const (*cellptr)) }) as i32),
            )
        }))
        .Cost[((*self.Class).Speed) as usize]
            != 0)
        {
            return (MoveType_MOVE_NO);
        }
        let mut crushable: bool = false;
        let mut obj: *mut ObjectClass = (unsafe { CellClass::Cell_Occupier(&raw const (*cellptr)) });
        'loop_: while !(obj).is_null() {
            if (((obj).cast_const()) != (self as *const UnitClass as *const ObjectClass)) {
                if (((obj as *mut TechnoClass)) == (unsafe { RadioClass::Contact_With_Whom((self as *const UnitClass as *const RadioClass)) }))
                    && ((self.get_IsTethered() != 0)
                        || ((((unsafe { AbstractClass::What_Am_I(&raw const (*( obj as *const AbstractClass))) }) as i32)
                            == (RTTIType_RTTI_BUILDING as i32))
                            && (unsafe {
                                BuildingClass::operator_eq(
                                    &raw const (*(obj as *mut BuildingClass)),
                                    StructType_STRUCT_REPAIR,
                                )
                            })))
                {
                    return (MoveType_MOVE_OK);
                }
                let is_moving: bool = ((((unsafe { AbstractClass::What_Am_I(&raw const (*( obj as *const AbstractClass))) })
                    as i32)
                    == (RTTIType_RTTI_INFANTRY as i32))
                    || (((unsafe { AbstractClass::What_Am_I(&raw const (*( obj as *const AbstractClass))) }) as i32)
                        == (RTTIType_RTTI_UNIT as i32)))
                    && (unsafe { Target_Legal_155((*(obj as *mut FootClass)).NavCom) });
                if (unsafe {
                    HouseClass::Is_Ally_11(
                        &raw const (*(self.House).cast_const()),
                        (obj).cast_const(),
                    )
                }) {
                    if is_moving {
                        let mut face: i32 = ((unsafe {
                            Dir_Facing_130(
                                (unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) }),
                            )
                        }) as i32);
                        let techface: i32 = (((unsafe {
                            Dir_Facing_130(
                                (unsafe {
                                    FacingClass::to_DirType(
                                        &raw const (*(obj as *const FootClass)).PrimaryFacing,
                                    )
                                }),
                            )
                        }) as i32)
                            ^ (4));
                        if ((face) == (techface))
                            && ((unsafe {
                                TechnoClass::Distance_50((self as *const UnitClass as *const TechnoClass), (obj as *const AbstractClass))
                            }) <= (511))
                        {
                            return (MoveType_MOVE_NO);
                        }
                        if ((retval as i32) < (MoveType_MOVE_MOVING_BLOCK as i32)) {
                            retval = MoveType_MOVE_MOVING_BLOCK;
                        }
                    } else {
                        if (((unsafe { AbstractClass::What_Am_I(&raw const (*( obj as *const AbstractClass))) }) as i32)
                            == (RTTIType_RTTI_BUILDING as i32))
                        {
                            return (MoveType_MOVE_NO);
                        }
                        if ((retval as i32) < (MoveType_MOVE_TEMP as i32)) {
                            retval = MoveType_MOVE_TEMP;
                        }
                    }
                } else {
                    if (!(unsafe { ObjectClass::Is_Techno(&raw const (*(obj).cast_const())) }))
                        || (((*(obj as *mut TechnoClass)).Cloak as i32)
                            != (CloakType_CLOAKED as i32))
                    {
                        if (!((*self.Class).get_IsCrusher() != 0))
                            || (!((*(unsafe {
                                ObjectClass::Class_Of(&raw const (*(obj).cast_const()))
                            })).get_IsCrushable()
                                != 0))
                        {
                            if (((*self.Class).Primary as i32) == (WeaponType_WEAPON_NONE as i32)) {
                                return (MoveType_MOVE_NO);
                            }
                            'switch: {
                                match {
                                    ((unsafe { AbstractClass::What_Am_I(&raw const (*( obj as *const AbstractClass))) })
                                        as i32)
                                } {
                                    __v if __v == (RTTIType_RTTI_TERRAIN as i32) => {
                                        if ((*(*(obj as *mut TerrainClass)).Class).get_IsFlammable() != 0)
                                            && (((*(unsafe {
                                                BulletTypeClass::As_Reference(
                                                    (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Weapons_124,
                                                    ))
                                                        [((*self.Class).Primary) as usize]
                                                        .Fires,
                                                )
                                            }))
                                            .Warhead
                                                as i32)
                                                == (WarheadType_WARHEAD_FIRE as i32))
                                        {
                                            if ((retval as i32)
                                                < (MoveType_MOVE_DESTROYABLE as i32))
                                            {
                                                retval = MoveType_MOVE_DESTROYABLE;
                                            }
                                        } else {
                                            return (MoveType_MOVE_NO);
                                        }
                                        break 'switch;
                                    }
                                    _ => {
                                        if ((retval as i32) < (MoveType_MOVE_DESTROYABLE as i32)) {
                                            retval = MoveType_MOVE_DESTROYABLE;
                                        }
                                        break 'switch;
                                    }
                                }
                            };
                        } else {
                            crushable = true;
                        }
                    } else {
                        if ((retval as i32) < (MoveType_MOVE_CLOAK as i32)) {
                            retval = MoveType_MOVE_CLOAK;
                        }
                    }
                }
            }
            obj = (*obj).Next;
        }
        if (((retval as i32) == (MoveType_MOVE_OK as i32)) && (!(crushable)))
            && ((*cellptr).Flag.Composite != 0)
        {
            if ((*cellptr).Flag.Occupy.Vehicle != 0) {
                retval = MoveType_MOVE_MOVING_BLOCK;
            } else {
                if (((*cellptr).InfType as i32) != (HousesType_HOUSE_NONE as i32))
                    && (unsafe {
                        HouseClass::Is_Ally_10(
                            &raw const (*(self.House).cast_const()),
                            (*cellptr).InfType,
                        )
                    })
                {
                    retval = MoveType_MOVE_MOVING_BLOCK;
                } else {
                    if !((*self.Class).get_IsCrusher() != 0) {
                        if (((*self.Class).Primary as i32) != (WeaponType_WEAPON_NONE as i32)) {
                            retval = MoveType_MOVE_DESTROYABLE;
                        } else {
                            return (MoveType_MOVE_NO);
                        }
                    }
                }
            }
        }
        if (((retval as i32) == (MoveType_MOVE_OK as i32)) && (crushable))
            && ((*cellptr).Flag.Occupy.Vehicle != 0)
        {
            return (MoveType_MOVE_MOVING_BLOCK);
        }
        return (retval);
    }
pub unsafe fn Init() {
        let mut ptr: *mut UnitClass = std::ptr::null_mut();
        (unsafe {
            DynamicVectorClass_UnitClass_ptr_::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_52)),
            )
        });
        ptr = {
            let mut __p: *mut UnitClass = Box::leak(Box::new(std::mem::zeroed()));

            __p
        };
        (*VTable_126_get_mut()) =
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
pub unsafe fn Target_Coord(&self) -> u32 {
        (unsafe { UnitClass::Validate((self as *const UnitClass)) });
        return (unsafe { ObjectClass::Center_Coord((self as *const UnitClass as *const ObjectClass)) });
    }
unsafe fn Scatter(&mut self, threat: u32, forced: bool, nokidding: bool) {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) }) as i32)
            != (UnitType_UNIT_GUNBOAT as i32))
            && (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                != (UnitType_UNIT_HOVER as i32))
        {
            if ((unsafe { FacingClass::Is_Rotating(&raw const self.PrimaryFacing) }) != 0) {
                return;
            }
            if (unsafe { Target_Legal_155(self.NavCom) }) && (!(nokidding)) {
                return;
            }
            if ((threat) == (0_u32)) {
                (unsafe {
                    let _destination: u16 = (unsafe {
                        As_Target_159(
                            (unsafe {
                                MapClass::Nearby_Location_28(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_41,
                                    )),
                                    (unsafe { Coord_Cell_112(self.Coord) }),
                                )
                            }),
                        )
                    });
                    TechnoClass::Assign_Destination((self as *mut UnitClass as *mut TechnoClass), _destination)
                });
            } else if (((((!(unsafe { Target_Legal_155(self.TarCom) }))
                && (!(unsafe { Target_Legal_155(self.NavCom) })))
                || (forced))
                || (nokidding))
                || ((unsafe { Random_Pick_125(1, 4) }) == (1)))
            {
                let mut toface: FacingType = (0 as c_char);
                let mut newface: FacingType = (0 as c_char);
                let mut newcell: i16 = 0_i16;
                if (threat != 0) {
                    toface = (unsafe {
                        Dir_Facing_130((unsafe { Direction8_160(threat, self.Coord) }))
                    });
                    toface = (unsafe {
                        let _a: FacingType = toface;
                        operator_add_5(_a, ((unsafe { Random_Pick_125(0, 2) }) - (1)))
                    });
                } else {
                    toface = (unsafe {
                        Dir_Facing_130(
                            (unsafe { FacingClass::Current(&raw const self.PrimaryFacing) }),
                        )
                    });
                }
                {
                    let mut face: FacingType = FacingType_FACING_N;
                    'loop_: while ((face as i32) < (FacingType_FACING_COUNT as i32)) {
                        'for_body: {
                            newface = (unsafe {
                                let _a: FacingType = toface;
                                operator_add_6(_a, face)
                            });
                            newcell = (unsafe {
                                Adjacent_Cell_152((unsafe { Coord_Cell_112(self.Coord) }), newface)
                            });
                            if (unsafe {
                                MapClass::In_Radar_9(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_41,
                                    )),
                                    newcell,
                                )
                            }) && (((unsafe {
                                self.Can_Enter_Cell(newcell, FacingType_FACING_NONE)
                            }) as i32)
                                == (MoveType_MOVE_OK as i32))
                            {
                                (unsafe {
                                    TechnoClass::Assign_Destination((self as *mut UnitClass as *mut TechnoClass),
                                        (unsafe { As_Target_157(newcell) }),
                                    )
                                });
                            }
                        }
                        (unsafe {
                            let _value: *mut FacingType = &mut face;
                            operator_post_inc_14(_value, 0)
                        });
                    }
                }
            }
        }
    }
unsafe fn Stop_Driver(&mut self) -> bool {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        if ((unsafe { FootClass::Head_To_Coord((self as *mut UnitClass as *mut FootClass)) }) != 0) {
            let temp: i32 = (self.get_IsDown() as i32);
            if (temp != 0) {
                (unsafe { TechnoClass::Mark((self as *mut UnitClass as *mut TechnoClass), MarkType_MARK_UP) });
            }
            (unsafe {
                let _coord: u32 = (unsafe { FootClass::Head_To_Coord((self as *mut UnitClass as *mut FootClass)) });
                FootClass::Mark_Track((self as *mut UnitClass as *mut FootClass), _coord, MarkType_MARK_UP)
            });
            if (temp != 0) {
                (unsafe { TechnoClass::Mark((self as *mut UnitClass as *mut TechnoClass), MarkType_MARK_DOWN) });
            }
        }
        return (unsafe { TarComClass::Stop_Driver((self as *mut UnitClass as *mut TarComClass)) });
    }
unsafe fn Start_Driver(&mut self, headto: *mut u32) -> bool {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        if (unsafe { TarComClass::Start_Driver((self as *mut UnitClass as *mut TarComClass), headto) }) {
            (unsafe {
                FootClass::Mark_Track((self as *mut UnitClass as *mut FootClass), (*headto), MarkType_MARK_DOWN)
            });
            return (true);
        }
        return (false);
    }
pub unsafe fn Limbo(&mut self) -> bool {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        if !(self.get_IsInLimbo() != 0) {
            (unsafe { self.Stop_Driver() });
        }
        if (unsafe { TechnoClass::Limbo((self as *mut UnitClass as *mut TechnoClass)) }) {
            if ((self.Flagged as i32) != (HousesType_HOUSE_NONE as i32)) {
                (unsafe {
                    let _cell: i16 = (unsafe { Coord_Cell_112(self.Coord) });
                    HouseClass::Flag_Attach_21(
                        &raw mut (*(unsafe { HouseClass::As_Pointer(self.Flagged) })),
                        _cell,
                    )
                });
            }
            return (true);
        }
        return (false);
    }
unsafe fn Response_Select(&mut self) {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        let mut response: VocType = (*_response_140_get_mut())[(unsafe {
            Sim_Random_Pick_141(
                0,
                ((((::std::mem::size_of::<[VocType; 6]>() as usize)
                    .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                    as i32)
                    - (1)),
            )
        })
            as usize];
        if (((((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
            as i32)
            == (UnitType_UNIT_TRIC as i32))
            || (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_TREX as i32)))
            || (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_RAPT as i32)))
            || (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_STEG as i32))
        {
            response = VocType_VOC_DINOYES;
        }
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_82)) {
            (unsafe {
                Sound_Effect_142(
                    (response as i32),
                    0,
                    -((unsafe {
                        DynamicVectorClass_UnitClass_ptr_::ID(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_52)),
                            ((self as *mut UnitClass) as *const c_void),
                        )
                    }) + (1)),
                )
            });
        }
    }
unsafe fn Response_Move(&mut self) {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        let mut response: VocType = (*_response_143_get_mut())[(unsafe {
            Sim_Random_Pick_141(
                0,
                ((((::std::mem::size_of::<[VocType; 6]>() as usize)
                    .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                    as i32)
                    - (1)),
            )
        })
            as usize];
        if (((((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
            as i32)
            == (UnitType_UNIT_TRIC as i32))
            || (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_TREX as i32)))
            || (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_RAPT as i32)))
            || (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_STEG as i32))
        {
            response = VocType_VOC_DINOMOUT;
        }
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_82)) {
            (unsafe {
                Sound_Effect_142(
                    (response as i32),
                    0,
                    -((unsafe {
                        DynamicVectorClass_UnitClass_ptr_::ID(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_52)),
                            ((self as *mut UnitClass) as *const c_void),
                        )
                    }) + (1)),
                )
            });
        }
    }
unsafe fn Response_Attack(&mut self) {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        let mut response: VocType = (*_response_144_get_mut())[(unsafe {
            Sim_Random_Pick_141(
                0,
                ((((::std::mem::size_of::<[VocType; 5]>() as usize)
                    .wrapping_div((::std::mem::size_of::<VocType>() as usize)))
                    as i32)
                    - (1)),
            )
        })
            as usize];
        if (((((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
            as i32)
            == (UnitType_UNIT_TRIC as i32))
            || (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_TREX as i32)))
            || (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_RAPT as i32)))
            || (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_STEG as i32))
        {
            response = VocType_VOC_DINOMOUT;
        }
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_82)) {
            (unsafe {
                Sound_Effect_142(
                    (response as i32),
                    0,
                    -((unsafe {
                        DynamicVectorClass_UnitClass_ptr_::ID(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_52)),
                            ((self as *mut UnitClass) as *const c_void),
                        )
                    }) + (1)),
                )
            });
        }
    }
unsafe fn What_Action_32(&self, object: *mut ObjectClass) -> ActionType {
        (unsafe { UnitClass::Validate((self as *const UnitClass)) });
        let mut action: ActionType =
            (unsafe { TechnoClass::What_Action_36((self as *const UnitClass as *const TechnoClass), object) });
        if ((action as i32) == (ActionType_ACTION_ATTACK as i32))
            && (!(unsafe { TechnoClass::Can_Player_Fire((self as *const UnitClass as *const TechnoClass)) }))
        {
            if ((*self.Class).get_IsCrusher() != 0)
                && ((*(unsafe { ObjectClass::Class_Of(&raw const (*(object).cast_const())) })).get_IsCrushable()
                    != 0)
            {
                action = ActionType_ACTION_MOVE;
            } else {
                action = ActionType_ACTION_SELECT;
            }
        }
        if ((action as i32) == (ActionType_ACTION_SELF as i32)) {
            if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) })
                as i32)
                != (UnitType_UNIT_MCV as i32))
            {
                if (!((*self.Class).get_IsTransporter() != 0))
                    || (!((unsafe { FootClass::How_Many((self as *const UnitClass as *const FootClass)) }) != 0))
                {
                    action = ActionType_ACTION_NONE;
                }
            } else {
                (unsafe {
                    ObjectClass::Mark(&raw const (*(self as *const UnitClass as *const ObjectClass)), MarkType_MARK_UP)
                });
                if !(unsafe {
                    TechnoTypeClass::Legal_Placement(
                        &raw const (*(unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_CONST) } as *const TechnoTypeClass)),
                        (unsafe {
                            Coord_Cell_112(
                                ((unsafe {
                                    Adjacent_Cell_139(
                                        (unsafe {
                                            ObjectClass::Center_Coord((self as *const UnitClass as *const ObjectClass))
                                        }),
                                        FacingType_FACING_NW,
                                    )
                                }) as u32),
                            )
                        }),
                    )
                }) {
                    action = ActionType_ACTION_NO_DEPLOY;
                }
                (unsafe {
                    ObjectClass::Mark(&raw const (*(self as *const UnitClass as *const ObjectClass)), MarkType_MARK_DOWN)
                });
            }
        }
        if (((unsafe { TechnoClass::Is_Owned_By_Player((self as *const UnitClass as *const TechnoClass)) })
            && (((*(*self.House).Class).House as i32) == ((unsafe { (*object).Owner() }) as i32)))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*( object as *const AbstractClass))) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32)))
            && ((unsafe {
                TechnoClass::Transmit_Message_52(
                    (self as *const UnitClass as *mut TechnoClass),
                    RadioMessageType_RADIO_CAN_LOAD,
                    (object as *mut TechnoClass),
                )
            }) == (RadioMessageType_RADIO_ROGER as i32))
        {
            action = ActionType_ACTION_ENTER;
        }
        if (((unsafe { TechnoClass::Is_Owned_By_Player((self as *const UnitClass as *const TechnoClass)) })
            && (((*(*self.House).Class).House as i32) == ((unsafe { (*object).Owner() }) as i32)))
            && ((action as i32) == (ActionType_ACTION_SELECT as i32)))
            && (((unsafe { AbstractClass::What_Am_I(&raw const (*( object as *const AbstractClass))) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32))
        {
            let building: *mut BuildingClass = (object as *mut BuildingClass);
            if ((((*(*building).Class).Type as i32) == (StructType_STRUCT_REPAIR as i32))
                && (!(unsafe { RadioClass::In_Radio_Contact(&raw const (*( building as *const RadioClass))) })))
                && (!(unsafe { RadioClass::Is_Something_Attached(&raw const (*( building as *const RadioClass))) }))
            {
                action = ActionType_ACTION_MOVE;
            }
        }
        return (action);
    }
unsafe fn What_Action_31(&self, mut cell: i16) -> ActionType {
        (unsafe { UnitClass::Validate((self as *const UnitClass)) });
        let mut action: ActionType =
            (unsafe { TechnoClass::What_Action_37((self as *const UnitClass as *const TechnoClass), cell) });
        if (((action as i32) == (ActionType_ACTION_MOVE as i32))
            && (((unsafe {
                CellClass::Land_Type(
                    &raw const (*(unsafe {
                        MapClass::operator_index_2(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)),
                            cell,
                        )
                    })),
                )
            }) as i32)
                == (LandType_LAND_TIBERIUM as i32)))
            && ((*self.Class).get_IsToHarvest() != 0)
        {
            return (ActionType_ACTION_HARVEST);
        }
        return (action);
    }
pub unsafe fn Can_Player_Move(&self) -> bool {
        (unsafe { UnitClass::Validate((self as *const UnitClass)) });
        return (((unsafe {
            TarComClass::Can_Player_Move((self as *const UnitClass as *const TarComClass).cast_const())
        }) && (((unsafe {
            UnitClass::to_UnitType(&raw const (*(self as *const UnitClass)))
        }) as i32)
            != (UnitType_UNIT_GUNBOAT as i32)))
            && (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *const UnitClass))) })
                as i32)
                != (UnitType_UNIT_HOVER as i32)));
    }
pub unsafe fn Read_INI(mut buffer: *mut c_char) {
        let mut unit: *mut UnitClass = std::ptr::null_mut();
        let mut tbuffer: *mut c_char = std::ptr::null_mut();
        let mut inhouse: HousesType = (0 as c_char);
        let mut classid: UnitType = (0 as c_char);
        let mut len: i32 = 0_i32;
        let mut buf: [c_char; 128] = [(0 as c_char); 128];
        len = (((cnc_strlen((buffer).cast_const())).wrapping_add(2_usize)) as i32);
        tbuffer = buffer.offset((len) as isize);
        (unsafe {
            WWGetPrivateProfileString_170(
                (unsafe { UnitClass::INI_Name() }).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ShapeBufferSize_121)) - (len)),
                buffer,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as c_char) as i32)) {
            (unsafe {
                let _retbuffer: *mut c_char = buf.as_mut_ptr();
                let _retlen: i32 = (((::std::mem::size_of::<[c_char; 128]>() as usize)
                    .wrapping_sub(1_usize)) as i32);
                WWGetPrivateProfileString_170(
                    (unsafe { UnitClass::INI_Name() }).cast_const(),
                    (tbuffer).cast_const(),
                    std::ptr::null(),
                    _retbuffer,
                    _retlen,
                    buffer,
                )
            });
            inhouse = (unsafe {
                HouseTypeClass::From_Name(
                    (unsafe { strtok_171(buf.as_mut_ptr(), c",".as_ptr()) }).cast_const(),
                )
            });
            if ((inhouse as i32) != (HousesType_HOUSE_NONE as i32)) {
                classid = (unsafe {
                    UnitTypeClass::From_Name(
                        (unsafe { strtok_171(std::ptr::null_mut(), c",".as_ptr()) }).cast_const(),
                    )
                });
                if ((classid as i32) != (UnitType_UNIT_NONE as i32)) {
                    if !((unsafe { HouseClass::As_Pointer(inhouse) }).is_null()) {
                        unit = {
                            let mut __p: *mut UnitClass = Box::leak(Box::new(std::mem::zeroed()));
                            UnitClass::construct_1(__p, classid, inhouse);
                            __p
                        };
                        if !(unit).is_null() {
                            let mut strength: i32 = (unsafe {
                                cnc_atoi(
                                    (unsafe {
                                        strtok_171(std::ptr::null_mut(), c",\r\n".as_ptr())
                                    })
                                    .cast_const(),
                                )
                            });
                            let mut coord: u32 = (unsafe {
                                Cell_Coord_111(
                                    ((unsafe {
                                        cnc_atoi(
                                            (unsafe {
                                                strtok_171(std::ptr::null_mut(), c",\r\n".as_ptr())
                                            })
                                            .cast_const(),
                                        )
                                    }) as i16),
                                )
                            });
                            let mut dir: DirType = ((unsafe {
                                cnc_atoi(
                                    (unsafe {
                                        strtok_171(std::ptr::null_mut(), c",\r\n".as_ptr())
                                    })
                                    .cast_const(),
                                )
                            }) as DirType);
                            let mut mission: MissionType = (unsafe {
                                MissionClass::Mission_From_Name(
                                    (unsafe {
                                        strtok_171(std::ptr::null_mut(), c",\n\r".as_ptr())
                                    })
                                    .cast_const(),
                                )
                            });
                            (*unit).Trigger = (unsafe {
                                TriggerClass::As_Pointer(
                                    (unsafe {
                                        strtok_171(std::ptr::null_mut(), c",\r\n".as_ptr())
                                    })
                                    .cast_const(),
                                )
                            });
                            if !((*unit).Trigger).is_null() {
                                (*(*unit).Trigger).AttachCount.postfix_inc();
                            }
                            if (unsafe { (*unit).Unlimbo(coord, dir) }) {
                                (*unit).Strength = ((unsafe {
                                    Fixed_To_Cardinal_127(
                                        ((*(*unit).Class).MaxStrength as i32),
                                        strength,
                                    )
                                }) as i16);
                                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_55))
                                    as i32)
                                    == (GameEnum_GAME_NORMAL as i32))
                                    || ((*(*unit).House).get_IsHuman() != 0)
                                {
                                    (unsafe {
                                        MissionClass::Assign_Mission(&raw mut (*( unit as *mut MissionClass)), mission)
                                    });
                                    (unsafe { MissionClass::Commence(&raw mut (*( unit as *mut MissionClass))) });
                                } else {
                                    (unsafe { (*unit).Enter_Idle_Mode(false) });
                                }
                                if (((unsafe { UnitClass::to_UnitType(&raw const (*unit)) })
                                    as i32)
                                    == (UnitType_UNIT_GUNBOAT as i32))
                                {
                                    (unsafe {
                                        FacingClass::Set_Desired(
                                            &raw mut (*unit).PrimaryFacing,
                                            DirType_DIR_W,
                                        )
                                    });
                                    (unsafe {
                                        FacingClass::Set_Current(
                                            &raw mut (*unit).PrimaryFacing,
                                            DirType_DIR_W,
                                        )
                                    });
                                    (unsafe {
                                        MissionClass::Assign_Mission(&raw mut (*( unit as *mut MissionClass)),
                                            MissionType_MISSION_HUNT,
                                        )
                                    });
                                    (unsafe { MissionClass::Commence(&raw mut (*( unit as *mut MissionClass))) });
                                    (unsafe {
                                        let _destination: u16 = (unsafe {
                                            As_Target_157(
                                                (unsafe {
                                                    XY_Cell_109(
                                                        (((*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Map_41,
                                                        ))
                                                        .MapCellX)
                                                            - (1)),
                                                        (unsafe {
                                                            Cell_Y_108(
                                                                (unsafe {
                                                                    Coord_Cell_112((*unit).Coord)
                                                                }),
                                                            )
                                                        }),
                                                    )
                                                }),
                                            )
                                        });
                                        TechnoClass::Assign_Destination(&raw mut (*( unit as *mut TechnoClass)),
                                            _destination,
                                        )
                                    });
                                }
                            } else {
                                {
                                    let mut __p = unit;
                                    if !__p.is_null() {

                                        ::std::mem::drop(Box::from_raw(__p))
                                    }
                                };
                            }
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
        let mut buf: [c_char; 128] = [(0 as c_char); 128];
        let mut tbuffer: *mut c_char = std::ptr::null_mut();
        tbuffer = buffer
            .offset((cnc_strlen((buffer).cast_const())) as isize)
            .offset((2) as isize);
        (unsafe {
            let _retlen: i32 =
                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut ShapeBufferSize_121)) as usize)
                    .wrapping_sub(cnc_strlen((buffer).cast_const()))) as i32);
            let _profile: *mut c_char = buffer;
            WWGetPrivateProfileString_170(
                (unsafe { UnitClass::INI_Name() }).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                _retlen,
                _profile,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as c_char) as i32)) {
            (unsafe {
                WWWritePrivateProfileString_173(
                    (unsafe { UnitClass::INI_Name() }).cast_const(),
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
                DynamicVectorClass_UnitClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_52)),
                )
            }))
        {
            'for_body: {
                let mut unit: *mut UnitClass = std::ptr::null_mut();
                unit = (*(unsafe {
                    DynamicVectorClass_UnitClass_ptr_::Ptr_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_52)),
                        index,
                    )
                }));
                if (!((*unit).get_IsInLimbo() != 0)) && ((*unit).get_IsActive() != 0) {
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
                            c"%s,%s,%d,%u,%d,%s,%s".as_ptr(),
                            Box::new(
                                [
                                    CrtArg::Str(((*(*(*unit).House).Class).IniName).cast_const()),
                                    CrtArg::Str(((*(*unit).Class).IniName.as_ptr()).cast_const()),
                                    (unsafe { TechnoClass::Health_Ratio(&raw const (*( unit as *const TechnoClass))) })
                                        .into(),
                                    ((unsafe { Coord_Cell_112((*unit).Coord) }) as i32).into(),
                                    ((unsafe {
                                        FacingClass::Current(&raw const (*unit).PrimaryFacing)
                                    }) as i32)
                                        .into(),
                                    CrtArg::Str(unsafe { MissionClass::Mission_Name((*unit).Mission) }),
                                    CrtArg::Str((if !((*unit).Trigger).is_null() {
                                        (unsafe {
                                            TriggerClass::Get_Name(
                                                &raw const (*((*unit).Trigger).cast_const()),
                                            )
                                        })
                                    } else {
                                        c"None".as_ptr()
                                    })),
                                ],
                            ),
                        )
                    });
                    (unsafe {
                        WWWritePrivateProfileString_173(
                            (unsafe { UnitClass::INI_Name() }).cast_const(),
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
pub unsafe fn Exit_Repair(this: *mut Self) {
        (unsafe { UnitClass::Validate((this).cast_const()) });
        let mut i: i32 = 0_i32;
        let mut cell: i16 = 0_i16;
        let mut found: bool = false;
        cell = ((((unsafe { Coord_Cell_112((*this).Coord) }) as i32)
            + ((*ExitRepair_175_get_mut())[(unsafe {
                Dir_Facing_130((unsafe { FacingClass::Current(&raw const (*this).PrimaryFacing) }))
            })
                as usize] as i32)) as i16);
        if (((unsafe { (*(this).cast_const()).Can_Enter_Cell(cell, FacingType_FACING_NONE) })
            as i32)
            == (MoveType_MOVE_OK as i32))
        {
            found = true;
        }
        if !(found) {
            i = 0;
            'loop_: while ((i) < (8)) {
                'for_body: {
                    cell = ((((unsafe { Coord_Cell_112((*this).Coord) }) as i32)
                        + ((*ExitRepair_175_get_mut())
                            [(i) as usize] as i32)) as i16);
                    if (((unsafe {
                        (*(this).cast_const()).Can_Enter_Cell(cell, FacingType_FACING_NONE)
                    }) as i32)
                        == (MoveType_MOVE_OK as i32))
                    {
                        found = true;
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
        if found {
            let mut dir: DirType = (unsafe { Direction_176(cell) });
            (unsafe { MissionClass::Assign_Mission((this as *mut MissionClass), MissionType_MISSION_MOVE) });
            (unsafe { TechnoClass::Assign_Destination((this as *mut TechnoClass), (unsafe { As_Target_157(cell) })) });
        }
    }
unsafe fn Mission_Guard(&mut self) -> i32 {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) }) as i32)
            == (UnitType_UNIT_HOVER as i32))
        {
            if (unsafe { RadioClass::Is_Something_Attached((self as *mut UnitClass as *mut RadioClass)) }) {
                (unsafe {
                    MissionClass::Assign_Mission((self as *mut UnitClass as *mut MissionClass),
                        MissionType_MISSION_UNLOAD,
                    )
                });
                (unsafe { UnitClass::Find_LZ((self as *mut UnitClass)) });
            } else {
                (unsafe { FootClass::Exit_Map((self as *mut UnitClass as *mut FootClass)) });
            }
            return (15);
        }
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) }) as i32)
            == (UnitType_UNIT_GUNBOAT as i32))
        {
            (unsafe {
                MissionClass::Assign_Mission((self as *mut UnitClass as *mut MissionClass), MissionType_MISSION_HUNT)
            });
            return (15);
        }
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) }) as i32)
            == (UnitType_UNIT_HARVESTER as i32))
            && (!((*self.House).get_IsHuman() != 0))
        {
            (unsafe {
                MissionClass::Assign_Mission((self as *mut UnitClass as *mut MissionClass), MissionType_MISSION_HARVEST)
            });
            return (15);
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_55)) as i32)
            != (GameEnum_GAME_NORMAL as i32))
        {
            if ((((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_MCV as i32))
                && ((*self.House).get_IsBaseBuilding() != 0))
                && (((*self.House).get_IsHuman() as i32) == (false as i32))
            {
                (unsafe {
                    MissionClass::Assign_Mission((self as *mut UnitClass as *mut MissionClass),
                        MissionType_MISSION_UNLOAD,
                    )
                });
                return ((15) + (unsafe { Random_Pick_125(0, 2) }));
            }
        }
        return (unsafe { MissionClass::Mission_Guard((self as *mut UnitClass as *mut MissionClass)) });
    }
unsafe fn Mission_Move(&mut self) -> i32 {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });self.set_IsHarvesting( (false as u32));
        if !(unsafe { TechnoClass::Is_Door_Closed((self as *mut UnitClass as *mut TechnoClass)) }) {
            (unsafe { UnitClass::APC_Close_Door((self as *mut UnitClass)) });
        }
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) }) as i32)
            == (UnitType_UNIT_GUNBOAT as i32))
        {
            (unsafe {
                MissionClass::Assign_Mission((self as *mut UnitClass as *mut MissionClass), MissionType_MISSION_HUNT)
            });
            return (15);
        }
        return (unsafe { MissionClass::Mission_Move((self as *mut UnitClass as *mut MissionClass)) });
    }
unsafe fn Desired_Load_Dir(&self, passenger: *mut ObjectClass, moveto: *mut i16) -> DirType {
        (unsafe { UnitClass::Validate((self as *const UnitClass)) });
        let mut faceto: DirType = 0_u8;
        if !(passenger).is_null() {
            faceto = (unsafe { Direction_151((passenger).cast_const()) });
        } else {
            faceto = (unsafe {
                let _a: DirType = (unsafe { FacingClass::Current(&raw const self.PrimaryFacing) });
                operator_add_3(_a, DirType_DIR_S)
            });
        }
        let mut bestdir: FacingType = (0 as c_char);
        let mut bestval: i32 = -1_i32;
        {
            let mut face: FacingType = FacingType_FACING_N;
            'loop_: while ((face as i32) < (FacingType_FACING_COUNT as i32)) {
                'for_body: {
                    let mut value: i32 = 0;
                    let cellnum: i16 = (unsafe {
                        Adjacent_Cell_152((unsafe { Coord_Cell_112(self.Coord) }), face)
                    });
                    if !(passenger).is_null() {
                        value = if ((((unsafe {
                            ObjectClass::Can_Enter_Cell(
                                &raw const (*(passenger).cast_const()),
                                cellnum,
                                FacingType_FACING_NONE,
                            )
                        }) as i32)
                            == (MoveType_MOVE_OK as i32))
                            || (((unsafe { Coord_Cell_112((*passenger).Coord) }) as i32)
                                == (cellnum as i32)))
                        {
                            128
                        } else {
                            -128_i32
                        };
                    } else {
                        let mut cell: *mut CellClass = (&mut (*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_41)),
                                cellnum,
                            )
                        })) as *mut CellClass);
                        if ((((((*(unsafe {
                            GroundTypeRecorder::operator_index_1(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Ground_84,
                                )),
                                ((unsafe {
                                    CellClass::Land_Type(&raw const (*(cell).cast_const()))
                                }) as i32),
                            )
                        }))
                        .Cost[(SpeedType_SPEED_FOOT) as usize])
                            == (0))
                            || ((*cell).Flag.Occupy.Building != 0))
                            || ((*cell).Flag.Occupy.Vehicle != 0))
                            || ((*cell).Flag.Occupy.Monolith != 0))
                            || ((((*cell).Flag.Composite as i32) & (31)) == (31))
                        {
                            value = -128_i32;
                        } else {
                            if (!(unsafe {
                                CellClass::Cell_Techno(&raw const (*(cell).cast_const()))
                            })
                            .is_null())
                                && (!(unsafe {
                                    HouseClass::Is_Ally_11(
                                        &raw const (*(self.House).cast_const()),
                                        (((unsafe {
                                            CellClass::Cell_Techno(
                                                &raw const (*(cell).cast_const()),
                                            )
                                        })) as *const ObjectClass),
                                    )
                                }))
                            {
                                value = -128_i32;
                            } else {
                                value = 128;
                            }
                        }
                    }
                    value -= (if ((unsafe {
                        Dir_Diff_153((unsafe { Facing_Dir_129((face as i32)) }), faceto)
                    }) < (0))
                    {
                        -(unsafe {
                            Dir_Diff_153((unsafe { Facing_Dir_129((face as i32)) }), faceto)
                        })
                    } else {
                        (unsafe {
                            Dir_Diff_153((unsafe { Facing_Dir_129((face as i32)) }), faceto)
                        })
                    });
                    if ((face as i32) == (FacingType_FACING_S as i32)) {
                        value -= 100;
                    }
                    if ((face as i32) == (FacingType_FACING_SW as i32))
                        || ((face as i32) == (FacingType_FACING_SE as i32))
                    {
                        value += 64;
                    }
                    if ((bestval) == (-1_i32)) || ((value) > (bestval)) {
                        bestval = value;
                        bestdir = face;
                    }
                }
                (unsafe {
                    let _value: *mut FacingType = &mut face;
                    operator_post_inc_14(_value, 0)
                });
            }
        }
        (*moveto) = 0_i16;
        if ((bestval) > (0)) {
            (*moveto) =
                (unsafe { Adjacent_Cell_152((unsafe { Coord_Cell_112(self.Coord) }), bestdir) });
            return ((*_desired_to_actual_154_get_mut())
                [(bestdir) as usize]);
        }
        return (DirType_DIR_S);
    }
pub unsafe fn Mission_Attack(&mut self) -> i32 {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) }) as i32)
            == (UnitType_UNIT_GUNBOAT as i32))
        {
            (unsafe {
                MissionClass::Assign_Mission((self as *mut UnitClass as *mut MissionClass), MissionType_MISSION_HUNT)
            });
            return (15);
        }
        return (unsafe { MissionClass::Mission_Attack((self as *mut UnitClass as *mut MissionClass)) });
    }
pub unsafe fn Flag_Attach(this: *mut Self, mut house: HousesType) -> bool {
        (unsafe { UnitClass::Validate((this).cast_const()) });
        if ((house as i32) != (HousesType_HOUSE_NONE as i32))
            && (((*this).Flagged as i32) == (HousesType_HOUSE_NONE as i32))
        {
            (*this).Flagged = house;
            (unsafe { TechnoClass::Mark((this as *mut TechnoClass), MarkType_MARK_CHANGE) });
            return (true);
        }
        return (false);
    }
pub unsafe fn Flag_Remove(this: *mut Self) -> bool {
        (unsafe { UnitClass::Validate((this).cast_const()) });
        if (((*this).Flagged as i32) != (HousesType_HOUSE_NONE as i32)) {
            (*this).Flagged = HousesType_HOUSE_NONE;
            (unsafe { TechnoClass::Mark((this as *mut TechnoClass), MarkType_MARK_CHANGE) });
            return (true);
        }
        return (false);
    }
unsafe fn Stun(&mut self) {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        if ((self.Flagged as i32) != (HousesType_HOUSE_NONE as i32)) {
            (unsafe {
                let _cell: i16 = (unsafe { Coord_Cell_112(self.Coord) });
                HouseClass::Flag_Attach_21(
                    &raw mut (*(unsafe { HouseClass::As_Pointer(self.Flagged) })),
                    _cell,
                )
            });
        }
        (unsafe { TarComClass::Stun((self as *mut UnitClass as *mut TarComClass)) });
    }
pub unsafe fn Pip_Count(&self) -> i32 {
        (unsafe { UnitClass::Validate((self as *const UnitClass)) });
        if ((*self.Class).get_IsTransporter() != 0) {
            return (unsafe { FootClass::How_Many((self as *const UnitClass as *const FootClass)) });
        }
        if ((*self.Class).get_IsToHarvest() != 0) {
            return (unsafe {
                Fixed_To_Cardinal_127(
                    ((*FULL_LOAD_CREDITS_32_get_mut())
                        / (100)),
                    ((unsafe { FootClass::Tiberium_Load_17((self as *const UnitClass as *const FootClass)) }) as i32),
                )
            });
        }
        return (0);
    }
pub unsafe fn APC_Close_Door(this: *mut Self) {
        (unsafe { UnitClass::Validate((this).cast_const()) });
        (unsafe { TechnoClass::Close_Door((this as *mut TechnoClass), 10, 2) });
    }
pub unsafe fn APC_Open_Door(this: *mut Self) {
        (unsafe { UnitClass::Validate((this).cast_const()) });
        if (!((*this).get_IsDriving() != 0)) && (!((*this).get_IsRotating() != 0)) {
            if (((unsafe { FacingClass::to_DirType(&raw const (*this).PrimaryFacing) }) as i32)
                == (DirType_DIR_NW as i32))
                || (((unsafe { FacingClass::to_DirType(&raw const (*this).PrimaryFacing) }) as i32)
                    == (DirType_DIR_NE as i32))
            {
                (unsafe { TechnoClass::Open_Door((this as *mut TechnoClass), 10, 2) });
            } else {
                (unsafe { TechnoClass::Open_Door((this as *mut TechnoClass), 1, 2) });
            }
        }
    }
unsafe fn Remap_Table(&mut self) -> *const c_void {
        (unsafe { UnitClass::Validate((self as *mut UnitClass).cast_const()) });
        if (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) }) as i32)
            == (UnitType_UNIT_MCV as i32))
            || (((unsafe { UnitClass::to_UnitType(&raw const (*(self as *mut UnitClass))) })
                as i32)
                == (UnitType_UNIT_HARVESTER as i32))
        {
            return (unsafe {
                let _blushing: bool = (self.get_IsBlushing() != 0);
                HouseClass::Remap_Table(&raw mut (*self.House), _blushing, false)
            });
        }
        return (unsafe { TarComClass::Remap_Table((self as *mut UnitClass as *mut TarComClass)) });
    }
pub unsafe fn Crew_Type(&self) -> InfantryType {
        (unsafe { UnitClass::Validate((self as *const UnitClass)) });
        if (((*self.Class).Primary as i32) == (WeaponType_WEAPON_NONE as i32)) {
            if ((unsafe { Random_Pick_125(0, 1) }) == (0)) {
                return (InfantryType_INFANTRY_C1);
            } else {
                return (InfantryType_INFANTRY_C7);
            }
        }
        return (unsafe { TechnoClass::Crew_Type((self as *const UnitClass as *const TechnoClass)) });
    }
pub unsafe fn What_Am_I(&self) -> RTTIType {
        (unsafe { UnitClass::Validate((self as *const UnitClass)) });
        return (RTTIType_RTTI_UNIT);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _gunboat_131_SyncCell<T>(T);
impl<T> std::ops::Deref for _gunboat_131_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _gunboat_131_SyncCell<T> {}
unsafe impl<T> Send for _gunboat_131_SyncCell<T> {}

unsafe fn __static_init__gunboat_131() -> _gunboat_131_SyncCell<[i16; 5]> {
    _gunboat_131_SyncCell(unsafe {
    [(-3_i32 as i16), (-2_i32 as i16), 2_i16, 3_i16, 32767_i16]

    })
}

/// The static, initialised exactly once.
pub static _gunboat_131: std::sync::OnceLock<_gunboat_131_SyncCell<[i16; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _gunboat_131_get() -> &'static [i16; 5] {
    &_gunboat_131.get_or_init(|| unsafe { __static_init__gunboat_131() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _gunboat_131_get_mut() -> &'static mut [i16; 5] {
    let cell = _gunboat_131.get_or_init(|| unsafe { __static_init__gunboat_131() });
    &mut (*(cell as *const _gunboat_131_SyncCell<[i16; 5]> as *mut _gunboat_131_SyncCell<[i16; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _hstage_135_SyncCell<T>(T);
impl<T> std::ops::Deref for _hstage_135_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _hstage_135_SyncCell<T> {}
unsafe impl<T> Send for _hstage_135_SyncCell<T> {}

unsafe fn __static_init__hstage_135() -> _hstage_135_SyncCell<[c_char; 6]> {
    _hstage_135_SyncCell(unsafe {
        [
            (0 as c_char),
            (1 as c_char),
            (2 as c_char),
            (3 as c_char),
            (2 as c_char),
            (1 as c_char),
        ]

    })
}

/// The static, initialised exactly once.
pub static _hstage_135: std::sync::OnceLock<_hstage_135_SyncCell<[c_char; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _hstage_135_get() -> &'static [c_char; 6] {
    &_hstage_135.get_or_init(|| unsafe { __static_init__hstage_135() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _hstage_135_get_mut() -> &'static mut [c_char; 6] {
    let cell = _hstage_135.get_or_init(|| unsafe { __static_init__hstage_135() });
    &mut (*(cell as *const _hstage_135_SyncCell<[c_char; 6]> as *mut _hstage_135_SyncCell<[c_char; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _response_140_SyncCell<T>(T);
impl<T> std::ops::Deref for _response_140_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _response_140_SyncCell<T> {}
unsafe impl<T> Send for _response_140_SyncCell<T> {}

unsafe fn __static_init__response_140() -> _response_140_SyncCell<[VocType; 6]> {
    _response_140_SyncCell(unsafe {
    [
        VocType_VOC_VEHIC,
        VocType_VOC_UNIT,
        VocType_VOC_YESSIR,
        VocType_VOC_YESSIR,
        VocType_VOC_YESSIR,
        VocType_VOC_AWAIT,
    ]

    })
}

/// The static, initialised exactly once.
pub static _response_140: std::sync::OnceLock<_response_140_SyncCell<[VocType; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _response_140_get() -> &'static [VocType; 6] {
    &_response_140.get_or_init(|| unsafe { __static_init__response_140() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _response_140_get_mut() -> &'static mut [VocType; 6] {
    let cell = _response_140.get_or_init(|| unsafe { __static_init__response_140() });
    &mut (*(cell as *const _response_140_SyncCell<[VocType; 6]> as *mut _response_140_SyncCell<[VocType; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _response_143_SyncCell<T>(T);
impl<T> std::ops::Deref for _response_143_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _response_143_SyncCell<T> {}
unsafe impl<T> Send for _response_143_SyncCell<T> {}

unsafe fn __static_init__response_143() -> _response_143_SyncCell<[VocType; 6]> {
    _response_143_SyncCell(unsafe {
    [
        VocType_VOC_MOVEOUT,
        VocType_VOC_MOVEOUT,
        VocType_VOC_MOVEOUT,
        VocType_VOC_ACKNOWL,
        VocType_VOC_AFFIRM,
        VocType_VOC_AFFIRM,
    ]

    })
}

/// The static, initialised exactly once.
pub static _response_143: std::sync::OnceLock<_response_143_SyncCell<[VocType; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _response_143_get() -> &'static [VocType; 6] {
    &_response_143.get_or_init(|| unsafe { __static_init__response_143() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _response_143_get_mut() -> &'static mut [VocType; 6] {
    let cell = _response_143.get_or_init(|| unsafe { __static_init__response_143() });
    &mut (*(cell as *const _response_143_SyncCell<[VocType; 6]> as *mut _response_143_SyncCell<[VocType; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _response_144_SyncCell<T>(T);
impl<T> std::ops::Deref for _response_144_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _response_144_SyncCell<T> {}
unsafe impl<T> Send for _response_144_SyncCell<T> {}

unsafe fn __static_init__response_144() -> _response_144_SyncCell<[VocType; 5]> {
    _response_144_SyncCell(unsafe {
    [
        VocType_VOC_AFFIRM,
        VocType_VOC_ACKNOWL,
        VocType_VOC_YESSIR,
        VocType_VOC_YESSIR,
        VocType_VOC_YESSIR,
    ]

    })
}

/// The static, initialised exactly once.
pub static _response_144: std::sync::OnceLock<_response_144_SyncCell<[VocType; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _response_144_get() -> &'static [VocType; 5] {
    &_response_144.get_or_init(|| unsafe { __static_init__response_144() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _response_144_get_mut() -> &'static mut [VocType; 5] {
    let cell = _response_144.get_or_init(|| unsafe { __static_init__response_144() });
    &mut (*(cell as *const _response_144_SyncCell<[VocType; 5]> as *mut _response_144_SyncCell<[VocType; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _desired_to_actual_154_SyncCell<T>(T);
impl<T> std::ops::Deref for _desired_to_actual_154_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _desired_to_actual_154_SyncCell<T> {}
unsafe impl<T> Send for _desired_to_actual_154_SyncCell<T> {}

unsafe fn __static_init__desired_to_actual_154() -> _desired_to_actual_154_SyncCell<[DirType; 8]> {
    _desired_to_actual_154_SyncCell(unsafe {
        [
            DirType_DIR_S,
            DirType_DIR_SW,
            DirType_DIR_NW,
            DirType_DIR_NW,
            DirType_DIR_NE,
            DirType_DIR_NE,
            DirType_DIR_NE,
            DirType_DIR_SE,
        ]

    })
}

/// The static, initialised exactly once.
pub static _desired_to_actual_154: std::sync::OnceLock<_desired_to_actual_154_SyncCell<[DirType; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _desired_to_actual_154_get() -> &'static [DirType; 8] {
    &_desired_to_actual_154.get_or_init(|| unsafe { __static_init__desired_to_actual_154() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _desired_to_actual_154_get_mut() -> &'static mut [DirType; 8] {
    let cell = _desired_to_actual_154.get_or_init(|| unsafe { __static_init__desired_to_actual_154() });
    &mut (*(cell as *const _desired_to_actual_154_SyncCell<[DirType; 8]> as *mut _desired_to_actual_154_SyncCell<[DirType; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VTable_126_SyncCell<T>(T);
impl<T> std::ops::Deref for VTable_126_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VTable_126_SyncCell<T> {}
unsafe impl<T> Send for VTable_126_SyncCell<T> {}

unsafe fn __static_init_VTable_126() -> VTable_126_SyncCell<*mut c_void> {
    VTable_126_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static VTable_126: std::sync::OnceLock<VTable_126_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VTable_126_get() -> &'static *mut c_void {
    &VTable_126.get_or_init(|| unsafe { __static_init_VTable_126() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VTable_126_get_mut() -> &'static mut *mut c_void {
    let cell = VTable_126.get_or_init(|| unsafe { __static_init_VTable_126() });
    &mut (*(cell as *const VTable_126_SyncCell<*mut c_void> as *mut VTable_126_SyncCell<*mut c_void>)).0
}

pub unsafe fn Recoil_Adjust_136(mut dir: DirType, x: *mut i32, y: *mut i32) {
    let mut index: i32 = (unsafe { Facing_To_32_133(dir) });
    (*x) +=
        ((*_adjust_163_get_mut())[(index) as usize].X as i32);
    (*y) +=
        ((*_adjust_163_get_mut())[(index) as usize].Y as i32);
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_162 {
    pub X: i8,
    pub Y: i8,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _adjust_163_SyncCell<T>(T);
impl<T> std::ops::Deref for _adjust_163_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _adjust_163_SyncCell<T> {}
unsafe impl<T> Send for _adjust_163_SyncCell<T> {}

unsafe fn __static_init__adjust_163() -> _adjust_163_SyncCell<[anon_162; 32]> {
    _adjust_163_SyncCell(unsafe {
    [
        anon_162 { X: 0_i8, Y: 1_i8 },
        anon_162 { X: 0_i8, Y: 1_i8 },
        anon_162 { X: 0_i8, Y: 1_i8 },
        anon_162 {
            X: (-1_i32 as i8),
            Y: 1_i8,
        },
        anon_162 {
            X: (-1_i32 as i8),
            Y: 1_i8,
        },
        anon_162 {
            X: (-1_i32 as i8),
            Y: 1_i8,
        },
        anon_162 {
            X: (-1_i32 as i8),
            Y: 0_i8,
        },
        anon_162 {
            X: (-1_i32 as i8),
            Y: 0_i8,
        },
        anon_162 {
            X: (-1_i32 as i8),
            Y: 0_i8,
        },
        anon_162 {
            X: (-1_i32 as i8),
            Y: 0_i8,
        },
        anon_162 {
            X: (-1_i32 as i8),
            Y: (-1_i32 as i8),
        },
        anon_162 {
            X: (-1_i32 as i8),
            Y: (-1_i32 as i8),
        },
        anon_162 {
            X: (-1_i32 as i8),
            Y: (-1_i32 as i8),
        },
        anon_162 {
            X: (-1_i32 as i8),
            Y: (-1_i32 as i8),
        },
        anon_162 {
            X: (-1_i32 as i8),
            Y: (-1_i32 as i8),
        },
        anon_162 {
            X: 0_i8,
            Y: (-1_i32 as i8),
        },
        anon_162 {
            X: 0_i8,
            Y: (-1_i32 as i8),
        },
        anon_162 {
            X: 0_i8,
            Y: (-1_i32 as i8),
        },
        anon_162 {
            X: 0_i8,
            Y: (-1_i32 as i8),
        },
        anon_162 {
            X: 1_i8,
            Y: (-1_i32 as i8),
        },
        anon_162 {
            X: 1_i8,
            Y: (-1_i32 as i8),
        },
        anon_162 {
            X: 1_i8,
            Y: (-1_i32 as i8),
        },
        anon_162 { X: 1_i8, Y: 0_i8 },
        anon_162 { X: 1_i8, Y: 0_i8 },
        anon_162 { X: 1_i8, Y: 0_i8 },
        anon_162 { X: 1_i8, Y: 0_i8 },
        anon_162 { X: 1_i8, Y: 1_i8 },
        anon_162 { X: 1_i8, Y: 1_i8 },
        anon_162 { X: 1_i8, Y: 1_i8 },
        anon_162 { X: 1_i8, Y: 1_i8 },
        anon_162 { X: 0_i8, Y: 1_i8 },
        anon_162 { X: 0_i8, Y: 1_i8 },
    ]

    })
}

/// The static, initialised exactly once.
pub static _adjust_163: std::sync::OnceLock<_adjust_163_SyncCell<[anon_162; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _adjust_163_get() -> &'static [anon_162; 32] {
    &_adjust_163.get_or_init(|| unsafe { __static_init__adjust_163() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _adjust_163_get_mut() -> &'static mut [anon_162; 32] {
    let cell = _adjust_163.get_or_init(|| unsafe { __static_init__adjust_163() });
    &mut (*(cell as *const _adjust_163_SyncCell<[anon_162; 32]> as *mut _adjust_163_SyncCell<[anon_162; 32]>)).0
}
pub unsafe fn Turret_Adjust_137(mut dir: DirType, x: *mut i32, y: *mut i32) {
    let mut index: i32 = (unsafe { Facing_To_32_133(dir) });
    (*x) +=
        ((*_adjust_165_get_mut())[(index) as usize].X as i32);
    (*y) +=
        ((*_adjust_165_get_mut())[(index) as usize].Y as i32);
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_164 {
    pub X: i8,
    pub Y: i8,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _adjust_165_SyncCell<T>(T);
impl<T> std::ops::Deref for _adjust_165_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _adjust_165_SyncCell<T> {}
unsafe impl<T> Send for _adjust_165_SyncCell<T> {}

unsafe fn __static_init__adjust_165() -> _adjust_165_SyncCell<[anon_164; 32]> {
    _adjust_165_SyncCell(unsafe {
    [
        anon_164 { X: 1_i8, Y: 2_i8 },
        anon_164 {
            X: (-1_i32 as i8),
            Y: 1_i8,
        },
        anon_164 {
            X: (-2_i32 as i8),
            Y: 0_i8,
        },
        anon_164 {
            X: (-3_i32 as i8),
            Y: 0_i8,
        },
        anon_164 {
            X: (-3_i32 as i8),
            Y: 1_i8,
        },
        anon_164 {
            X: (-4_i32 as i8),
            Y: (-1_i32 as i8),
        },
        anon_164 {
            X: (-4_i32 as i8),
            Y: (-1_i32 as i8),
        },
        anon_164 {
            X: (-5_i32 as i8),
            Y: (-2_i32 as i8),
        },
        anon_164 {
            X: (-5_i32 as i8),
            Y: (-3_i32 as i8),
        },
        anon_164 {
            X: (-5_i32 as i8),
            Y: (-3_i32 as i8),
        },
        anon_164 {
            X: (-3_i32 as i8),
            Y: (-3_i32 as i8),
        },
        anon_164 {
            X: (-3_i32 as i8),
            Y: (-4_i32 as i8),
        },
        anon_164 {
            X: (-3_i32 as i8),
            Y: (-4_i32 as i8),
        },
        anon_164 {
            X: (-3_i32 as i8),
            Y: (-5_i32 as i8),
        },
        anon_164 {
            X: (-2_i32 as i8),
            Y: (-5_i32 as i8),
        },
        anon_164 {
            X: (-1_i32 as i8),
            Y: (-5_i32 as i8),
        },
        anon_164 {
            X: 0_i8,
            Y: (-5_i32 as i8),
        },
        anon_164 {
            X: 1_i8,
            Y: (-6_i32 as i8),
        },
        anon_164 {
            X: 2_i8,
            Y: (-5_i32 as i8),
        },
        anon_164 {
            X: 3_i8,
            Y: (-5_i32 as i8),
        },
        anon_164 {
            X: 4_i8,
            Y: (-5_i32 as i8),
        },
        anon_164 {
            X: 6_i8,
            Y: (-4_i32 as i8),
        },
        anon_164 {
            X: 6_i8,
            Y: (-3_i32 as i8),
        },
        anon_164 {
            X: 6_i8,
            Y: (-3_i32 as i8),
        },
        anon_164 {
            X: 6_i8,
            Y: (-3_i32 as i8),
        },
        anon_164 {
            X: 5_i8,
            Y: (-1_i32 as i8),
        },
        anon_164 {
            X: 5_i8,
            Y: (-1_i32 as i8),
        },
        anon_164 { X: 4_i8, Y: 0_i8 },
        anon_164 { X: 3_i8, Y: 0_i8 },
        anon_164 { X: 2_i8, Y: 0_i8 },
        anon_164 { X: 2_i8, Y: 1_i8 },
        anon_164 { X: 1_i8, Y: 2_i8 },
    ]

    })
}

/// The static, initialised exactly once.
pub static _adjust_165: std::sync::OnceLock<_adjust_165_SyncCell<[anon_164; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _adjust_165_get() -> &'static [anon_164; 32] {
    &_adjust_165.get_or_init(|| unsafe { __static_init__adjust_165() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _adjust_165_get_mut() -> &'static mut [anon_164; 32] {
    let cell = _adjust_165.get_or_init(|| unsafe { __static_init__adjust_165() });
    &mut (*(cell as *const _adjust_165_SyncCell<[anon_164; 32]> as *mut _adjust_165_SyncCell<[anon_164; 32]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _offset_count_166_SyncCell<T>(T);
impl<T> std::ops::Deref for _offset_count_166_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _offset_count_166_SyncCell<T> {}
unsafe impl<T> Send for _offset_count_166_SyncCell<T> {}

unsafe fn __static_init__offset_count_166() -> _offset_count_166_SyncCell<i32> {
    _offset_count_166_SyncCell(unsafe {  36
    })
}

/// The static, initialised exactly once.
pub static _offset_count_166: std::sync::OnceLock<_offset_count_166_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _offset_count_166_get() -> &'static i32 {
    &_offset_count_166.get_or_init(|| unsafe { __static_init__offset_count_166() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _offset_count_166_get_mut() -> &'static mut i32 {
    let cell = _offset_count_166.get_or_init(|| unsafe { __static_init__offset_count_166() });
    &mut (*(cell as *const _offset_count_166_SyncCell<i32> as *mut _offset_count_166_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _offsets_167_SyncCell<T>(T);
impl<T> std::ops::Deref for _offsets_167_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _offsets_167_SyncCell<T> {}
unsafe impl<T> Send for _offsets_167_SyncCell<T> {}

unsafe fn __static_init__offsets_167() -> _offsets_167_SyncCell<[i32; 37]> {
    _offsets_167_SyncCell(unsafe {
    [
        ((-((1) << (6))) * (1)),
        ((-((1) << (6))) * (2)),
        ((-(((1) << (6)) * (2))) + (1)),
        ((-(((1) << (6)) * (2))) - (1)),
        ((-((1) << (6))) * (3)),
        ((-(((1) << (6)) * (3))) + (1)),
        ((-(((1) << (6)) * (3))) - (1)),
        ((-(((1) << (6)) * (3))) + (2)),
        ((-(((1) << (6)) * (3))) - (2)),
        ((-((1) << (6))) * (4)),
        ((-(((1) << (6)) * (4))) + (1)),
        ((-(((1) << (6)) * (4))) - (1)),
        ((-(((1) << (6)) * (4))) + (2)),
        ((-(((1) << (6)) * (4))) - (2)),
        (((1) << (6)) * (1)),
        (((1) << (6)) * (2)),
        ((((1) << (6)) * (2)) + (1)),
        ((((1) << (6)) * (2)) - (1)),
        (((1) << (6)) * (3)),
        ((((1) << (6)) * (3)) + (1)),
        ((((1) << (6)) * (3)) - (1)),
        ((((1) << (6)) * (3)) + (2)),
        ((((1) << (6)) * (3)) - (2)),
        (((1) << (6)) * (4)),
        ((((1) << (6)) * (4)) + (1)),
        ((((1) << (6)) * (4)) - (1)),
        ((((1) << (6)) * (4)) + (2)),
        ((((1) << (6)) * (4)) - (2)),
        -1_i32,
        -2_i32,
        -3_i32,
        -4_i32,
        1,
        2,
        3,
        4,
        0,
    ]

    })
}

/// The static, initialised exactly once.
pub static _offsets_167: std::sync::OnceLock<_offsets_167_SyncCell<[i32; 37]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _offsets_167_get() -> &'static [i32; 37] {
    &_offsets_167.get_or_init(|| unsafe { __static_init__offsets_167() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _offsets_167_get_mut() -> &'static mut [i32; 37] {
    let cell = _offsets_167.get_or_init(|| unsafe { __static_init__offsets_167() });
    &mut (*(cell as *const _offsets_167_SyncCell<[i32; 37]> as *mut _offsets_167_SyncCell<[i32; 37]>)).0
}

pub type UnitMissionUnloadState = u32;
pub const UnitMissionUnloadState_INITIAL_CHECK: UnitMissionUnloadState = 0;
pub const UnitMissionUnloadState_MANEUVERING: UnitMissionUnloadState = 1;
pub const UnitMissionUnloadState_OPENING_DOOR: UnitMissionUnloadState = 2;
pub const UnitMissionUnloadState_UNLOADING: UnitMissionUnloadState = 3;
pub const UnitMissionUnloadState_CLOSING_DOOR: UnitMissionUnloadState = 4;

pub type UnitMissionHarvestState = u32;
pub const UnitMissionHarvestState_LOOKING: UnitMissionHarvestState = 0;
pub const UnitMissionHarvestState_HARVESTING: UnitMissionHarvestState = 1;
pub const UnitMissionHarvestState_FINDHOME: UnitMissionHarvestState = 2;
pub const UnitMissionHarvestState_HEADINGHOME: UnitMissionHarvestState = 3;
pub const UnitMissionHarvestState_GOINGTOIDLE: UnitMissionHarvestState = 4;

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExitRepair_175_SyncCell<T>(T);
impl<T> std::ops::Deref for ExitRepair_175_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExitRepair_175_SyncCell<T> {}
unsafe impl<T> Send for ExitRepair_175_SyncCell<T> {}

unsafe fn __static_init_ExitRepair_175() -> ExitRepair_175_SyncCell<[i16; 8]> {
    ExitRepair_175_SyncCell(unsafe {
    [
        ((((-2_i32) * ((1) << (6))) + (0)) as i16),
        ((((-1_i32) * ((1) << (6))) + (1)) as i16),
        ((((0) * ((1) << (6))) + (2)) as i16),
        ((((1) * ((1) << (6))) + (1)) as i16),
        ((((2) * ((1) << (6))) + (0)) as i16),
        ((((1) * ((1) << (6))) + (-1_i32)) as i16),
        ((((0) * ((1) << (6))) + (-2_i32)) as i16),
        ((((-1_i32) * ((1) << (6))) + (-1_i32)) as i16),
    ]

    })
}

/// The static, initialised exactly once.
pub static ExitRepair_175: std::sync::OnceLock<ExitRepair_175_SyncCell<[i16; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExitRepair_175_get() -> &'static [i16; 8] {
    &ExitRepair_175.get_or_init(|| unsafe { __static_init_ExitRepair_175() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExitRepair_175_get_mut() -> &'static mut [i16; 8] {
    let cell = ExitRepair_175.get_or_init(|| unsafe { __static_init_ExitRepair_175() });
    &mut (*(cell as *const ExitRepair_175_SyncCell<[i16; 8]> as *mut ExitRepair_175_SyncCell<[i16; 8]>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *ANIMATION_STAGES_23_get();
    *BACKUP_INTO_REFINERY_26_get();
    *OUT_OF_REFINERY_27_get();
    *OUT_OF_WEAPON_FACTORY_28_get();
    *ACTION_WINLOSE_29_get();
    *STEP_COUNT_31_get();
    *FULL_LOAD_CREDITS_32_get();
    *TIBERIUM_STEP_33_get();
    *PRIMARY_37_get();
    *ARCHIVE_38_get();
    *SELL_39_get();
    *VTable_126_get();
}
